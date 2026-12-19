# hermod: rules for AI agents

hermod is an adb-style CLI for Linux phones over SSH on USB. Its contract with PantheonOS is
`docs/hermod-protocol.md` in the pantheonOS repository; change both together.

- Commands and flags mirror adb where adb has an equivalent; PantheonOS extras are separate commands.
- Any command that writes to a phone's partitions (`sideload`, restore) asks the user first and
  shows the exact action.
- Test first (`cargo test`), then `cargo fmt` and `cargo clippy --all-targets -- -D warnings`.
- Work on `feat/*`, `fix/*`, `docs/*`, `ci/*` branches; PRs into `main`; CI must pass.
- `.claude/hooks/block-dangerous-git.sh` (same as PantheonOS, tested there) blocks force pushes,
  pushes to `main`, `reset --hard`, `clean -f`, `branch -D` and `checkout .`/`restore .`.
- Sign off commits (`git commit -s`). No AI attribution lines in commits or PRs.
- Writing follows antislop: no em dashes, no buzzwords, no invented numbers.
