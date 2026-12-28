//! Terminal drawing primitives. Coordinates and clipping use display cells.
use crate::clean;
use std::fmt::Write;
use unicode_width::UnicodeWidthChar;

#[derive(Clone, Copy)]
pub enum Ink {
    Text,
    Muted,
    Accent,
    Violet,
    Good,
    Alert,
    Border,
    Selected,
    Tab,
    Bar,
}
use Ink::*;

impl Ink {
    fn colors(self) -> (&'static str, &'static str) {
        match self {
            Text => ("219;223;239", "26;28;40"),
            Muted => ("161;170;200", "26;28;40"),
            Accent => ("255;170;111", "26;28;40"),
            Violet => ("197;164;255", "26;28;40"),
            Good => ("121;222;192", "26;28;40"),
            Alert => ("255;154;159", "26;28;40"),
            Border => ("96;105;139", "26;28;40"),
            Selected => ("243;235;255", "60;61;90"),
            Tab => ("27;25;42", "192;161;251"),
            Bar => ("217;224;255", "45;50;74"),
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
            buf.push_str("\x1b[48;2;26;28;40m");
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
        if matches!(style, Selected | Tab | Bar) {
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
            if active { Accent } else { Violet },
            &format!(" {title} "),
        );
    }
    pub fn header(&mut self, step: usize, title: &str) {
        let w = self.w;
        self.put(1, 0, 15, Accent, "⇢ ChatTransit");
        if w < 69 {
            self.put(16, 0, w - 16, Violet, title);
            return;
        }
        self.put(16, 0, 10, Muted, env!("CARGO_PKG_VERSION"));
        for (i, label) in ["Import", "Review", "Save"].iter().enumerate() {
            let x = (w / 2).max(43) - 17 + i * 11;
            let name = if i == step {
                format!("› {label}")
            } else {
                format!("  {label}")
            };
            self.put(x, 0, 10, if i == step { Tab } else { Muted }, &name);
        }
        self.put(w - 10, 0, 10, Good, "● Offline");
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
                    "\x1b[{};{}H\x1b[38;2;255;181;126m{}\x1b[38;2;217;224;255m {}",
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
