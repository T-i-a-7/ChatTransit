//! Terminal drawing primitives. Coordinates and clipping use display cells.
use crate::clean;
use std::fmt::Write;
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy)]
pub enum Ink {
    Text,
    Muted,
    Accent,
    Blue,
    Gold,
    Alert,
    Border,
    Selected,
    Badge,
    Bar,
}
use Ink::*;

impl Ink {
    fn colors(self) -> (&'static str, &'static str) {
        match self {
            Text => ("225;238;246", "13;24;36"),
            Muted => ("151;178;197", "13;24;36"),
            Accent => ("95;229;209", "13;24;36"),
            Blue => ("137;190;255", "13;24;36"),
            Gold => ("255;205;129", "13;24;36"),
            Alert => ("255;154;159", "13;24;36"),
            Border => ("73;103;129", "13;24;36"),
            Selected => ("244;253;255", "25;65;81"),
            Badge => ("10;32;43", "95;229;209"),
            Bar => ("211;231;243", "24;46;64"),
        }
    }
}

pub fn fit(s: &str, width: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for c in clean(s).chars() {
        let n = c.width().unwrap_or(0);
        if used + n > width {
            while used >= width && width > 0 {
                used -= out.pop().unwrap().width().unwrap_or(0);
            }
            if width > 0 {
                out.push('…');
            }
            break;
        }
        used += n;
        out.push(c)
    }
    out
}

pub struct Frame {
    pub w: usize,
    pub h: usize,
    buf: String,
    color: bool,
}
impl Frame {
    pub fn new(w: usize, h: usize) -> Self {
        let color = std::env::var_os("NO_COLOR").is_none();
        let mut buf = String::from("\x1b[0m");
        if color {
            buf.push_str("\x1b[48;2;13;24;36m");
        }
        buf.push_str("\x1b[2J");
        Self { w, h, buf, color }
    }
    pub fn put(&mut self, x: usize, y: usize, n: usize, style: Ink, text: &str) {
        if x >= self.w || y >= self.h || n == 0 {
            return;
        }
        let n = n.min(self.w - x);
        let text = fit(text, n);
        write!(self.buf, "\x1b[{};{}H", y + 1, x + 1).unwrap();
        if self.color {
            let (fg, bg) = style.colors();
            write!(self.buf, "\x1b[38;2;{fg}m\x1b[48;2;{bg}m").unwrap();
        }
        self.buf.push_str(&text);
        if matches!(style, Selected | Badge | Bar) {
            let used: usize = text.chars().filter_map(|c| c.width()).sum();
            self.buf.push_str(&" ".repeat(n.saturating_sub(used)));
        }
    }
    pub fn panel(&mut self, x: usize, y: usize, w: usize, h: usize, title: &str, active: bool) {
        let ink = if active { Accent } else { Border };
        let rule = "─".repeat(w - 2);
        self.put(x, y, w, ink, &format!("╭{rule}╮"));
        self.put(x, y + h - 1, w, ink, &format!("╰{rule}╯"));
        for row in y + 1..y + h - 1 {
            self.put(x, row, 1, ink, "│");
            self.put(x + w - 1, row, 1, ink, "│");
        }
        self.put(
            x + 2,
            y,
            w - 4,
            if active { Accent } else { Blue },
            &format!(" {title} "),
        );
    }
    pub fn header(&mut self, step: usize, title: &str) {
        let w = self.w;
        self.put(1, 0, 15, Accent, "⇢ ChatTransit");
        if w < 69 {
            self.put(16, 0, w - 16, Blue, title);
            return;
        }
        self.put(16, 0, 10, Muted, env!("CARGO_PKG_VERSION"));
        let stage = ["Choose files", "Review chats", "Save export"][step];
        let progress = format!("Step {} of 3  ──  {stage}", step + 1);
        let width = progress.chars().count();
        self.put(w - width - 2, 0, width, Blue, &progress);
    }
    pub fn footer(&mut self, hints: &str) {
        let row = self.h - 1;
        self.put(0, row, self.w, Bar, "");
        let mut x = 1;
        for hint in hints.split('|') {
            let (key, label) = hint.split_once(' ').unwrap_or((hint, ""));
            let count = key.chars().count() + label.chars().count() + 1;
            if x + count > self.w {
                break;
            }
            if self.color {
                write!(
                    self.buf,
                    "\x1b[{};{}H\x1b[38;2;95;229;209m{}\x1b[38;2;211;231;243m {}",
                    row + 1,
                    x + 1,
                    key,
                    label
                )
                .unwrap();
            } else {
                self.put(x, row, count, Text, &format!("{key} {label}"));
            }
            x += count + 2;
        }
    }
    pub fn draw(mut self) -> std::io::Result<()> {
        use std::io::Write;
        self.buf.push_str("\x1b[0m");
        let mut stdout = std::io::stdout().lock();
        stdout.write_all(self.buf.as_bytes())?;
        stdout.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clips_wide_text_and_removes_terminal_controls() {
        assert_eq!(fit("hello", 5), "hello");
        assert_eq!(fit("界面", 3), "界…");
        assert_eq!(fit("界", 1), "…");
        assert_eq!(fit("\x1bline\n\r", 5), "line");
        assert_eq!(fit("a", 0), "");
    }
}
