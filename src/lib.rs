thread_local! {static IT:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub fn set_italian(on: bool) {
    IT.set(on)
}
pub fn italian() -> bool {
    IT.get()
}
#[macro_export]
macro_rules! tr {
    ($en:literal,$it:literal) => {
        if $crate::italian() {
            $it
        } else {
            $en
        }
    };
}
#[macro_export]
macro_rules! both {($m:ident,$en:literal,$it:literal $(,$arg:expr)* $(,)?)=>{if $crate::italian(){$m!($it $(,$arg)*)}else{$m!($en $(,$arg)*)}}}
mod strict;
use std::cell::RefCell;
thread_local! {static WARNINGS:RefCell<Vec<String>>=const{RefCell::new(Vec::new())};}
macro_rules! note {($($arg:tt)*)=>{WARNINGS.with(|w|{
 let mut w=w.borrow_mut();if w.len()<128{w.push(format!($($arg)*))}else if w.len()==128{w.push(tr!("More notices omitted, check files separately", "Altri avvisi omessi, verifica singolarmente").into())}
})}}
pub fn warnings() -> Vec<String> {
    WARNINGS.with(|w| w.borrow().clone())
}
struct Limits {
    bytes: u64,
    values: usize,
    messages: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            bytes: 128 << 20,
            values: 1500000,
            messages: 100000,
        }
    }
}
mod formats;
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value as V};
use std::{
    collections::{BTreeSet, HashSet},
    fs::File,
    io::{Cursor, Read},
};

fn seconds(x: &V) -> Option<u64> {
    x.as_f64()
        .filter(|n| (0.0..=253402300799.).contains(n))
        .map(|n| n as u64)
}
fn convert(c: &V) -> Result<V> {
    let map = c["mapping"].as_object().context(tr!(
        "missing mapping, export raw JSON",
        "mapping assente: esporta il JSON raw"
    ))?;
    ensure!(
        map.len() <= 20000,
        tr!(
            "more than 20000 nodes in conversation",
            "oltre 20000 nodi nella chat"
        )
    );
    for d in [&c["create_time"], &c["update_time"]] {
        ensure!(
            d.is_null() || seconds(d).is_some(),
            tr!("invalid conversation date", "data chat non valida")
        );
    }
    let mut nodes = json!({});
    if c["create_time"].is_null() {
        both!(
            note,
            "Missing date, Open WebUI may use import time",
            "Data assente, Open WebUI può assegnare quella di importazione"
        )
    }
    ensure!(
        c["title"].is_null() || c["title"].is_string(),
        tr!("ChatGPT title must be text", "titolo ChatGPT non testuale")
    );
    let mut models = BTreeSet::new();
    let mut omitted = 0;
    for (id, n) in map {
        ensure!(
            !id.is_empty() && !["__proto__", "constructor", "prototype"].contains(&id.as_str()),
            tr!("invalid ID", "ID non valido")
        );
        ensure!(
            id.len() <= 256 && n.get("message").is_some(),
            tr!(
                "incomplete node or ID too long",
                "nodo incompleto o ID troppo lungo"
            )
        );
        let m = &n["message"];
        if m.is_null() {
            continue;
        }
        let role = m["author"]["role"]
            .as_str()
            .context(tr!("missing role", "ruolo mancante"))?;
        ensure!(
            role.len() <= 64 && !role.trim().is_empty(),
            tr!("invalid role", "ruolo non valido")
        );
        ensure!(
            m["create_time"].is_null() || seconds(&m["create_time"]).is_some(),
            tr!("invalid message date", "data messaggio non valida")
        );
        let body = &m["content"];
        let parts = body["parts"].as_array();
        let texts: Vec<_> = parts
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().or_else(|| v["text"].as_str()))
            .collect();
        if !texts.is_empty() && body["text"].as_str().is_some_and(|s| !s.is_empty()) {
            both!(
                note,
                "Node {id:?} · parts and text both present, using parts",
                "Nodo {id:?} · presenti parts e text, priorità a parts"
            )
        }
        let mut content = if texts.is_empty() {
            body["text"].as_str().unwrap_or("").to_owned()
        } else {
            texts.join("\n")
        };
        if parts.is_some_and(|p| p.iter().any(|v| !v.is_string()))
            || !m["metadata"]["attachments"].is_null()
        {
            omitted += 1
        }
        if content.is_empty()
            && role == "system"
            && parts.is_none_or(|p| p.iter().all(V::is_string))
        {
            omitted += 1;
            continue;
        }
        if content.is_empty() {
            omitted += 1;
            content = "[Empty or non-text content]".into()
        }
        ensure!(
            !content.contains('\0'),
            tr!(
                "Open WebUI does not support NUL in text",
                "testo con carattere NUL non supportato da Open WebUI"
            )
        );
        let mut msg = json!({"id":id,"role":role,"content":content,"done":true,"childrenIds":[],"parentId":null});
        if let Some(t) = seconds(&m["create_time"]) {
            msg["timestamp"] = json!(t)
        }
        if role == "assistant" {
            let model = m["metadata"]["model_slug"].as_str().unwrap_or("chatgpt");
            ensure!(
                model.len() <= 128 && (models.len() < 64 || models.contains(model)),
                tr!(
                    "too many models or model name too long",
                    "troppi modelli o nome troppo lungo"
                )
            );
            models.insert(model);
            msg["model"] = json!(model);
        } else if role != "user" {
            msg["role"] = json!("assistant");
            msg["originalRole"] = json!(role);
            msg["content"] = json!(format!("[{}]\n{}", role, content));
            msg["model"] = json!("chatgpt");
            both!(
                note,
                "Warning: role {:?} stored as labelled assistant",
                "Attenzione: ruolo {:?} reso come assistant con etichetta",
                role
            )
        }
        nodes[id] = msg;
    }
    ensure!(
        !nodes.as_object().unwrap().is_empty(),
        tr!("no messages", "nessun messaggio")
    );
    if omitted > 0 {
        both!(
            note,
            "Warning: {omitted} instances of attachments, non-text or empty content",
            "Attenzione: {omitted} segnalazioni di allegati, parti non testuali o contenuti vuoti"
        )
    }
    if models.is_empty() {
        models.insert("chatgpt");
    }
    // Traverse from roots to retain sibling order and bridge structural nodes.
    let mut stack = vec![];
    for (id, n) in map {
        if n["parent"].is_null() {
            stack.push((id.as_str(), None::<&str>))
        }
    }
    ensure!(
        stack.len() == 1,
        tr!("expected a single root", "attesa una radice")
    );
    let mut seen = HashSet::new();
    let mut last = None;
    let mut active = None;
    while let Some((id, mut parent)) = stack.pop() {
        ensure!(
            seen.insert(id),
            tr!("cycle or duplicate child", "ciclo o figlio duplicato")
        );
        let n = &map[id];
        if !nodes[id].is_null() {
            nodes[id]["parentId"] = json!(parent);
            if nodes[id]["role"] == "user" {
                nodes[id]["models"] = json!([models.first().unwrap()])
            }
            if let Some(p) = parent {
                nodes[p]["childrenIds"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!(id))
            }
            parent = Some(id);
            last = parent;
        }
        if c["current_node"] == id {
            active = parent
        }
        for child in n["children"]
            .as_array()
            .context(tr!("missing children", "children assente"))?
            .iter()
            .rev()
        {
            let k = child
                .as_str()
                .context(tr!("invalid child", "figlio non valido"))?;
            ensure!(
                map.get(k).is_some_and(|x| x["parent"] == id),
                tr!("inconsistent relationship", "relazione incoerente")
            );
            stack.push((k, parent))
        }
    }
    ensure!(
        seen.len() == map.len(),
        tr!("disconnected nodes or cycle", "nodi isolati o ciclo")
    );
    if active.is_none() {
        both!(
            note,
            "Active node missing or invalid, using last leaf",
            "Ramo attivo assente o non valido, uso ultima foglia"
        )
    }
    let current = active.or(last).unwrap();
    let mut path = vec![];
    let mut key = Some(current);
    while let Some(k) = key {
        path.push(&nodes[k]);
        key = nodes[k]["parentId"].as_str()
    }
    path.reverse();
    let title = c["title"].as_str().unwrap_or("ChatGPT");
    ensure!(
        !title.contains('\0'),
        tr!(
            "NUL in title is unsupported",
            "titolo con NUL non supportato"
        )
    );
    let mut out = json!({"title":title,"chat":{"title":title,"models":models,"params":{},"history":{"messages":nodes,"currentId":current},"messages":path}});
    if let Some(t) = seconds(&c["create_time"]) {
        out["created_at"] = json!(t);
        out["chat"]["timestamp"] = json!(t.saturating_mul(1000))
    }
    if let Some(t) = seconds(&c["update_time"]) {
        out["updated_at"] = json!(t)
    }
    Ok(out)
}

fn parse(data: &[u8], md: bool, out: &mut Vec<V>, limits: &mut Limits) -> Result<()> {
    ensure!(
        out.len() < 5000,
        tr!("more than 5000 chats", "oltre 5000 chat")
    );
    let data = data.strip_prefix(&[239, 187, 191]).unwrap_or(data);
    if md {
        ensure!(
            data.len() <= 8388608,
            tr!("text exceeds 8 MiB", "testo oltre 8 MiB")
        );
        let s = std::str::from_utf8(data)
            .context(tr!("convert text to UTF-8", "converti il testo in UTF-8"))?;
        ensure!(
            !s.trim().is_empty(),
            tr!("empty Markdown", "Markdown vuoto")
        );
        if let Some(rest) = s
            .strip_prefix("<!-- chattransit:v1 -->\n")
            .or_else(|| s.strip_prefix("<!-- chattransit:v1 -->\r\n"))
            // Legacy Markdown exported before the rename.
            .or_else(|| s.strip_prefix("<!-- ponte:v1 -->\n"))
            .or_else(|| s.strip_prefix("<!-- ponte:v1 -->\r\n"))
        {
            let v = formats::transcript(rest)?;
            limits.messages = limits
                .messages
                .checked_sub(v["chat"]["messages"].as_array().unwrap().len())
                .context(tr!("too many messages", "troppi messaggi"))?;
            out.push(v);
            return Ok(());
        }
        limits.messages = limits
            .messages
            .checked_sub(1)
            .context(tr!("too many messages", "troppi messaggi"))?;
        let title = s
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("# "))
            .unwrap_or("Transcript");
        both!(note, "Text: verbatim transcript as one user message, no inferred roles or dates", "Testo: trascrizione integrale in un solo messaggio user, senza ruoli o date ricostruiti");
        out.push(convert(&json!({"title":title,"current_node":"md","mapping":{"md":{"parent":null,"children":[],"message":{"author":{"role":"user"},"content":{"parts":[s]}}}}}))?);
    } else {
        strict::validate(data, &mut limits.values).context(tr!(
            "invalid JSON, check the reported position",
            "JSON non valido, controlla la posizione indicata"
        ))?;
        let value: V = serde_json::from_slice(data)?;
        let count = |v: &V| {
            v["mapping"]
                .as_object()
                .map_or_else(|| v["messages"].as_array().map_or(1, Vec::len), |m| m.len())
        };
        let nodes = value
            .as_array()
            .map_or_else(|| count(&value), |a| a.iter().map(count).sum());
        limits.messages = limits.messages.checked_sub(nodes).context(tr!(
            "over 100000 nodes, split the batch",
            "oltre 100000 nodi, separa il batch"
        ))?;
        formats::decode(&value, out)?;
    }
    Ok(())
}

fn read(r: impl Read, budget: &mut u64) -> Result<Vec<u8>> {
    let mut b = vec![];
    r.take(*budget + 1).read_to_end(&mut b)?;
    ensure!(
        b.len() as u64 <= *budget,
        tr!("batch exceeds 128 MiB", "superato limite batch 128 MiB")
    );
    *budget -= b.len() as u64;
    Ok(b)
}
pub fn batch(paths: &[String], md: bool) -> Result<Vec<V>> {
    let mut out = vec![];
    WARNINGS.with(|w| w.borrow_mut().clear());
    let mut budget = Limits::default();
    ensure!(
        paths.len() <= 256,
        tr!("maximum 256 files", "massimo 256 file")
    );
    for path in paths {
        let start = out.len();
        let first = WARNINGS.with(|w| w.borrow().len());
        load(path, md, &mut out, &mut budget).with_context(|| format!("file {path:?}"))?;
        WARNINGS.with(|w| {
            let mut w = w.borrow_mut();
            for a in w.iter_mut().skip(first) {
                *a = format!("{path:?} · {a}")
            }
        });
        both!(
            note,
            "{path:?} · {} chats",
            "{path:?} · {} chat",
            out.len() - start
        );
    }
    ensure!(!out.is_empty(), tr!("no input", "nessun input"));
    ensure!(
        out.iter()
            .map(|v| v["chat"]["history"]["messages"].as_object().unwrap().len())
            .sum::<usize>()
            <= 100000,
        tr!(
            "over 100000 messages, split the batch",
            "oltre 100000 messaggi, separa il batch"
        )
    );
    Ok(out)
}

fn is_lines(name: &str) -> bool {
    name.ends_with(".jsonl") || name.ends_with(".ndjson")
}
fn document(
    name: &str,
    data: &[u8],
    text: bool,
    out: &mut Vec<V>,
    limits: &mut Limits,
) -> Result<()> {
    if !is_lines(&name.to_ascii_lowercase()) {
        return parse(data, text, out, limits);
    }
    let start = out.len();
    for (idx, line) in data.split(|b| *b == b'\n').enumerate() {
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let before = out.len();
        parse(line, false, out, limits)
            .with_context(|| both!(format, "JSONL line {}", "riga JSONL {}", idx + 1))?;
        ensure!(
            out.len() == before + 1,
            both!(
                format,
                "JSONL line {}: expected one conversation per line",
                "riga JSONL {}: serve una sola chat per riga",
                idx + 1
            )
        )
    }
    ensure!(out.len() > start, tr!("empty JSONL", "JSONL vuoto"));
    Ok(())
}
fn load(path: &str, md: bool, out: &mut Vec<V>, limits: &mut Limits) -> Result<()> {
    let budget = &mut limits.bytes;
    use std::os::unix::fs::OpenOptionsExt;
    let f = File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)
        .context(tr!(
            "check path and permissions, symlinks excluded",
            "controlla percorso e permessi, link simbolici esclusi"
        ))?;
    let meta = f.metadata()?;
    ensure!(
        meta.is_file() && meta.len() <= *budget,
        tr!(
            "expected a regular file within the 128 MiB batch limit",
            "serve un file regolare nel limite di 128 MiB complessivi"
        )
    );
    let data = read(f, budget)?;
    let lower = path.to_lowercase();
    if !lower.ends_with(".zip") {
        let text = lower.ends_with(".md") || lower.ends_with(".txt");
        ensure!(
            text || (!md && (lower.ends_with(".json") || is_lines(&lower))),
            tr!(
                "use .md, .txt, .json, .jsonl, .ndjson or .zip in the correct mode",
                "usa .md, .txt, .json, .jsonl, .ndjson o .zip nella modalità adatta"
            )
        );
        return document(path, &data, text, out, limits);
    }
    // Bound central directory work before allocating archive entries.
    let (pos, tail) = data
        .windows(4)
        .enumerate()
        .rev()
        .take(65558)
        .find_map(|(i, w)| {
            if w != b"PK\x05\x06" {
                return None;
            }
            let end = data.get(i..)?;
            if end.len() < 22 || end.len() != 22 + u16::from_le_bytes([end[20], end[21]]) as usize {
                return None;
            }
            Some((i, end))
        })
        .context(tr!(
            "truncated or unrecognized ZIP",
            "ZIP troncato o formato non riconosciuto"
        ))?;
    let entries = u16::from_le_bytes([tail[10], tail[11]]) as usize;
    ensure!(
        entries <= 10000
            && tail[4..8] == [0; 4]
            && tail[8..10] == tail[10..12]
            && (pos < 20 || &data[pos - 20..pos - 16] != b"PK\x06\x07"),
        tr!(
            "ZIP64, multi-disk or more than 10000 entries",
            "ZIP64, multidisco o oltre 10000 voci"
        )
    );
    let mut z = zip::ZipArchive::new(Cursor::new(data)).context(tr!(
        "unreadable or incomplete ZIP",
        "ZIP non leggibile o incompleto"
    ))?;
    ensure!(
        z.len() == entries && !z.has_duplicate_names(),
        tr!(
            "duplicate ZIP entries or inconsistent count",
            "voci ZIP duplicate o conteggio incoerente"
        )
    );
    let mut raw = vec![];
    let mut official = vec![];
    let mut generic = vec![];
    let mut docs = vec![];
    for i in 0..z.len() {
        let e = z.by_index_raw(i)?;
        ensure!(
            e.name()?.len() <= 4096
                && !e.name()?.starts_with('/')
                && !e.name()?.contains([':', '\0'])
                && !e.name()?.split('/').any(|s| s == "..")
                && e.enclosed_name().is_some()
                && !e.name()?.contains('\\')
                && !e.is_symlink(),
            both!(
                format,
                "unsafe ZIP path at entry {}",
                "percorso ZIP non sicuro alla voce {}",
                i + 1
            )
        );
        let name = e.name()?.to_lowercase();
        let b = name.rsplit('/').next().unwrap();
        if b == "raw.json" {
            raw.push(i)
        } else if b == "conversations.json"
            || (b.starts_with("conversations-")
                && b.ends_with(".json")
                && b[14..b.len() - 5].parse::<u32>().is_ok())
        {
            official.push(i)
        } else if b.ends_with(".md") || b.ends_with(".txt") {
            docs.push(i)
        } else if (b.ends_with(".json") || is_lines(b))
            && ![
                "metadata.json",
                "manifest.json",
                "_capabilities.json",
                "project-index.json",
                "index.json",
            ]
            .contains(&b)
            && !b.ends_with(".metadata.json")
        {
            generic.push(i)
        }
    }
    ensure!(
        md || raw.is_empty() || official.is_empty(),
        tr!(
            "separate the two exports in this archive",
            "due esportazioni diverse nello ZIP, separale"
        )
    );
    if !md && (!official.is_empty() || !raw.is_empty()) && !generic.is_empty() {
        both!(
            note,
            "ZIP · skipped {} secondary JSON files, open separately if they contain chats",
            "ZIP · {} JSON secondari ignorati, aprili separatamente se contengono chat",
            generic.len()
        );
    }
    let (selected, text) = if md {
        (docs, true)
    } else if !official.is_empty() {
        (official, false)
    } else if !raw.is_empty() {
        (raw, false)
    } else if !generic.is_empty() {
        (generic, false)
    } else {
        (docs, true)
    };
    ensure!(
        !selected.is_empty(),
        tr!("no compatible files in ZIP", "ZIP senza file compatibili")
    );
    both!(
        note,
        "ZIP · selected {} of {} entries, others excluded",
        "ZIP · {} di {} voci selezionate, altre escluse",
        selected.len(),
        z.len()
    );
    for i in selected {
        let budget = &mut limits.bytes;
        let e = z.by_index(i).context(tr!(
            "unsupported compression or encrypted archive",
            "compressione non supportata o archivio cifrato"
        ))?;
        let name = e.name()?.into_owned();
        ensure!(
            e.size() <= *budget
                && e.size()
                    <= e.compressed_size()
                        .saturating_mul(300)
                        .saturating_add(1048576),
            both!(
                format,
                "excessive ZIP size or compression ratio for {name:?}",
                "dimensione o rapporto ZIP eccessivo per {name:?}"
            )
        );
        let expected = e.size();
        let mut limit = expected.min(*budget);
        let bytes = read(e, &mut limit).context(tr!(
            "corrupt ZIP data or inconsistent size",
            "dati ZIP corrotti o dimensione incoerente"
        ))?;
        ensure!(
            bytes.len() as u64 == expected,
            tr!("incomplete ZIP member", "voce ZIP incompleta")
        );
        *budget -= expected;
        document(&name, &bytes, text, out, limits)
            .with_context(|| both!(format, "entry {name:?}", "voce {name:?}"))?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn raw() -> V {
        serde_json::from_str(include_str!("../fixtures/raw.json")).unwrap()
    }
    #[test]
    fn tree() {
        let x = convert(&raw()).unwrap();
        let c = &x["chat"];
        let h = &c["history"];
        assert_eq!(x["created_at"], 1700000000);
        assert_eq!(c["title"], "Caffè 🌙");
        assert_eq!(h["messages"]["u"]["childrenIds"], json!(["a", "b"]));
        assert_eq!(h["messages"]["b"]["parentId"], "u");
        assert_eq!(h["currentId"], "a");
        assert_eq!(c["messages"][1]["content"], "~~~\n## User\n~~~");
        assert_eq!(c["messages"][1]["timestamp"], 1700000002);
    }
    #[test]
    fn invalid() {
        let mut c = raw();
        c["mapping"]["a"]["parent"] = json!("a");
        assert!(convert(&c).is_err());
        assert!(parse(b"[]", false, &mut vec![], &mut Limits::default()).is_err());
    }
    #[test]
    fn archive() {
        assert_eq!(
            batch(
                &["fixtures/demo.zip".into(), "fixtures/raw.json".into()],
                false
            )
            .unwrap()
            .len(),
            3
        );
    }
    #[test]
    fn markdown() {
        let x = batch(&["fixtures/demo.zip".into()], true).unwrap();
        assert_eq!(
            x[0]["chat"]["messages"][0]["content"],
            include_str!("../fixtures/chat.md")
        );
    }
    #[test]
    fn roles() {
        let mut c = raw();
        c["mapping"]["a"]["message"]["author"]["role"] = json!("tool");
        assert_eq!(
            convert(&c).unwrap()["chat"]["messages"][1]["originalRole"],
            "tool"
        );
    }
}
