//! Tantivy-powered full-text search across cards, bookmarks and notes.
//! The index lives in RAM and is rebuilt whenever workspace data changes.

use std::collections::HashSet;

use tantivy::collector::DocSetCollector;
use tantivy::query::QueryParser;
use tantivy::schema::{Field, Schema, Value, STORED, STRING, TEXT};
use tantivy::{doc, Index, IndexReader, TantivyDocument};

use crate::models::kanban::find_label;
use crate::storage::WorkspaceData;

#[derive(Default, Debug)]
pub struct SearchResults {
    pub cards: HashSet<String>,
    pub bookmarks: HashSet<String>,
    pub notes: HashSet<String>,
}

pub struct SearchEngine {
    schema: Schema,
    kind_field: Field,
    id_field: Field,
    title_field: Field,
    body_field: Field,
    index: Index,
    reader: Option<IndexReader>,
}

impl SearchEngine {
    pub fn new() -> Self {
        let mut sb = Schema::builder();
        let kind_field = sb.add_text_field("kind", STRING | STORED);
        let id_field = sb.add_text_field("id", STRING | STORED);
        let title_field = sb.add_text_field("title", TEXT);
        let body_field = sb.add_text_field("body", TEXT);
        let schema = sb.build();
        let index = Index::create_in_ram(schema.clone());
        let reader = index.reader().ok();
        Self {
            schema,
            kind_field,
            id_field,
            title_field,
            body_field,
            index,
            reader,
        }
    }

    /// Rebuild the whole in-memory index from the workspace data.
    pub fn reindex(&mut self, data: &WorkspaceData) {
        let index = Index::create_in_ram(self.schema.clone());
        let mut writer = match index.writer::<TantivyDocument>(50_000_000) {
            Ok(w) => w,
            Err(_) => return,
        };

        for card in &data.cards {
            let mut body = format!("{}\n{}", card.description, card.assignee_name);
            for lid in &card.label_ids {
                if let Some(def) = find_label(lid) {
                    body.push('\n');
                    body.push_str(def.name);
                }
            }
            if let Some(p) = data.projects.iter().find(|p| p.id == card.project_id) {
                body.push('\n');
                body.push_str(&p.name);
            }
            if let Some(l) = data.lists.iter().find(|l| l.id == card.list_id) {
                body.push('\n');
                body.push_str(&l.title);
            }
            let _ = writer.add_document(doc!(
                self.kind_field => "card",
                self.id_field => card.id.as_str(),
                self.title_field => card.title.as_str(),
                self.body_field => body.as_str(),
            ));
        }

        for bm in &data.bookmarks {
            let collection_name = data
                .collections
                .iter()
                .find(|c| c.id == bm.collection_id)
                .map(|c| c.name.as_str())
                .unwrap_or("");
            let body = format!(
                "{}\n{}\n{}\n{}\n{}",
                bm.url,
                bm.excerpt,
                bm.domain,
                bm.tags.join(" "),
                collection_name,
            );
            let _ = writer.add_document(doc!(
                self.kind_field => "bookmark",
                self.id_field => bm.id.as_str(),
                self.title_field => bm.title.as_str(),
                self.body_field => body.as_str(),
            ));
        }

        for note in &data.notes {
            let _ = writer.add_document(doc!(
                self.kind_field => "note",
                self.id_field => note.id.as_str(),
                self.title_field => note.title.as_str(),
                self.body_field => note.content.as_str(),
            ));
        }

        if writer.commit().is_err() {
            return;
        }
        drop(writer);

        self.index = index;
        self.reader = self.index.reader().ok();
    }

    /// Search the index; returns matching ids grouped by entity kind.
    /// An empty query yields empty result sets (callers show everything).
    pub fn search(&self, query: &str) -> SearchResults {
        let mut out = SearchResults::default();
        let q = query.trim();
        if q.is_empty() {
            return out;
        }
        let Some(reader) = &self.reader else {
            return out;
        };
        let parser = QueryParser::for_index(&self.index, vec![self.title_field, self.body_field]);
        let Ok(parsed) = parser.parse_query(q) else {
            return out;
        };
        let searcher = reader.searcher();
        let Ok(addrs) = searcher.search(&parsed, &DocSetCollector) else {
            return out;
        };
        for addr in addrs {
            let Ok(doc) = searcher.doc::<TantivyDocument>(addr) else {
                continue;
            };
            let kind = doc
                .get_first(self.kind_field)
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let id = doc
                .get_first(self.id_field)
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if id.is_empty() {
                continue;
            }
            let set = match kind {
                "card" => &mut out.cards,
                "bookmark" => &mut out.bookmarks,
                "note" => &mut out.notes,
                _ => continue,
            };
            set.insert(id.to_string());
        }
        out
    }
}
