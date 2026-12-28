use iced::widget::{button, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, BookmarkFilterScope, Message};
use crate::models::bookmark::{
    format_bookmark_date_vi, Bookmark, BookmarkSortMode, BookmarkViewMode,
};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let sidebar = view_sidebar(app);

    // Top bar
    let search = text_input("Tìm kiếm dấu trang, URL, thẻ...", &app.bm_search)
        .on_input(Message::BmSearchChanged)
        .padding([9, 14])
        .width(Length::Fill)
        .size(14)
        .style(theme::input);

    let next_sort = match app.bm_sort_mode {
        BookmarkSortMode::Newest => BookmarkSortMode::Oldest,
        BookmarkSortMode::Oldest => BookmarkSortMode::Title,
        BookmarkSortMode::Title => BookmarkSortMode::Domain,
        BookmarkSortMode::Domain => BookmarkSortMode::Newest,
    };
    let sort_label = match app.bm_sort_mode {
        BookmarkSortMode::Newest => "Mới nhất",
        BookmarkSortMode::Oldest => "Cũ nhất",
        BookmarkSortMode::Title => "Tên A-Z",
        BookmarkSortMode::Domain => "Tên miền",
    };

    let top_bar = row![
        search,
        button(text(format!("⇅ {}", sort_label)).size(12).color(theme::text_secondary()))
            .style(theme::ghost_button)
            .padding([9, 13])
            .on_press(Message::BmSortModeChanged(next_sort)),
        button(
            row![
                crate::icons::bookmark(13.0, theme::accent_text()),
                text("Lưu dấu trang").size(12).color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::primary_button)
        .padding([9, 15])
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
            column![
                crate::icons::bookmark(28.0, theme::text_muted()),
                text("Chưa có dấu trang nào trong mục này.")
                    .size(14)
                    .color(theme::text_secondary()),
            ]
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .padding(40)
        .style(theme::empty_state)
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
        column![top_bar, scrollable(list_content)
            .style(theme::scrollable)
            .height(Length::Fill)]
        .spacing(16)
        .padding(24),
    )
    .width(Length::Fill)
    .height(Length::Fill);

    row![sidebar, main_area]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_sidebar(app: &BoardmarkApp) -> Element<'_, Message> {
    let mut nav = column![
        text("Dấu trang").size(15).color(theme::text_primary()),
        text("Bộ sưu tập & mục lọc").size(11).color(theme::text_muted()),
    ]
    .spacing(2)
    .padding([4, 6]);

    nav = nav.push(sidebar_btn(
        "Tất cả",
        matches!(app.bm_scope, BookmarkFilterScope::All),
        BookmarkFilterScope::All,
    ));
    nav = nav.push(sidebar_btn(
        "Yêu thích",
        matches!(app.bm_scope, BookmarkFilterScope::Favorites),
        BookmarkFilterScope::Favorites,
    ));
    nav = nav.push(sidebar_btn(
        "Chưa phân loại",
        matches!(app.bm_scope, BookmarkFilterScope::Inbox),
        BookmarkFilterScope::Inbox,
    ));
    nav = nav.push(sidebar_btn(
        "Lưu trữ",
        matches!(app.bm_scope, BookmarkFilterScope::Archived),
        BookmarkFilterScope::Archived,
    ));

    nav = nav.push(
        row![
            text("Bộ sưu tập").size(11).color(theme::text_muted()),
            iced::widget::horizontal_space(),
            button(crate::icons::plus(13.0, theme::accent_text()))
                .style(theme::ghost_button)
                .padding(4)
                .on_press(Message::OpenModal(ActiveModal::CollectionForm(None))),
        ]
        .align_y(Alignment::Center)
        .padding(iced::Padding {
            top: 14.0,
            right: 0.0,
            bottom: 6.0,
            left: 6.0,
        }),
    );

    for col in &app.data.collections {
        let active = matches!(&app.bm_scope, BookmarkFilterScope::Collection(id) if id == &col.id);
        let dot = theme::hex_to_color(&col.color);
        nav = nav.push(
            row![
                container(text(" ").size(6))
                    .width(Length::Fixed(8.0))
                    .height(Length::Fixed(8.0))
                    .style(theme::pill_badge(dot, dot)),
                sidebar_btn(&col.name, active, BookmarkFilterScope::Collection(col.id.clone())),
                button(crate::icons::settings(12.0, theme::text_muted()))
                    .style(theme::ghost_button)
                    .padding(4)
                    .on_press(Message::OpenModal(ActiveModal::CollectionForm(Some(
                        col.id.clone(),
                    )))),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
    }

    container(scrollable(nav).style(theme::scrollable).height(Length::Fill))
        .width(Length::Fixed(250.0))
        .height(Length::Fill)
        .padding(14)
        .style(theme::sidebar_surface)
        .into()
}

fn sidebar_btn<'a>(
    label: &'a str,
    active: bool,
    scope: BookmarkFilterScope,
) -> Element<'a, Message> {
    button(
        text(label)
            .size(13)
            .color(if active {
                theme::accent_text()
            } else {
                theme::text_secondary()
            })
            .width(Length::Fill),
    )
    .style(theme::chip_or_ghost(active))
    .padding([8, 10])
    .on_press(Message::BmScopeChanged(scope))
    .into()
}

fn view_bookmark_card<'a>(bm: &'a Bookmark, is_grid: bool) -> Element<'a, Message> {
    let type_color = theme::hex_to_color(bm.content_type.color_hex());
    let fav_icon = if bm.favorite {
        crate::icons::star(14.0, Color::from_rgb8(251, 191, 36))
    } else {
        crate::icons::star(14.0, theme::text_muted())
    };

    let mut tags_row = row![].spacing(6);
    tags_row = tags_row.push(
        container(text(bm.content_type.label()).size(10).color(Color::WHITE))
            .padding([2, 8])
            .style(theme::pill_badge(type_color, Color::WHITE)),
    );
    for t in &bm.tags {
        tags_row = tags_row.push(
            container(text(format!("#{}", t)).size(10).color(theme::text_secondary()))
                .padding([2, 8])
                .style(theme::pill_badge(
                    Color::from_rgba8(255, 255, 255, 0.06),
                    theme::text_secondary(),
                )),
        );
    }

    let content = column![
        row![
            container(text(" ").size(4))
                .width(Length::Fixed(8.0))
                .height(Length::Fixed(8.0))
                .style(theme::pill_badge(type_color, type_color)),
            text(&bm.title).size(15).color(theme::text_primary()),
            iced::widget::horizontal_space(),
            button(fav_icon)
                .style(theme::ghost_button)
                .padding(4)
                .on_press(Message::ToggleBookmarkFavorite(bm.id.clone())),
        ]
        .spacing(9)
        .align_y(Alignment::Center),
        row![
            text(&bm.domain).size(12).color(theme::accent_text()),
            text("·").size(12).color(theme::text_muted()),
            text(format_bookmark_date_vi(bm.created_at))
                .size(12)
                .color(theme::text_muted()),
        ]
        .spacing(6),
        text(&bm.excerpt).size(13).color(theme::text_secondary()),
        tags_row.wrap(),
        row![
            button(
                row![
                    crate::icons::external(12.0, Color::WHITE),
                    text("Mở liên kết").size(12).color(Color::WHITE),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .style(theme::primary_button)
            .padding([6, 12])
            .on_press(Message::OpenBookmarkUrl(bm.url.clone())),
            button(text("Sửa").size(12).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([6, 11])
                .on_press(Message::OpenModal(ActiveModal::BookmarkForm(Some(
                    bm.id.clone(),
                )))),
            button(
                text(if bm.archived {
                    "Khôi phục"
                } else {
                    "Lưu trữ"
                })
                .size(12)
                .color(theme::text_secondary()),
            )
            .style(theme::ghost_button)
            .padding([6, 11])
            .on_press(Message::ToggleBookmarkArchive(bm.id.clone())),
        ]
        .spacing(8),
    ]
    .spacing(9)
    .padding(16);

    let card = container(content).style(theme::glass_card);
    if is_grid {
        card.width(Length::Fixed(320.0)).into()
    } else {
        card.width(Length::Fill).into()
    }
}
