"""Check the staged distribution before writing an archive."""

from pathlib import Path
import subprocess
import sys


def check(root: Path, source: bool) -> None:
    staged = {p.relative_to(root) for p in root.rglob("*") if not p.is_dir()}
    for path in staged:
        if (root / path).is_symlink() or not (root / path).is_file():
            raise SystemExit(f"Unexpected package entry: {path}")

    license_file = root / "LICENSE"
    if not license_file.is_file() or license_file.read_bytes() != Path("LICENSE").read_bytes():
        raise SystemExit("Missing or altered project license.")

    # An extracted source archive has no Git index. Its explicit copy list
    # still applies, but only a checkout can detect newly tracked files.
    if Path(".git").exists():
        names = subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0")
        expected = {Path(name) for name in names if name}
        actual = staged
        if not source:
            expected = {
                path for path in expected
                if path.parts[0] in {"docs", "fixtures", "README.md", "CONTRIBUTING.md", "LICENSE", "install.sh"}
            }
            # Only the source archive needs the full-size artwork.
            expected.discard(Path("docs/assets/banner-original.png"))
            actual = {p for p in staged if p.parts[0] not in {"licenses", "ctransit"}}
        if expected != actual:
            for path in sorted(expected - actual):
                print(f"Missing from package: {path}", file=sys.stderr)
            for path in sorted(actual - expected):
                print(f"Unexpected in package: {path}", file=sys.stderr)
            raise SystemExit("Review tools/package.sh and the Git index before packaging.")

    if source:
        if not (root / "tools/package.sh").stat().st_mode & 0o111:
            raise SystemExit("The packaged build script must be executable.")
    else:
        if not (root / "ctransit").stat().st_mode & 0o111:
            raise SystemExit("The packaged binary must be executable.")
        if not (root / "licenses/NOTICE.md").is_file():
            raise SystemExit("Missing dependency notices.")


if __name__ == "__main__":
    check(Path(sys.argv[1]), sys.argv[2] == "src")
