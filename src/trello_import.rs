use std::collections::HashMap;
use chrono::Utc;
use serde::Deserialize;
use uuid::Uuid;

use crate::models::kanban::{
    BackgroundType, Board, BoardCard, BoardList, CardPriority, ChecklistItem,
};

#[derive(Debug, Deserialize)]
struct TrelloBoard {
    name: String,
    #[serde(default)]
    desc: String,
    #[serde(default)]
    lists: Vec<TrelloList>,
    #[serde(default)]
    cards: Vec<TrelloCard>,
    #[serde(default)]
    checklists: Vec<TrelloChecklist>,
}

#[derive(Debug, Deserialize)]
struct TrelloList {
    id: String,
    name: String,
    #[serde(default)]
    closed: bool,
    #[serde(default)]
    pos: f64,
}

#[derive(Debug, Deserialize)]
struct TrelloCard {
    id: String,
    #[serde(rename = "idList")]
    id_list: String,
    name: String,
    #[serde(default)]
    desc: String,
    #[serde(default)]
    closed: bool,
    #[serde(default)]
    pos: f64,
    #[serde(default)]
    due: Option<String>,
    #[serde(rename = "dueComplete", default)]
    due_complete: bool,
}

#[derive(Debug, Deserialize)]
struct TrelloChecklist {
    #[serde(rename = "idCard")]
    id_card: String,
    #[serde(rename = "checkItems", default)]
    check_items: Vec<TrelloCheckItem>,
}

#[derive(Debug, Deserialize)]
struct TrelloCheckItem {
    name: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    pos: f64,
}

pub struct ImportedTrelloData {
    pub board: Board,
    pub lists: Vec<BoardList>,
    pub cards: Vec<BoardCard>,
    pub checklists: Vec<ChecklistItem>,
}

pub fn parse_trello_json(
    json_str: &str,
    owner_id: &str,
    default_project_id: &str,
) -> Result<ImportedTrelloData, String> {
    let trello: TrelloBoard =
        serde_json::from_str(json_str).map_err(|e| format!("Lỗi đọc JSON Trello: {}", e))?;

    let now = Utc::now().timestamp();
    let board_id = Uuid::new_v4().to_string();

    let board = Board {
        id: board_id.clone(),
        title: if trello.name.trim().is_empty() {
            "Trello Import".to_string()
        } else {
            trello.name.trim().to_string()
        },
        description: trello.desc,
        owner_id: owner_id.to_string(),
        background_type: BackgroundType::Image,
        background_value: "assets/images/board_cover_slate_horizon_1798332412763.jpg".to_string(),
        starred: false,
        archived: false,
        position: now,
        created_at: now,
        updated_at: now,
    };

    let mut list_id_map: HashMap<String, String> = HashMap::new();
    let mut lists = Vec::new();
    for tl in trello.lists.into_iter().filter(|l| !l.closed) {
        let new_list_id = Uuid::new_v4().to_string();
        list_id_map.insert(tl.id, new_list_id.clone());
        lists.push(BoardList {
            id: new_list_id,
            board_id: board_id.clone(),
            owner_id: owner_id.to_string(),
            title: tl.name,
            position: (tl.pos * 100.0) as i64,
            wip_limit: 0,
            archived: false,
            created_at: now,
            updated_at: now,
        });
    }

    let mut card_id_map: HashMap<String, String> = HashMap::new();
    let mut cards = Vec::new();
    for tc in trello.cards.into_iter().filter(|c| !c.closed) {
        let Some(mapped_list_id) = list_id_map.get(&tc.id_list) else {
            continue;
        };
        let new_card_id = Uuid::new_v4().to_string();
        card_id_map.insert(tc.id, new_card_id.clone());

        let due_date = tc
            .due
            .as_deref()
            .and_then(|d| d.get(0..10))
            .unwrap_or("")
            .to_string();

        cards.push(BoardCard {
            id: new_card_id,
            board_id: board_id.clone(),
            list_id: mapped_list_id.clone(),
            project_id: default_project_id.to_string(),
            owner_id: owner_id.to_string(),
            title: tc.name,
            description: tc.desc,
            position: (tc.pos * 100.0) as i64,
            priority: CardPriority::Medium,
            cover_color: String::new(),
            label_ids: vec![],
            attached_bookmark_ids: vec![],
            due_date,
            is_completed: tc.due_complete,
            assignee_name: String::new(),
            checklist_total: 0,
            checklist_done: 0,
            comment_count: 0,
            archived: false,
            created_at: now,
            updated_at: now,
        });
    }

    let mut checklists = Vec::new();
    for cl in trello.checklists {
        let Some(mapped_card_id) = card_id_map.get(&cl.id_card) else {
            continue;
        };
        for item in cl.check_items {
            let done = item.state == "complete";
            if let Some(card) = cards.iter_mut().find(|c| &c.id == mapped_card_id) {
                card.checklist_total += 1;
                if done {
                    card.checklist_done += 1;
                }
            }
            checklists.push(ChecklistItem {
                id: Uuid::new_v4().to_string(),
                board_id: board_id.clone(),
                card_id: mapped_card_id.clone(),
                owner_id: owner_id.to_string(),
                text: item.name,
                done,
                position: (item.pos * 100.0) as i64,
                created_at: now,
                updated_at: now,
            });
        }
    }

    Ok(ImportedTrelloData {
        board,
        lists,
        cards,
        checklists,
    })
}

#[derive(Debug, Clone, Deserialize)]
pub struct TrelloBoardSummary {
    pub id: String,
    pub name: String,
}

pub async fn fetch_trello_boards(
    api_key: String,
    token: String,
) -> Result<Vec<TrelloBoardSummary>, String> {
    if api_key.trim().is_empty() || token.trim().is_empty() {
        return Err("Vui lòng nhập Trello API Key và Token.".to_string());
    }
    let url = format!(
        "https://api.trello.com/1/members/me/boards?filter=open&fields=id,name&key={}&token={}",
        api_key.trim(),
        token.trim()
    );
    let resp = reqwest::get(&url)
        .await
        .map_err(|e| format!("Lỗi kết nối Trello API: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Trello API trả về lỗi: {}", resp.status()));
    }
    resp.json::<Vec<TrelloBoardSummary>>()
        .await
        .map_err(|e| format!("Lỗi đọc danh sách board: {}", e))
}

pub fn extract_trello_board_id(input: &str) -> String {
    let trimmed = input.trim();
    if let Some(rest) = trimmed.split("/b/").nth(1) {
        return rest.split('/').next().unwrap_or(trimmed).to_string();
    }
    trimmed.to_string()
}

pub async fn fetch_trello_board_from_api(
    api_key: String,
    token: String,
    board_input: String,
) -> Result<String, String> {
    let board_id = extract_trello_board_id(&board_input);
    if board_id.is_empty() || api_key.trim().is_empty() || token.trim().is_empty() {
        return Err("Vui lòng nhập đầy đủ API Key, Token và Board ID/URL.".to_string());
    }

    let url = format!(
        "https://api.trello.com/1/boards/{}?lists=open&cards=open&checklists=all&key={}&token={}",
        board_id,
        api_key.trim(),
        token.trim()
    );

    let resp = reqwest::get(&url)
        .await
        .map_err(|e| format!("Lỗi kết nối Trello API: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Trello API trả về lỗi: {}", resp.status()));
    }

    resp.text()
        .await
        .map_err(|e| format!("Lỗi đọc dữ liệu Trello API: {}", e))
}
