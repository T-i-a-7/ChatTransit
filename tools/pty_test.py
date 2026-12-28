"""Run from the project root with pyte installed and a release binary."""

import os, pty, json, subprocess, termios, fcntl, struct, select, tempfile, shutil, pathlib, sys
import time
import pyte

binary = pathlib.Path(sys.argv[1]).resolve()
for width, height in [(110, 30), (80, 24), (72, 17), (40, 11), (35, 9), (30, 8)]:
    with tempfile.TemporaryDirectory() as tmp:
        for name in ["demo.zip", "generic.json", "roles.md"]:
            shutil.copy("fixtures/" + name, tmp)
        pathlib.Path(tmp, "z.json").write_text('{"messages":[],"messages":[]}')
        if width == 110:
            pathlib.Path(tmp, "exports").mkdir()
            pathlib.Path(tmp, ".private").mkdir()
            shutil.copy("fixtures/generic.json", pathlib.Path(tmp, ".test chat.json"))
        master, slave = pty.openpty()
        old = termios.tcgetattr(slave)
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
        runner = (
            [os.environ["CHATTRANSIT_TEST_EMULATOR"]]
            if "CHATTRANSIT_TEST_EMULATOR" in os.environ
            else []
        )
        env = dict(os.environ, TERM="xterm-256color")
        if width == 35:
            env["NO_COLOR"] = "1"
        else:
            env.pop("NO_COLOR", None)
        p = subprocess.Popen(
            runner + [binary],
            cwd=tmp,
            stdin=slave,
            stdout=slave,
            stderr=slave,
            env=env,
        )
        screen = pyte.Screen(width, height)
        stream = pyte.ByteStream(screen)
        received = bytearray()

        def send(keys=b""):
            if keys:
                os.write(master, keys)
            timeout = 1
            while select.select([master], [], [], timeout)[0]:
                data = os.read(master, 65536)
                received.extend(data)
                stream.feed(data)
                timeout = 0.09
            return "\n".join(l.rstrip() for l in screen.display).rstrip()

        def switch_pane(keys, title):
            deadline = time.monotonic() + 5
            display = send(keys)
            while title not in display and time.monotonic() < deadline:
                display = send()
            assert title in display, display

        first = send()
        if width >= 35:
            assert "ChatTransit" in first and "Open WebUI" in first, first
            assert "Browse exports" in first and "demo.zip" not in first, first
            assert tmp not in first and "generic.json" not in first
        if width < 35:
            assert "Minimum" in first, first
            assert "Minimum" in send(b"\x1b")
            send(b"\x03")
        elif width == 35:
            assert b"38;" not in received and b"48;" not in received
            switch_pane(b"m", "Text only")
            switch_pane(b"p", "Add export")
            switch_pane(b"roles.md\r", "Selected files")
            switch_pane(b"v", "Chats to export")
            switch_pane(b"q", "Quit ChatTransit?")
            switch_pane(b"\x1b", "Chats to export")
            switch_pane(b"q", "Quit ChatTransit?")
            send(b"y")
        elif width == 110:
            assert b"38;2;" in received and b"48;2;" in received
            assert "Source" in first and "Destination" in first and "Offline" not in first
            assert "Step 1 of 3" in first
            switch_pane(b"\x1b", "Quit ChatTransit?")
            switch_pane(b"\x1b", "Browse exports")
            switch_pane(b"b", "Show hidden files")
            visible = send(b"h")
            assert ".private" in visible and ".test chat.json" in visible
            switch_pane(b"h", "Show hidden files")
            assert ".test chat.json" not in "\n".join(screen.display)
            switch_pane(b"\x1b", "New conversion")
            switch_pane(b"'/tmp/quit mode.json' ", "Add export")
            switch_pane(b"\x1b", "New conversion")
            uri = pathlib.Path(tmp, ".test chat.json").as_uri().encode()
            switch_pane(b"\x1b[200~" + uri + b"\x1b[201~", "Add export")
            switch_pane(b"\r", "Selected files")
            assert ".test chat.json" in "\n".join(screen.display)
            switch_pane(b"\r", "Chats to export")
            switch_pane(b"\x1b", "Selected files")
            switch_pane(b"\x1b[3~", "No files yet")
            switch_pane(b"\x1b", "New conversion")
            switch_pane(b"\x1b[200~generic.json\x1b[201~", "generic.json")
            switch_pane(b"\r", "Selected files")
            switch_pane(b"\x1b[3~", "No files yet")
            switch_pane(b"\x1b", "Browse exports")
            switch_pane(b"\r", "demo.zip")
            switch_pane(b"\r", "Chats to export")
            switch_pane(b"\r", "Save as")
            switch_pane(b"\x15generic.json\r", "File exists")
            switch_pane(b"\x15converted.json\t", "Choose folder")
            switch_pane(b"\r", "No subfolders")
            switch_pane(b"\x1b", "Save as")
            assert "/exports/" not in "\n".join(screen.display)
            switch_pane(b"\t", "Choose folder")
            switch_pane(b"h", ".private")
            assert ".private" not in send(b"h")
            switch_pane(b"\r", "No subfolders")
            switch_pane(b" ", "exports/converted.json")
            assert not pathlib.Path(tmp, "exports", "converted.json").exists()
            switch_pane(b"\x17", "/exports/")
            send(b"renamed.json\r")
        elif width == 40:
            switch_pane(b"\r", "demo.zip")
            bad = send(b"\x1b[F v")
            print(bad)
            assert "duplicate" in bad, bad
            send(b"\x1b")
            send(b"\x03")
        else:
            switch_pane(b"\r", "demo.zip")
            review = send(b" \x1b[B \x1b[B v")
            print(review)
            assert "4 chat" in review and "Ciao" not in review
            assert "10 messages" in review and "2 branched" in review
            assert "Possible duplicates" in review
            switch_pane(b"a", "1 and 2")
            switch_pane(b"\x1b", "Chats to export")
            switch_pane(b"p", "Ciao")
            switch_pane(b"\x1b[B", "## User")
            switch_pane(b"\x1b[C", "È B")
            assert "È B" not in send(b"p")
            switch_pane(b"\r", "Save as")
            switch_pane(b"\x1b", "Chats to export")
            assert not pathlib.Path(tmp, "openwebui.json").exists()
            switch_pane(b"\r", "Save as")
            send(b"\r")
        assert p.wait(timeout=5) == 0
        if width == 110:
            assert len(json.loads(pathlib.Path(tmp, "exports", "renamed.json").read_text())) == 2
            assert pathlib.Path(tmp, "generic.json").read_bytes() == pathlib.Path("fixtures/generic.json").read_bytes()
        if width in (72, 80):
            saved = json.loads(pathlib.Path(tmp, "openwebui.json").read_text())
            assert len(saved) == 4
            assert saved[0]["chat"]["history"]["currentId"] == "a"
            assert saved[0]["chat"]["messages"][-1]["id"] == "a"
        assert termios.tcgetattr(slave) == old
        os.close(slave)
        os.close(master)
        print("PTY OK", width, height)
