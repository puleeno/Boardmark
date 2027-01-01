use std::cell::RefCell;
use std::rc::Rc;

use chrono::Utc;
use slint::{ComponentHandle, ModelRc, VecModel};
use uuid::Uuid;

use crate::models::account::Account;
use crate::models::bookmark::{
    extract_domain, normalize_tags, sanitize_http_url, Bookmark, BookmarkContentType,
};
use crate::models::contact::Contact;
use crate::models::kanban::{BoardCard, BoardList, CardPriority};
use crate::models::note::Note;
use crate::storage::{self, UserProfile, WorkspaceData};

slint::include_modules!();

struct AppState {
    data: WorkspaceData,
    active_board_id: String,
    rt: tokio::runtime::Runtime,
}

impl AppState {
    fn save(&self, ui_weak: slint::Weak<MainWindow>) {
        let data = self.data.clone();
        self.rt.spawn(async move {
            let res = storage::save_to_turso(data).await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    match res {
                        Ok(_) => ui.set_sync_status("Synced with Turso".into()),
                        Err(e) => ui.set_sync_status(format!("Sync error: {}", e).into()),
                    }
                }
            });
        });
    }

    fn current_uid(&self) -> String {
        self.data
            .user
            .as_ref()
            .map(|u| u.uid.clone())
            .unwrap_or_else(|| "local_user".to_string())
    }

    fn current_user_name(&self) -> String {
        self.data
            .user
            .as_ref()
            .map(|u| u.display_name.clone())
            .unwrap_or_else(|| "Puleeno".to_string())
    }
}

fn hex_to_slint_color(hex: &str) -> slint::Color {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&clean[0..2], 16),
            u8::from_str_radix(&clean[2..4], 16),
            u8::from_str_radix(&clean[4..6], 16),
        ) {
            return slint::Color::from_rgb_u8(r, g, b);
        }
    }
    slint::Color::from_rgb_u8(109, 93, 252)
}

fn refresh_ui(ui: &MainWindow, state: &AppState) {
    ui.set_is_authenticated(state.data.user.is_some());
    ui.set_user_name(state.current_user_name().into());
    ui.global::<Theme>().set_dark_mode(state.data.dark_mode);

    // Active board title
    let board_title = state
        .data
        .boards
        .iter()
        .find(|b| b.id == state.active_board_id)
        .map(|b| b.title.clone())
        .unwrap_or_else(|| "Boardmark".to_string());
    ui.set_active_board_title(board_title.into());

    // Kanban lists & cards
    let k_query = ui.get_kanban_search().to_string().trim().to_lowercase();
    let mut lists: Vec<_> = state
        .data
        .lists
        .iter()
        .filter(|l| l.board_id == state.active_board_id && !l.archived)
        .collect();
    lists.sort_by_key(|l| l.position);

    let list_models: Vec<ListColumnData> = lists
        .into_iter()
        .map(|list| {
            let mut cards: Vec<_> = state
                .data
                .cards
                .iter()
                .filter(|c| {
                    c.board_id == state.active_board_id
                        && c.list_id == list.id
                        && !c.archived
                        && (k_query.is_empty() || c.title.to_lowercase().contains(&k_query))
                })
                .collect();
            cards.sort_by_key(|c| c.position);

            let card_models: Vec<CardItemData> = cards
                .iter()
                .map(|c| CardItemData {
                    id: c.id.clone().into(),
                    list_id: c.list_id.clone().into(),
                    title: c.title.clone().into(),
                    priority_label: c.priority.label().into(),
                    priority_color: hex_to_slint_color(c.priority.color_hex()),
                    due_date: c.due_date.clone().into(),
                    is_completed: c.is_completed,
                    checklist_text: if c.checklist_total > 0 {
                        format!("{}/{}", c.checklist_done, c.checklist_total).into()
                    } else {
                        "".into()
                    },
                    comment_count: c.comment_count as i32,
                    cover_color: slint::Color::from_rgb_u8(109, 93, 252),
                    has_cover: false,
                })
                .collect();

            ListColumnData {
                id: list.id.clone().into(),
                title: list.title.clone().into(),
                card_count: card_models.len() as i32,
                cards: ModelRc::new(VecModel::from(card_models)),
            }
        })
        .collect();
    ui.set_kanban_lists(ModelRc::new(VecModel::from(list_models)));

    // Collections
    let col_models: Vec<CollectionItemData> = state
        .data
        .collections
        .iter()
        .map(|c| CollectionItemData {
            id: c.id.clone().into(),
            name: c.name.clone().into(),
        })
        .collect();
    ui.set_bm_collections(ModelRc::new(VecModel::from(col_models)));

    // Bookmarks
    let bm_q = ui.get_bm_search().to_string().trim().to_lowercase();
    let bm_scope = ui.get_bm_scope();
    let bm_col_id = ui.get_bm_active_collection_id().to_string();
    let bm_models: Vec<BookmarkItemData> = state
        .data
        .bookmarks
        .iter()
        .filter(|bm| {
            let scope_ok = match bm_scope {
                0 => !bm.archived,
                1 => !bm.archived && bm.favorite,
                2 => !bm.archived && bm.collection_id.is_empty(),
                3 => bm.archived,
                4 => !bm.archived && bm.collection_id == bm_col_id,
                _ => !bm.archived,
            };
            if !scope_ok {
                return false;
            }
            if !bm_q.is_empty() {
                return bm.title.to_lowercase().contains(&bm_q)
                    || bm.url.to_lowercase().contains(&bm_q)
                    || bm.excerpt.to_lowercase().contains(&bm_q);
            }
            true
        })
        .map(|bm| BookmarkItemData {
            id: bm.id.clone().into(),
            title: bm.title.clone().into(),
            url: bm.url.clone().into(),
            domain: bm.domain.clone().into(),
            excerpt: bm.excerpt.clone().into(),
            type_label: bm.content_type.label().into(),
            favorite: bm.favorite,
            archived: bm.archived,
        })
        .collect();
    ui.set_bm_items(ModelRc::new(VecModel::from(bm_models)));

    // Notes
    let n_q = ui.get_note_search().to_string().trim().to_lowercase();
    let mut notes: Vec<_> = state
        .data
        .notes
        .iter()
        .filter(|n| {
            !n.archived
                && (n_q.is_empty()
                    || n.title.to_lowercase().contains(&n_q)
                    || n.content.to_lowercase().contains(&n_q))
        })
        .collect();
    notes.sort_by(|a, b| b.pinned.cmp(&a.pinned).then(b.updated_at.cmp(&a.updated_at)));
    let note_models: Vec<NoteItemData> = notes
        .into_iter()
        .map(|n| NoteItemData {
            id: n.id.clone().into(),
            title: if n.title.trim().is_empty() {
                "Untitled".into()
            } else {
                n.title.clone().into()
            },
            preview: n.content.lines().next().unwrap_or("").chars().take(40).collect::<String>().into(),
            pinned: n.pinned,
        })
        .collect();
    ui.set_note_items(ModelRc::new(VecModel::from(note_models)));

    // Boards & Projects
    let board_models: Vec<BoardItemData> = state
        .data
        .boards
        .iter()
        .filter(|b| !b.archived)
        .map(|b| BoardItemData {
            id: b.id.clone().into(),
            title: b.title.clone().into(),
            description: b.description.clone().into(),
            starred: b.starred,
            is_active: b.id == state.active_board_id,
        })
        .collect();
    ui.set_board_items(ModelRc::new(VecModel::from(board_models)));

    let proj_models: Vec<ProjectItemData> = state
        .data
        .projects
        .iter()
        .filter(|p| !p.archived)
        .map(|p| {
            let count = state
                .data
                .cards
                .iter()
                .filter(|c| c.project_id == p.id && !c.archived)
                .count() as i32;
            ProjectItemData {
                id: p.id.clone().into(),
                name: p.name.clone().into(),
                description: p.description.clone().into(),
                card_count: count,
            }
        })
        .collect();
    ui.set_project_items(ModelRc::new(VecModel::from(proj_models)));

    // Contacts
    let ct_q = ui.get_contact_search().to_string().trim().to_lowercase();
    let contact_models: Vec<ContactItemData> = state
        .data
        .contacts
        .iter()
        .filter(|c| {
            ct_q.is_empty()
                || c.name.to_lowercase().contains(&ct_q)
                || c.phone.to_lowercase().contains(&ct_q)
                || c.company.to_lowercase().contains(&ct_q)
        })
        .map(|c| ContactItemData {
            id: c.id.clone().into(),
            name: c.name.clone().into(),
            subtitle: c.company.clone().into(),
            phone: c.phone.clone().into(),
            group: c.group.clone().into(),
            favorite: c.favorite,
        })
        .collect();
    ui.set_contact_items(ModelRc::new(VecModel::from(contact_models)));

    // Accounts
    let acc_q = ui.get_account_search().to_string().trim().to_lowercase();
    let account_models: Vec<AccountItemData> = state
        .data
        .accounts
        .iter()
        .filter(|a| {
            acc_q.is_empty()
                || a.name.to_lowercase().contains(&acc_q)
                || a.username.to_lowercase().contains(&acc_q)
        })
        .map(|a| AccountItemData {
            id: a.id.clone().into(),
            name: a.name.clone().into(),
            username: a.username.clone().into(),
            url: a.url.clone().into(),
            favorite: a.favorite,
        })
        .collect();
    ui.set_account_items(ModelRc::new(VecModel::from(account_models)));
}

pub fn run() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let data = storage::load_local_cache();
    let active_board_id = data
        .boards
        .iter()
        .find(|b| !b.archived)
        .map(|b| b.id.clone())
        .unwrap_or_default();

    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let state = Rc::new(RefCell::new(AppState {
        data,
        active_board_id,
        rt,
    }));

    refresh_ui(&ui, &state.borrow());

    // Initial Turso sync
    {
        let ui_weak = ui.as_weak();
        state.borrow().rt.spawn(async move {
            let res = storage::load_from_turso().await;
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    match res {
                        Ok(_) => ui.set_sync_status("Synced with Turso".into()),
                        Err(e) => ui.set_sync_status(format!("Offline ({})", e).into()),
                    }
                }
            });
        });
    }

    // Auth
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_sign_in_clicked(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let name = ui.get_auth_name_input().to_string();
                let email = ui.get_auth_email_input().to_string();
                let mut s = st.borrow_mut();
                s.data.user = Some(UserProfile {
                    uid: "local_user".to_string(),
                    display_name: if name.trim().is_empty() { "Puleeno".to_string() } else { name.trim().to_string() },
                    email: if email.trim().is_empty() { "local@boardmark.app".to_string() } else { email.trim().to_string() },
                });
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_sign_out_clicked(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.data.user = None;
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_toggle_dark_mode(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.data.dark_mode = !s.data.dark_mode;
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_sync_now_clicked(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_sync_status("Syncing...".into());
                st.borrow().save(ui.as_weak());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        ui.on_switch_section(move |sec| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_active_section(sec);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        ui.on_close_modal(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_active_modal("".into());
            }
        });
    }

    // Kanban callbacks
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_kanban_search_changed(move |_| {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_ui(&ui, &st.borrow());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_start_add_list(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_adding_list(true);
                ui.set_new_list_title("".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_cancel_add_list(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_adding_list(false);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_submit_add_list(move |title| {
            if let Some(ui) = ui_weak.upgrade() {
                let t = title.trim().to_string();
                if !t.is_empty() {
                    let mut s = st.borrow_mut();
                    let now = Utc::now().timestamp();
                    let max_pos = s.data.lists.iter().filter(|l| l.board_id == s.active_board_id).map(|l| l.position).max().unwrap_or(0);
                    let board_id = s.active_board_id.clone();
                    let uid = s.current_uid();
                    s.data.lists.push(BoardList {
                        id: Uuid::new_v4().to_string(),
                        board_id,
                        owner_id: uid,
                        title: t,
                        position: max_pos + 1000,
                        wip_limit: 0,
                        archived: false,
                        created_at: now,
                        updated_at: now,
                    });
                    ui.set_adding_list(false);
                    ui.set_new_list_title("".into());
                    s.save(ui.as_weak());
                    refresh_ui(&ui, &s);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_delete_list(move |list_id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                let lid = list_id.to_string();
                s.data.lists.retain(|l| l.id != lid);
                s.data.cards.retain(|c| c.list_id != lid);
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_start_add_card(move |list_id| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_adding_card_list_id(list_id);
                ui.set_new_card_title("".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.on_cancel_add_card(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_adding_card_list_id("".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_submit_add_card(move |list_id, title| {
            if let Some(ui) = ui_weak.upgrade() {
                let t = title.trim().to_string();
                if !t.is_empty() {
                    let mut s = st.borrow_mut();
                    let now = Utc::now().timestamp();
                    let lid = list_id.to_string();
                    let max_pos = s.data.cards.iter().filter(|c| c.list_id == lid).map(|c| c.position).max().unwrap_or(0);
                    let default_proj = s.data.projects.iter().find(|p| p.is_default).or_else(|| s.data.projects.first()).map(|p| p.id.clone()).unwrap_or_default();
                    let board_id = s.active_board_id.clone();
                    let uid = s.current_uid();
                    let uname = s.current_user_name();
                    s.data.cards.push(BoardCard {
                        id: Uuid::new_v4().to_string(),
                        board_id,
                        list_id: lid,
                        project_id: default_proj,
                        owner_id: uid,
                        title: t,
                        description: String::new(),
                        position: max_pos + 1000,
                        priority: CardPriority::Medium,
                        label_ids: vec![],
                        attached_bookmark_ids: vec![],
                        attachments: vec![],
                        due_date: String::new(),
                        is_completed: false,
                        assignee_name: uname,
                        checklist_total: 0,
                        checklist_done: 0,
                        comment_count: 0,
                        archived: false,
                        created_at: now,
                        updated_at: now,
                    });
                    ui.set_adding_card_list_id("".into());
                    ui.set_new_card_title("".into());
                    s.save(ui.as_weak());
                    refresh_ui(&ui, &s);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_open_card_detail(move |card_id| {
            if let Some(ui) = ui_weak.upgrade() {
                let s = st.borrow();
                if let Some(c) = s.data.cards.iter().find(|c| c.id == card_id.as_str()) {
                    ui.set_modal_card_id(c.id.clone().into());
                    ui.set_modal_card_title(c.title.clone().into());
                    ui.set_modal_card_desc(c.description.clone().into());
                    ui.set_modal_card_due(c.due_date.clone().into());
                    ui.set_modal_card_assignee(c.assignee_name.clone().into());
                    ui.set_modal_card_completed(c.is_completed);
                    ui.set_active_modal("card".into());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_save_card_detail(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let cid = ui.get_modal_card_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(c) = s.data.cards.iter_mut().find(|c| c.id == cid) {
                    let t = ui.get_modal_card_title().to_string();
                    if !t.trim().is_empty() {
                        c.title = t.trim().to_string();
                    }
                    c.description = ui.get_modal_card_desc().to_string();
                    c.due_date = ui.get_modal_card_due().to_string().trim().to_string();
                    c.assignee_name = ui.get_modal_card_assignee().to_string().trim().to_string();
                    c.updated_at = Utc::now().timestamp();
                }
                ui.set_active_modal("".into());
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_toggle_card_completed(move |card_id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(c) = s.data.cards.iter_mut().find(|c| c.id == card_id.as_str()) {
                    c.is_completed = !c.is_completed;
                    ui.set_modal_card_completed(c.is_completed);
                }
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_delete_card(move |card_id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                let cid = card_id.to_string();
                s.data.cards.retain(|c| c.id != cid);
                ui.set_active_modal("".into());
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }

    // Bookmarks
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_bm_search_changed(move |_| {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_ui(&ui, &st.borrow());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_bm_scope_changed(move |scope, col_id| {
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_bm_scope(scope);
                ui.set_bm_active_collection_id(col_id);
                refresh_ui(&ui, &st.borrow());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_open_bookmark_modal(move |bm_id| {
            if let Some(ui) = ui_weak.upgrade() {
                if bm_id.is_empty() {
                    ui.set_modal_bm_id("".into());
                    ui.set_modal_bm_url("".into());
                    ui.set_modal_bm_title("".into());
                    ui.set_modal_bm_excerpt("".into());
                    ui.set_modal_bm_tags("".into());
                } else if let Some(bm) = st.borrow().data.bookmarks.iter().find(|b| b.id == bm_id.as_str()) {
                    ui.set_modal_bm_id(bm.id.clone().into());
                    ui.set_modal_bm_url(bm.url.clone().into());
                    ui.set_modal_bm_title(bm.title.clone().into());
                    ui.set_modal_bm_excerpt(bm.excerpt.clone().into());
                    ui.set_modal_bm_tags(bm.tags.join(", ").into());
                }
                ui.set_active_modal("bookmark".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_save_bookmark(move || {
            if let Some(ui) = ui_weak.upgrade() {
                if let Some(url) = sanitize_http_url(&ui.get_modal_bm_url()) {
                    let domain = extract_domain(&url);
                    let title_raw = ui.get_modal_bm_title().to_string();
                    let title = if title_raw.trim().is_empty() { domain.clone() } else { title_raw.trim().to_string() };
                    let tags_raw: Vec<String> = ui.get_modal_bm_tags().split(',').map(|x| x.to_string()).collect();
                    let tags = normalize_tags(&tags_raw);
                    let now = Utc::now().timestamp();
                    let bm_id = ui.get_modal_bm_id().to_string();
                    let mut s = st.borrow_mut();
                    if bm_id.is_empty() {
                        let uid = s.current_uid();
                        s.data.bookmarks.insert(0, Bookmark {
                            id: Uuid::new_v4().to_string(),
                            owner_id: uid,
                            url,
                            domain,
                            title,
                            excerpt: ui.get_modal_bm_excerpt().to_string(),
                            collection_id: String::new(),
                            content_type: BookmarkContentType::Link,
                            tags,
                            cover_color: "#1D63D8".to_string(),
                            favorite: false,
                            archived: false,
                            attachments: vec![],
                            created_at: now,
                            updated_at: now,
                        });
                    } else if let Some(bm) = s.data.bookmarks.iter_mut().find(|b| b.id == bm_id) {
                        bm.url = url;
                        bm.domain = domain;
                        bm.title = title;
                        bm.excerpt = ui.get_modal_bm_excerpt().to_string();
                        bm.tags = tags;
                        bm.updated_at = now;
                    }
                    ui.set_active_modal("".into());
                    s.save(ui.as_weak());
                    refresh_ui(&ui, &s);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_delete_bookmark(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.data.bookmarks.retain(|b| b.id != id.as_str());
                ui.set_active_modal("".into());
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_toggle_bookmark_fav(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(bm) = s.data.bookmarks.iter_mut().find(|b| b.id == id.as_str()) {
                    bm.favorite = !bm.favorite;
                }
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    ui.on_open_url(move |url| {
        let _ = open::that(url.as_str());
    });

    // Notes
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_note_search_changed(move |_| {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_ui(&ui, &st.borrow());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_select_note(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                if let Some(n) = st.borrow().data.notes.iter().find(|n| n.id == id.as_str()) {
                    ui.set_active_note_id(n.id.clone().into());
                    ui.set_note_title_input(n.title.clone().into());
                    ui.set_note_content_input(n.content.clone().into());
                    ui.set_active_note_pinned(n.pinned);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_create_note(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                let now = Utc::now().timestamp();
                let nid = Uuid::new_v4().to_string();
                let uid = s.current_uid();
                s.data.notes.insert(0, Note {
                    id: nid.clone(),
                    owner_id: uid,
                    title: "New Note".to_string(),
                    content: String::new(),
                    color: "#1D63D8".to_string(),
                    pinned: false,
                    archived: false,
                    attachments: vec![],
                    checklist: vec![],
                    created_at: now,
                    updated_at: now,
                });
                ui.set_active_note_id(nid.into());
                ui.set_note_title_input("New Note".into());
                ui.set_note_content_input("".into());
                ui.set_active_note_pinned(false);
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_note_title_changed(move |title| {
            if let Some(ui) = ui_weak.upgrade() {
                let nid = ui.get_active_note_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(n) = s.data.notes.iter_mut().find(|n| n.id == nid) {
                    n.title = title.to_string();
                    n.updated_at = Utc::now().timestamp();
                    s.save(ui.as_weak());
                    refresh_ui(&ui, &s);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_note_content_changed(move |content| {
            if let Some(ui) = ui_weak.upgrade() {
                let nid = ui.get_active_note_id().to_string();
                let mut s = st.borrow_mut();
                if let Some(n) = s.data.notes.iter_mut().find(|n| n.id == nid) {
                    n.content = content.to_string();
                    n.updated_at = Utc::now().timestamp();
                    s.save(ui.as_weak());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_toggle_note_pin(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(n) = s.data.notes.iter_mut().find(|n| n.id == id.as_str()) {
                    n.pinned = !n.pinned;
                    ui.set_active_note_pinned(n.pinned);
                }
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_delete_note(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.data.notes.retain(|n| n.id != id.as_str());
                ui.set_active_note_id("".into());
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }

    // Boards & Trello
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_select_board(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.active_board_id = id.to_string();
                ui.set_active_section(0);
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_toggle_board_star(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                if let Some(b) = s.data.boards.iter_mut().find(|b| b.id == id.as_str()) {
                    b.starred = !b.starred;
                }
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_import_trello_clicked(move || {
            if let Some(file) = rfd::FileDialog::new().add_filter("Trello JSON", &["json"]).pick_file() {
                if let Ok(json_str) = std::fs::read_to_string(file) {
                    if let Some(ui) = ui_weak.upgrade() {
                        let mut s = st.borrow_mut();
                        let uid = s.current_uid();
                        let default_proj = s.data.projects.iter().find(|p| p.is_default).or_else(|| s.data.projects.first()).map(|p| p.id.clone()).unwrap_or_default();
                        if let Ok(imported) = crate::trello_import::parse_trello_json(&json_str, &uid, &default_proj) {
                            s.data.lists.extend(imported.lists);
                            s.data.cards.extend(imported.cards);
                            s.data.checklists.extend(imported.checklists);
                            ui.set_active_section(0);
                            s.save(ui.as_weak());
                            refresh_ui(&ui, &s);
                        }
                    }
                }
            }
        });
    }

    // Contacts
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_contact_search_changed(move |_| {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_ui(&ui, &st.borrow());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_open_contact_modal(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                if id.is_empty() {
                    ui.set_modal_contact_id("".into());
                    ui.set_modal_contact_name("".into());
                    ui.set_modal_contact_phone("".into());
                    ui.set_modal_contact_company("".into());
                    ui.set_modal_contact_extra(false);
                } else if let Some(c) = st.borrow().data.contacts.iter().find(|c| c.id == id.as_str()) {
                    ui.set_modal_contact_id(c.id.clone().into());
                    ui.set_modal_contact_name(c.name.clone().into());
                    ui.set_modal_contact_phone(c.phone.clone().into());
                    ui.set_modal_contact_company(c.company.clone().into());
                    ui.set_modal_contact_extra(!c.company.is_empty());
                }
                ui.set_active_modal("contact".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_save_contact(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let name = ui.get_modal_contact_name().to_string();
                if !name.trim().is_empty() {
                    let cid = ui.get_modal_contact_id().to_string();
                    let now = Utc::now().timestamp();
                    let mut s = st.borrow_mut();
                    if cid.is_empty() {
                        let uid = s.current_uid();
                        s.data.contacts.insert(0, Contact {
                            id: Uuid::new_v4().to_string(),
                            owner_id: uid,
                            name: name.trim().to_string(),
                            nickname: String::new(),
                            company: ui.get_modal_contact_company().to_string(),
                            address: String::new(),
                            phone: ui.get_modal_contact_phone().to_string(),
                            facebook: String::new(),
                            telegram: String::new(),
                            zalo: String::new(),
                            whatsapp: String::new(),
                            instagram: String::new(),
                            twitter: String::new(),
                            group: "other".to_string(),
                            color: "#1D63D8".to_string(),
                            attachments: vec![],
                            favorite: false,
                            archived: false,
                            created_at: now,
                            updated_at: now,
                        });
                    } else if let Some(c) = s.data.contacts.iter_mut().find(|c| c.id == cid) {
                        c.name = name.trim().to_string();
                        c.phone = ui.get_modal_contact_phone().to_string();
                        c.company = ui.get_modal_contact_company().to_string();
                        c.updated_at = now;
                    }
                    ui.set_active_modal("".into());
                    s.save(ui.as_weak());
                    refresh_ui(&ui, &s);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_delete_contact(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.data.contacts.retain(|c| c.id != id.as_str());
                ui.set_active_modal("".into());
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }

    // Accounts
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_account_search_changed(move |_| {
            if let Some(ui) = ui_weak.upgrade() {
                refresh_ui(&ui, &st.borrow());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_open_account_modal(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                if id.is_empty() {
                    ui.set_modal_account_id("".into());
                    ui.set_modal_account_name("".into());
                    ui.set_modal_account_username("".into());
                    ui.set_modal_account_password("".into());
                    ui.set_modal_account_url("".into());
                } else if let Some(a) = st.borrow().data.accounts.iter().find(|a| a.id == id.as_str()) {
                    ui.set_modal_account_id(a.id.clone().into());
                    ui.set_modal_account_name(a.name.clone().into());
                    ui.set_modal_account_username(a.username.clone().into());
                    ui.set_modal_account_password(a.password.clone().into());
                    ui.set_modal_account_url(a.url.clone().into());
                }
                ui.set_active_modal("account".into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_save_account(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let name = ui.get_modal_account_name().to_string();
                if !name.trim().is_empty() {
                    let aid = ui.get_modal_account_id().to_string();
                    let now = Utc::now().timestamp();
                    let mut s = st.borrow_mut();
                    if aid.is_empty() {
                        let uid = s.current_uid();
                        s.data.accounts.insert(0, Account {
                            id: Uuid::new_v4().to_string(),
                            owner_id: uid,
                            name: name.trim().to_string(),
                            username: ui.get_modal_account_username().to_string(),
                            url: ui.get_modal_account_url().to_string(),
                            app: String::new(),
                            password: ui.get_modal_account_password().to_string(),
                            password_hint: String::new(),
                            sec_q1: String::new(),
                            sec_a1: String::new(),
                            sec_q2: String::new(),
                            sec_a2: String::new(),
                            sec_q3: String::new(),
                            sec_a3: String::new(),
                            backup_codes: String::new(),
                            login_code: String::new(),
                            type_id: "email".to_string(),
                            notes: String::new(),
                            attachments: vec![],
                            favorite: false,
                            archived: false,
                            created_at: now,
                            updated_at: now,
                        });
                    } else if let Some(a) = s.data.accounts.iter_mut().find(|a| a.id == aid) {
                        a.name = name.trim().to_string();
                        a.username = ui.get_modal_account_username().to_string();
                        a.password = ui.get_modal_account_password().to_string();
                        a.url = ui.get_modal_account_url().to_string();
                        a.updated_at = now;
                    }
                    ui.set_active_modal("".into());
                    s.save(ui.as_weak());
                    refresh_ui(&ui, &s);
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let st = state.clone();
        ui.on_delete_account(move |id| {
            if let Some(ui) = ui_weak.upgrade() {
                let mut s = st.borrow_mut();
                s.data.accounts.retain(|a| a.id != id.as_str());
                ui.set_active_modal("".into());
                s.save(ui.as_weak());
                refresh_ui(&ui, &s);
            }
        });
    }
    ui.on_copy_text(move |txt| {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(txt.as_str());
        }
    });

    ui.run()
}
