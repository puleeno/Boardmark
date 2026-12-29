use iced::widget::{
    button, column, container, mouse_area, row, scrollable, text, text_input,
};
use iced::{Alignment, Color, Element, Length};

use crate::app::{ActiveModal, BoardmarkApp, BookmarkFilterScope, Message};
use crate::i18n::{self, Lang};
use crate::models::bookmark::{Bookmark, BookmarkSortMode};
use crate::theme;

pub fn view(app: &BoardmarkApp) -> Element<'_, Message> {
    let lang = app.lang();
    let sidebar = view_sidebar(app);

    // Top bar
    let search = text_input(&i18n::tr(lang, "Search bookmarks, URLs, tags..."), &app.bm_search)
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
    let sort_label = i18n::tr(
        lang,
        match app.bm_sort_mode {
            BookmarkSortMode::Newest => "Newest",
            BookmarkSortMode::Oldest => "Oldest",
            BookmarkSortMode::Title => "Title A-Z",
            BookmarkSortMode::Domain => "Domain",
        },
    );

    let top_bar = row![
        search,
        button(text(format!("⇅ {}", sort_label)).size(12).color(theme::text_secondary()))
            .style(theme::ghost_button)
            .padding([9, 13])
            .on_press(Message::BmSortModeChanged(next_sort)),
        button(
            row![
                crate::icons::bookmark(13.0, theme::accent_text()),
                text(i18n::tr(lang, "Save bookmark")).size(12).color(Color::WHITE),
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

    let q = app.bm_search.trim();
    let results = if q.is_empty() {
        None
    } else {
        Some(app.search_engine.search(q))
    };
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
            };
            if !scope_ok {
                return false;
            }
            if let Some(r) = &results {
                if !r.bookmarks.contains(&bm.id) {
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
                text(i18n::tr(lang, "No bookmarks in this section."))
                    .size(14)
                    .color(theme::text_secondary()),
            ]
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .padding(40)
        .style(theme::empty_state)
        .into()
    } else {
        let mut list_col = column![].spacing(10);
        for bm in items {
            list_col = list_col.push(view_bookmark_card(bm, lang, false));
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
    let lang = app.lang();
    let mut nav = column![
        text(i18n::tr(lang, "Bookmarks")).size(15).color(theme::text_primary()),
        text(i18n::tr(lang, "Collections & filters"))
            .size(11)
            .color(theme::text_muted()),
    ]
    .spacing(2)
    .padding([4, 6]);

    nav = nav.push(sidebar_btn(
        i18n::tr(lang, "All"),
        matches!(app.bm_scope, BookmarkFilterScope::All),
        BookmarkFilterScope::All,
    ));
    nav = nav.push(sidebar_btn(
        i18n::tr(lang, "Favorites"),
        matches!(app.bm_scope, BookmarkFilterScope::Favorites),
        BookmarkFilterScope::Favorites,
    ));
    nav = nav.push(sidebar_btn(
        i18n::tr(lang, "Unsorted"),
        matches!(app.bm_scope, BookmarkFilterScope::Inbox),
        BookmarkFilterScope::Inbox,
    ));
    nav = nav.push(sidebar_btn(
        i18n::tr(lang, "Archived"),
        matches!(app.bm_scope, BookmarkFilterScope::Archived),
        BookmarkFilterScope::Archived,
    ));

    nav = nav.push(
        row![
            text(i18n::tr(lang, "Collections")).size(11).color(theme::text_muted()),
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
                sidebar_btn(col.name.clone(), active, BookmarkFilterScope::Collection(col.id.clone())),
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
    label: String,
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

fn view_bookmark_card<'a>(
    bm: &'a Bookmark,
    lang: Lang,
    is_grid: bool,
) -> Element<'a, Message> {
    let type_color = theme::hex_to_color(bm.content_type.color_hex());
    let fav_icon = if bm.favorite {
        crate::icons::star(14.0, Color::from_rgb8(251, 191, 36))
    } else {
        crate::icons::star(14.0, theme::text_muted())
    };

    let mut tags_row = row![].spacing(6);
    tags_row = tags_row.push(
        container(
            text(i18n::tr(lang, bm.content_type.label()))
                .size(10)
                .color(Color::WHITE),
        )
            .padding([2, 8])
            .style(theme::pill_badge(type_color, Color::WHITE)),
    );
    for t in &bm.tags {
        tags_row = tags_row.push(
            container(
                row![
                    crate::icons::tag(10.0, theme::text_secondary()),
                    text(t).size(10).color(theme::text_secondary()),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([2, 8])
            .style(theme::pill_badge(
                theme::surface_strong(),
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
            text(i18n::format_relative_date(lang, bm.created_at))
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
                    text(i18n::tr(lang, "Open link")).size(12).color(Color::WHITE),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .style(theme::primary_button)
            .padding([6, 12])
            .on_press(Message::OpenBookmarkUrl(bm.url.clone())),
            button(text(i18n::tr(lang, "Edit")).size(12).color(theme::text_secondary()))
                .style(theme::ghost_button)
                .padding([6, 11])
                .on_press(Message::OpenModal(ActiveModal::BookmarkForm(Some(
                    bm.id.clone(),
                )))),
            button(
                text(if bm.archived {
                    i18n::tr(lang, "Restore")
                } else {
                    i18n::tr(lang, "Archive")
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
    let card: Element<'_, Message> = if is_grid {
        card.width(Length::Fixed(320.0)).into()
    } else {
        card.width(Length::Fill).into()
    };
    mouse_area(card)
        .on_right_press(Message::OpenModal(ActiveModal::BookmarkMenu(bm.id.clone())))
        .into()
}
