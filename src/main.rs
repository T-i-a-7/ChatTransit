use chattransit::{convert_files, messages, Batch, Conversation};
mod screen;
use anyhow::{ensure, Context, Result};

use std::{
    fs,
    io::{self, IsTerminal, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

fn paint(s: &str) -> String {
    if io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && std::env::var("TERM").as_deref() != Ok("dumb")
    {
        format!("\x1b[1;36m{s}\x1b[0m")
    } else {
        s.into()
    }
}
fn page(name: &str) {
    println!(
        "\n{}  /  {}\n{}",
        paint(concat!("ChatTransit  ", env!("CARGO_PKG_VERSION"))),
        name,
        "─".repeat(32)
    );
}
fn ask(s: &str) -> Result<String> {
    print!("{} › ", paint(s));
    io::stdout().flush()?;
    let mut a = String::new();
    ensure!(io::stdin().read_line(&mut a)? > 0, messages::CANCELLED);
    Ok(a.trim_end_matches(['\n', '\r']).into())
}
fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| {
            !c.is_control() && !matches!(*c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
        .collect()
}
fn short(s: &str) -> String {
    let a = clean(s);
    if a.chars().count() > 38 {
        a.chars().take(37).chain(['…']).collect()
    } else {
        a
    }
}
fn expand(s: &str) -> String {
    if let (Some(tail), Ok(home)) = (s.strip_prefix("~/"), std::env::var("HOME")) {
        return format!("{home}/{tail}");
    }
    s.into()
}
fn add(paths: &mut Vec<String>, s: String) {
    if paths.contains(&s) {
        println!("{}", messages::ALREADY_SELECTED)
    } else if paths.len() >= 256 {
        println!("{}", messages::SELECTION_LIMIT)
    } else if fs::symlink_metadata(&s).is_ok_and(|m| m.is_file()) {
        paths.push(s)
    } else {
        println!("{}", messages::MISSING_FILE)
    }
}
fn browse(paths: &mut Vec<String>, mut dir: PathBuf) -> Result<()> {
    let mut offset = 0;
    loop {
        let mut items = vec![];
        for (idx, entry) in fs::read_dir(&dir)?.take(10001).enumerate() {
            if idx == 10000 {
                println!("{}", messages::LIST_LIMIT);
                break;
            }
            let e = entry?;
            let kind = e.file_type()?;
            if kind.is_dir()
                || kind.is_file()
                    && ["md", "txt", "json", "jsonl", "ndjson", "zip"].contains(
                        &e.path()
                            .extension()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_lowercase()
                            .as_str(),
                    )
            {
                items.push((!kind.is_dir(), e.path()))
            }
        }
        items.sort();
        page(messages::BROWSE);
        println!("{}", messages::selection(&dir, paths.len()));
        for (i, (file, p)) in items.iter().enumerate().skip(offset).take(7) {
            println!(
                "{:>3} {} {}",
                i + 1,
                if !file {
                    "▸"
                } else if paths.iter().any(|s| Path::new(s) == p) {
                    "✓"
                } else {
                    "·"
                },
                short(&p.file_name().unwrap_or_default().to_string_lossy())
            )
        }
        println!("{}", messages::NAVIGATION);
        let choice = ask(messages::NUMBER)?;
        match choice.as_str() {
            "" => return Ok(()),
            ".." => {
                dir.pop();
                offset = 0
            }
            "n" if offset + 7 < items.len() => offset += 7,
            "p" => offset = offset.saturating_sub(7),
            _ => {
                if let Some((file, p)) = choice
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| i.checked_sub(1))
                    .and_then(|i| items.get(i))
                {
                    if *file {
                        if let Some(s) = p.to_str() {
                            add(paths, s.into())
                        } else {
                            println!("{}", messages::INVALID_PATH)
                        }
                    } else {
                        dir = p.clone();
                        offset = 0
                    }
                } else {
                    println!("{}", messages::UNAVAILABLE)
                }
            }
        }
    }
}
fn save(dest: &str, chats: &[Conversation]) -> Result<()> {
    let p = Path::new(dest);
    ensure!(
        dest.to_lowercase().ends_with(".json"),
        messages::JSON_FILENAME
    );
    let mut temp = tempfile::NamedTempFile::new_in(
        p.parent()
            .filter(|s| !s.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )
    .context(messages::FOLDER)?;
    temp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;
    {
        let mut w = io::BufWriter::new(&mut temp);
        serde_json::to_writer(&mut w, chats)?;
        w.flush()?;
    }
    temp.as_file().sync_all()?;
    temp.persist_noclobber(p)
        .map_err(|e| e.error)
        .context(messages::SAVE_ERROR)?;
    if !crossterm::terminal::is_raw_mode_enabled().unwrap_or(false) {
        println!("{}", messages::saved(dest));
    }
    Ok(())
}
fn preview(batch: &Batch) {
    let chats = &batch.chats;
    for w in &batch.warnings {
        eprintln!("! {}", clean(w))
    }
    page(messages::PREVIEW);
    for v in chats.iter().take(7) {
        let history = &v.chat.history;
        println!(
            "{}",
            messages::summary(short(&v.title), history.messages.len(), history.leaves())
        );
    }
    if chats.len() > 7 {
        println!("{}", messages::remaining(chats.len() - 7))
    }
    println!("{}", messages::total(chats.len()));
}
fn tui() -> Result<()> {
    page("OPEN WEBUI");
    println!("{}", messages::MODES);
    let md = loop {
        match ask(messages::MODE)?.as_str() {
            "" | "1" => break false,
            "2" => break true,
            "q" => return Ok(()),
            _ => println!("{}", messages::CHOOSE_MODE),
        }
    };
    let mut paths = vec![];
    loop {
        page(messages::SOURCES);
        println!("{}", messages::SOURCE_HELP);
        loop {
            let s = ask(&messages::files(paths.len()))?;
            match s.as_str() {
                "q" => return Ok(()),
                "-" => {
                    paths.pop();
                }
                "" if !paths.is_empty() => break,
                "b" | "" => {
                    if let Err(e) = browse(&mut paths, std::env::current_dir()?) {
                        println!("{e}")
                    }
                }
                _ => {
                    let p = expand(&s);
                    if Path::new(&p).is_dir() {
                        if let Err(e) = browse(&mut paths, fs::canonicalize(p)?) {
                            println!("{e}")
                        }
                    } else {
                        add(&mut paths, p)
                    }
                }
            }
            if let Some(p) = paths.last() {
                println!("  + {p:?}")
            }
        }
        let report = match convert_files(&paths, md) {
            Ok(v) => v,
            Err(e) => {
                println!("{}", messages::retry(clean(&format!("{e:#}"))));
                continue;
            }
        };
        preview(&report);
        loop {
            let d = ask(messages::DESTINATION)?;
            if d == "-" {
                break;
            }
            let dest = if d.is_empty() {
                "openwebui.json".into()
            } else {
                expand(&d)
            };
            println!("→ {dest:?}");
            match ask(messages::CONFIRM)?.as_str() {
                "p" => {
                    println!(
                        "{}",
                        short(
                            report
                                .chats
                                .first()
                                .and_then(|c| c.chat.messages.first())
                                .map_or("", |m| m.content.as_str())
                        )
                    );
                    continue;
                }
                "-" => break,
                "y" | "Y" => match save(&dest, &report.chats) {
                    Ok(()) => return Ok(()),
                    Err(e) => println!("! {}", clean(&format!("{e:#}"))),
                },
                _ => return Ok(()),
            }
        }
    }
}
fn run() -> Result<()> {
    let mut a = std::env::args_os()
        .skip(1)
        .map(|s| {
            s.into_string()
                .map_err(|_| anyhow::anyhow!(messages::PATH_ENCODING))
        })
        .collect::<Result<Vec<_>>>()?;
    if a.first().is_some_and(|s| s == "--version") {
        println!("ChatTransit {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if a.is_empty() {
        if io::stdin().is_terminal()
            && io::stdout().is_terminal()
            && std::env::var("TERM").as_deref() != Ok("dumb")
        {
            return screen::run();
        }
        return tui();
    }
    if a[0] == "--simple" {
        return tui();
    }
    if a[0] == "--help" {
        println!("{}", messages::HELP);
        return Ok(());
    }
    let md = a[0] == "--md";
    if md {
        a.remove(0);
    }
    ensure!(a.len() >= 2, messages::USAGE);
    let check = a[0] == "--check";
    ensure!(check || (a[0] == "-o" && a.len() > 2), messages::USAGE);
    let report = convert_files(&a[if check { 1 } else { 2 }..], md)?;
    preview(&report);
    if !check {
        save(&a[1], &report.chats)?
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("! {}", clean(&format!("{e:#}")));
        std::process::exit(1)
    }
}
