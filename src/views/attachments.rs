//! Section đính kèm ảnh dùng chung cho Card detail, Note editor và Account form.

use iced::widget::{button, column, container, mouse_area, row, text};
use iced::{Alignment, Element, Length};

use crate::app::{AttachmentImageState, AttachmentTarget, BoardmarkApp, Message};
use crate::i18n;
use crate::models::attachment::Attachment;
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
    let image_el: Element<'_, Message> = match app.attachment_images.get(&att.url) {
        Some(AttachmentImageState::Ready(handle)) => {
            iced::widget::image::Image::new(handle.clone())
                .width(Length::Fixed(120.0))
                .height(Length::Fixed(90.0))
                .content_fit(iced::ContentFit::Cover)
                .into()
        }
        Some(AttachmentImageState::Loading) | None => container(
            column![
                crate::icons::image(22.0, theme::text_muted()),
                text(i18n::tr(app.lang(), "Loading…"))
                    .size(10)
                    .color(theme::text_muted()),
            ]
            .spacing(4)
            .align_x(Alignment::Center),
        )
        .width(Length::Fixed(120.0))
        .height(Length::Fixed(90.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(theme::glass_card)
        .into(),
        Some(AttachmentImageState::Failed) => container(
            column![
                crate::icons::external(22.0, theme::text_muted()),
                text(i18n::tr(app.lang(), "Preview unavailable"))
                    .size(10)
                    .color(theme::text_muted()),
            ]
            .spacing(4)
            .align_x(Alignment::Center),
        )
        .width(Length::Fixed(120.0))
        .height(Length::Fixed(90.0))
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Center)
        .style(theme::glass_card)
        .into(),
    };

    container(
        column![
            mouse_area(image_el).on_press(viewer_msg),
            row![
                // Giới hạn width để tên file dài không đẩy nút xóa/open ra ngoài card.
                column![
                    text(&att.file_name)
                        .size(11)
                        .color(theme::text_primary())
                        .width(Length::Fixed(78.0)),
                    text(format_size(att.size)).size(10).color(theme::text_muted()),
                ]
                .spacing(1)
                .width(Length::Fixed(80.0)),
                iced::widget::horizontal_space(),
                button(crate::icons::external(12.0, theme::text_muted()))
                    .style(theme::ghost_button)
                    .padding(5)
                    .on_press(Message::OpenExternalUrl(att.url.clone())),
                button(crate::icons::trash(12.0, theme::danger()))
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
                crate::icons::upload(13.0, theme::accent_text()),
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

    let body = column![
        row![
            crate::icons::paperclip(13.0, theme::text_secondary()),
            text(i18n::tr(lang, "Attachments"))
                .size(12)
                .color(theme::text_secondary()),
            iced::widget::horizontal_space(),
            text(attachments.len().to_string())
                .size(11)
                .color(theme::text_muted()),
            button(
                row![
                    crate::icons::image(13.0, theme::accent_text()),
                    text(i18n::tr(lang, "Attach image"))
                        .size(12)
                        .color(theme::accent_text()),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::ghost_button)
            .padding([7, 11])
            .on_press(Message::PickAttachments(target.clone())),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        if attachments.is_empty() && app.pending_uploads.iter().all(|p| &p.target != target) {
            text(i18n::tr(lang, "No attachments yet."))
                .size(12)
                .color(theme::text_muted())
                .into()
        } else {
            grid_el
        },
        pending,
    ]
    .spacing(10);

    body.into()
}
