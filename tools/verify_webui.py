"""Optional Open WebUI integration test. Use synthetic inputs in a disposable venv."""

import os, secrets, json, sys, pathlib
import tempfile

sandbox = tempfile.TemporaryDirectory()
here = pathlib.Path(sandbox.name)
(here / "data").mkdir()
for key in list(os.environ):
    if key.startswith(("DATABASE_", "REDIS_", "WEBUI_", "OPENAI_", "OLLAMA_")):
        del os.environ[key]
os.environ.update(
    HOME=str(here),
    DATA_DIR=str(here / "data"),
    OFFLINE_MODE="true",
    HF_HUB_OFFLINE="1",
    WEBUI_AUTH="False",
    WEBUI_SECRET_KEY=secrets.token_hex(32),
    ENABLE_VERSION_UPDATE_CHECK="false",
    ENABLE_OLLAMA_API="false",
    ENABLE_OPENAI_API="false",
    RAG_EMBEDDING_ENGINE="openai",
    DO_NOT_TRACK="true",
    ANONYMIZED_TELEMETRY="false",
)
from fastapi.testclient import TestClient
import importlib.util

os.environ["FRONTEND_BUILD_DIR"] = str(
    pathlib.Path(importlib.util.find_spec("open_webui").origin).parent / "frontend"
)
from open_webui.main import app

with TestClient(app) as c:
    r = c.post(
        "/api/v1/auths/signin", json=dict(email="admin@localhost.com", password="admin")
    )
    print("signin", r.status_code)
    r.raise_for_status()
    c.headers["Authorization"] = "Bearer " + r.json()["token"]
    chats = json.load(open(sys.argv[1]))
    r = c.post("/api/v1/chats/import", json={"chats": chats})
    print("import", r.status_code)
    r.raise_for_status()
    items = r.json()
    for original, x in zip(chats, items, strict=True):
        r = c.get("/api/v1/chats/" + x["id"])
        r.raise_for_status()
        d = r.json()
        for key in ("title", "created_at", "updated_at"):
            if key in original:
                assert original[key] == d[key], key
        h = d["chat"]["history"]
        o = original["chat"]["history"]
        assert h["currentId"] == o["currentId"]
        for k, m in o["messages"].items():
            if "timestamp" not in m:
                print("absent source timestamp ->", h["messages"][k].get("timestamp"))
            for field in ("role", "content", "parentId", "childrenIds", "timestamp", "model", "models"):
                if field not in m:
                    continue
                assert m.get(field) == h["messages"][k].get(field), field
    print("ROUNDTRIP OK", len(chats))
    ids = {item["id"] for item in items}
    repeated = c.post("/api/v1/chats/import", json={"chats": chats})
    repeated.raise_for_status()
    assert len(repeated.json()) == len(chats)
    assert not ids.intersection(x["id"] for x in repeated.json())
    print("REPEAT OK, separate copies", len(chats))
    url = "/api/v1/chats/" + items[0]["id"]
    obj = c.get(url).json()["chat"]
    history = obj["history"]
    assert history["currentId"] == "a"
    history["currentId"] = "b"
    obj["messages"] = [history["messages"][i] for i in ["u", "b"]]
    changed = c.post(url, json={"chat": obj})
    changed.raise_for_status()
    after = c.get(url).json()["chat"]["history"]
    assert after["currentId"] == "b"
    assert after["messages"]["u"]["childrenIds"] == ["a", "b"]
    assert after["messages"]["b"]["content"] == "È B"
    print("SWITCH OK a -> b")
