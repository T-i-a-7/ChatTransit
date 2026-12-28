"""Run from the project root with pyte installed and a release binary."""

import os, pty, json, subprocess, termios, fcntl, struct, select, tempfile, shutil, pathlib, sys
import time
import pyte

binary = pathlib.Path(sys.argv[1]).resolve()
for width, height in [(72, 17), (40, 11), (30, 8)]:
    with tempfile.TemporaryDirectory() as tmp:
        for name in ["demo.zip", "generic.json", "roles.md"]:
            shutil.copy("fixtures/" + name, tmp)
        pathlib.Path(tmp, "z.json").write_text('{"messages":[],"messages":[]}')
        master, slave = pty.openpty()
        old = termios.tcgetattr(slave)
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))
        runner = (
            [os.environ["CHATTRANSIT_TEST_EMULATOR"]]
            if "CHATTRANSIT_TEST_EMULATOR" in os.environ
            else []
        )
        p = subprocess.Popen(
            runner + [binary],
            cwd=tmp,
            stdin=slave,
            stdout=slave,
            stderr=slave,
            env=dict(os.environ, TERM="xterm-256color"),
        )
        screen = pyte.Screen(width, height)
        stream = pyte.ByteStream(screen)

        def send(keys=b""):
            if keys:
                os.write(master, keys)
            timeout = 1
            while select.select([master], [], [], timeout)[0]:
                data = os.read(master, 65536)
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
        if width < 35:
            assert "Minimum" in first, first
            send(b"\x1b")
        elif width == 40:
            assert "ChatTransit" in first, first
            bad = send(b"\x1b[F v")
            print(bad)
            assert "duplicate" in bad, bad
            send(b"\x1b")
            send(b"\x03")
        else:
            assert "ChatTransit" in first, first
            review = send(b" \x1b[B \x1b[B v")
            print(review)
            assert "4 chat" in review and "Ciao" not in review
            assert "10 messages" in review and "2 branched" in review
            assert "Possible duplicates" in review
            switch_pane(b"a", "1 and 2")
            switch_pane(b"\x1b", "02  Review")
            switch_pane(b"p", "Ciao")
            switch_pane(b"\x1b[B", "## User")
            switch_pane(b"\x1b[C", "È B")
            assert "È B" not in send(b"p")
            switch_pane(b"\r", "03  Save")
            switch_pane(b"\x1b", "02  Review")
            assert not pathlib.Path(tmp, "openwebui.json").exists()
            switch_pane(b"\r", "03  Save")
            send(b"\r")
        assert p.wait(timeout=5) == 0
        if width == 72:
            saved = json.loads(pathlib.Path(tmp, "openwebui.json").read_text())
            assert len(saved) == 4
            assert saved[0]["chat"]["history"]["currentId"] == "a"
            assert saved[0]["chat"]["messages"][-1]["id"] == "a"
        assert termios.tcgetattr(slave) == old
        os.close(slave)
        os.close(master)
        print("PTY OK", width, height)
