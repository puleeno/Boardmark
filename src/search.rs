//! Tantivy-powered full-text search across cards, bookmarks and notes.
//! The index lives in RAM and is rebuilt whenever workspace data changes.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Arc;

use tantivy::collector::DocSetCollector;
use tantivy::query::{BooleanQuery, Occur, Query, RegexQuery};
use tantivy::schema::{Field, Schema, Value, STORED, STRING, TEXT};
use tantivy::{doc, Index, IndexReader, TantivyDocument};
use unicode_normalization::UnicodeNormalization;

use crate::models::kanban::find_label;
use crate::storage::WorkspaceData;

/// Tên thẻ theo id — ưu tiên thẻ custom của board, fallback về
/// BOARD_LABELS cho dữ liệu cũ chưa migrate.
fn label_name(data: &WorkspaceData, label_id: &str) -> Option<String> {
    if let Some(l) = data
        .boards
        .iter()
        .flat_map(|b| b.labels.iter())
        .find(|l| l.id == label_id)
    {
        return Some(l.name.clone());
    }
    find_label(label_id).map(|d| d.name.to_string())
}

#[derive(Default, Debug)]
pub struct SearchResults {
    pub cards: HashSet<String>,
    pub bookmarks: HashSet<String>,
    pub notes: HashSet<String>,
    pub projects: HashSet<String>,
    pub contacts: HashSet<String>,
    pub accounts: HashSet<String>,
}

pub struct SearchEngine {
    schema: Schema,
    kind_field: Field,
    id_field: Field,
    title_field: Field,
    body_field: Field,
    index: Index,
    reader: Option<IndexReader>,
    /// Cache kết quả của query gần nhất — search() được gọi mỗi frame nên
    /// phải tránh chạy RegexQuery lặp lại khi query không đổi.
    cache: RefCell<Option<(String, Arc<SearchResults>)>>,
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
            cache: RefCell::new(None),
        }
    }

    /// Rebuild the whole in-memory index from the workspace data.
    pub fn reindex(&mut self, data: &WorkspaceData) {
        let index = Index::create_in_ram(self.schema.clone());
        let mut writer = match index.writer::<TantivyDocument>(50_000_000) {
            Ok(w) => w,
            Err(_) => return,
        };

        // Group checklist items and comments by card so card search also
        // matches their full text content (comment text and author).
        let mut card_extra: std::collections::HashMap<&str, String> =
            std::collections::HashMap::new();
        for item in &data.checklists {
            card_extra
                .entry(item.card_id.as_str())
                .or_default()
                .push_str(&format!("\n{}", item.text));
        }
        for cmt in &data.comments {
            let extra = card_extra.entry(cmt.card_id.as_str()).or_default();
            extra.push_str(&format!("\n{}", cmt.text));
            extra.push_str(&format!("\n{}", cmt.author_name));
        }

        for card in &data.cards {
            let mut body = format!("{}\n{}", card.description, card.assignee_name);
            if let Some(extra) = card_extra.get(card.id.as_str()) {
                body.push_str(extra);
            }
            for lid in &card.label_ids {
                if let Some(name) = label_name(data, lid) {
                    body.push('\n');
                    body.push_str(&name);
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
            let title = normalize_text(&card.title);
            let body = normalize_text(&body);
            let _ = writer.add_document(doc!(
                self.kind_field => "card",
                self.id_field => card.id.as_str(),
                self.title_field => title.as_str(),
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
            let title = normalize_text(&bm.title);
            let body = normalize_text(&body);
            let _ = writer.add_document(doc!(
                self.kind_field => "bookmark",
                self.id_field => bm.id.as_str(),
                self.title_field => title.as_str(),
                self.body_field => body.as_str(),
            ));
        }

        for project in &data.projects {
            let body = format!("{}\n{}", project.description, project.tags.join(" "));
            let title = normalize_text(&project.name);
            let body = normalize_text(&body);
            let _ = writer.add_document(doc!(
                self.kind_field => "project",
                self.id_field => project.id.as_str(),
                self.title_field => title.as_str(),
                self.body_field => body.as_str(),
            ));
        }

        for note in &data.notes {
            let mut body = note.content.clone();
            for item in &note.checklist {
                body.push('\n');
                body.push_str(&item.text);
            }
            let title = normalize_text(&note.title);
            let body = normalize_text(&body);
            let _ = writer.add_document(doc!(
                self.kind_field => "note",
                self.id_field => note.id.as_str(),
                self.title_field => title.as_str(),
                self.body_field => body.as_str(),
            ));
        }

        for contact in &data.contacts {
            let body = format!(
                "{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
                contact.nickname,
                contact.company,
                contact.address,
                contact.phone,
                contact.facebook,
                contact.telegram,
                contact.zalo,
                contact.whatsapp,
                contact.instagram,
                contact.twitter,
            );
            let title = normalize_text(&contact.name);
            let body = normalize_text(&body);
            let _ = writer.add_document(doc!(
                self.kind_field => "contact",
                self.id_field => contact.id.as_str(),
                self.title_field => title.as_str(),
                self.body_field => body.as_str(),
            ));
        }

        for account in &data.accounts {
            // Không index các trường bí mật (password, answers, codes).
            let type_name = data
                .account_types
                .iter()
                .find(|t| t.id == account.type_id)
                .map(|t| t.name.as_str())
                .unwrap_or("");
            let body = format!(
                "{}\n{}\n{}\n{}\n{}\n{}\n{}",
                account.username,
                account.url,
                account.app,
                account.password_hint,
                account.notes,
                account.sec_q1,
                type_name,
            );
            let title = normalize_text(&account.name);
            let body = normalize_text(&body);
            let _ = writer.add_document(doc!(
                self.kind_field => "account",
                self.id_field => account.id.as_str(),
                self.title_field => title.as_str(),
                self.body_field => body.as_str(),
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
    ///
    /// Matching is substring-based per word: the query is split into
    /// alphanumeric terms (mirroring the index tokenizer), each term becomes
    /// a `.*term.*` regex over the title and body fields, and every term must
    /// match somewhere — so partial words like "rus" find "rust".
    ///
    /// Kết quả được cache theo query — gọi lại với cùng query chỉ tốn một
    /// Arc clone thay vì chạy lại RegexQuery (hàm này được gọi mỗi frame).
    pub fn search(&self, query: &str) -> Arc<SearchResults> {
        let q = query.trim();
        if let Some((cached_q, cached)) = self.cache.borrow().as_ref() {
            if cached_q == q {
                return cached.clone();
            }
        }
        let result = Arc::new(self.search_uncached(q));
        *self.cache.borrow_mut() = Some((q.to_string(), result.clone()));
        result
    }

    fn search_uncached(&self, query: &str) -> SearchResults {
        let mut out = SearchResults::default();
        let terms: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty())
            .map(|t| normalize_text(t))
            .collect();
        if terms.is_empty() {
            return out;
        }
        let Some(reader) = &self.reader else {
            return out;
        };

        let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        for term in &terms {
            let escaped = escape_regex(term);
            let pattern = format!(".*{}.*", escaped);
            let mut field_clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
            for field in [self.title_field, self.body_field] {
                if let Ok(q) = RegexQuery::from_pattern(&pattern, field) {
                    field_clauses.push((Occur::Should, Box::new(q)));
                }
            }
            if !field_clauses.is_empty() {
                clauses.push((Occur::Must, Box::new(BooleanQuery::new(field_clauses))));
            }
        }
        if clauses.is_empty() {
            return out;
        }
        let parsed: Box<dyn Query> = Box::new(BooleanQuery::new(clauses));

        let searcher = reader.searcher();
        let Ok(addrs) = searcher.search(parsed.as_ref(), &DocSetCollector) else {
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
                "project" => &mut out.projects,
                "contact" => &mut out.contacts,
                "account" => &mut out.accounts,
                _ => continue,
            };
            set.insert(id.to_string());
        }
        out
    }
}

/// Lowercase + strip Vietnamese/Unicode diacritics (NFD, drop combining
/// marks, map đ→d) so searches match with or without tone marks:
/// "khong" finds "không" and vice versa.
fn normalize_text(s: &str) -> String {
    s.nfd()
        .filter_map(|c| match c {
            // Letters that do not decompose under NFD.
            'đ' | 'Đ' => Some('d'),
            'ư' | 'Ư' => Some('u'),
            'ơ' | 'Ơ' => Some('o'),
            '\u{0300}'..='\u{036F}' => None,
            c => Some(c),
        })
        .collect::<String>()
        .to_lowercase()
}

/// Escape regex metacharacters so user input is matched literally.
fn escape_regex(term: &str) -> String {
    let mut out = String::with_capacity(term.len() * 2);
    for c in term.chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else {
            out.push('\\');
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::normalize_text;

    #[test]
    fn strips_vietnamese_diacritics() {
        assert_eq!(normalize_text("không"), "khong");
        assert_eq!(normalize_text("người"), "nguoi");
        assert_eq!(normalize_text("Đà Nẵng"), "da nang");
        assert_eq!(normalize_text("café"), "cafe");
        assert_eq!(normalize_text("đường"), "duong");
    }
}
