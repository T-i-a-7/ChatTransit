"""Offline installer tests. Run in a disposable HOME with a local release mirror."""
import io
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


def run(*args, **kwargs):
    return subprocess.run(args, check=True, capture_output=True, **kwargs)


def script(path, body):
    path.write_text("#!/bin/sh\nset -eu\n" + body)
    path.chmod(0o755)


class Installer(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.home = root / "home with spaces"
        self.home.mkdir()
        self.bin = self.home / ".local/bin/ctransit"
        self.fake = root / "commands"
        self.fake.mkdir()
        self.mirror = root / "releases"
        self.mirror.mkdir()
        self.env = dict(os.environ, HOME=str(self.home), MIRROR=str(self.mirror),
                        PATH=f"{self.fake}:/usr/bin:/bin", MACHINE="x86_64")
        script(self.fake / "uname", 'case $1 in -m) echo "$MACHINE";; -s) echo "${SYSTEM-Linux}";; esac')
        script(self.fake / "curl", """
while [ "$1" != --output ]; do shift; done
case "$3" in https://github.com/T-i-a-7/ChatTransit/releases/*) ;; *) exit 2;; esac
cp "$MIRROR/${3#*/releases/}" "$2"
""")
        self.installer = root / "install.sh"
        self.key = root / "private.pem"
        run("openssl", "genpkey", "-algorithm", "EC", "-pkeyopt",
            "ec_paramgen_curve:prime256v1", "-out", self.key)
        pub = run("openssl", "pkey", "-in", self.key, "-pubout").stdout.decode()
        text = (ROOT / "install.sh").read_text()
        start = text.index("\n", text.index("cat <<'PUBLIC_KEY'")) + 1
        self.installer.write_text(text[:start] + pub + text[text.index("PUBLIC_KEY\n}", start):])

    def release(self, version, reported=None):
        folder = self.mirror / "download" / ("v" + version)
        folder.mkdir(parents=True)
        for arch in ["x86_64", "aarch64"]:
            name = f"ctransit-{version}-linux-{arch}"
            data = f'#!/bin/sh\necho "ChatTransit {reported or version}"\n# {arch}\n'.encode()
            with tarfile.open(folder / (name + ".tar.gz"), "w:gz") as archive:
                item = tarfile.TarInfo(name + "/ctransit")
                item.size = len(data)
                archive.addfile(item, io.BytesIO(data))
        sums = run("sha256sum", *sorted(p.name for p in folder.iterdir()), cwd=folder).stdout
        (folder / "SHA256SUMS").write_bytes(sums)
        run("openssl", "dgst", "-sha256", "-sign", self.key, "-out",
            folder / "SHA256SUMS.sig", folder / "SHA256SUMS")
        latest = self.mirror / "latest/download"
        latest.parent.mkdir(exist_ok=True)
        latest.unlink(missing_ok=True)
        latest.symlink_to(folder)
        return folder

    def execute(self, *args, success=True, pipe=False):
        result = subprocess.run(["sh", *([] if pipe else [self.installer]), *args],
            env=self.env, cwd=self.home, capture_output=True,
            input=self.installer.read_bytes() if pipe else b"")
        self.assertEqual(result.returncode == 0, success, result)
        return result.stdout

    def test_release_signing(self):
        project = self.installer.parent
        tools = project / "tools"
        tools.mkdir()
        signer = tools / "sign-release.sh"
        shutil.copy(ROOT / "tools/sign-release.sh", signer)
        (project / "Cargo.toml").write_text('version = "1.2.0"\n')
        dist = project / "dist"
        dist.mkdir()
        for kind in ("linux-x86_64", "linux-aarch64", "src"):
            asset = f"ctransit-1.2.0-{kind}"
            (dist / (asset + ".tar.gz")).write_text(kind)
            (dist / (asset + ".sha256")).write_bytes(
                run("sha256sum", asset + ".tar.gz", cwd=dist).stdout)

        def sign(*args, success=True):
            result = subprocess.run(["sh", signer, *args], env=self.env, cwd=self.home,
                                    capture_output=True, stdin=subprocess.DEVNULL)
            self.assertEqual(result.returncode == 0, success, result)

        sign(success=False)
        sign(self.key)
        key = self.home / ".config/chattransit/keys/release-private.pem"
        key.parent.mkdir(parents=True)
        shutil.copy(self.key, key)
        signature = dist / "SHA256SUMS.sig"
        signature.unlink()
        sign("--draft")
        pub = run("openssl", "pkey", "-in", self.key, "-pubout").stdout
        (dist / "test.pub").write_bytes(pub)
        run("openssl", "dgst", "-sha256", "-verify", "test.pub", "-signature",
            signature, "SHA256SUMS", cwd=dist)
        signature.unlink()
        (dist / "ctransit-1.2.0-src.tar.gz").write_text("changed")
        sign("--draft", success=False)
        self.assertFalse(signature.exists())

    def test_lifecycle(self):
        self.release("1.2.0")
        log = self.execute(pipe=True)
        for label in (b"PATH", b"1/3", b"Signature verified", b"2/3", b"checksum verified",
                      b"3/3", b"Ready", b"ctransit --help"):
            self.assertIn(label, log)
        self.assertNotIn(b"\x1b", log)
        self.env["PATH"] = str(self.bin.parent) + ":" + self.env["PATH"]
        self.assertIn(b"Already installed", self.execute())
        update = self.execute("--update")
        self.assertIn(b"up to date", update)
        self.assertEqual(update.count(b"Next steps"), 1)
        self.assertNotIn(b"2/3", update)
        self.release("1.10.0")
        self.execute("--update")
        self.assertEqual(run(self.bin, "--version").stdout, b"ChatTransit 1.10.0\n")
        self.release("1.3.0")
        self.execute("--update", success=False)
        chat = self.home / "chat.json"
        chat.write_text("synthetic")
        shutil.rmtree(self.mirror)
        self.execute("--uninstall")
        self.assertFalse(self.bin.is_symlink())
        self.assertEqual(chat.read_text(), "synthetic")

    def test_failed_updates_preserve_install(self):
        self.release("1.0.0")
        self.execute()
        old = self.bin.resolve()
        folder = self.release("1.1.0")
        (folder / "SHA256SUMS.sig").write_bytes(b"bad")
        self.execute("--update", success=False)
        folder = self.release("1.2.0")
        next(folder.glob("*x86_64.tar.gz")).write_bytes(b"corrupt")
        self.execute("--update", success=False)
        self.release("1.3.0", "9.0.0")
        self.execute("--update", success=False)
        self.assertEqual(self.bin.resolve(), old)
        self.assertEqual(run(old).stdout, b"ChatTransit 1.0.0\n")

    def test_arm_and_modified_binary(self):
        self.env["MACHINE"] = "arm64"
        self.release("1.0.0")
        self.execute()
        self.assertIn("aarch64", self.bin.read_text())
        self.bin.write_text("changed")
        self.execute("--uninstall", success=False)
        self.assertEqual(self.bin.read_text(), "changed")

    def test_conflicts(self):
        self.release("1.0.0")
        self.bin.parent.mkdir(parents=True)
        self.bin.write_text("unmanaged")
        for args in [[], ["--update"], ["--uninstall"]]:
            self.execute(*args, success=False)
        self.assertEqual(self.bin.read_text(), "unmanaged")
        self.bin.unlink()
        self.bin.symlink_to("missing")
        self.execute(success=False)
        self.bin.unlink()
        script(self.fake / "rpm", "exit 0")
        self.execute(success=False)
        (self.fake / "rpm").unlink()
        script(self.fake / "ctransit", "exit 0")
        self.execute(success=False)
        self.assertFalse(self.bin.exists())

    def test_interrupted_switch_can_be_retried(self):
        self.release("1.0.0")
        self.execute()
        old = self.bin.resolve()
        self.release("1.1.0")
        script(self.fake / "mv", 'if [ "$1" = -Tf ]; then exit 1; fi\nexec /usr/bin/mv "$@"')
        self.execute("--update", success=False)
        self.assertEqual(self.bin.resolve(), old)
        (self.fake / "mv").unlink()
        self.execute("--update")
        self.assertFalse(old.exists())

    def test_invalid_requests(self):
        self.release("1.0.0")
        self.execute("--update", success=False)
        self.execute("--unknown", success=False)
        self.env["MACHINE"] = "i686"
        self.execute(success=False)
        self.env.update(MACHINE="arm64", SYSTEM="Darwin")
        self.execute(success=False)
        self.assertFalse(self.bin.exists())


if __name__ == "__main__":
    unittest.main()
