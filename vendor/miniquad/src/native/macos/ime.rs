//! Keep game controls on physical keys. Only focused editors use AppKit composition.
use super::*;
use objc::runtime::Protocol;

#[derive(Default)]
pub(super) struct Input {
    enabled: bool,
    pub(super) position: Option<(i32, i32)>,
}

// AppKit and the game render on the main thread. Keep uncommitted text
// separate from the character queue and from the game's persistent data.
#[derive(Default)]
struct Marked {
    text: String,
    cursor: u64,
    length: u64,
}

impl Marked {
    fn new(text: String, selection: NSRange) -> Self {
        let len = text.encode_utf16().count() as u64;
        let cursor = selection.location.min(len);
        Self { text, cursor, length: selection.length.min(len - cursor) }
    }

    fn substring(&self, range: NSRange) -> Option<String> {
        let units: Vec<_> = self.text.encode_utf16().collect();
        let start = range.location as usize;
        let end = start.saturating_add(range.length as usize).min(units.len());
        if start >= end { return None; }
        String::from_utf16(&units[start..end]).ok()
    }
}

thread_local! {
    static MARKED: std::cell::RefCell<Marked> = Default::default();
}

pub fn marked_text() -> (String, u64) {
    MARKED.with(|m| {
        let m = m.borrow();
        (m.text.clone(), m.cursor)
    })
}

fn clear() {
    MARKED.with(|m| *m.borrow_mut() = Marked::default());
}

impl Input {
    pub(super) fn enable(&mut self, enabled: bool, view: ObjcId) {
        self.enabled = enabled;
        if !enabled {
            self.position = None;
            clear();
            unsafe {
                let context: ObjcId = msg_send![view, inputContext];
                if !context.is_null() {
                    let () = msg_send![context, discardMarkedText];
                }
            }
        }
    }
}

pub(super) fn interpret(view: &Object, event: ObjcId) -> bool {
    let input = &get_window_payload(view).ime;
    if !input.enabled { return false; }
    // Escape, Return, deletion and arrows belong to the game outside composition.
    if MARKED.with(|m| m.borrow().text.is_empty()) {
        match get_event_char(event) {
            Some(c) if !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(&c) => (),
            _ => return false,
        }
    }
    unsafe {
        let events: ObjcId = msg_send![class!(NSArray), arrayWithObject: event];
        let () = msg_send![view, interpretKeyEvents: events];
    }
    true
}

fn plain(text: ObjcId) -> String {
    if text.is_null() { return String::new(); }
    unsafe {
        let attributed: BOOL = msg_send![text, isKindOfClass: class!(NSAttributedString)];
        nsstring_to_string(if attributed == YES { msg_send![text, string] } else { text })
    }
}

extern "C" fn insert(view: &Object, sel: Sel, text: ObjcId, _: NSRange) {
    unmark(view, sel);
    if let Some(handler) = get_window_payload(view).context() {
        for c in plain(text).chars().filter(|c| !c.is_control()) {
            handler.char_event(c, Default::default(), false);
        }
    }
}

extern "C" fn mark(_: &Object, _: Sel, text: ObjcId, selection: NSRange, _: NSRange) {
    let marked = Marked::new(plain(text), selection);
    MARKED.with(|m| *m.borrow_mut() = marked);
}

extern "C" fn unmark(_: &Object, _: Sel) {
    clear();
}

extern "C" fn has_mark(_: &Object, _: Sel) -> BOOL {
    MARKED.with(|m| if m.borrow().text.is_empty() { NO } else { YES })
}

extern "C" fn marked_range(_: &Object, _: Sel) -> NSRange {
    let len = MARKED.with(|m| m.borrow().text.encode_utf16().count() as u64);
    NSRange::new(if len == 0 { isize::MAX as u64 } else { 0 }, len)
}

extern "C" fn selected_range(_: &Object, _: Sel) -> NSRange {
    MARKED.with(|m| {
        let m = m.borrow();
        NSRange::new(m.cursor, m.length)
    })
}

extern "C" fn attributes(_: &Object, _: Sel) -> ObjcId {
    unsafe { msg_send![class!(NSArray), array] }
}

extern "C" fn rect(view: &Object, _: Sel, range: NSRange, actual: *mut c_void) -> NSRect {
    let display = get_window_payload(view);
    let scale = crate::window::dpi_scale() as f64;
    unsafe {
        if !actual.is_null() { actual.cast::<NSRange>().write(range); }
        let bounds: NSRect = msg_send![view, bounds];
        let (x, y) = display.ime.position.map(|(x, y)| (x as f64 / scale, bounds.size.height - y as f64 / scale))
            .unwrap_or((bounds.size.width * 0.5, bounds.size.height * 0.5));
        let caret = NSRect::new(x, y - 10., 1., 20.);
        let window_rect: NSRect = msg_send![view, convertRect: caret toView: nil];
        msg_send![display.window, convertRectToScreen: window_rect]
    }
}

// The view only owns the marked string. The game owns the committed document.
extern "C" fn substring(_: &Object, _: Sel, range: NSRange, actual: *mut c_void) -> ObjcId {
    let text = match MARKED.with(|m| m.borrow().substring(NSRange::new(range.location, range.length))) {
        Some(text) => text,
        None => return nil,
    };
    unsafe {
        if !actual.is_null() {
            actual.cast::<NSRange>().write(NSRange::new(range.location, text.encode_utf16().count() as u64));
        }
        let attr: ObjcId = msg_send![class!(NSAttributedString), alloc];
        let attr: ObjcId = msg_send![attr, initWithString: str_to_nsstring(&text)];
        msg_send![attr, autorelease]
    }
}

#[test]
fn utf16_marked_range_handles_non_bmp_and_invalid_offsets() {
    let m = Marked::new("海𠮷岛".to_owned(), NSRange::new(3, 20));
    assert_eq!((m.cursor, m.length), (3, 1));
    assert_eq!(m.substring(NSRange::new(1, 2)).as_deref(), Some("𠮷"));
    assert_eq!(m.substring(NSRange::new(1, 1)), None);
    assert_eq!(m.substring(NSRange::new(u64::MAX, 8)), None);
}

extern "C" fn index(_: &Object, _: Sel, _: NSPoint) -> u64 { isize::MAX as u64 }
extern "C" fn command(_: &Object, _: Sel, _: Sel) {}

pub(super) unsafe fn register(decl: &mut ClassDecl) {
    decl.add_protocol(Protocol::get("NSTextInputClient").unwrap());
    decl.add_method(sel!(insertText:replacementRange:), insert as extern "C" fn(&Object, Sel, ObjcId, NSRange));
    decl.add_method(sel!(setMarkedText:selectedRange:replacementRange:), mark as extern "C" fn(&Object, Sel, ObjcId, NSRange, NSRange));
    decl.add_method(sel!(unmarkText), unmark as extern "C" fn(&Object, Sel));
    decl.add_method(sel!(hasMarkedText), has_mark as extern "C" fn(&Object, Sel) -> BOOL);
    decl.add_method(sel!(markedRange), marked_range as extern "C" fn(&Object, Sel) -> NSRange);
    decl.add_method(sel!(selectedRange), selected_range as extern "C" fn(&Object, Sel) -> NSRange);
    decl.add_method(sel!(validAttributesForMarkedText), attributes as extern "C" fn(&Object, Sel) -> ObjcId);
    decl.add_method(sel!(firstRectForCharacterRange:actualRange:), rect as extern "C" fn(&Object, Sel, NSRange, *mut c_void) -> NSRect);
    decl.add_method(sel!(attributedSubstringForProposedRange:actualRange:), substring as extern "C" fn(&Object, Sel, NSRange, *mut c_void) -> ObjcId);
    decl.add_method(sel!(characterIndexForPoint:), index as extern "C" fn(&Object, Sel, NSPoint) -> u64);
    decl.add_method(sel!(doCommandBySelector:), command as extern "C" fn(&Object, Sel, Sel));
}
