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
        ensure!(
            i < 10000,
            tr!(
                "Directory too large, use --simple",
                "Cartella troppo grande, usa --simple"
            )
        );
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
#[derive(PartialEq, Clone, Copy)]
enum Pane {
    Files,
    Review,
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
    let mut chats = Vec::<Value>::new();
    let mut notes = Vec::<String>::new();
    let mut dest = String::from("openwebui.json");
    let mut msg = String::new();
    let mut private = false;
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
            Pane::Files => tr!("01  Files", "01  File"),
            Pane::Selected => tr!("Queue", "Coda"),
            Pane::Review => tr!("02  Review", "02  Verifica"),
            Pane::Notes => tr!("Diagnostics", "Diagnostica"),
            Pane::Output => tr!("03  Save", "03  Salva"),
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
                    both!(
                        format,
                        "{} selected · {} · {}",
                        "{} scelti · {} · {}",
                        selected.len(),
                        if md { tr!("text", "testi") } else { "auto" },
                        dir.display()
                    ),
                    tr!(
                        "↑↓ move  Enter open/mark  ← up",
                        "↑↓ muovi  Invio apri/segna  ← su"
                    ),
                    tr!(
                        "v check  c queue  m mode  q quit",
                        "v verifica  c coda  m modo  q esci"
                    ),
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
                    both!(format, "{} files", "{} file", items.len()),
                    tr!("↑↓ move   Del remove", "↑↓ muovi   Canc rimuovi"),
                    tr!(
                        "Esc files  v check  q quit",
                        "Esc file   v verifica   q esci"
                    ),
                )
            }
            Pane::Review => {
                for (i, c) in chats.iter().enumerate() {
                    let tree = c["chat"]["history"]["messages"].as_object().unwrap();
                    let leaves = tree
                        .values()
                        .filter(|m| m["childrenIds"].as_array().unwrap().is_empty())
                        .count();
                    items.push(both!(
                        format,
                        "{:02}  {} msg  {} leaves  {}",
                        "{:02}  {} msg  {} foglie  {}",
                        i + 1,
                        tree.len(),
                        leaves,
                        short(c["title"].as_str().unwrap_or(""))
                    ))
                }
                (
                    both!(
                        format,
                        "{} files · {} chats · {} notes",
                        "{} file · {} chat · {} note",
                        selected.len(),
                        chats.len(),
                        notes.len()
                    ),
                    tr!("↑↓ chat  p text  a notes", "↑↓ chat  p testo  a note"),
                    tr!(
                        "Enter save  Esc files  q quit",
                        "Invio salva  Esc file  q esci"
                    ),
                )
            }
            Pane::Notes => {
                for note in &notes {
                    let mut part = String::new();
                    let mut used = 0;
                    for c in clean(note).chars() {
                        let n = c.width().unwrap_or(0);
                        if used + n > w.saturating_sub(5) {
                            items.push(std::mem::take(&mut part));
                            used = 0
                        }
                        part.push(c);
                        used += n
                    }
                    items.push(part)
                }
                (
                    tr!("Conversion details", "Dettagli della conversione").into(),
                    tr!("↑↓ scroll", "↑↓ scorri"),
                    tr!("Esc back  q quit", "Esc indietro  q esci"),
                )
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
                    tr!(
                        "New JSON file · no overwrite",
                        "Nuovo file JSON · nessuna sovrascrittura"
                    )
                    .into(),
                    tr!(
                        "Type path · Ctrl+U clear",
                        "Scrivi percorso · Ctrl+U svuota"
                    ),
                    tr!("Enter confirm   Esc cancel", "Invio conferma   Esc annulla"),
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
            let c = &chats[pos]["chat"];
            let path = c["messages"].as_array().unwrap();
            let model = path
                .iter()
                .rev()
                .find_map(|m| m["model"].as_str())
                .unwrap_or("—");
            lines.push(("─".repeat(w.saturating_sub(1).min(110)), false));
            lines.push((
                both!(
                    format,
                    "  ACTIVE PATH   {} messages",
                    "  RAMO ATTIVO   {} messaggi",
                    path.len()
                ),
                true,
            ));
            lines.push((
                both!(format, "  Model         {model}", "  Modello       {model}"),
                false,
            ));
            lines.push((
                both!(
                    format,
                    "  Last role     {}",
                    "  Ultimo ruolo  {}",
                    path.last().unwrap()["role"].as_str().unwrap_or("—")
                ),
                false,
            ));
            lines.push((
                tr!("  Attachments   excluded", "  Allegati      esclusi").into(),
                false,
            ));
        }
        let info = if !msg.is_empty() {
            msg.clone()
        } else if pane == Pane::Review && private {
            both!(
                format,
                "Text · {}",
                "Testo · {}",
                short(
                    chats[pos]["chat"]["messages"][0]["content"]
                        .as_str()
                        .unwrap_or("")
                )
            )
        } else if pane == Pane::Review {
            both!(
                format,
                "Text only · Unix time {}",
                "Solo testo · data Unix {}",
                chats[pos]["created_at"]
                    .as_u64()
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| tr!("missing", "assente").into())
            )
        } else if len == 0 {
            tr!("No items", "Nessun elemento").into()
        } else {
            format!("{} / {}", pos + 1, len)
        };
        lines.extend([(info, false), (help.into(), false), (keys.into(), false)]);
        if h < 9 || w < 34 {
            lines = vec![
                (tr!("Minimum 35×9", "Minimo 35×9").into(), true),
                (tr!("Esc to quit", "Esc per uscire").into(), false),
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
                            both!(
                                println,
                                "✓ Saved to {path:?} · {} chats",
                                "✓ Salvato in {path:?} · {} chat",
                                chats.len()
                            );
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
                private = false;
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
            K::Char('p') if pane == Pane::Review => private = !private,
            K::Char('a') if pane == Pane::Review => {
                private = false;
                review_pos = pos;
                pane = Pane::Notes;
                pos = 0
            }
            K::Enter if pane == Pane::Review => {
                private = false;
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
                match chattransit::batch(&selected, md) {
                    Ok(v) => {
                        chats = v;
                        notes = chattransit::warnings();
                        notes.push(
                            tr!(
                                "Attachments and internal metadata excluded",
                                "Allegati e metadati interni esclusi"
                            )
                            .into(),
                        );
                        pane = Pane::Review;
                        pos = 0;
                        private = false
                    }
                    Err(e) => {
                        let detail = format!("{e:#}");
                        msg = format!("! {}", detail.rsplit(": ").next().unwrap_or(&detail));
                        notes = vec![
                            detail,
                            tr!(
                                "Remove file with Del or fix it and press v",
                                "Rimuovi il file con Canc o correggilo e premi v"
                            )
                            .into(),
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
                            msg = tr!("Maximum 256 files", "Massimo 256 file").into()
                        }
                    } else {
                        msg = tr!("Path is not UTF-8", "Percorso non UTF-8").into()
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}
