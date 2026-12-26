use super::*;

// Linear JSON is deliberately strict. A tree must never be mistaken for a list.
fn fields(v: &V, keys: &[&str]) -> Result<()> {
    for key in v
        .as_object()
        .context(tr!("expected a JSON object", "atteso oggetto JSON"))?
        .keys()
    {
        ensure!(
            keys.contains(&key.as_str()),
            both!(
                format,
                "unknown field {key:?}, see README",
                "campo non previsto {key:?}, vedi README"
            )
        );
    }
    Ok(())
}
fn date(v: &V) -> Result<()> {
    ensure!(
        v.is_null() || seconds(v).is_some(),
        tr!(
            "invalid timestamp, use Unix seconds",
            "timestamp non valido, servono secondi Unix"
        )
    );
    Ok(())
}
fn linear(v: &V) -> Result<V> {
    let messages = if v.is_array() {
        v.as_array().unwrap()
    } else {
        fields(v, &["title", "messages", "created_at", "updated_at"])?;
        ensure!(
            v["title"].is_null() || v["title"].is_string(),
            tr!("title must be text", "titolo non testuale")
        );
        v["messages"].as_array().context(tr!(
            "expected messages or ChatGPT mapping",
            "atteso messages oppure mapping ChatGPT"
        ))?
    };
    ensure!(
        (1..=20000).contains(&messages.len()),
        tr!(
            "expected 1 to 20000 messages",
            "servono da 1 a 20000 messaggi"
        )
    );
    date(&v["created_at"])?;
    date(&v["updated_at"])?;
    let mut map = json!({});
    for (i, m) in messages.iter().enumerate() {
        let no = i + 1;
        fields(m, &["role", "content", "timestamp", "model"])
            .with_context(|| both!(format, "message {no}", "messaggio {no}"))?;
        let role = m["role"]
            .as_str()
            .context(tr!("missing role", "role mancante"))?;
        ensure!(
            matches!(role, "user" | "assistant" | "system" | "tool" | "developer"),
            both!(
                format,
                "message {no}, unknown role",
                "messaggio {no}, role sconosciuto"
            )
        );
        ensure!(
            m["content"].is_string(),
            both!(
                format,
                "message {no}, content must be text",
                "messaggio {no}, content deve essere testo"
            )
        );
        ensure!(
            m["model"].is_null() || (role == "assistant" && m["model"].is_string()),
            both!(
                format,
                "message {no}, model only allowed for assistant",
                "messaggio {no}, model ammesso solo per assistant"
            )
        );
        date(&m["timestamp"]).with_context(|| both!(format, "message {no}", "messaggio {no}"))?;
        let children = if no < messages.len() {
            vec![format!("m{}", no + 1)]
        } else {
            vec![]
        };
        map[format!("m{no}")] = json!({"parent":(i>0).then(||format!("m{i}")),"children":children,"message":{"author":{"role":role},"content":{"parts":[m["content"]]},"create_time":m["timestamp"],"metadata":{"model_slug":m["model"]}}});
    }
    convert(
        &json!({"mapping":map,"title":v["title"].as_str().unwrap_or("Conversation"),"current_node":format!("m{}",messages.len()),"create_time":v["created_at"],"update_time":v["updated_at"]}),
    )
}
pub(super) fn decode(v: &V, out: &mut Vec<V>) -> Result<()> {
    if v.get("role").is_some()
        || v.as_array()
            .is_some_and(|a| a.first().is_some_and(|m| m.get("role").is_some()))
    {
        ensure!(
            v.is_array(),
            tr!(
                "use a message array [{{...}}]",
                "usa un array di messaggi [{{...}}]"
            )
        );
        out.push(linear(v)?);
        return Ok(());
    }
    let items = v
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(std::slice::from_ref(v));
    ensure!(!items.is_empty(), tr!("empty array", "array vuoto"));
    for (i, item) in items.iter().enumerate() {
        ensure!(
            out.len() < 5000,
            tr!("more than 5000 chats", "oltre 5000 chat")
        );
        out.push(
            if item.get("mapping").is_some() {
                convert(item)
            } else {
                linear(item)
            }
            .with_context(|| format!("chat {}", i + 1))?,
        );
    }
    Ok(())
}

// Only an explicit signature enables parsing. Ordinary Markdown stays opaque.
pub(super) fn transcript(s: &str) -> Result<V> {
    let mut lines = s.split_inclusive('\n');
    let title = lines
        .next()
        .unwrap_or("")
        .trim_end()
        .strip_prefix("# ")
        .context(tr!(
            "expected # Title on first line",
            "prima riga richiesta # Titolo"
        ))?;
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
                ensure!(
                    body.trim().is_empty(),
                    tr!("text before first role", "testo prima del primo ruolo")
                );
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
    ensure!(
        fence.is_none(),
        tr!("unclosed code block", "blocco di codice non chiuso")
    );
    msgs.last_mut().context(tr!(
        "missing ## user or ## assistant headings",
        "mancano le intestazioni ## user o ## assistant"
    ))?["content"] = json!(body);
    linear(&json!({"messages":msgs,"title":title}))
}
