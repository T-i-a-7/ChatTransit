import os, sys, time, pathlib, threading, json, tempfile, subprocess, shutil, copy
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from selenium import webdriver
from selenium.webdriver.firefox.service import Service
from selenium.webdriver.common.by import By

root = pathlib.Path.cwd()
assert (root / "fixtures/branches.json").exists()
received = []
os.environ.update(NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost")


class Stub(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(
            b'{"object":"list","data":[{"id":"chatgpt","object":"model","owned_by":"local","created":1}]}'
        )

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        received.append(body.get("messages", []))
        stream = body.get("stream")
        self.send_response(200)
        self.send_header(
            "Content-Type", "text/event-stream" if stream else "application/json"
        )
        self.end_headers()
        for i in range(2 if stream else 1):
            chunk = dict(
                id="test",
                object="chat.completion.chunk" if stream else "chat.completion",
                created=int(time.time()),
                model="chatgpt",
                choices=[
                    dict(
                        index=0,
                        finish_reason="stop" if i or not stream else None,
                        **{
                            ("delta" if stream else "message"): {}
                            if i
                            else dict(role="assistant", content="STUB_OK")
                        },
                    )
                ],
            )
            self.wfile.write(
                (("data: " if stream else "") + json.dumps(chunk) + "\n\n").encode()
            )
        if stream:
            self.wfile.write(b"data: [DONE]\n\n")


server = ThreadingHTTPServer(("127.0.0.1", 18432), Stub)
threading.Thread(target=server.serve_forever, daemon=True).start()


def browser():
    o = webdriver.FirefoxOptions()
    o.page_load_strategy = "eager"
    o.add_argument("-headless")
    o.binary_location = os.environ["FIREFOX"]
    for k, v in {
        "network.proxy.type": 1,
        "network.proxy.http": "127.0.0.1",
        "network.proxy.http_port": 1,
        "network.proxy.ssl": "127.0.0.1",
        "network.proxy.ssl_port": 1,
        "network.proxy.no_proxies_on": "localhost,127.0.0.1",
        "browser.shell.checkDefaultBrowser": False,
        "intl.accept_languages": "en-US",
        "app.update.enabled": False,
    }.items():
        o.set_preference(k, v)
    return webdriver.Firefox(
        options=o, service=Service(os.environ["GECKODRIVER"], log_output=os.devnull)
    )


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
    ENABLE_OPENAI_API="true",
    OPENAI_API_BASE_URL="http://127.0.0.1:18432/v1",
    OPENAI_API_KEY="synthetic",
    OPENAI_API_BASE_URLS="http://127.0.0.1:18432/v1",
    OPENAI_API_KEYS="synthetic",
    CORS_ALLOW_ORIGIN="http://127.0.0.1:18431",
    DEFAULT_MODELS="chatgpt",
    RAG_EMBEDDING_ENGINE="openai",
    DO_NOT_TRACK="true",
    ANONYMIZED_TELEMETRY="false",
)

import importlib.util

os.environ["FRONTEND_BUILD_DIR"] = str(
    pathlib.Path(importlib.util.find_spec("open_webui").origin).parent / "frontend"
)
from open_webui.main import app
import uvicorn, sqlite3
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.support.ui import WebDriverWait
from urllib.request import urlopen
from selenium.common.exceptions import StaleElementReferenceException

mode = sys.argv[1]
binpath = pathlib.Path(sys.argv[2]).resolve()
src = root / "fixtures/branches.json"
output = here / "result.json"
prefix = []
if mode == "D":
    # A previous exchange and a second fork outside the selected path.
    prefix = ["First question", "First answer"]
    conversation = json.loads(src.read_text())[0]
    nodes = conversation["mapping"]
    for key, role, content, parent, children in [
        ("start", "user", prefix[0], "root", ["first", "unused"]),
        ("first", "assistant", prefix[1], "start", ["u"]),
        ("unused", "assistant", "OTHER_PATH", "start", []),
    ]:
        node = copy.deepcopy(nodes["u" if role == "user" else "a"])
        node.update(id=key, parent=parent, children=children)
        node["message"].update(id=key)
        node["message"]["content"]["parts"] = [content]
        nodes[key] = node
    nodes["root"]["children"] = ["start"]
    nodes["u"]["parent"] = "first"
    source = here / "nested.json"
    source.write_text(json.dumps(conversation))
    subprocess.run([binpath, "-o", output, source], check=True)
elif mode == "A":
    output = src
elif mode == "B":
    subprocess.run([binpath, "-o", output, src], check=True)
elif mode == "C":
    subprocess.run(
        [
            binpath,
            "-o",
            output,
            "fixtures/demo.zip",
            "fixtures/roles.md",
            "fixtures/sample.jsonl",
        ],
        check=True,
    )
else:
    raise ValueError(mode)
svc = uvicorn.Server(
    uvicorn.Config(app, host="127.0.0.1", port=18431, log_level="warning")
)
threading.Thread(target=svc.run, daemon=True).start()
for i in range(120):
    if svc.started:
        break
    time.sleep(0.5)
assert svc.started
d = browser()


def until(f):
    return WebDriverWait(
        d, 18, ignored_exceptions=(StaleElementReferenceException,)
    ).until(lambda _: f())


def css(s):
    return d.find_element(By.CSS_SELECTOR, s)


def text():
    return css("body").text


def key(k):
    ActionChains(d).send_keys(k).perform()
    time.sleep(0.7)


def button(label):
    return css('button[aria-label="' + label + '"]')


def click(label):
    until(
        lambda: next(
            (
                e
                for e in d.find_elements(
                    By.XPATH, "//*[normalize-space(text())='" + label + "']"
                )
                if e.is_displayed()
            ),
            None,
        )
    ).click()
    time.sleep(0.8)


def stored():
    with sqlite3.connect(here / "data/webui.db") as conn:
        return [json.loads(row[0]) for row in conn.execute("SELECT chat FROM chat")]


def active():
    time.sleep(1)
    visible = [c for c in ("RED", "BLUE") if "BRANCH_" + c in text()]
    print("visible", visible, flush=True)
    assert len(visible) == 1
    return visible[0]


def switch(target):
    label = "Next message" if target == "BLUE" else "Previous message"
    buttons = d.find_elements(By.CSS_SELECTOR, f'button[aria-label="{label}"]')
    [b for b in buttons if b.is_displayed()][-1].click()
    until(lambda: "BRANCH_" + target in text())
    assert active() == target


def send(target):
    marker = "QA_" + mode + "_" + target
    el = css("#chat-input")
    el.click()
    el.send_keys(marker)
    el.send_keys(Keys.ENTER)
    until(lambda: "STUB_OK" in text())
    time.sleep(1)
    calls = [m for m in received if m and m[-1].get("content") == marker]
    assert len(calls) == 1
    ctx = [m["content"] for m in calls[0]]
    print("PRIMARY", ctx, flush=True)
    assert ctx == prefix + ["Ciao", "BRANCH_" + target, marker]


try:
    d.set_window_size(1500, 960)
    d.get("http://127.0.0.1:18431/")
    until(lambda: "What's New" in text())
    key(Keys.ESCAPE)
    assert not stored()
    button("User menu").click()
    time.sleep(0.5)
    click("Settings")
    click("Data Controls")
    css("#chat-import-input").send_keys(str(output))
    count = 5 if mode == "C" else 1
    until(lambda: len(stored()) == count)
    time.sleep(2)
    key(Keys.ESCAPE)
    print("IMPORTED", mode, len(stored()), [v["title"] for v in stored()], flush=True)
    if mode == "C":
        assert sorted(v["title"] for v in stored()) == sorted(
            v["title"] for v in json.load(open(output))
        )
    else:
        with sqlite3.connect(here / "data/webui.db") as conn:
            cid, active_id = conn.execute(
                "SELECT id,current_message_id FROM chat"
            ).fetchone()
            parents = {
                k[len(cid) + 1 :]: v
                for k, v in conn.execute("SELECT id,parent_id FROM chat_message")
            }
            print("IMPORTED GRAPH", active_id, parents, flush=True)
            expected = {"u": None, "a": "u", "b": "u"}
            if mode == "D":
                expected.update(start=None, first="start", unused="start", u="first")
            assert active_id == "a" and parents == expected
        if any(
            e.is_displayed()
            for e in d.find_elements(
                By.CSS_SELECTOR, 'button[aria-label="Open Sidebar"]'
            )
        ):
            button("Open Sidebar").click()
            time.sleep(1)
        click("Transit QA")
        until(lambda: "BRANCH_" in text())
        initial = active()
        assert initial == "RED"
        target = "BLUE" if initial == "RED" else "RED"
        switch(target)
        d.refresh()
        until(lambda: "BRANCH_" in text())
        time.sleep(1)
        key(Keys.ESCAPE)
        after = active()
        print("RELOAD", initial, target, after, flush=True)
        if after != target:
            switch(target)
        send(target)
        switch(initial)
        send(initial)
        print("AUXILIARY", len(received) - 2)
    print("PASS", mode, flush=True)
finally:
    d.quit()
    svc.should_exit = True
    server.shutdown()
