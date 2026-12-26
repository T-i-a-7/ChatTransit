use super::*;
impl Session {
    // Linear JSON is deliberately strict. A tree must never be mistaken for a list.
    fn fields(&self, v: &V, keys: &[&str]) -> Result<()> {
        let lang = self.lang;
        for key in v.as_object().context(lang.expected_object())?.keys() {
            ensure!(keys.contains(&key.as_str()), lang.unknown_field(key));
        }
        Ok(())
    }
    fn date(&self, v: &V) -> Result<()> {
        let lang = self.lang;
        ensure!(v.is_null() || seconds(v).is_some(), lang.timestamp());
        Ok(())
    }
    fn linear(&mut self, v: &V) -> Result<Conversation> {
        let lang = self.lang;
        let messages = if let Some(items) = v.as_array() {
            items
        } else {
            self.fields(v, &["title", "messages", "created_at", "updated_at"])?;
            ensure!(
                v["title"].is_null() || v["title"].is_string(),
                lang.title_type()
            );
            v["messages"].as_array().context(lang.expected_messages())?
        };
        ensure!((1..=20000).contains(&messages.len()), lang.message_count());
        self.date(&v["created_at"])?;
        self.date(&v["updated_at"])?;
        let mut map = json!({});
        for (i, m) in messages.iter().enumerate() {
            let no = i + 1;
            self.fields(m, &["role", "content", "timestamp", "model"])
                .with_context(|| lang.message(no))?;
            let role = m["role"].as_str().context(lang.role_required())?;
            ensure!(
                matches!(role, "user" | "assistant" | "system" | "tool" | "developer"),
                lang.unknown_role(no)
            );
            ensure!(m["content"].is_string(), lang.content_type(no));
            ensure!(
                m["model"].is_null() || (role == "assistant" && m["model"].is_string()),
                lang.assistant_model(no)
            );
            self.date(&m["timestamp"])
                .with_context(|| lang.message(no))?;
            let children = if no < messages.len() {
                vec![format!("m{}", no + 1)]
            } else {
                vec![]
            };
            map[format!("m{no}")] = json!({
                "parent": (i > 0).then(|| format!("m{i}")),
                "children": children,
                "message": {
                    "author": {"role": role},
                    "content": {"parts": [m["content"]]},
                    "create_time": m["timestamp"],
                    "metadata": {"model_slug": m["model"]}
                }
            });
        }
        self.convert(&json!({
            "mapping": map,
            "title": v["title"].as_str().unwrap_or("Conversation"),
            "current_node": format!("m{}", messages.len()),
            "create_time": v["created_at"],
            "update_time": v["updated_at"]
        }))
    }

    pub(super) fn decode(&mut self, v: &V, out: &mut Vec<Conversation>) -> Result<()> {
        let lang = self.lang;
        if v.get("role").is_some()
            || v.as_array()
                .is_some_and(|a| a.first().is_some_and(|m| m.get("role").is_some()))
        {
            ensure!(v.is_array(), lang.message_array());
            out.push(self.linear(v)?);
            return Ok(());
        }
        let items = v
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(std::slice::from_ref(v));
        ensure!(!items.is_empty(), lang.empty_array());
        for (i, item) in items.iter().enumerate() {
            ensure!(out.len() < 5000, lang.chat_limit());
            out.push(
                if item.get("mapping").is_some() {
                    self.convert(item)
                } else {
                    self.linear(item)
                }
                .with_context(|| format!("chat {}", i + 1))?,
            );
        }
        Ok(())
    }

    // Only an explicit signature enables parsing. Ordinary Markdown stays opaque.
    pub(super) fn transcript(&mut self, s: &str) -> Result<Conversation> {
        let lang = self.lang;
        let mut lines = s.split_inclusive('\n');
        let title = lines
            .next()
            .unwrap_or("")
            .trim_end()
            .strip_prefix("# ")
            .context(lang.expected_heading())?;
        let mut msgs = Vec::<V>::new();
        let mut body = String::new();
        let mut fence = None;
        for line in lines {
            let t = line.trim_end_matches(['\r', '\n']);
            let left = t.trim_start_matches(' ');
            if t.len() - left.len() <= 3 {
                let ch = left.chars().next().unwrap_or(' ');
                let n = left.chars().take_while(|c| *c == ch).count();
                if matches!(ch, '~' | '\x60') && n >= 3 {
                    match fence {
                        None => fence = Some((ch, n)),
                        Some((c, k)) if c == ch && n >= k && left[n..].trim().is_empty() => {
                            fence = None
                        }
                        _ => {}
                    }
                }
            }
            if fence.is_none()
                && matches!(
                    t,
                    "## Prompt:"
                        | "## Response:"
                        | "## user"
                        | "## assistant"
                        | "## system"
                        | "## tool"
                        | "## developer"
                )
            {
                if let Some(prev) = msgs.last_mut() {
                    prev["content"] = json!(std::mem::take(&mut body))
                } else {
                    ensure!(body.trim().is_empty(), lang.before_role());
                    body.clear()
                }
                let role = match t {
                    "## Prompt:" => "user",
                    "## Response:" => "assistant",
                    _ => &t[3..],
                };
                msgs.push(json!({"role":role}));
            } else {
                body.push_str(line)
            }
        }
        ensure!(fence.is_none(), lang.unclosed_fence());
        msgs.last_mut().context(lang.missing_headings())?["content"] = json!(body);
        self.linear(&json!({"messages":msgs,"title":title}))
    }
}
