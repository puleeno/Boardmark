use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, BookmarkFilterScope, Message};
use crate::models::bookmark::{format_bookmark_date_vi, BookmarkSortMode, BookmarkViewMode};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    // Sidebar
    let sidebar = view_sidebar(app);

    // Main area
    let top_bar = row![
        text_input("Tìm kiếm dấu trang, URL, thẻ...", &app.bm_search)
            .on_input(Message::BmSearchChanged)
            .padding([8, 12])
            .width(Length::Fill)
            .size(14),
        button(text("Danh sách").size(12))
            .style(if app.bm_view_mode == BookmarkViewMode::List {
                theme::primary_button
            } else {
                theme::ghost_button
            })
            .padding([6, 10])
            .on_press(Message::BmViewModeChanged(BookmarkViewMode::List)),
        button(text("Lưới").size(12))
            .style(if app.bm_view_mode == BookmarkViewMode::Grid {
                theme::primary_button
            } else {
                theme::ghost_button
            })
            .padding([6, 10])
            .on_press(Message::BmViewModeChanged(BookmarkViewMode::Grid)),
        button(text("+ Lưu dấu trang").size(13))
            .style(theme::primary_button)
            .padding([8, 14])
            .on_press(Message::OpenModal(ActiveModal::BookmarkForm(None))),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let q = app.bm_search.trim().to_lowercase();
    let mut items: Vec<_> = app
        .data
        .bookmarks
        .iter()
        .filter(|bm| {
            let scope_ok = match &app.bm_scope {
                BookmarkFilterScope::All => !bm.archived,
                BookmarkFilterScope::Favorites => !bm.archived && bm.favorite,
                BookmarkFilterScope::Inbox => !bm.archived && bm.collection_id.is_empty(),
                BookmarkFilterScope::Archived => bm.archived,
                BookmarkFilterScope::Collection(cid) => !bm.archived && &bm.collection_id == cid,
                BookmarkFilterScope::Tag(tag) => !bm.archived && bm.tags.contains(tag),
            };
            if !scope_ok {
                return false;
            }
            if !q.is_empty() {
                let in_title = bm.title.to_lowercase().contains(&q);
                let in_url = bm.url.to_lowercase().contains(&q);
                let in_desc = bm.excerpt.to_lowercase().contains(&q);
                let in_tags = bm.tags.iter().any(|t| t.to_lowercase().contains(&q));
                if !in_title && !in_url && !in_desc && !in_tags {
                    return false;
                }
            }
            true
        })
        .collect();

    match app.bm_sort_mode {
        BookmarkSortMode::Newest => items.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        BookmarkSortMode::Oldest => items.sort_by(|a, b| a.created_at.cmp(&b.created_at)),
        BookmarkSortMode::Title => items.sort_by(|a, b| a.title.cmp(&b.title)),
        BookmarkSortMode::Domain => items.sort_by(|a, b| a.domain.cmp(&b.domain)),
    }

    let list_content: Element<'_, Message> = if items.is_empty() {
        container(
            text("Chưa có dấu trang nào trong mục này.")
                .size(14)
                .color(Color::from_rgb8(100, 116, 139)),
        )
        .padding(32)
        .into()
    } else if app.bm_view_mode == BookmarkViewMode::Grid {
        let mut grid = row![].spacing(14);
        for bm in items {
            grid = grid.push(view_bookmark_card(bm, true));
        }
        grid.wrap().into()
    } else {
        let mut list_col = column![].spacing(10);
        for bm in items {
            list_col = list_col.push(view_bookmark_card(bm, false));
        }
        list_col.into()
    };

    let main_area = container(
        column![top_bar, scrollable(list_content).height(Length::Fill)]
            .spacing(16)
            .padding(24),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_t| container::Style {
        background: Some(iced::Background::Color(Color::from_rgb8(248, 250, 252))),
        ..Default::default()
    });

    row![sidebar, main_area]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_sidebar(app: &BoardmarkApp) -> Element<'_, Message> {
    let mut nav = column![
        text("Dấu trang").size(16).color(Color::from_rgb8(15, 23, 42)),
        sidebar_btn("Tất cả", matches!(app.bm_scope, BookmarkFilterScope::All), BookmarkFilterScope::All),
        sidebar_btn("Yêu thích", matches!(app.bm_scope, BookmarkFilterScope::Favorites), BookmarkFilterScope::Favorites),
        sidebar_btn("Chưa phân loại", matches!(app.bm_scope, BookmarkFilterScope::Inbox), BookmarkFilterScope::Inbox),
        sidebar_btn("Lưu trữ", matches!(app.bm_scope, BookmarkFilterScope::Archived), BookmarkFilterScope::Archived),
    ]
    .spacing(6);

    nav = nav.push(
        row![
            text("Bộ sưu tập").size(13).color(Color::from_rgb8(100, 116, 139)),
            iced::widget::horizontal_space(),
            button(text("+").size(14))
                .style(theme::ghost_button)
                .padding([2, 6])
                .on_press(Message::OpenModal(ActiveModal::CollectionForm(None))),
        ]
        .align_y(Alignment::Center)
        .padding(iced::Padding { top: 12.0, right: 0.0, bottom: 4.0, left: 0.0 }),
    );

    for col in &app.data.collections {
        let active = matches!(&app.bm_scope, BookmarkFilterScope::Collection(id) if id == &col.id);
        nav = nav.push(
            row![
                sidebar_btn(&col.name, active, BookmarkFilterScope::Collection(col.id.clone())),
                button(text("✎").size(12))
                    .style(theme::ghost_button)
                    .padding([4, 6])
                    .on_press(Message::OpenModal(ActiveModal::CollectionForm(Some(col.id.clone())))),
            ]
            .align_y(Alignment::Center),
        );
    }

    container(scrollable(nav).height(Length::Fill))
        .width(Length::Fixed(240.0))
        .height(Length::Fill)
        .padding(16)
        .style(theme::sidebar_surface)
        .into()
}

fn sidebar_btn<'a>(
    label: &'a str,
    active: bool,
    scope: BookmarkFilterScope,
) -> Element<'a, Message> {
    button(text(label).size(13))
        .style(if active {
            theme::primary_button
        } else {
            theme::ghost_button
        })
        .width(Length::Fill)
        .padding([8, 10])
        .on_press(Message::BmScopeChanged(scope))
        .into()
}

fn view_bookmark_card<'a>(
    bm: &'a crate::models::bookmark::Bookmark,
    is_grid: bool,
) -> Element<'a, Message> {
    let type_color = theme::hex_to_color(bm.content_type.color_hex());
    let fav_icon = if bm.favorite { "★" } else { "☆" };

    let mut tags_row = row![].spacing(6);
    tags_row = tags_row.push(
        container(text(bm.content_type.label()).size(10))
            .padding([2, 6])
            .style(theme::pill_badge(type_color, Color::WHITE)),
    );
    for t in &bm.tags {
        tags_row = tags_row.push(
            container(text(format!("#{}", t)).size(10))
                .padding([2, 6])
                .style(theme::pill_badge(
                    Color::from_rgb8(241, 245, 249),
                    Color::from_rgb8(71, 85, 105),
                )),
        );
    }

    let content = column![
        row![
            text(&bm.title).size(15).color(Color::from_rgb8(15, 23, 42)),
            iced::widget::horizontal_space(),
            button(text(fav_icon).size(14))
                .style(theme::ghost_button)
                .padding([2, 6])
                .on_press(Message::ToggleBookmarkFavorite(bm.id.clone())),
        ]
        .align_y(Alignment::Center),
        text(format!("{} · {}", bm.domain, format_bookmark_date_vi(bm.created_at)))
            .size(12)
            .color(Color::from_rgb8(100, 116, 139)),
        text(&bm.excerpt)
            .size(13)
            .color(Color::from_rgb8(51, 65, 85)),
        tags_row.wrap(),
        row![
            button(text("Mở liên kết").size(12))
                .style(theme::primary_button)
                .padding([5, 10])
                .on_press(Message::OpenBookmarkUrl(bm.url.clone())),
            button(text("Sửa").size(12))
                .style(theme::ghost_button)
                .padding([5, 10])
                .on_press(Message::OpenModal(ActiveModal::BookmarkForm(Some(bm.id.clone())))),
            button(text(if bm.archived { "Khôi phục" } else { "Lưu trữ" }).size(12))
                .style(theme::ghost_button)
                .padding([5, 10])
                .on_press(Message::ToggleBookmarkArchive(bm.id.clone())),
        ]
        .spacing(8),
    ]
    .spacing(8)
    .padding(14);

    let card = container(content).style(theme::surface_card);
    if is_grid {
        card.width(Length::Fixed(310.0)).into()
    } else {
        card.width(Length::Fill).into()
    }
}
