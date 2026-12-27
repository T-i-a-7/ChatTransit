"""Review only the pinned dependency set. Fail closed on license changes."""

import json
import pathlib
import shutil
import subprocess
import sys

out = pathlib.Path(sys.argv[1])
target = sys.argv[2]
packages = json.loads(
    subprocess.check_output(
        [
            "cargo",
            "metadata",
            "--locked",
            "--offline",
            "--format-version",
            "1",
            "--filter-platform",
            target,
        ]
    )
)["packages"]
approved = json.loads(pathlib.Path("tools/reviewed.json").read_text())
out.mkdir(parents=True, exist_ok=True)
with (out / "NOTICE.md").open("w") as notice:
    print(
        ("# WebAssembly" if target.startswith("wasm") else "# Linux")
        + " dependency notices · "
        + target
        + "\n\nIncludes build dependencies. These notices cover third-party packages. ChatTransit is licensed under AGPL-3.0-only.\n",
        file=notice,
    )
    for package in sorted(packages, key=lambda x: (x["name"], x["version"])):
        if package["source"] is None:
            assert package["name"] == "chattransit"
            continue
        name = package["name"] + "-" + package["version"]
        if not package["license"] or approved.get(name) != package["license"]:
            raise SystemExit("Review new package or license: " + name)
        dest = out / name
        dest.mkdir(exist_ok=True)
        for path in pathlib.Path(package["manifest_path"]).parent.iterdir():
            if path.is_file() and path.name.lower().startswith(
                ("license", "notice", "copyright", "copying")
            ):
                shutil.copyfile(path, dest / path.name)
        if not list(dest.iterdir()):
            raise SystemExit("No notices: " + name)
        print("-", name, package["license"], package["repository"] or "", file=notice)
