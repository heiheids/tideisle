use super::*;

#[test]
fn chat_limit_uses_letter_cells_not_utf8_bytes() {
    assert_eq!(clean(&"海".repeat(42)), "海".repeat(40));
    assert_eq!(clean(&"R".repeat(81)), "R".repeat(80));
    let almost = format!("{}a", "龙".repeat(39));
    assert_eq!(clean(&format!("{almost}岛x")), almost);
    assert_eq!(clean(&format!("{almost}b水")), format!("{almost}b"));
}

#[test]
fn chat_removes_newlines_and_invisible_direction_overrides() {
    assert_eq!(
        clean("\t\x00AB\r\n\u{200b}海\u{2028}浪\u{2029}\u{202e}!\u{feff}  "),
        "AB海浪!"
    );
    assert!(clean("\n\u{2028}\u{2067}\t").is_empty());
}

#[test]
fn ime_confirmation_is_not_a_send_and_backspace_erases_one_character() {
    let mut c = Chat::default();
    c.preview("Hi");
    assert_eq!(c.edit("你好\r", false, true), None);
    assert!(c.open());
    c.edit("\x08", true, false);
    assert_eq!(c.edit("\r", false, true).as_deref(), Some("Hi你"));
    assert!(!c.open());
    c.preview("   ");
    assert_eq!(c.edit("", false, true), None);
    c.preview("取消");
    c.input(false, &Bindings::default());
    assert!(!c.open());
}

#[test]
fn scroll_keeps_anchor_and_history_is_limited() {
    let mut c = Chat::default();
    c.system("  ");
    c.player("\n", "\r");
    assert!(c.messages.is_empty());
    c.system("欢迎");
    assert!(c.messages[0].sender.is_none());
    for i in 1..HISTORY {
        c.player("海]风", &i.to_string());
    }
    assert_eq!(c.messages[1].sender.as_deref(), Some("海风"));
    c.scroll(1);
    let anchor = c.messages[HISTORY - 2].text.clone();
    c.system("新消息");
    assert_eq!(c.messages.len(), HISTORY);
    assert_eq!(c.messages[HISTORY - 1 - c.offset].text, anchor);
    c.scroll(100);
    assert_eq!(c.offset, HISTORY - 1);
    c.scroll(-100);
    assert_eq!(c.offset, 0);
}
