# updater

Check and upgrade project dependencies, development runtimes, and tools using the package managers you already have. Updater uses each manager's own registry and authentication settings.

## Quick start

Build with a current stable Rust toolchain. Run the binary from a trusted project directory with your managers on `PATH`.

```sh
cargo build --locked
./target/debug/updater managers
./target/debug/updater check
./target/debug/updater check brew
```

`check` runs `mise outdated --json` and `brew outdated --json=v2 --formula` when available. It also runs `pnpm outdated --format json` when the current directory contains `pnpm-lock.yaml`. Naming a manager skips automatic detection. Checks can access the network, update caches, and load project configuration. A failed check or no matching manager results in a nonzero exit code.

Automatic checks also run `npm outdated --global --json` when npm is available. `updater check npm` inspects the active npm global prefix, not local dependencies. Use `[managers.npm]` with `enabled = false` to opt out.

## Upgrade one target

```sh
updater upgrade pnpm semver          # Preview a compatible update
updater upgrade pnpm semver --apply  # Check again, apply, then recheck
updater upgrade mise node            # Preview mise upgrade --no-prune node
updater upgrade brew ripgrep         # Preview brew upgrade --formula ripgrep
```

Without `--apply`, `upgrade` only previews the command. The candidate version is not locked. For pnpm, `check` shows the latest release, but `upgrade` uses `outdated --compatible` and `update --ignore-scripts` to respect declared ranges and skip dependency build scripts.

Native managers can change related dependencies, lockfiles, and global tools. After an upgrade, updater checks whether the target is still reported as outdated. It does not verify the exact installed version or roll back changes.

## Configuration

All managers are enabled by default. To skip a manager, create `~/.config/updater/config.toml` (or `$XDG_CONFIG_HOME/updater/config.toml` if the variable is an absolute path):

Checks run concurrently and print results in `updater managers` order. If a check fails or times out, other results are still shown and the command exits with status 1. Each query has a separate 60-second timeout by default, including pre- and post-upgrade queries. The timeout never interrupts the actual upgrade. On Unix, a timeout stops the query's process group; elsewhere it stops only the direct child.

```toml
# Optional positive integer, before any [managers.*] tables
check_timeout_secs = 30

[managers.brew]
enabled = false
```

`updater managers` marks disabled managers. Automatic checks skip them, and explicit checks and upgrades reject them. Remove the entry or set `enabled = true` to re-enable the manager. Unknown manager names, unknown settings, and invalid TOML stop the command before any manager runs.

## Adding a manager

Implement `Manager` in a new module under `src/managers/`, then register it in `MANAGERS` in `src/managers.rs`. Provide the native command arguments, JSON parser, and tests. Override detection and exit-code handling when needed. The shared runner handles previews, explicit execution, and post-checks. Keep registry selection in the native manager rather than duplicating source configuration.
