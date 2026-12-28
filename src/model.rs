//! Open WebUI import schema. Field order preserves the previous JSON encoding.
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize)]
pub struct Conversation {
    pub chat: Chat,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<u64>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct Chat {
    pub history: History,
    /// Only the path ending at the active message.
    pub messages: Vec<Message>,
    pub models: BTreeSet<String>,
    pub params: BTreeMap<String, serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub current_id: String,
    pub messages: BTreeMap<String, Message>,
}

impl History {
    // A warning only. Ignore export-specific IDs, dates, titles and selection.
    pub(crate) fn content_key(&self) -> u64 {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut state = DefaultHasher::new();
        let mut stack: Vec<_> = self
            .messages
            .values()
            .filter(|m| m.parent_id.is_none())
            .collect();
        while let Some(m) = stack.pop() {
            (&m.role, &m.original_role, &m.content, m.children_ids.len()).hash(&mut state);
            stack.extend(m.children_ids.iter().rev().map(|id| &self.messages[id]));
        }
        state.finish()
    }

    pub fn leaves(&self) -> usize {
        self.messages
            .values()
            .filter(|m| m.children_ids.is_empty())
            .count()
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub children_ids: Vec<String>,
    pub content: String,
    pub done: bool,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<[String; 1]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_role: Option<String>,
    pub parent_id: Option<String>,
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,
}
