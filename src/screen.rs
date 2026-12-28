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

fn list(dir: &Path, hidden: bool, folders_only: bool) -> Result<Vec<Entry>> {
    let mut files = vec![];
    for (i, e) in fs::read_dir(dir)?.enumerate() {
        ensure!(i < 10000, messages::LARGE_DIRECTORY);
        let e = e?;
        if !hidden && e.file_name().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let t = e.file_type()?;
        let p = e.path();
        if t.is_dir()
            || !folders_only
                && t.is_file()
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
// A terminal can deliver a drop as a path or a local file URI. Never run shell input.
fn input_path(value: &str) -> Option<String> {
    let text = value.trim();
    let quoted = text
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| text.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')));
    let raw = quoted.unwrap_or(text);
    let path = if let Some(uri) = raw.strip_prefix("file://") {
        let local = uri
            .strip_prefix("localhost/")
            .or_else(|| uri.strip_prefix('/'))?;
        if local.contains(['?', '#', ' ']) {
            return None;
        }
        let mut bytes = local.bytes();
        let mut decoded = vec![b'/'];
        while let Some(c) = bytes.next() {
            decoded.push(if c == b'%' {
                let hi = (bytes.next()? as char).to_digit(16)?;
                let lo = (bytes.next()? as char).to_digit(16)?;
                (hi * 16 + lo) as u8
            } else {
                c
            });
        }
        String::from_utf8(decoded).ok()?
    } else {
        let path = expand(raw);
        if quoted.is_none() && path.contains("\\ ") && !Path::new(&path).exists() {
            path.replace("\\ ", " ")
        } else {
            path
        }
    };
    (!path.is_empty() && path.len() <= 4096 && clean(&path) == path).then_some(path)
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
    Folder,
    Notes,
    Selected,
}
pub fn run() -> Result<()> {
    let mut dir = std::env::current_dir()?;
    let mut files: Vec<Entry> = vec![];
    let mut show_hidden_files = false;
    let mut show_hidden_folders = false;
    let mut folder = dir.clone();
    let mut folders = vec![];
    let mut confirming = false;
    let mut input_back = (Pane::Home, 0);
    let mut review_back = (Pane::Home, 0);
    terminal::enable_raw_mode()?;
    let guard = Guard;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, event::EnableBracketedPaste, Hide)?;
    let mut pane = Pane::Home;
    let mut selected_back = (Pane::Home, 0);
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
        let hidden = if pane == Pane::Folder {
            show_hidden_folders
        } else {
            show_hidden_files
        };
        let (cols, rows) = terminal::size()?;
        let w = cols.saturating_sub(1) as usize;
        let h = rows as usize;
        if confirming {
            views::confirm_quit(w, h, selected.len())?;
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                    K::Char('y' | 'Y') => break,
                    K::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                    K::Esc | K::Char('n' | 'N') | K::Enter => confirming = false,
                    _ => {}
                },
                _ => {}
            }
            continue;
        }
        let (current, len, size) = views::View {
            pane,
            pos,
            selected: &selected,
            files: if pane == Pane::Folder {
                &folders
            } else {
                &files
            },
            dir: if pane == Pane::Folder { &folder } else { &dir },
            hidden,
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
                if matches!(pane, Pane::Home | Pane::Selected | Pane::Files) {
                    input_back = (pane, pos);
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
        // Some terminals type an absolute path on drop instead of sending Event::Paste.
        // Switch to the editor before any letters can trigger navigation shortcuts.
        if matches!(pane, Pane::Home | Pane::Files | Pane::Selected)
            && !ctrl
            && matches!(k.code, K::Char('/' | '~' | '\'' | '"' | 'f'))
        {
            input_back = (pane, pos);
            pane = Pane::Input;
        }
        if pane == Pane::Input {
            match k.code {
                K::Esc => {
                    (pane, pos) = input_back;
                    input.clear();
                }
                K::Char('u') if ctrl => input.clear(),
                K::Char(c) if !ctrl && !c.is_control() && input.len() < 4096 => input.push(c),
                K::Backspace => {
                    input.pop();
                }
                K::Enter => {
                    let Some(path) = input_path(&input) else {
                        msg = "Enter one local file path.".into();
                        continue;
                    };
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
                        if input_back.0 != Pane::Selected {
                            selected_back = input_back;
                        }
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
                K::Tab => {
                    let path = std::env::current_dir()?.join(expand(&dest));
                    let start = if path.is_dir() {
                        path.as_path()
                    } else {
                        path.parent().unwrap_or(&dir)
                    };
                    let start = start.ancestors().find(|p| p.is_dir()).unwrap_or(&dir);
                    match list(start, show_hidden_folders, true) {
                        Ok(entries) => {
                            folder = start.to_owned();
                            folders = entries;
                            pane = Pane::Folder;
                            pos = 0;
                        }
                        Err(e) => msg = format!("! {e}"),
                    }
                }
                K::Char('w') if ctrl => dest.truncate(dest.rfind('/').map_or(0, |i| i + 1)),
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
        if matches!(pane, Pane::Files | Pane::Folder) && k.code == K::Char('h') {
            let (at, entries) = if pane == Pane::Folder {
                (&folder, &mut folders)
            } else {
                (&dir, &mut files)
            };
            match list(at, !hidden, pane == Pane::Folder) {
                Ok(updated) => {
                    pos = entries
                        .get(pos)
                        .and_then(|current| updated.binary_search(current).ok())
                        .unwrap_or(0);
                    *entries = updated;
                    if pane == Pane::Folder {
                        show_hidden_folders = !hidden;
                    } else {
                        show_hidden_files = !hidden;
                    }
                }
                Err(e) => msg = format!("! {e}"),
            }
            continue;
        }
        if pane == Pane::Folder && k.code == K::Char(' ') {
            let name = Path::new(&dest)
                .file_name()
                .filter(|_| !dest.ends_with('/') && !Path::new(&expand(&dest)).is_dir())
                .unwrap_or("openwebui.json".as_ref());
            let path = folder.join(name);
            if let Some(value) = path.to_str().filter(|v| clean(v) == *v && v.len() <= 4096) {
                dest = value.to_owned();
                pane = Pane::Output;
                pos = 0;
            } else {
                msg = "Folder path too long or contains unsupported characters.".into();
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
            K::Char('q') => confirming = true,
            K::Char('b') if pane == Pane::Home => match list(&dir, hidden, false) {
                Ok(listing) => {
                    files = listing;
                    pane = Pane::Files;
                    pos = 0;
                }
                Err(e) => msg = format!("! {e}"),
            },
            K::Char('p') if matches!(pane, Pane::Home | Pane::Selected | Pane::Files) => {
                input_back = (pane, pos);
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
                    confirming = true;
                } else if pane == Pane::Folder {
                    pane = Pane::Output;
                } else if pane == Pane::Review {
                    (pane, pos) = review_back;
                } else if pane == Pane::Files {
                    pane = Pane::Home;
                    pos = 0;
                } else if pane == Pane::Selected {
                    (pane, pos) = selected_back;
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
                selected_back = (pane, pos);
                pane = Pane::Selected;
                pos = 0
            }
            K::Char('m') if matches!(pane, Pane::Home | Pane::Files) => md = !md,
            K::Delete | K::Backspace if pane == Pane::Selected && pos < len => {
                selected.remove(pos);
            }
            K::Char('v') if matches!(pane, Pane::Home | Pane::Selected | Pane::Files) => {
                review_back = (pane, pos);
                if pane != Pane::Selected {
                    selected_back = (pane, pos);
                }
                if selected.is_empty() {
                    msg = "Choose an export first".into();
                    continue;
                }
                let mut busy = Frame::new(w, h);
                busy.header(0, "Checking files");
                busy.put(
                    2,
                    h / 2,
                    w - 3,
                    Blue,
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
            K::Left | K::Backspace | K::Enter | K::Right | K::Char(' ')
                if matches!(pane, Pane::Files | Pane::Folder) =>
            {
                let (dir, files) = if pane == Pane::Folder {
                    (&mut folder, &mut folders)
                } else {
                    (&mut dir, &mut files)
                };
                let target = if matches!(k.code, K::Left | K::Backspace) {
                    dir.parent().map(Path::to_owned)
                } else {
                    files.get(pos).map(|file| file.path.clone())
                };
                if let Some(p) = target {
                    if p.is_dir() {
                        match list(&p, hidden, pane == Pane::Folder) {
                            Ok(v) => {
                                *dir = p;
                                *files = v;
                                pos = 0
                            }
                            Err(e) => msg = format!("! {e}"),
                        }
                    } else if pane == Pane::Folder {
                        msg = "Folder unavailable.".into()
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
    fn drops_accept_only_local_paths() {
        for input in [r"my\ chat.json", "'my chat.json' ", r#""my chat.json""#] {
            assert_eq!(input_path(input).as_deref(), Some("my chat.json"));
        }
        assert_eq!(
            input_path("file://localhost/tmp/a%20caf%C3%A9.json").as_deref(),
            Some("/tmp/a café.json")
        );
        for invalid in [
            "file://other/tmp/z",
            "file:///tmp/%00",
            "file:///tmp/%0a",
            "file:///tmp/%ff",
            "file:///tmp/%",
            "file:///tmp/a file:///tmp/b",
            "abc\ndef",
        ] {
            assert!(input_path(invalid).is_none());
        }
    }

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
