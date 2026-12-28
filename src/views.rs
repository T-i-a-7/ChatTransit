//! Render the current step without changing the selection or reading chat files.
use super::*;

pub(super) fn confirm_quit(w: usize, h: usize, count: usize) -> Result<()> {
    let mut f = Frame::new(w, h);
    if w < 34 || h < 9 {
        f.put(0, 0, w, Accent, "Quit? y / Esc to stay");
    } else {
        let width = (w - 2).min(54);
        let x = (w - width) / 2;
        let y = (h - 7) / 2;
        f.panel(x, y, width, 7, "Quit ChatTransit?", true);
        f.put(
            x + 2,
            y + 2,
            width - 4,
            Text,
            if count > 0 {
                "Clear the list and quit?"
            } else {
                "End this session?"
            },
        );
        f.put(x + 2, y + 3, width - 4, Muted, "Originals stay intact.");
        f.put(x + 2, y + 5, width - 4, Selected, " Esc Stay     y Quit");
    }
    f.draw()?;
    Ok(())
}

fn home(frame: &mut Frame, pos: usize, count: usize, mode: bool, msg: &str) {
    let (w, h) = (frame.w, frame.h);
    frame.header(0, "Choose files");
    let wide = w >= 79 && h >= 20;
    let left = if wide { w * 3 / 5 } else { w };
    let boxed = h >= 13;
    let pad = if boxed { 4.min((w - 28) / 2) } else { 1 };
    let start = if boxed { 4 } else { 1 };
    let inner = left - 2 * pad;
    let spacious = h >= 18;
    if boxed {
        frame.panel(1, 2, left - 2, h - 5, "New conversion", true);
    }
    frame.put(pad, start, inner, Text, "Convert chats to Open WebUI");
    if h >= 15 {
        frame.put(
            pad,
            start + 1,
            inner,
            Muted,
            if inner >= 40 {
                "Combine exports into a single JSON file."
            } else {
                "Create one JSON file."
            },
        );
    }
    let actions = [
        (
            "Browse exports".to_owned(),
            "Choose a file or combine several.",
            "b",
        ),
        (
            "Paste or drop a file".to_owned(),
            "Type, paste or drop one path.",
            "p",
        ),
        (
            format!("Selected files  ·  {count}"),
            "Check the list or remove a file.",
            "c",
        ),
        (
            format!("Input mode  ·  {}", if mode { "Text only" } else { "Auto" }),
            "Choose auto or text only.",
            "m",
        ),
    ];
    let gap = if h >= 23 {
        3
    } else if spacious {
        2
    } else {
        1
    };
    let top = start
        + if h >= 23 {
            4
        } else if h >= 15 {
            3
        } else {
            1
        };
    for (i, (label, hint, key)) in actions.iter().enumerate() {
        let y = top + i * gap;
        let ink = if i == pos { Selected } else { Text };
        let prefix = if i == pos { "›" } else { " " };
        frame.put(pad, y, inner, ink, &format!("{prefix} {label}"));
        if inner >= 34 {
            frame.put(
                left - pad - 7,
                y,
                7,
                if i == pos { Badge } else { Blue },
                &format!(" {}", if i == pos { "Enter" } else { key }),
            );
        }
        if gap == 3 && inner >= 37 {
            frame.put(pad + 2, y + 1, inner - 2, Muted, hint);
        }
    }
    if h >= 29 && inner >= 44 {
        frame.put(pad, h - 8, inner, Border, &"─".repeat(inner));
        frame.put(
            pad,
            h - 7,
            inner,
            Blue,
            "Choose files   →   Review chats   →   Save",
        );
        frame.put(
            pad,
            h - 6,
            inner,
            Muted,
            "No files are changed during review.",
        );
    }
    if wide {
        let rw = w - left - 1;
        let rh = (h - 6) / 2;
        frame.panel(left, 2, rw, rh, "Source", false);
        frame.panel(left, 3 + rh, rw, h - rh - 6, "Destination", false);
        let x = left + 3;
        let n = rw - 6;
        frame.put(
            x,
            4,
            n,
            Blue,
            if mode { "Text only" } else { "Auto detection" },
        );
        frame.put(
            x,
            5,
            n,
            Text,
            if mode {
                "Markdown · TXT"
            } else {
                "ChatGPT · AI Archive"
            },
        );
        frame.put(
            x,
            6,
            n,
            Text,
            if mode {
                "Text inside ZIP files"
            } else {
                "JSON · JSONL · MD · TXT"
            },
        );
        if !mode {
            frame.put(x, 7, n, Text, "ZIP archives");
        }
        let y = 5 + rh;
        frame.put(x, y, n, Gold, "Open WebUI");
        frame.put(x, y + 1, n, Text, "One JSON file");
        frame.put(x, y + 3, n, Muted, "Pick folder at save");
        if y + 4 < h - 4 {
            frame.put(x, y + 4, n, Muted, "Originals stay intact");
        }
    }
    let next = if count > 0 {
        "v  Review selected files"
    } else if w >= 60 {
        "Your chats stay on this device. Choose an export to begin."
    } else {
        "Select an option with ↑↓"
    };
    frame.put(
        1,
        h - 2,
        w - 1,
        if msg.is_empty() { Muted } else { Alert },
        if msg.is_empty() { next } else { msg },
    );
    frame.footer("↑↓ Move|Enter Select|q Quit|p Path|c Selected|m Mode|v Review");
}

fn tail(text: &str, width: usize) -> String {
    let mut used = 0;
    for (i, c) in text.char_indices().rev() {
        used += c.width().unwrap_or(0);
        if used > width.saturating_sub(1) {
            return format!("…{}", &text[i + c.len_utf8()..]);
        }
    }
    text.to_owned()
}

fn path_editor(frame: &mut Frame, input: bool, text: &str, msg: &str, overview: &str) {
    let (w, h) = (frame.w, frame.h);
    let title = if input { "Add export" } else { messages::SAVE };
    frame.header(if input { 0 } else { 2 }, title);
    let y = if h >= 15 { (h - 11) / 2 } else { 1 };
    let height = (h - 3).min(10);
    frame.panel(1, y, w - 2, height, title, true);
    let n = w - 8;
    frame.put(
        4,
        y + 1,
        n,
        Text,
        if input {
            "Type, paste or drop a file"
        } else {
            "Edit path · Tab for folder"
        },
    );
    frame.put(4, y + 3, n, Selected, &format!(" {}▏", tail(text, n - 2)));
    if height >= 8 {
        frame.put(
            4,
            y + 5,
            n,
            Muted,
            if input {
                "Use a full path, ~/ or a relative path."
            } else {
                overview
            },
        );
        frame.put(
            4,
            y + 6,
            n,
            Muted,
            if input {
                "Enter adds the file to your selection."
            } else {
                "Use a new .json filename. Existing files are safe."
            },
        );
    }
    let hint = if input {
        "One export at a time".to_owned()
    } else {
        let path = expand(text);
        let full = std::env::current_dir().unwrap_or_default().join(path);
        format!("To  {}", tail(&full.to_string_lossy(), w - 6))
    };
    frame.put(
        1,
        h - 2,
        w - 1,
        if msg.is_empty() { Muted } else { Alert },
        if msg.is_empty() { &hint } else { msg },
    );
    frame.footer(if input {
        "Enter Add|Esc Back|^U Clear|⌫ Delete"
    } else {
        "Enter Save|Tab Folder|Esc Back|^W Rename|^U Clear path"
    });
}

pub(super) struct View<'a> {
    pub pane: Pane,
    pub pos: usize,
    pub selected: &'a [String],
    pub files: &'a [Entry],
    pub dir: &'a Path,
    pub hidden: bool,
    pub chats: &'a [Conversation],
    pub notes: &'a [String],
    pub overview: &'a str,
    pub duplicates: bool,
    pub md: bool,
    pub msg: &'a str,
    pub dest: &'a str,
    pub input: &'a str,
    pub view: &'a Preview,
    pub review_pos: usize,
}

impl View<'_> {
    pub(super) fn draw(self, w: usize, h: usize) -> Result<(usize, usize, usize)> {
        let Self {
            pane,
            mut pos,
            selected,
            files,
            dir,
            hidden,
            chats,
            notes,
            overview,
            duplicates,
            md,
            msg,
            dest,
            input,
            view,
            review_pos,
        } = self;
        let mut frame = Frame::new(w, h);
        let wide = w >= 79 && h >= 20;
        let left = if wide { (w * 2 / 3).max(54) } else { w };
        let mut size = h.saturating_sub(if h >= 14 { 9 } else { 4 }).max(1);
        if pane == Pane::Review && h >= 16 {
            size -= 1;
        }
        let mut len = 0;
        if h < 9 || w < 34 {
            frame.put(0, 0, w, Accent, messages::MINIMUM);
            frame.put(0, 1, w, Text, messages::QUIT);
        } else if pane == Pane::Home {
            len = 4;
            pos = pos.min(3);
            home(&mut frame, pos, selected.len(), md, msg);
        } else if matches!(pane, Pane::Input | Pane::Output) {
            path_editor(
                &mut frame,
                pane == Pane::Input,
                if pane == Pane::Input { input } else { dest },
                msg,
                overview,
            );
        } else {
            let title = match pane {
                Pane::Home | Pane::Input => unreachable!(),
                Pane::Files => messages::FILES_TITLE,
                Pane::Folder => "Choose folder",
                Pane::Selected => messages::SELECTED,
                Pane::Review => messages::REVIEW,
                Pane::Notes => messages::DIAGNOSTICS,
                Pane::Preview => "Preview",
                Pane::Output => messages::SAVE,
            };

            let mut items = vec![];
            let (summary, help, keys) = match pane {
                Pane::Files | Pane::Folder => {
                    for entry in files {
                        let p = &entry.path;
                        let name = p.file_name().unwrap_or_default().to_string_lossy();
                        let icon = if entry.directory {
                            "▸"
                        } else if selected.iter().any(|s| Path::new(s) == p) {
                            "✓"
                        } else {
                            "·"
                        };
                        items.push(format!("{icon} {name}"))
                    }
                    (
                        tail(&dir.to_string_lossy(), left.saturating_sub(6)),
                        messages::MOVE_FILES,
                        if pane == Pane::Folder {
                            "Space Use here|Enter Open|← Up|Esc Back|h Hidden"
                        } else if files.get(pos).is_some_and(|e| e.directory) {
                            "Enter Open|← Up|Esc Back|v Review|c Selected files|p Path|m Mode|q Quit"
                        } else {
                            "Enter Review|Space Mark|v Review marked|Esc Back|← Up|c Selected files|p Path|m Mode|q Quit"
                        },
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
                        messages::MOVE_SELECTED,
                        "Enter Review|Del Remove|Esc Back|p Add path|q Quit",
                    )
                }
                Pane::Review => {
                    for (i, c) in chats.iter().enumerate() {
                        let tree = &c.chat.history;
                        let leaves = tree.leaves();
                        items.push(if left >= 54 && h >= 14 {
                            let width = left - 30;
                            let name = crate::layout::fit(&c.title, width);
                            let used: usize = name.chars().filter_map(|c| c.width()).sum();
                            format!(
                                "{:>3}  {}{}  {:>8}  {:>5}",
                                i + 1,
                                name,
                                " ".repeat(width - used),
                                tree.messages.len(),
                                leaves
                            )
                        } else {
                            messages::chat_row(i + 1, tree.messages.len(), leaves, short(&c.title))
                        });
                    }
                    (
                        if left >= 54 {
                            overview.to_owned()
                        } else {
                            format!("{} chats · {} files", chats.len(), selected.len())
                        },
                        messages::MOVE_CHAT,
                        "Enter Save as…|p Preview|a Details|Esc Back|↑↓ Move|q Quit",
                    )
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
                    wrap(
                        &excerpt,
                        left.saturating_sub(if h >= 14 { 8 } else { 4 }),
                        &mut items,
                    );
                    if excerpt.len() < turn.content.len() {
                        items.push("… Preview truncated".into());
                    }
                    (
                        format!("Path {}/{} · {status}", view.branch + 1, view.ends.len()),
                        "←→ path  ↑↓ turn  PgUp/Dn text",
                        "←→ Path|↑↓ Turn|Esc Back|PgUp/Dn Scroll|q Quit",
                    )
                }
                Pane::Notes => {
                    for note in notes {
                        wrap(
                            note,
                            left.saturating_sub(if h >= 14 { 8 } else { 4 }),
                            &mut items,
                        );
                    }
                    (
                        messages::DETAILS.into(),
                        messages::SCROLL,
                        "Esc Back|↑↓ Scroll|q Quit",
                    )
                }
                Pane::Home | Pane::Input | Pane::Output => unreachable!(),
            };
            len = items.len();
            pos = pos.min(len.saturating_sub(1));
            let start = pos.saturating_sub(size / 2).min(len.saturating_sub(size));
            let stage = if pane == Pane::Folder {
                2
            } else if pane == Pane::Review
                || pane == Pane::Preview
                || (pane == Pane::Notes && !chats.is_empty())
            {
                1
            } else {
                0
            };
            frame.header(stage, title);
            let boxed = h >= 14;
            let (x, y) = if boxed { (3, 5) } else { (1, 2) };
            let n = left - 2 * x;
            if boxed {
                frame.panel(1, 2, left - 2, h - 5, title, true);
                frame.put(x, 3, n, Blue, &summary);
                if pane == Pane::Review && h >= 16 {
                    frame.put(
                        x,
                        h - 5,
                        n,
                        Muted,
                        if n >= 40 {
                            "All chats and branches will be exported."
                        } else {
                            "All branches included."
                        },
                    );
                }
                if pane == Pane::Review && left >= 54 {
                    frame.put(
                        x,
                        4,
                        n,
                        Badge,
                        &format!(
                            "    #  {:<width$}  Messages  Paths",
                            "Conversation",
                            width = left - 30
                        ),
                    );
                }
            } else {
                frame.put(1, 1, n, Blue, &summary);
            }
            if len == 0 {
                frame.put(
                    x,
                    y,
                    n,
                    Muted,
                    if pane == Pane::Folder {
                        "No subfolders. Space to use this folder."
                    } else if pane == Pane::Selected {
                        "No files yet. Esc to go back."
                    } else {
                        "No supported files here."
                    },
                );
            }
            for (row, item) in items.iter().skip(start).take(size).enumerate() {
                let at = start + row == pos;
                let ink = if at {
                    Selected
                } else if item.starts_with('✓') {
                    Gold
                } else {
                    Text
                };
                frame.put(
                    x,
                    y + row,
                    n,
                    ink,
                    &format!("{} {item}", if at { "›" } else { " " }),
                );
            }
            let count = format!("{}/{}", (pos + 1).min(len), len);
            if boxed {
                frame.put(
                    left - 4 - count.len(),
                    h - 4,
                    count.len() + 2,
                    Border,
                    &format!(" {count} "),
                );
            }
            if wide {
                let rw = w - left - 1;
                let side = left + 2;
                let sn = rw - 4;
                let mut rows = vec![];
                let label = match pane {
                    Pane::Review | Pane::Preview => {
                        let chat = &chats[if pane == Pane::Review {
                            pos
                        } else {
                            review_pos
                        }];
                        let path = &chat.chat.messages;
                        rows.push((Blue, short(&chat.title)));
                        rows.push((Gold, format!("{} active turns", path.len())));
                        rows.push((
                            Text,
                            if chat.chat.history.leaves() > 1 {
                                "Multiple paths"
                            } else {
                                "Single path"
                            }
                            .into(),
                        ));
                        rows.push((
                            Muted,
                            format!(
                                "Model · {}",
                                path.iter()
                                    .rev()
                                    .find_map(|m| m.model.as_deref())
                                    .unwrap_or("—")
                            ),
                        ));
                        rows.push((
                            Muted,
                            format!("Last · {}", path.last().map_or("—", |m| m.role.as_str())),
                        ));
                        if pane == Pane::Review {
                            rows.push((Blue, "p  Preview chat".into()));
                        }
                        "Focused chat"
                    }
                    Pane::Folder => {
                        rows.push((Text, "Enter opens a folder".into()));
                        rows.push((Text, "← goes up a level".into()));
                        rows.push((Gold, "Space selects here".into()));
                        rows.push((Muted, "Esc cancels".into()));
                        "Choose folder"
                    }
                    Pane::Notes => {
                        rows.push((Text, format!("{} selected files", selected.len())));
                        rows.push((
                            Muted,
                            if chats.is_empty() {
                                "Fix the input to continue"
                            } else {
                                "Pick folder at save"
                            }
                            .into(),
                        ));
                        "Import status"
                    }
                    _ => {
                        rows.push((Blue, format!("{} selected", selected.len())));
                        for file in selected.iter().rev().take(h.saturating_sub(16)) {
                            rows.push((
                                Text,
                                format!(
                                    "✓ {}",
                                    Path::new(file)
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                ),
                            ));
                        }
                        if selected.is_empty() {
                            rows.push((Muted, "Space marks a file".into()));
                            rows.push((Muted, "Enter to review".into()));
                        }
                        "Selected files"
                    }
                };
                frame.panel(left, 2, rw, h - 12, label, false);
                for (i, (color, line)) in rows.iter().take(h - 14).enumerate() {
                    frame.put(side, 3 + i, sn, *color, line);
                }
                frame.panel(left, h - 9, rw, 6, "Destination", false);
                frame.put(side, h - 8, sn, Gold, "Open WebUI");
                let destination = if pane == Pane::Folder {
                    dir.to_string_lossy()
                } else {
                    dest.into()
                };
                frame.put(side, h - 7, sn, Text, &tail(&destination, sn));
                frame.put(
                    side,
                    h - 5,
                    sn,
                    Muted,
                    if pane == Pane::Review {
                        "Enter to change path"
                    } else if pane == Pane::Folder {
                        "Space to use folder"
                    } else {
                        "Pick folder at save"
                    },
                );
            }
            let info = if !msg.is_empty() {
                msg.to_owned()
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
            } else if pane == Pane::Review && duplicates {
                "Possible duplicates · a Details · All copies kept".into()
            } else if pane == Pane::Review {
                format!(
                    "All {} chats included · a Details · Attachments excluded",
                    chats.len()
                )
            } else if pane == Pane::Selected {
                "p Add path · Enter Review".into()
            } else if matches!(pane, Pane::Files | Pane::Folder) {
                let toggle = if hidden {
                    "h Hide hidden files"
                } else {
                    "h Show hidden files"
                };
                if pane == Pane::Folder {
                    format!("{toggle} · Esc Back")
                } else {
                    format!(
                        "{toggle} · {} selected · {} · ← Up",
                        selected.len(),
                        if md { "Text only" } else { "Auto" }
                    )
                }
            } else {
                format!("{count} · {help}")
            };
            frame.put(
                1,
                h - 2,
                w - 1,
                if !msg.is_empty() {
                    Alert
                } else if pane == Pane::Review && duplicates {
                    Accent
                } else {
                    Muted
                },
                &info,
            );
            frame.footer(keys);
        }
        frame.draw()?;
        Ok((pos, len, size))
    }
}
