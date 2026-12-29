use iced::Font;

pub fn contains_emoji(text: &str) -> bool {
    text.chars().any(is_emoji)
}

pub fn is_emoji(c: char) -> bool {
    match c as u32 {
        0x1F600..=0x1F64F
        | 0x1F300..=0x1F5FF
        | 0x1F680..=0x1F6FF
        | 0x1F1E0..=0x1F1FF
        | 0x2600..=0x26FF
        | 0x2700..=0x27BF
        | 0x1F900..=0x1F9FF
        | 0x1FA00..=0x1FA6F
        | 0x1FA70..=0x1FAFF
        | 0x1F000..=0x1F02F
        | 0x2300..=0x23FF
        | 0xFE00..=0xFE0F
        | 0x200D
        | 0x20E3 => true,
        _ => false,
    }
}

pub const EMOJI_FONT: Font = Font::with_name("Apple Color Emoji");
