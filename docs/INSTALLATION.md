# Linux installation

ChatTransit runs on Linux x86_64 and ARM64. Conversion is offline. Only installation and updates contact GitHub.

> [!IMPORTANT]
> The installer requires a signed [stable release](https://github.com/T-i-a-7/ChatTransit/releases/latest). Until the first signed release is available, use the source build below. The installer will stop if the release is missing or verification fails.

## Install from a signed release

Use your regular account. The installer uses a POSIX shell, curl, OpenSSL, tar with gzip, awk and standard Linux utilities including GNU-compatible coreutils. No Rust toolchain, administrator privileges or background service is needed.

```sh
curl -fsSL https://raw.githubusercontent.com/T-i-a-7/ChatTransit/main/install.sh | sh
```

This runs the script from the current main branch. Only do this if you trust that source. The embedded public key verifies the downloaded release. It cannot verify the script that contains it.

The installer identifies your CPU, verifies the signature on the latest release's SHA-256 manifest, checks the matching archive and runs the extracted command with `--version`. It links `~/.local/bin/ctransit` to a versioned executable under `~/.local/share/chattransit-installer/`. It leaves your shell configuration alone.

If the command is missing from your PATH, run the following in your shell. Add the export line to your shell profile yourself if desired.

```sh
export PATH="$HOME/.local/bin:$PATH"
ctransit --version
ctransit
```

## Optional inspection

Save and read the script in a fresh directory. Run the exact file you reviewed. To inspect a fixed revision, replace `main` in the URL with a trusted commit ID.

```sh
curl -fsSLo install.sh https://raw.githubusercontent.com/T-i-a-7/ChatTransit/main/install.sh
less install.sh
sh install.sh
```

## Update and uninstall

Use the saved script or download it as shown above. If you installed from a checkout, run these commands from its root.

```sh
sh install.sh --update
```

The updater checks the latest signed version. It skips an identical version, rejects a downgrade and switches the command only after checking the new executable. If the project changes signing keys, inspect the updated installer before using it.

```sh
sh install.sh --uninstall
```

Removal is immediate and works offline. It removes the managed link and verified executable. It preserves conversation files, downloads and the installer itself.

## Existing installations

The script stops if another `ctransit` is active on PATH or the destination is occupied by a foreign file or link. It checks package ownership with dpkg-query, rpm, pacman and apk where available. A manually copied or modified binary is never automatically adopted. Use the original installation method to update or remove it.

If interrupted, check that no installer is running before removing an empty `~/.local/share/chattransit-installer/.lock` directory. A failed verification should be investigated before retrying.

## Build from source

From a checkout with stable Rust, Cargo and a C linker, run the following commands. Cargo may download dependencies on first build.

```sh
cargo build --release --locked
./target/release/ctransit --version
./target/release/ctransit --check fixtures/demo.zip
```

This runs directly from the build directory. Keep using Cargo for this copy.

## Manual archives

If you have a verified Linux archive, extract it, enter the extracted directory and run `./ctransit`. Choose `ctransit-X.Y.Z-linux-x86_64.tar.gz` for x86_64 or `ctransit-X.Y.Z-linux-aarch64.tar.gz` for ARM64. Manual copies remain independent of the installer.
