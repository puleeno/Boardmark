use serde::{Deserialize, Serialize};

use super::attachment::Attachment;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteChecklistItem {
    pub id: String,
    pub text: String,
    pub done: bool,
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub owner_id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub checklist: Vec<NoteChecklistItem>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    pub color: String,
    pub pinned: bool,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}
