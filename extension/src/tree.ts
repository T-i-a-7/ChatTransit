export type Message = {
  id: string;
  parentId: string | null;
  childrenIds: string[];
  role: string;
  originalRole?: string;
  content: string;
  model?: string;
  timestamp?: number;
};
export type Chat = {
  title: string;
  created_at?: number;
  updated_at?: number;
  chat: { history: { currentId: string; messages: Record<string, Message> } };
};
export type Report = { chats: Chat[]; warnings: string[] };
export type Scope = "all" | "active" | "branches" | "messages";
export type Graph = ReturnType<typeof graph>;

export function graph(c: Chat) {
  const map = new Map(Object.entries(c.chat.history.messages));
  const stack = [...map.values()]
    .filter((m) => m.parentId === null)
    .reverse()
    .map((m) => ({ m, depth: 0 }));
  const rows = [];
  while (stack.length) {
    const row = stack.pop()!;
    rows.push(row);
    const ids = row.m.childrenIds;
    for (let i = ids.length - 1; i >= 0; i--)
      stack.push({
        m: map.get(ids[i])!,
        depth: row.depth + (ids.length > 1 ? 1 : 0),
      });
  }
  return {
    map,
    rows,
    leaves: rows.filter((r) => !r.m.childrenIds.length).map((r) => r.m),
  };
}

export function path(g: Graph, id: string) {
  const result: Message[] = [];
  let m = g.map.get(id);
  while (m) {
    result.push(m);
    m = m.parentId ? g.map.get(m.parentId) : undefined;
  }
  return result.reverse();
}

export function select(
  g: Graph,
  scope: Scope,
  active: string,
  checked: string[],
) {
  if (scope === "all") return g.rows.map((r) => r.m);
  if (scope === "active") return path(g, active);
  const ids = new Set<string>();
  for (const id of checked) {
    let m = g.map.get(id);
    while (m && !ids.has(m.id)) {
      ids.add(m.id);
      m =
        scope === "messages" || !m.parentId ? undefined : g.map.get(m.parentId);
    }
  }
  return g.rows.filter((r) => ids.has(r.m.id)).map((r) => r.m);
}

export function body(m: Message) {
  const prefix = "[" + m.originalRole + "]\n";
  return m.originalRole && m.content.startsWith(prefix)
    ? m.content.slice(prefix.length)
    : m.content;
}

// Never retain parent references to an excluded message.
export function native(
  c: Chat,
  messages: Message[],
  active: string,
  essential: boolean,
) {
  const ids = new Map(messages.map((m, i) => [m.id, "m" + (i + 1)]));
  return {
    format: "chattransit",
    version: 1,
    active: ids.get(active) ?? ids.get(messages.at(-1)?.id ?? ""),
    ...(!essential && {
      title: c.title,
      created_at: c.created_at,
      updated_at: c.updated_at,
    }),
    messages: messages.map((m) => ({
      id: ids.get(m.id),
      parent: ids.get(m.parentId ?? "") ?? null,
      role: m.originalRole ?? m.role,
      content: body(m),
      ...(!essential && {
        timestamp: m.timestamp,
        model: m.originalRole ? undefined : m.model,
      }),
    })),
  };
}
export type Native = ReturnType<typeof native>;
