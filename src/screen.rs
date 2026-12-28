use super::*;
#[path = "views.rs"]
mod views;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode as K, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use unicode_width::UnicodeWidthChar;

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            event::DisableBracketedPaste,
            Show,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}
use crate::layout::{Frame, Ink::*};

#[derive(Clone, Ord, PartialOrd, Eq, PartialEq)]
struct Entry {
    // Keep supported exports above directories, even in a busy home folder.
    directory: bool,
    path: PathBuf,
}

fn list(dir: &Path) -> Result<Vec<Entry>> {
    let mut files = vec![];
    for (i, e) in fs::read_dir(dir)?.enumerate() {
        ensure!(i < 10000, messages::LARGE_DIRECTORY);
        let e = e?;
        let t = e.file_type()?;
        let p = e.path();
        if t.is_dir()
            || t.is_file()
                && matches!(
                    p.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_ascii_lowercase()
                        .as_str(),
                    "json" | "jsonl" | "ndjson" | "txt" | "zip" | "md"
                )
        {
            files.push(Entry {
                directory: t.is_dir(),
                path: p,
            })
        }
    }
    files.sort();
    Ok(files)
}
fn wrap(text: &str, width: usize, items: &mut Vec<String>) {
    for line in text.lines() {
        let mut part = String::new();
        let mut used = 0;
        for c in clean(line).chars() {
            let n = c.width().unwrap_or(0);
            if used + n > width {
                items.push(std::mem::take(&mut part));
                used = 0
            }
            part.push(c);
            used += n
        }
        items.push(part)
    }
}

// Store one path at a time. Shared prefixes can be very long.
#[derive(Default)]
struct Preview {
    ends: Vec<String>,
    branch: usize,
    path: Vec<String>,
    turn: usize,
}

impl Preview {
    fn open(history: &chattransit::History) -> Self {
        let mut view = Self::default();
        let mut stack: Vec<_> = history
            .messages
            .values()
            .rev()
            .filter(|m| m.parent_id.is_none())
            .collect();
        while let Some(m) = stack.pop() {
            if m.id == history.current_id || m.children_ids.is_empty() {
                if m.id == history.current_id {
                    view.branch = view.ends.len();
                }
                view.ends.push(m.id.clone());
            }
            stack.extend(m.children_ids.iter().rev().map(|id| &history.messages[id]));
        }
        view.load(history);
        view
    }

    fn load(&mut self, history: &chattransit::History) {
        self.path.clear();
        let mut next = Some(&self.ends[self.branch]);
        while let Some(id) = next {
            self.path.push(id.clone());
            next = history.messages[id].parent_id.as_ref();
        }
        self.path.reverse();
        self.turn = self.turn.min(self.path.len() - 1);
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Pane {
    Home,
    Input,
    Files,
    Review,
    Preview,
    Output,
    Notes,
    Selected,
}
pub fn run() -> Result<()> {
    let mut dir = std::env::current_dir()?;
    let mut files: Vec<Entry> = vec![];
    terminal::enable_raw_mode()?;
    let guard = Guard;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, event::EnableBracketedPaste, Hide)?;
    let mut pane = Pane::Home;
    let mut back = Pane::Home;
    let mut input = String::new();
    let mut pos = 0usize;
    let mut selected = Vec::<String>::new();
    let mut chats = Vec::<Conversation>::new();
    let mut notes = Vec::<String>::new();
    let mut dest = String::from("openwebui.json");
    let mut msg = String::new();
    let mut view = Preview::default();
    let mut overview = String::new();
    let mut duplicates = false;
    let mut md = false;
    let mut review_pos = 0;
    loop {
        let (cols, rows) = terminal::size()?;
        let w = cols.saturating_sub(1) as usize;
        let h = rows as usize;
        let (current, len, size) = views::View {
            pane,
            pos,
            selected: &selected,
            files: &files,
            dir: &dir,
            chats: &chats,
            notes: &notes,
            overview: &overview,
            duplicates,
            md,
            msg: &msg,
            dest: &dest,
            input: &input,
            view: &view,
            review_pos,
        }
        .draw(w, h)?;
        pos = current;
        let k = match event::read()? {
            Event::Key(k) => k,
            Event::Paste(value) if h >= 9 && w >= 34 => {
                let text = value.trim();
                if text.is_empty() || text.chars().any(char::is_control) || clean(text) != text {
                    msg = "Paste one file path at a time.".into();
                    continue;
                }
                if matches!(pane, Pane::Home | Pane::Selected) {
                    pane = Pane::Input;
                }
                let field = match pane {
                    Pane::Input => &mut input,
                    Pane::Output => &mut dest,
                    _ => continue,
                };
                if field.len() + text.len() > 4096 {
                    msg = "Path too long.".into();
                } else {
                    msg.clear();
                    field.push_str(text);
                }
                continue;
            }
            _ => continue,
        };
        if k.kind == KeyEventKind::Release {
            continue;
        }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && k.code == K::Char('c') {
            break;
        }
        if h < 9 || w < 34 {
            if k.code == K::Esc {
                break;
            }
            continue;
        }
        msg.clear();
        if pane == Pane::Preview {
            match k.code {
                K::Esc | K::Char('p') => {
                    pane = Pane::Review;
                    pos = review_pos;
                    view = Preview::default();
                    continue;
                }
                K::Left | K::Right => {
                    let count = view.ends.len();
                    view.branch =
                        (view.branch + if k.code == K::Left { count - 1 } else { 1 }) % count;
                    view.load(&chats[review_pos].chat.history);
                    pos = 0;
                    continue;
                }
                K::Up | K::Down => {
                    view.turn = if k.code == K::Up {
                        view.turn.saturating_sub(1)
                    } else {
                        (view.turn + 1).min(view.path.len() - 1)
                    };
                    pos = 0;
                    continue;
                }
                _ => {}
            }
        }
        if pane == Pane::Input {
            match k.code {
                K::Esc => {
                    pane = Pane::Home;
                    pos = 0;
                    input.clear();
                }
                K::Char('u') if ctrl => input.clear(),
                K::Char(c) if !ctrl && !c.is_control() && input.len() < 4096 => input.push(c),
                K::Backspace => {
                    input.pop();
                }
                K::Enter => {
                    let raw = input.trim();
                    let raw = raw
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
                        .unwrap_or(raw);
                    let path = expand(raw);
                    let full = std::env::current_dir()?.join(path);
                    if !fs::symlink_metadata(&full).is_ok_and(|m| m.is_file()) {
                        msg = messages::MISSING_FILE.into()
                    } else if selected.len() >= 256 {
                        msg = messages::MAXIMUM_FILES.into()
                    } else if let Some(path) = full.to_str() {
                        if let Some(index) = selected.iter().position(|s| s == path) {
                            msg = messages::ALREADY_SELECTED.into();
                            pos = index;
                        } else {
                            selected.push(path.into());
                            pos = selected.len() - 1;
                        }
                        input.clear();
                        back = Pane::Home;
                        pane = Pane::Selected;
                    } else {
                        msg = messages::INVALID_PATH.into();
                    }
                }
                _ => {}
            }
            continue;
        }
        if pane == Pane::Output {
            match k.code {
                K::Esc => {
                    pane = if chats.is_empty() {
                        Pane::Selected
                    } else {
                        Pane::Review
                    };
                    pos = review_pos
                }
                K::Char('u') if ctrl => dest.clear(),
                K::Char(c) if !ctrl && !c.is_control() && dest.len() < 4096 => dest.push(c),
                K::Backspace => {
                    dest.pop();
                }
                K::Enter => {
                    let path = expand(&dest);
                    match save(&path, &chats) {
                        Ok(()) => {
                            drop(guard);
                            println!("{}", messages::saved_count(path, chats.len()));
                            return Ok(());
                        }
                        Err(e) => msg = format!("! {e:#}"),
                    }
                }
                _ => {}
            }
            continue;
        }
        let code = if pane == Pane::Files
            && k.code == K::Enter
            && files.get(pos).is_some_and(|p| !p.directory)
        {
            let Some(name) = files[pos].path.to_str() else {
                msg = messages::INVALID_PATH.into();
                continue;
            };
            if !selected.iter().any(|s| s == name) {
                if selected.len() >= 256 {
                    msg = messages::MAXIMUM_FILES.into();
                    continue;
                }
                selected.push(name.to_owned());
            }
            K::Char('v')
        } else if pane == Pane::Selected && k.code == K::Enter {
            K::Char('v')
        } else if pane == Pane::Home && k.code == K::Enter {
            K::Char(['b', 'p', 'c', 'm'][pos])
        } else {
            k.code
        };
        match code {
            K::Char('q') => break,
            K::Char('b') if pane == Pane::Home => match list(&dir) {
                Ok(listing) => {
                    files = listing;
                    pane = Pane::Files;
                    pos = 0;
                }
                Err(e) => msg = format!("! {e}"),
            },
            K::Char('p') if matches!(pane, Pane::Home | Pane::Selected) => {
                pane = Pane::Input;
                pos = 0;
            }
            K::Up => pos = pos.saturating_sub(1),
            K::Down => pos += 1,
            K::Home => pos = 0,
            K::End => pos = len.saturating_sub(1),
            K::PageUp => pos = pos.saturating_sub(size),
            K::PageDown => pos += size,
            K::Esc => {
                if pane == Pane::Home {
                    break;
                } else if pane == Pane::Files {
                    pane = Pane::Home;
                    pos = 0;
                } else if matches!(pane, Pane::Selected | Pane::Review) {
                    pane = back;
                    pos = 0;
                } else if pane == Pane::Notes {
                    pane = if chats.is_empty() {
                        Pane::Selected
                    } else {
                        Pane::Review
                    };
                    pos = review_pos
                }
            }
            K::Char('p') if pane == Pane::Review => {
                review_pos = pos;
                view = Preview::open(&chats[pos].chat.history);
                pane = Pane::Preview;
                pos = 0;
            }
            K::Char('a') if pane == Pane::Review => {
                review_pos = pos;
                pane = Pane::Notes;
                pos = 0
            }
            K::Enter if pane == Pane::Review => {
                review_pos = pos;
                pane = Pane::Output;
                pos = 0
            }
            K::Char('c') if matches!(pane, Pane::Files | Pane::Home) => {
                back = pane;
                pane = Pane::Selected;
                pos = 0
            }
            K::Char('m') if matches!(pane, Pane::Home | Pane::Files) => md = !md,
            K::Delete | K::Backspace if pane == Pane::Selected && pos < len => {
                selected.remove(pos);
            }
            K::Char('v') if matches!(pane, Pane::Home | Pane::Selected | Pane::Files) => {
                if pane != Pane::Selected {
                    back = pane;
                }
                if selected.is_empty() {
                    msg = "Choose an export first".into();
                    continue;
                }
                let mut busy = Frame::new(w, h);
                busy.header(0, "Import");
                busy.put(
                    2,
                    h / 2,
                    w - 3,
                    Violet,
                    &format!("Checking {} file(s)…", selected.len()),
                );
                busy.draw()?;
                chats.clear();
                match convert_files(&selected, md) {
                    Ok(v) => {
                        chats = v.chats;
                        overview = messages::overview(&chats);
                        notes = v.warnings;
                        duplicates = notes
                            .iter()
                            .any(|note| note.starts_with(messages::DUPLICATE));
                        notes.push(messages::EXCLUDED.into());
                        pane = Pane::Review;
                        pos = 0;
                    }
                    Err(e) => {
                        let detail = format!("{e:#}");
                        msg = "Esc to edit the selection".into();
                        notes = vec![
                            format!("Could not convert · {}", e.root_cause()),
                            messages::CORRECT_FILE.into(),
                            detail,
                        ];
                        review_pos = 0;
                        pane = Pane::Notes;
                        pos = 0;
                    }
                }
            }
            K::Left | K::Backspace | K::Enter | K::Right | K::Char(' ') if pane == Pane::Files => {
                let target = if matches!(k.code, K::Left | K::Backspace) {
                    dir.parent().map(Path::to_owned)
                } else {
                    files.get(pos).map(|file| file.path.clone())
                };
                if let Some(p) = target {
                    if p.is_dir() {
                        match list(&p) {
                            Ok(v) => {
                                dir = p;
                                files = v;
                                pos = 0
                            }
                            Err(e) => msg = format!("! {e}"),
                        }
                    } else if let Some(s) = p.to_str() {
                        if let Some(i) = selected.iter().position(|x| x == s) {
                            selected.remove(i);
                        } else if selected.len() < 256 {
                            selected.push(s.into())
                        } else {
                            msg = messages::MAXIMUM_FILES.into()
                        }
                    } else {
                        msg = messages::INVALID_PATH.into()
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_keeps_non_leaf_selection_and_supports_independent_roots() {
        let batch = chattransit::convert_bytes(
            "example.json",
            br#"{"format":"chattransit","version":1,"active":"u","messages":[
                {"id":"u","parent":null,"role":"user","content":"Question"},
                {"id":"b","parent":"u","role":"assistant","content":"First"},
                {"id":"a","parent":"u","role":"assistant","content":"Second"},
                {"id":"x","parent":null,"role":"user","content":"Other"}
            ]}"#
            .to_vec(),
        )
        .unwrap();
        let history = &batch.chats[0].chat.history;
        let mut view = Preview::open(history);
        assert_eq!(view.path, ["u"]);
        assert_eq!(view.ends, ["u", "b", "a", "x"]);
        view.branch = 1;
        view.load(history);
        assert_eq!(view.path, ["u", "b"]);
        view.turn = 1;
        view.branch = 3;
        view.load(history);
        assert_eq!(view.path, ["x"]);
        assert_eq!(view.turn, 0);
        assert_eq!(history.current_id, "u");
    }
}
