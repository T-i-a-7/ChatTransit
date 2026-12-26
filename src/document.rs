use super::*;
use crate::archive::is_lines;
impl Session {
    pub(super) fn parse(
        &mut self,
        data: &[u8],
        md: bool,
        out: &mut Vec<Conversation>,
    ) -> Result<()> {
        let lang = self.lang;
        ensure!(out.len() < 5000, lang.chat_limit());
        let data = data.strip_prefix(&[239, 187, 191]).unwrap_or(data);
        if md {
            ensure!(data.len() <= 8388608, lang.text_limit());
            let s = std::str::from_utf8(data).context(lang.utf8())?;
            ensure!(!s.trim().is_empty(), lang.empty_markdown());
            if let Some(rest) = s
                .strip_prefix("<!-- chattransit:v1 -->\n")
                .or_else(|| s.strip_prefix("<!-- chattransit:v1 -->\r\n"))
                // Legacy Markdown exported before the rename.
                .or_else(|| s.strip_prefix("<!-- ponte:v1 -->\n"))
                .or_else(|| s.strip_prefix("<!-- ponte:v1 -->\r\n"))
            {
                let v = self.transcript(rest)?;
                self.limits.messages = self
                    .limits
                    .messages
                    .checked_sub(v.chat.messages.len())
                    .context(lang.message_limit())?;
                out.push(v);
                return Ok(());
            }
            self.limits.messages = self
                .limits
                .messages
                .checked_sub(1)
                .context(lang.message_limit())?;
            let title = s
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("# "))
                .unwrap_or("Transcript");
            self.note(lang.verbatim().into());
            out.push(self.convert(&json!({
                "title": title,
                "current_node": "md",
                "mapping": {"md": {
                    "parent": null,
                    "children": [],
                    "message": {"author": {"role": "user"}, "content": {"parts": [s]}}
                }}
            }))?);
        } else {
            strict::validate(lang, data, &mut self.limits.values).context(lang.invalid_json())?;
            let value: V = serde_json::from_slice(data)?;
            let count = |v: &V| {
                v["mapping"]
                    .as_object()
                    .map_or_else(|| v["messages"].as_array().map_or(1, Vec::len), |m| m.len())
            };
            let nodes = value
                .as_array()
                .map_or_else(|| count(&value), |a| a.iter().map(count).sum());
            self.limits.messages = self
                .limits
                .messages
                .checked_sub(nodes)
                .context(lang.batch_nodes())?;
            self.decode(&value, out)?;
        }
        Ok(())
    }

    pub(super) fn document(
        &mut self,
        name: &str,
        data: &[u8],
        text: bool,
        out: &mut Vec<Conversation>,
    ) -> Result<()> {
        let lang = self.lang;
        if !is_lines(&name.to_ascii_lowercase()) {
            return self.parse(data, text, out);
        }
        let start = out.len();
        for (idx, line) in data.split(|b| *b == b'\n').enumerate() {
            if line.iter().all(u8::is_ascii_whitespace) {
                continue;
            }
            let before = out.len();
            self.parse(line, false, out)
                .with_context(|| lang.jsonl_line(idx + 1))?;
            ensure!(out.len() == before + 1, lang.jsonl_record(idx + 1))
        }
        ensure!(out.len() > start, lang.empty_jsonl());
        Ok(())
    }
}
