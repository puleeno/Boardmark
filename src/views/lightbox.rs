//! Lightbox xem ảnh đính kèm full-size với điều hướng prev/next.

use iced::widget::{button, column, container, image, mouse_area, row, stack, text};
use iced::{Alignment, Color, Element, Length};

use crate::app::{AttachmentImageState, BoardmarkApp, LightboxState, Message};
use crate::i18n;
use crate::theme;

fn nav_button<'a>(
    icon: iced::widget::svg::Svg<'static>,
    on_press: Message,
    label: String,
) -> Element<'a, Message> {
    button(
        row![icon, text(label).size(12).color(Color::WHITE)]
            .spacing(6)
            .align_y(Alignment::Center),
    )
    .style(theme::ghost_button)
    .padding([8, 14])
    .on_press(on_press)
    .into()
}

pub fn view<'a>(app: &'a BoardmarkApp) -> Element<'a, Message> {
    let lang = app.lang();
    let Some(LightboxState {
        attachments, index, ..
    }) = app.lightbox.as_ref()
    else {
        return text("").into();
    };
    if attachments.is_empty() {
        return text("").into();
    }
    let att = &attachments[*index];
    let total = attachments.len();

    // Ảnh full-size lấy từ cache thumbnail đã tải; chưa có thì hiện placeholder.
    let image_area: Element<'a, Message> = match app.attachment_images.get(&att.url) {
        Some(AttachmentImageState::Ready(handle)) => {
            mouse_area(
                container(
                    image::Image::new(handle.clone())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .content_fit(iced::ContentFit::Contain),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(24),
            )
            .on_press(Message::AttachmentViewerInteract)
            .into()
        }
        Some(AttachmentImageState::Loading) | None => container(
            column![
                crate::icons::image(40.0, theme::text_muted()),
                text(i18n::tr(lang, "Loading…"))
                    .size(13)
                    .color(theme::text_muted()),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into(),
        Some(AttachmentImageState::Failed) => container(
            column![
                crate::icons::image(40.0, theme::text_muted()),
                text(i18n::tr(lang, "Preview unavailable"))
                    .size(13)
                    .color(theme::text_muted()),
                button(
                    row![
                        crate::icons::external(13.0, theme::accent_text()),
                        text(i18n::tr(lang, "Open original"))
                            .size(12)
                            .color(theme::accent_text()),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::ghost_button)
                .padding([8, 14])
                .on_press(Message::OpenExternalUrl(att.url.clone())),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .into(),
    };

    let top_bar = row![
        column![
            text(&att.file_name).size(13).color(Color::WHITE),
            text(format!("{} / {}", index + 1, total))
                .size(11)
                .color(Color::from_rgba8(255, 255, 255, 0.63)),
        ]
        .spacing(2),
        iced::widget::horizontal_space(),
        button(
            row![
                crate::icons::external(13.0, Color::WHITE),
                text(i18n::tr(lang, "Open original"))
                    .size(12)
                    .color(Color::WHITE),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(theme::ghost_button)
        .padding([8, 14])
        .on_press(Message::OpenExternalUrl(att.url.clone())),
        button(crate::icons::trash(14.0, Color::WHITE))
            .style(theme::ghost_button)
            .padding(8)
            .on_press(Message::DeleteViewerAttachment),
        button(crate::icons::x(14.0, Color::WHITE))
            .style(theme::ghost_button)
            .padding(8)
            .on_press(Message::CloseAttachmentViewer),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let bottom_bar = row![
        nav_button(
            crate::icons::chevron_left(16.0, Color::WHITE),
            Message::AttachmentViewerPrev,
            i18n::tr(lang, "Prev"),
        ),
        iced::widget::horizontal_space(),
        nav_button(
            crate::icons::chevron_right(16.0, Color::WHITE),
            Message::AttachmentViewerNext,
            i18n::tr(lang, "Next"),
        ),
    ]
    .spacing(12);

    let content = column![top_bar, image_area, bottom_bar]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(16);

    // Backdrop tối: click vào vùng trống để đóng; nút/ảnh nằm trên nên không bị ảnh hưởng.
    let backdrop = mouse_area(
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme| container::Style {
                background: Some(iced::Background::Color(Color::from_rgba8(
                    0, 0, 0, 0.82,
                ))),
                ..container::Style::default()
            }),
    )
    .on_press(Message::CloseAttachmentViewer);

    stack![backdrop, content]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
