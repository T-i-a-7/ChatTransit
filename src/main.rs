use chattransit::{convert_files, messages, Batch, Conversation};
mod layout;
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
    if let Err(e) = temp.persist_noclobber(p) {
        if e.error.kind() == io::ErrorKind::AlreadyExists {
            anyhow::bail!("File exists. Choose a new name.");
        }
        return Err(e.error).context(messages::SAVE_ERROR);
    }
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
    println!("{}", messages::overview(chats));
    println!("{}", messages::EXCLUDED);
}
fn run() -> Result<()> {
    let a = std::env::args_os()
        .skip(1)
        .map(|s| {
            s.into_string()
                .map_err(|_| anyhow::anyhow!(messages::PATH_ENCODING))
        })
        .collect::<Result<Vec<_>>>()?;
    if a.is_empty() {
        if io::stdin().is_terminal()
            && io::stdout().is_terminal()
            && std::env::var("TERM").as_deref() != Ok("dumb")
        {
            return screen::run();
        }
        anyhow::bail!(
            "Open ctransit in an interactive terminal, or use --check or -o. {}",
            messages::USAGE
        );
    }
    if matches!(a[0].as_str(), "--help" | "--version") {
        ensure!(
            a.len() == 1,
            "{} must be used alone. {}",
            a[0],
            messages::USAGE
        );
        match a[0].as_str() {
            "--help" => println!("{}", messages::HELP),
            _ => println!("ChatTransit {}", env!("CARGO_PKG_VERSION")),
        }
        return Ok(());
    }
    let md = a[0] == "--md";
    let args = &a[usize::from(md)..];
    let (dest, inputs) = match args {
        [action, files @ ..] if action == "--check" => (None, files),
        [action, path, files @ ..] if action == "-o" && !path.starts_with('-') => {
            ensure!(
                path.to_ascii_lowercase().ends_with(".json"),
                messages::JSON_FILENAME
            );
            (Some(path), files)
        }
        [action, ..] if action == "-o" => {
            anyhow::bail!("Expected a new JSON filename after -o. {}", messages::USAGE)
        }
        _ => anyhow::bail!("Expected --check or -o NEW.json. {}", messages::USAGE),
    };
    ensure!(
        !inputs.is_empty(),
        "Choose at least one input file. {}",
        messages::USAGE
    );
    if let Some(flag) = inputs.iter().find(|f| f.starts_with('-')) {
        anyhow::bail!(
            "Unexpected option {flag:?}. Use ./ for filenames starting with a dash. {}",
            messages::USAGE
        );
    }
    let report = convert_files(inputs, md)?;
    preview(&report);
    if let Some(path) = dest {
        save(path, &report.chats).with_context(|| format!("Output {path:?}"))?;
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("! {}", clean(&format!("{e:#}")));
        std::process::exit(1)
    }
}
