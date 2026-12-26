use super::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};
pub(super) fn seconds(x: &V) -> Option<u64> {
    x.as_f64()
        .filter(|n| (0.0..=253402300799.).contains(n))
        .map(|n| n as u64)
}
impl Session {
    pub(super) fn convert(&mut self, c: &V) -> Result<Conversation> {
        let lang = self.lang;
        let map = c["mapping"].as_object().context(lang.missing_mapping())?;
        ensure!(map.len() <= 20000, lang.node_limit());
        for d in [&c["create_time"], &c["update_time"]] {
            ensure!(d.is_null() || seconds(d).is_some(), lang.invalid_date());
        }
        let mut nodes = BTreeMap::new();
        if c["create_time"].is_null() {
            self.note(lang.missing_date().into())
        }
        ensure!(
            c["title"].is_null() || c["title"].is_string(),
            lang.invalid_title()
        );
        let mut models = BTreeSet::new();
        let mut omitted = 0;
        for (id, n) in map {
            ensure!(
                !id.is_empty() && !["__proto__", "constructor", "prototype"].contains(&id.as_str()),
                lang.invalid_id()
            );
            ensure!(
                id.len() <= 256 && n.get("message").is_some(),
                lang.incomplete_node()
            );
            let m = &n["message"];
            if m.is_null() {
                continue;
            }
            let role = m["author"]["role"].as_str().context(lang.missing_role())?;
            ensure!(
                role.len() <= 64 && !role.trim().is_empty(),
                lang.invalid_role()
            );
            ensure!(
                m["create_time"].is_null() || seconds(&m["create_time"]).is_some(),
                lang.invalid_message_date()
            );
            let body = &m["content"];
            let parts = body["parts"].as_array();
            let texts: Vec<_> = parts
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().or_else(|| v["text"].as_str()))
                .collect();
            if !texts.is_empty() && body["text"].as_str().is_some_and(|s| !s.is_empty()) {
                self.note(lang.prefer_parts(id))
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
            ensure!(!content.contains('\0'), lang.nul_text());
            let mut msg = Message {
                id: id.clone(),
                role: role.to_owned(),
                content,
                done: true,
                children_ids: vec![],
                parent_id: None,
                timestamp: seconds(&m["create_time"]),
                model: None,
                models: None,
                original_role: None,
            };
            if role == "assistant" {
                let model = m["metadata"]["model_slug"].as_str().unwrap_or("chatgpt");
                ensure!(
                    model.len() <= 128 && (models.len() < 64 || models.contains(model)),
                    lang.model_limit()
                );
                models.insert(model);
                msg.model = Some(model.to_owned());
            } else if role != "user" {
                msg.role = "assistant".into();
                msg.original_role = Some(role.to_owned());
                msg.content = format!("[{role}]\n{}", msg.content);
                msg.model = Some("chatgpt".into());
                self.note(lang.labelled_role(role))
            }
            nodes.insert(id.clone(), msg);
        }
        ensure!(!nodes.is_empty(), lang.no_messages());
        if omitted > 0 {
            self.note(lang.omitted_content(omitted))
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
        ensure!(stack.len() == 1, lang.single_root());
        let mut seen = HashSet::new();
        let mut last = None;
        let mut active = None;
        while let Some((id, mut parent)) = stack.pop() {
            ensure!(seen.insert(id), lang.cycle());
            let n = map.get(id).context(lang.relationship())?;
            if let Some(msg) = nodes.get_mut(id) {
                msg.parent_id = parent.map(str::to_owned);
                if msg.role == "user" {
                    msg.models = Some([models.first().context(lang.no_messages())?.to_string()]);
                }
                if let Some(p) = parent {
                    nodes
                        .get_mut(p)
                        .context(lang.relationship())?
                        .children_ids
                        .push(id.to_owned());
                }
                parent = Some(id);
                last = parent;
            }
            if c["current_node"] == id {
                active = parent
            }
            for child in n["children"]
                .as_array()
                .context(lang.missing_children())?
                .iter()
                .rev()
            {
                let k = child.as_str().context(lang.invalid_child())?;
                ensure!(
                    map.get(k).is_some_and(|x| x["parent"] == id),
                    lang.relationship()
                );
                stack.push((k, parent))
            }
        }
        ensure!(seen.len() == map.len(), lang.disconnected());
        if active.is_none() {
            self.note(lang.fallback_branch().into())
        }
        let current = active.or(last).context(lang.no_messages())?;
        let mut path = vec![];
        let mut key = Some(current);
        while let Some(k) = key {
            let msg = nodes.get(k).context(lang.relationship())?;
            path.push(msg.clone());
            key = msg.parent_id.as_deref()
        }
        path.reverse();
        let title = c["title"].as_str().unwrap_or("ChatGPT");
        ensure!(!title.contains('\0'), lang.nul_title());
        let created_at = seconds(&c["create_time"]);
        Ok(Conversation {
            title: title.into(),
            created_at,
            updated_at: seconds(&c["update_time"]),
            chat: Chat {
                title: title.into(),
                timestamp: created_at.map(|t| t * 1000),
                history: History {
                    messages: nodes,
                    current_id: current.into(),
                },
                models: models.into_iter().map(str::to_owned).collect(),
                params: BTreeMap::new(),
                messages: path,
            },
        })
    }
}
