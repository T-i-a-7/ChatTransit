//! Local conversion with per-invocation diagnostics.
mod archive;
mod convert;
mod document;
mod formats;
mod i18n;
mod model;
mod strict;

use anyhow::{ensure, Context, Result};
use convert::seconds;
pub use i18n::Language;
pub use model::{Chat, Conversation, History, Message};
use serde_json::{json, Value as V};

#[derive(Debug, serde::Serialize)]
pub struct Batch {
    pub chats: Vec<Conversation>,
    pub warnings: Vec<String>,
}

#[derive(Default)]
struct Session {
    lang: Language,
    warnings: Vec<String>,
    limits: Limits,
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

/// Convert files with independent language, limits and diagnostics for each call.
#[cfg(not(target_arch = "wasm32"))]
pub fn convert_files(paths: &[String], text_only: bool, lang: Language) -> Result<Batch> {
    Session {
        lang,
        ..Default::default()
    }
    .run(paths, text_only)
}

/// JSON compatibility API for callers using English defaults.
#[cfg(not(target_arch = "wasm32"))]
pub fn batch(paths: &[String], md: bool) -> Result<Vec<V>> {
    convert_files(paths, md, Language::English)?
        .chats
        .into_iter()
        .map(|chat| serde_json::to_value(chat).map_err(Into::into))
        .collect()
}

impl Session {
    fn note(&mut self, text: String) {
        match self.warnings.len() {
            0..128 => self.warnings.push(text),
            128 => self.warnings.push(self.lang.truncated().into()),
            _ => {}
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn run(mut self, paths: &[String], md: bool) -> Result<Batch> {
        let lang = self.lang;
        let mut out = vec![];
        ensure!(paths.len() <= 256, lang.file_limit());
        for path in paths {
            let start = out.len();
            let first = self.warnings.len();
            self.load(path, md, &mut out)
                .with_context(|| format!("file {path:?}"))?;
            for note in &mut self.warnings[first..] {
                *note = format!("{path:?} · {note}");
            }
            self.note(lang.file_summary(path, out.len() - start));
        }
        self.finish(out)
    }

    fn finish(self, out: Vec<Conversation>) -> Result<Batch> {
        let lang = self.lang;
        ensure!(!out.is_empty(), lang.no_input());
        ensure!(
            out.iter()
                .map(|v| v.chat.history.messages.len())
                .sum::<usize>()
                <= 100000,
            lang.batch_messages()
        );
        Ok(Batch {
            chats: out,
            warnings: self.warnings,
        })
    }
}
/// Same format dispatch, validation and resource limits as one CLI input.
pub fn convert_bytes(name: &str, data: Vec<u8>, lang: Language) -> Result<Batch> {
    let mut session = Session {
        lang,
        ..Default::default()
    };
    session.limits.bytes = session
        .limits
        .bytes
        .checked_sub(data.len() as u64)
        .context(lang.batch_bytes())?;
    let mut chats = Vec::new();
    session.decode_file(name, data, false, &mut chats)?;
    session.finish(chats)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn import_file(name: &str, data: Vec<u8>, italian: bool) -> Result<String, String> {
    let lang = if italian {
        Language::Italian
    } else {
        Language::English
    };
    let batch = convert_bytes(name, data, lang).map_err(|e| format!("{e:#}"))?;
    serde_json::to_string(&batch).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn convert(c: &V) -> Result<V> {
        Ok(serde_json::to_value(Session::default().convert(c)?)?)
    }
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
        assert!(Session::default().parse(b"[]", false, &mut vec![]).is_err());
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
