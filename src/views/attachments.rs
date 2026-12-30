//! Section đính kèm dùng chung cho Card detail, Note editor và Account form.
//! Hỗ trợ cả file upload Catbox lẫn URL đối ngoại (với cache Open Graph).

use iced::widget::{button, column, container, mouse_area, row, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::app::{AttachmentImageState, AttachmentTarget, BoardmarkApp, Message};
use crate::icons;
use crate::i18n;
use crate::models::attachment::{Attachment, AttachmentType};
use crate::theme;

fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{} KB", bytes / KB)
    } else {
        format!("{} B", bytes)
    }
}

fn thumbnail<'a>(
    app: &'a BoardmarkApp,
    target: &AttachmentTarget,
    attachments: &'a [Attachment],
    index: usize,
    att: &'a Attachment,
) -> Element<'a, Message> {
    let viewer_msg = Message::OpenAttachmentViewer(target.clone(), attachments.to_vec(), index);
    let size = Length::Fixed(120.0);
    let image_el: Element<'_, Message> = match app.attachment_images.get(&att.url) {
        Some(AttachmentImageState::Ready(handle)) => {
            iced::widget::image::Image::new(handle.clone())
                .width(size)
                .height(size)
                .content_fit(iced::ContentFit::Cover)
                .into()
        }
        Some(AttachmentImageState::Loading) | None => {
            if att.attachment_type == AttachmentType::Url {
                container(
                    column![icons::external(26.0, theme::text_muted()), text("URL").size(9).color(theme::text_muted())]
                        .spacing(4)
                        .align_x(Alignment::Center),
                )
                .width(size)
                .height(Length::Fixed(90.0))
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
                .style(theme::glass_card)
                .into()
            } else {
                container(
                    column![
                        icons::image(22.0, theme::text_muted()),
                        text(i18n::tr(app.lang(), "Loading…")).size(10).color(theme::text_muted()),
                    ]
                    .spacing(4)
                    .align_x(Alignment::Center),
                )
                .width(size)
                .height(Length::Fixed(90.0))
                .align_x(iced::alignment::Horizontal::Center)
                .align_y(iced::alignment::Vertical::Center)
                .style(theme::glass_card)
                .into()
            }
        }
        Some(AttachmentImageState::Failed) => container(
            column![
                icons::external(22.0, theme::text_muted()),
                text(i18n::tr(app.lang(), "Preview unavailable")).size(10).color(theme::text_muted()),
            ]
            .spacing(4)
            .align_x(Alignment::Center),
        )
        .width(size)
        .height(Length::Fixed(90.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(theme::glass_card)
        .into(),
    };

    let display_name = if att.attachment_type == AttachmentType::Url {
        att.og_cache
            .as_ref()
            .and_then(|o| o.title.as_ref())
            .cloned()
            .unwrap_or_else(|| att.file_name.clone())
    } else {
        att.file_name.clone()
    };

    let subtitle = if att.attachment_type == AttachmentType::Url {
        att.og_cache
            .as_ref()
            .and_then(|o| o.description.as_ref())
            .cloned()
            .unwrap_or_default()
    } else {
        format_size(att.size)
    };

    let meta = column![
        text(display_name.clone()).size(11).color(theme::text_primary()).width(Length::Fixed(78.0)),
        if subtitle.is_empty() {
            text("").size(0)
        } else {
            text(subtitle.clone()).size(9).color(theme::text_muted())
        },
    ]
    .spacing(1)
    .width(Length::Fixed(80.0));

    container(
        column![
            mouse_area(image_el).on_press(viewer_msg),
            row![
                meta,
                iced::widget::horizontal_space(),
                button(icons::external(12.0, theme::text_muted()))
                    .style(theme::ghost_button)
                    .padding(5)
                    .on_press(Message::OpenExternalUrl(att.url.clone())),
                button(icons::trash(12.0, theme::danger()))
                    .style(theme::ghost_button)
                    .padding(5)
                    .on_press(Message::DeleteAttachment(
                        target.clone(),
                        att.id.clone(),
                    )),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(6),
    )
    .padding(10)
    .width(Length::Fixed(170.0))
    .style(theme::glass_card)
    .into()
}

/// Section "Attachments": nút upload + lưới thumbnail + các upload đang chờ.
pub fn view<'a>(
    app: &'a BoardmarkApp,
    target: &AttachmentTarget,
    attachments: &'a [Attachment],
) -> Element<'a, Message> {
    let lang = app.lang();

    let mut grid = row![].spacing(12);
    for (idx, att) in attachments.iter().enumerate() {
        grid = grid.push(thumbnail(app, target, attachments, idx, att));
    }
    let grid_el: Element<'_, Message> = grid.wrap().into();

    let mut pending = column![].spacing(6);
    for p in app
        .pending_uploads
        .iter()
        .filter(|p| &p.target == target)
    {
        pending = pending.push(
            row![
                icons::upload(13.0, theme::accent_text()),
                text(&p.file_name).size(12).color(theme::text_secondary()),
                iced::widget::horizontal_space(),
                text(i18n::tr(lang, "Uploading…"))
                    .size(11)
                    .color(theme::text_muted()),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }

    // Ô nhập URL đính kèm (chỉ hiện khi target này đang được chọn).
    let is_url_target = app.url_attachment_target.as_ref() == Some(target);
            let url_field: iced::widget::TextInput<'_, Message, iced::Theme, iced::Renderer> =
                text_input(
                    &i18n::tr(lang, "URL (https://...)"),
                    &app.url_attachment_input,
                )
                .on_input(Message::UrlAttachmentChanged)
                .on_submit(Message::AddUrlAttachment)
                .padding([7, 10])
                .size(12)
                .width(Length::Fill);
            let url_input: Element<'_, Message> = if is_url_target {
                column![
                    row![
                        url_field,
                        button(text(i18n::tr(lang, "Add URL")).size(12).color(Color::WHITE))
                    .style(theme::primary_button)
                    .padding([7, 14])
                    .on_press(Message::AddUrlAttachment),
                button(text(i18n::tr(lang, "Cancel")).size(12).color(theme::text_muted()))
                    .style(theme::ghost_button)
                    .padding([7, 12])
                    .on_press(Message::SetUrlAttachmentTarget(None)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text(i18n::tr(lang, "Lưu metadata Open Graph vào thẻ khi thêm URL"))
                .size(9)
                .color(theme::text_muted()),
        ]
        .spacing(8)
        .into()
    } else {
        text("").into()
    };

    let header_row = row![
        icons::paperclip(13.0, theme::text_secondary()),
        text(i18n::tr(lang, "Attachments"))
            .size(12)
            .color(theme::text_secondary()),
        iced::widget::horizontal_space(),
        text(attachments.len().to_string())
            .size(11)
            .color(theme::text_muted()),
        button(
            row![
                icons::image(13.0, theme::accent_text()),
                text(i18n::tr(lang, "Attach image")).size(12).color(theme::accent_text()),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .padding([7, 11])
        .on_press(Message::PickAttachments(target.clone())),
        button(
            row![
                icons::external(13.0, theme::accent_text()),
                text(i18n::tr(lang, "Attach URL")).size(12).color(theme::accent_text()),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .padding([7, 11])
        .on_press(Message::SetUrlAttachmentTarget(Some(target.clone()))),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let attachments_view: Element<'_, Message> = if attachments.is_empty()
        && app.pending_uploads.iter().all(|p| &p.target != target)
        && !is_url_target
    {
        text(i18n::tr(lang, "No attachments yet."))
            .size(12)
            .color(theme::text_muted())
            .into()
    } else {
        column![grid_el, pending, url_input].into()
    };
    let body = column![header_row, attachments_view].spacing(10);
    body.into()
}
