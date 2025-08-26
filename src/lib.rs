pub mod renderer;

use opentui_sys::{setCursorPosition, setCursorStyle};

pub fn set_cursor_position(x: i32, y: i32, visible: bool) {
    unsafe {
        setCursorPosition(x, y, visible);
    }
}

pub enum CursorStyle {
    Bar,
    Block,
    Underline,
}

impl CursorStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            CursorStyle::Bar => "bar",
            CursorStyle::Block => "block",
            CursorStyle::Underline => "underline",
        }
    }
}

pub fn set_cursor_style(style: CursorStyle, blinking: bool) {
    let style = style.as_str();
    unsafe {
        setCursorStyle(style.as_ptr(), style.len(), blinking);
    }
}
