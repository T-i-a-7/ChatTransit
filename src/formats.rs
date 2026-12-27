use super::*;
impl Session {
    // Linear JSON is deliberately strict. A tree must never be mistaken for a list.
    fn fields(&self, v: &V, keys: &[&str]) -> Result<()> {
        for key in v.as_object().context(messages::EXPECTED_OBJECT)?.keys() {
            ensure!(keys.contains(&key.as_str()), messages::unknown_field(key));
        }
        Ok(())
    }
    fn date(&self, v: &V) -> Result<()> {
        ensure!(v.is_null() || seconds(v).is_some(), messages::TIMESTAMP);
        Ok(())
    }
    fn linear(&mut self, v: &V) -> Result<Conversation> {
        let messages = if let Some(items) = v.as_array() {
            items
        } else {
            self.fields(v, &["title", "messages", "created_at", "updated_at"])?;
            ensure!(
                v["title"].is_null() || v["title"].is_string(),
                messages::TITLE_TYPE
            );
            v["messages"]
                .as_array()
                .context(messages::EXPECTED_MESSAGES)?
        };
        ensure!(
            (1..=20000).contains(&messages.len()),
            messages::MESSAGE_COUNT
        );
        self.date(&v["created_at"])?;
        self.date(&v["updated_at"])?;
        let mut map = json!({});
        for (i, m) in messages.iter().enumerate() {
            let no = i + 1;
            self.fields(m, &["role", "content", "timestamp", "model"])
                .with_context(|| messages::message(no))?;
            let role = m["role"].as_str().context(messages::ROLE_REQUIRED)?;
            ensure!(
                matches!(role, "user" | "assistant" | "system" | "tool" | "developer"),
                messages::unknown_role(no)
            );
            ensure!(m["content"].is_string(), messages::content_type(no));
            ensure!(
                m["model"].is_null() || (role == "assistant" && m["model"].is_string()),
                messages::assistant_model(no)
            );
            self.date(&m["timestamp"])
                .with_context(|| messages::message(no))?;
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

    // Native v1 uses array order for siblings. Build child lists only after
    // indexing all IDs so a child may precede its parent.
    fn native(&mut self, v: &V) -> Result<Conversation> {
        self.fields(
            v,
            &[
                "format",
                "version",
                "title",
                "active",
                "messages",
                "created_at",
                "updated_at",
            ],
        )?;
        ensure!(
            v["format"] == "chattransit" && v["version"] == 1,
            messages::NATIVE_VERSION
        );
        ensure!(
            v["title"].is_null() || v["title"].is_string(),
            messages::TITLE_TYPE
        );
        let messages = v["messages"]
            .as_array()
            .context(messages::EXPECTED_MESSAGES)?;
        ensure!(
            (1..=20000).contains(&messages.len()),
            messages::MESSAGE_COUNT
        );
        let mut nodes = serde_json::Map::new();
        for m in messages {
            self.fields(
                m,
                &["id", "parent", "role", "content", "timestamp", "model"],
            )?;
            let id = m["id"].as_str().context(messages::INVALID_ID)?;
            ensure!(!nodes.contains_key(id), messages::INVALID_ID);
            ensure!(
                m.get("parent")
                    .is_some_and(|p| p.is_null() || p.is_string()),
                messages::RELATIONSHIP
            );
            ensure!(m["content"].is_string(), messages::content_type(id));
            ensure!(
                m["model"].is_null() || (m["role"] == "assistant" && m["model"].is_string()),
                messages::assistant_model(id)
            );
            nodes.insert(
                id.into(),
                json!({
                    "parent":m["parent"], "children":[],
                    "message":{"author":{"role":m["role"]},"content":{"parts":[m["content"]]},
                        "create_time":m["timestamp"],"metadata":{"model_slug":m["model"]}}
                }),
            );
        }
        let active = v["active"].as_str().context(messages::RELATIONSHIP)?;
        ensure!(nodes.contains_key(active), messages::RELATIONSHIP);
        let mut roots = vec![];
        for m in messages {
            if let Some(parent) = m["parent"].as_str() {
                let p = nodes.get_mut(parent).context(messages::RELATIONSHIP)?;
                p["children"]
                    .as_array_mut()
                    .context(messages::RELATIONSHIP)?
                    .push(m["id"].clone());
            } else {
                roots.push(m["id"].clone());
            }
        }
        // Some providers branch before the first visible turn.
        if roots.len() > 1 {
            let root = (0..=nodes.len())
                .map(|n| format!("root-{n}"))
                .find(|key| !nodes.contains_key(key))
                .context(messages::INVALID_ID)?;
            for id in &roots {
                nodes
                    .get_mut(id.as_str().context(messages::INVALID_ID)?)
                    .context(messages::INVALID_ID)?["parent"] = json!(root);
            }
            nodes.insert(root, json!({"parent":null,"children":roots,"message":null}));
        }
        self.convert(&json!({"mapping":nodes,"current_node":active,
            "title":v["title"].as_str().unwrap_or("Conversation"),
            "create_time":v["created_at"],"update_time":v["updated_at"]}))
    }

    pub(super) fn decode(&mut self, v: &V, out: &mut Vec<Conversation>) -> Result<()> {
        if v.get("role").is_some()
            || v.as_array()
                .is_some_and(|a| a.first().is_some_and(|m| m.get("role").is_some()))
        {
            ensure!(v.is_array(), messages::MESSAGE_ARRAY);
            out.push(self.linear(v)?);
            return Ok(());
        }
        let items = v
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(std::slice::from_ref(v));
        ensure!(!items.is_empty(), messages::EMPTY_ARRAY);
        for (i, item) in items.iter().enumerate() {
            ensure!(out.len() < 5000, messages::CHAT_LIMIT);
            out.push(
                if item["format"] == "chattransit" {
                    self.native(item)
                } else if item.get("mapping").is_some() {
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
        let mut lines = s.split_inclusive('\n');
        let title = lines
            .next()
            .unwrap_or("")
            .trim_end()
            .strip_prefix("# ")
            .context(messages::EXPECTED_HEADING)?;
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
                    ensure!(body.trim().is_empty(), messages::BEFORE_ROLE);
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
        ensure!(fence.is_none(), messages::UNCLOSED_FENCE);
        msgs.last_mut().context(messages::MISSING_HEADINGS)?["content"] = json!(body);
        self.linear(&json!({"messages":msgs,"title":title}))
    }
}
