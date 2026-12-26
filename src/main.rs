use chattransit::{both, tr};
mod screen;
use anyhow::{ensure, Context, Result};
use serde_json::Value;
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
        paint("ChatTransit  1.3.1"),
        name,
        "─".repeat(32)
    );
}
fn ask(s: &str) -> Result<String> {
    print!("{} › ", paint(s));
    io::stdout().flush()?;
    let mut a = String::new();
    ensure!(
        io::stdin().read_line(&mut a)? > 0,
        tr!(
            "Input closed, conversion cancelled",
            "input terminato, conversione annullata"
        )
    );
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
        both!(println, "Already selected", "Già selezionato")
    } else if paths.len() >= 256 {
        both!(println, "Limit of 256 files", "Limite di 256 file")
    } else if fs::symlink_metadata(&s).is_ok_and(|m| m.is_file()) {
        paths.push(s)
    } else {
        both!(
            println,
            "Missing or unsupported file. Enter a path without quotes.",
            "File assente o non regolare. Usa un percorso senza virgolette."
        )
    }
}
fn browse(paths: &mut Vec<String>, mut dir: PathBuf) -> Result<()> {
    let mut offset = 0;
    loop {
        let mut items = vec![];
        for (idx, entry) in fs::read_dir(&dir)?.take(10001).enumerate() {
            if idx == 10000 {
                both!(
                    println,
                    "Showing up to 10000 entries",
                    "Elenco limitato a 10000 voci"
                );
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
        page(tr!("BROWSE", "SFOGLIA"));
        both!(
            println,
            "{:?} · {} selected",
            "{:?} · {} scelti",
            dir,
            paths.len()
        );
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
        both!(
            println,
            "n/p page · .. up · Enter done",
            "n/p pagina · .. su · Invio fine"
        );
        let choice = ask(tr!("Number", "Numero"))?;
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
                            both!(println, "Path is not UTF-8", "Percorso non UTF-8")
                        }
                    } else {
                        dir = p.clone();
                        offset = 0
                    }
                } else {
                    both!(println, "Unavailable selection", "Scelta non disponibile")
                }
            }
        }
    }
}
fn save(dest: &str, chats: &[Value]) -> Result<()> {
    let p = Path::new(dest);
    ensure!(
        dest.to_lowercase().ends_with(".json"),
        tr!(
            "use a .json filename",
            "scegli un nome con estensione .json"
        )
    );
    let mut temp = tempfile::NamedTempFile::new_in(
        p.parent()
            .filter(|s| !s.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )
    .context(tr!(
        "folder missing or not writable",
        "cartella assente o non scrivibile"
    ))?;
    temp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o600))?;
    {
        let mut w = io::BufWriter::new(&mut temp);
        serde_json::to_writer(&mut w, chats)?;
        w.flush()?;
    }
    temp.as_file().sync_all()?;
    temp.persist_noclobber(p).map_err(|e| e.error).context(tr!(
        "cannot save, check permissions and use an unused name",
        "salvataggio fallito, usa un nome libero e controlla i permessi"
    ))?;
    if !crossterm::terminal::is_raw_mode_enabled().unwrap_or(false) {
        both!(
            println,
            "✓ Saved to {dest:?}\nOpen WebUI → Settings → Data Controls → Import Chats",
            "✓ Salvato in {dest:?}\nOpen WebUI → Impostazioni → Controlli dati → Importa chat"
        );
    }
    Ok(())
}
fn preview(chats: &[Value]) {
    for w in chattransit::warnings() {
        eprintln!("! {}", clean(&w))
    }
    page(tr!("PREVIEW", "ANTEPRIMA"));
    for v in chats.iter().take(7) {
        let h = &v["chat"]["history"];
        let msgs = h["messages"].as_object().unwrap();
        let leaves = msgs
            .values()
            .filter(|m| m["childrenIds"].as_array().unwrap().is_empty())
            .count();
        both!(
            println,
            "{} · messages {} · leaves {}",
            "{} · msg {} · foglie {}",
            short(v["title"].as_str().unwrap_or("")),
            msgs.len(),
            leaves
        );
    }
    if chats.len() > 7 {
        both!(println, "… {} more", "… altre {}", chats.len() - 7)
    }
    both!(
        println,
        "{} chats · text only\nAttachments and internal metadata excluded.",
        "{} chat · solo testo\nAllegati e metadati interni esclusi.",
        chats.len()
    );
}
fn tui() -> Result<()> {
    page("OPEN WEBUI");
    both!(
        println,
        "1  Auto · JSON, JSONL, MD, TXT, ZIP\n2  Text only · MD and TXT including ZIP\nq  Quit",
        "1  Automatico · JSON, MD, TXT, ZIP\n2  Solo testi · MD e TXT anche in ZIP\nq  Esci"
    );
    let md = loop {
        match ask(tr!("Mode [1]", "Modalità [1]"))?.as_str() {
            "" | "1" => break false,
            "2" => break true,
            "q" => return Ok(()),
            _ => both!(println, "Choose 1, 2 or q", "Scegli 1, 2 o q"),
        }
    };
    let mut paths = vec![];
    loop {
        page(tr!("01  SOURCES", "01  SORGENTI"));
        both!(
            println,
            "Path or directory · b browse\n- remove last · q quit\nEnter to check",
            "Percorso o cartella · b sfoglia\n- rimuovi ultimo · q esci\nInvio per verificare"
        );
        loop {
            let s = ask(&both!(format, "{} files", "{} file", paths.len()))?;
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
        let chats = match chattransit::batch(&paths, md) {
            Ok(v) => v,
            Err(e) => {
                both!(
                    println,
                    "! {}\nRemove the last file with - or quit with q.",
                    "! {}\nCorreggi la selezione con - oppure esci con q.",
                    clean(&format!("{e:#}"))
                );
                continue;
            }
        };
        preview(&chats);
        loop {
            let d = ask(tr!(
                "02  Output [openwebui.json] · - back",
                "02  Output [openwebui.json] · - indietro"
            ))?;
            if d == "-" {
                break;
            }
            let dest = if d.is_empty() {
                "openwebui.json".into()
            } else {
                expand(&d)
            };
            println!("→ {dest:?}");
            match ask(tr!(
                "Save [y/N] · p first message · - back",
                "Salva [s/N] · p primo messaggio · - indietro"
            ))?
            .as_str()
            {
                "p" => {
                    println!(
                        "{}",
                        short(
                            chats[0]["chat"]["messages"][0]["content"]
                                .as_str()
                                .unwrap_or("")
                        )
                    );
                    continue;
                }
                "-" => break,
                "s" | "S" | "y" | "Y" => match save(&dest, &chats) {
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
                .map_err(|_| anyhow::anyhow!(tr!("path is not UTF-8", "percorso non UTF-8")))
        })
        .collect::<Result<Vec<_>>>()?;
    if a.first().is_some_and(|s| s == "--lang") {
        ensure!(
            a.len() >= 2 && matches!(a[1].as_str(), "it" | "en"),
            "--lang en|it"
        );
        chattransit::set_italian(a[1] == "it");
        a.drain(0..2);
    }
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
        both!(println, "chattransit [--lang en|it] [--simple]\nchattransit [--lang en|it] [--md] (-o NEW.json | --check) FILE ...\nRun without options for the interactive menu.", "chattransit --simple\nchattransit [--md] (-o NUOVO.json | --check) FILE ...\nSenza argomenti apre il menu.");
        return Ok(());
    }
    let md = a[0] == "--md";
    if md {
        a.remove(0);
    }
    ensure!(
        a.len() >= 2,
        tr!("see chattransit --help", "vedi chattransit --help")
    );
    let check = a[0] == "--check";
    ensure!(
        check || (a[0] == "-o" && a.len() > 2),
        tr!("see chattransit --help", "vedi chattransit --help")
    );
    let chats = chattransit::batch(&a[if check { 1 } else { 2 }..], md)?;
    preview(&chats);
    if !check {
        save(&a[1], &chats)?
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("! {}", clean(&format!("{e:#}")));
        std::process::exit(1)
    }
}
