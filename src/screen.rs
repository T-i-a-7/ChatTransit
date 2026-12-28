use super::*;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode as K, KeyEventKind, KeyModifiers},
    execute, queue,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use unicode_width::UnicodeWidthChar;

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}
fn fit(s: &str, width: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for c in clean(s).chars() {
        used += c.width().unwrap_or(0);
        if used > width.saturating_sub(1) {
            out.push('…');
            break;
        }
        out.push(c)
    }
    out
}
fn list(dir: &Path) -> Result<Vec<PathBuf>> {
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
            files.push(p)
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
    Files,
    Review,
    Preview,
    Output,
    Notes,
    Selected,
}
pub fn run() -> Result<()> {
    let mut dir = std::env::current_dir()?;
    let mut files = list(&dir)?;
    terminal::enable_raw_mode()?;
    let guard = Guard;
    let mut out = io::stdout();
    execute!(out, EnterAlternateScreen, Hide)?;
    let mut pane = Pane::Files;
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
        let expanded = pane == Pane::Review && h >= 16;
        let size = h.saturating_sub(if expanded { 12 } else { 7 }).max(1);
        let mut lines: Vec<(String, bool)> = vec![];
        let title = match pane {
            Pane::Files => messages::FILES_TITLE,
            Pane::Selected => messages::QUEUE,
            Pane::Review => messages::REVIEW,
            Pane::Notes => messages::DIAGNOSTICS,
            Pane::Preview => "Preview",
            Pane::Output => messages::SAVE,
        };
        lines.push((format!(" ChatTransit   /   {title}"), true));
        let mut items = vec![];
        let (summary, help, keys) = match pane {
            Pane::Files => {
                for p in &files {
                    let name = p.file_name().unwrap_or_default().to_string_lossy();
                    let icon = if p.is_dir() {
                        "▸"
                    } else if selected.iter().any(|s| Path::new(s) == p) {
                        "✓"
                    } else {
                        "·"
                    };
                    items.push(format!("{icon} {name}"))
                }
                (
                    messages::selected(
                        selected.len(),
                        if md { messages::TEXT } else { "auto" },
                        dir.display(),
                    ),
                    messages::MOVE_FILES,
                    messages::FILE_KEYS,
                )
            }
            Pane::Selected => {
                items = selected
                    .iter()
                    .map(|s| {
                        format!(
                            "{} · {s}",
                            Path::new(s)
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                        )
                    })
                    .collect();
                (
                    messages::files(items.len()),
                    messages::MOVE_QUEUE,
                    messages::QUEUE_KEYS,
                )
            }
            Pane::Review => {
                for (i, c) in chats.iter().enumerate() {
                    let tree = &c.chat.history;
                    let leaves = tree.leaves();
                    items.push(messages::chat_row(
                        i + 1,
                        tree.messages.len(),
                        leaves,
                        short(&c.title),
                    ))
                }
                (overview.clone(), messages::MOVE_CHAT, messages::REVIEW_KEYS)
            }
            Pane::Preview => {
                let history = &chats[review_pos].chat.history;
                let turn = &history.messages[&view.path[view.turn]];
                let status = if view.ends[view.branch] == history.current_id {
                    "active"
                } else {
                    "preview only"
                };
                let excerpt: String = turn.content.chars().take(4096).collect();
                wrap(&excerpt, w.saturating_sub(5), &mut items);
                if excerpt.len() < turn.content.len() {
                    items.push("… Preview truncated".into());
                }
                (
                    format!("Path {}/{} · {status}", view.branch + 1, view.ends.len()),
                    "←→ path  ↑↓ turn  PgUp/Dn text",
                    "Esc or p back  q quit",
                )
            }
            Pane::Notes => {
                for note in &notes {
                    wrap(note, w.saturating_sub(5), &mut items);
                }
                (messages::DETAILS.into(), messages::SCROLL, messages::BACK)
            }
            Pane::Output => {
                let mut tail = dest
                    .chars()
                    .rev()
                    .take(w.saturating_sub(7))
                    .collect::<Vec<_>>();
                tail.reverse();
                items.push(format!(
                    "{}{}▏",
                    if tail.len() < dest.chars().count() {
                        "…"
                    } else {
                        ""
                    },
                    tail.into_iter().collect::<String>()
                ));
                (
                    messages::OUTPUT_HINT.into(),
                    messages::EDIT_PATH,
                    messages::CONFIRM_KEYS,
                )
            }
        };
        let len = items.len();
        pos = pos.min(len.saturating_sub(1));
        lines.push((summary, false));
        lines.push(("─".repeat(w.saturating_sub(1).min(110)), false));
        let start = pos.saturating_sub(size / 2).min(len.saturating_sub(size));
        for i in start..start + size {
            let text = items
                .get(i)
                .map(|s| format!("{} {s}", if pos == i { "›" } else { " " }))
                .unwrap_or_default();
            lines.push((text, pos == i && i < len))
        }
        if expanded {
            let path = &chats[pos].chat.messages;
            let model = path
                .iter()
                .rev()
                .find_map(|m| m.model.as_deref())
                .unwrap_or("—");
            lines.push(("─".repeat(w.saturating_sub(1).min(110)), false));
            lines.push((messages::active_path(path.len()), true));
            lines.push((messages::model(model), false));
            lines.push((
                messages::last_role(path.last().map_or("—", |m| m.role.as_str())),
                false,
            ));
            lines.push((
                messages::unix_time(
                    chats[pos]
                        .created_at
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| messages::MISSING.into()),
                ),
                false,
            ));
        }
        let info = if !msg.is_empty() {
            msg.clone()
        } else if pane == Pane::Preview {
            let turn = &chats[review_pos].chat.history.messages[&view.path[view.turn]];
            let model = turn
                .model
                .as_deref()
                .map(|m| format!(" · {m}"))
                .unwrap_or_default();
            format!(
                "Turn {}/{} · {}{model}",
                view.turn + 1,
                view.path.len(),
                turn.original_role.as_ref().unwrap_or(&turn.role)
            )
        } else if pane == Pane::Review {
            if duplicates {
                "Possible duplicates · a notes".into()
            } else {
                format!("{} files · {} notes", selected.len(), notes.len())
            }
        } else if len == 0 {
            messages::EMPTY.into()
        } else {
            format!("{} / {}", pos + 1, len)
        };
        lines.extend([(info, false), (help.into(), false), (keys.into(), false)]);
        if h < 9 || w < 34 {
            lines = vec![
                (messages::MINIMUM.into(), true),
                (messages::QUIT.into(), false),
            ]
        }
        queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
        for (i, (s, accent)) in lines.iter().take(h).enumerate() {
            queue!(out, MoveTo(0, i as u16))?;
            let line = fit(s, w);
            write!(out, "{}", if *accent { paint(&line) } else { line })?;
        }
        out.flush()?;
        let Event::Key(k) = event::read()? else {
            continue;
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
        match k.code {
            K::Char('q') => break,
            K::Up => pos = pos.saturating_sub(1),
            K::Down => pos += 1,
            K::Home => pos = 0,
            K::End => pos = len.saturating_sub(1),
            K::PageUp => pos = pos.saturating_sub(size),
            K::PageDown => pos += size,
            K::Esc => {
                if pane == Pane::Files {
                    break;
                } else if pane == Pane::Notes {
                    pane = if chats.is_empty() {
                        Pane::Selected
                    } else {
                        Pane::Review
                    };
                    pos = review_pos
                } else {
                    pane = Pane::Files;
                    pos = 0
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
            K::Char('c') if pane == Pane::Files => {
                pane = Pane::Selected;
                pos = 0
            }
            K::Char('m') if pane == Pane::Files => md = !md,
            K::Delete | K::Backspace if pane == Pane::Selected && pos < len => {
                selected.remove(pos);
            }
            K::Char('v') if matches!(pane, Pane::Selected | Pane::Files) => {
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
                        msg = if selected.is_empty() {
                            format!("! {detail}")
                        } else {
                            "Esc to edit the selection".into()
                        };
                        notes = vec![
                            format!("Could not convert · {}", e.root_cause()),
                            messages::CORRECT_FILE.into(),
                            detail,
                        ];
                        review_pos = 0;
                        if !selected.is_empty() {
                            pane = Pane::Notes;
                            pos = 0
                        }
                    }
                }
            }
            K::Left | K::Backspace | K::Enter | K::Right | K::Char(' ') if pane == Pane::Files => {
                let target = if matches!(k.code, K::Left | K::Backspace) {
                    dir.parent().map(Path::to_owned)
                } else {
                    files.get(pos).cloned()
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
