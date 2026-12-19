# hermod

`hermod` is a command line tool for Linux phones that works like `adb`. You type the same commands
you know from Android (`hermod devices`, `hermod shell`, `hermod push`, `hermod logcat`,
`hermod reboot download`), and hermod carries them over SSH on the phone's USB network link, or over
Wi-Fi. It works with any Linux phone that runs an SSH server, and adds extra commands for
[PantheonOS](https://github.com/n1th1n-19/pantheonOS) phones.

The name comes from Hermóðr, the Norse messenger who rode between worlds.

> **Status: skeleton.** `hermod version` and `hermod help` work. Every other command prints
> "not implemented yet" and exits with code 2. The SSH transport is built during PantheonOS
> phase 2.

## Contents

- [Why not adb](#why-not-adb)
- [How it works](#how-it-works)
- [Commands](#commands)
- [Pairing and security](#pairing-and-security)
- [Install](#install)
- [Development](#development)
- [Relationship to PantheonOS](#relationship-to-pantheonos)
- [License](#license)

## Why not adb

`adb` talks to `adbd`, a daemon that is part of Android. When a phone runs a Linux system instead of
Android (PantheonOS, postmarketOS, Droidian, Mobian), `adbd` is gone and `adb` stops working. These
systems already offer SSH over a USB network link, but plain `ssh` and `scp` do not give you
`devices`, `logcat`, `forward` or `reboot download`. hermod puts adb's commands on top of SSH so
your habits and scripts keep working.

Samsung download mode lives in the bootloader, not in Android, so flashing works the same before and
after the switch to Linux. hermod wraps it with `odin4` for that.

## How it works

```text
your computer                                 the phone
hermod  ── SSH over USB network (NCM) ──────▶  sshd ──▶ shell, files, journal, services
        ── or SSH over Wi-Fi (opt-in) ──────▶
        ── odin4 in download mode ──────────▶  bootloader (flashing only)
```

- **Finding phones:** hermod looks at the USB network link first (the phone answers at
  `172.16.42.1`), then for `_pantheon._tcp` over mDNS on the home network.
- **Connections:** one shared SSH connection per phone, so repeated commands start quickly.
- **Files:** SFTP for `push` and `pull`.
- **Logs:** `logcat` follows the systemd journal, with adb-style filters.

The contract between hermod and PantheonOS (addresses, discovery, pairing, version check) is
[docs/hermod-protocol.md](https://github.com/n1th1n-19/pantheonOS/blob/main/docs/hermod-protocol.md)
in the PantheonOS repository.

## Commands

Global flags match adb: `-s <serial>`, `-d` (USB only), `-w` (Wi-Fi only; adb's `-e`),
`-t <id>`, `-H`/`-P` (host and port).

### Same as adb

| Command | What it does |
|---|---|
| `hermod devices [-l]` | list phones on USB and the home network, with state (`device`, `unauthorized`, `download`) |
| `hermod get-state`, `get-serialno`, `wait-for-device` | as in adb |
| `hermod shell [command]` | open a shell, or run one command |
| `hermod exec-out <command>` | run a command and pass raw output through, for example a screenshot |
| `hermod push <local> <remote>` | copy files to the phone |
| `hermod pull <remote> <local>` | copy files from the phone |
| `hermod install <package.deb>` | install a package |
| `hermod uninstall <name>` | remove a package |
| `hermod logcat [-s tag] [-c]` | follow the logs |
| `hermod bugreport [file.zip]` | collect logs, kernel messages and versions into a zip |
| `hermod forward tcp:A tcp:B` | forward a port on this computer to the phone |
| `hermod reverse tcp:A tcp:B` | forward a port on the phone to this computer |
| `hermod tcpip`, `connect <ip>`, `disconnect` | switch to and from Wi-Fi |
| `hermod root`, `unroot` | start and stop a root session |
| `hermod reboot [download\|recovery\|bootloader]` | reboot, optionally into Samsung download mode |
| `hermod sideload <image>` | flash an image in download mode with `odin4`; asks first |
| `hermod pair` | trust this computer; you approve it on the phone with your PIN |
| `hermod start-server`, `kill-server` | manage the shared connection |
| `hermod version`, `help` | versions and the command list |

### PantheonOS extras

| Command | What it does |
|---|---|
| `hermod status`, `top` | memory, temperature, battery, loaded model, speed, services |
| `hermod screen`, `record`, `mirror` | screenshot, screen recording, live mirror |
| `hermod models list\|search\|pull\|rm\|load\|unload` | manage models |
| `hermod bench` | benchmark the phone and print the tuned settings |
| `hermod ask "<question>"` | ask the assistant (no phone-control tools) |
| `hermod say "<text>"`, `listen` | speak on the phone; record a clip |
| `hermod service list\|start\|stop\|restart <name>` | manage services |
| `hermod config get\|set <key> [value]` | read and change settings |
| `hermod gaia export\|import <file>` | copy first-run setup answers between phones |
| `hermod theme list\|apply\|push <dir>` | boot and interface themes |
| `hermod plugins list\|enable\|disable` | plugins |
| `hermod token new\|list\|revoke` | API tokens for the phone's OpenAI-compatible server |
| `hermod wifi ...`, `bt ...` | Wi-Fi and Bluetooth |
| `hermod update [--channel dev\|test\|stable]` | update the phone |
| `hermod snapshot list\|rollback` | system snapshots |
| `hermod backup`, `restore` | back up or restore the phone (PantheonOS Isis) |
| `hermod cluster join\|leave\|status` | phone clusters |
| `hermod audit [--today]` | what the assistant changed |
| `hermod apis <service>.<method>` | call the PantheonOS system API |
| `hermod kill` | trigger the kill switch remotely; turning it back on needs the phone and the PIN |

On phones that do not run PantheonOS, the extras report that the phone does not support them.

## Pairing and security

- hermod uses SSH keys only, never passwords.
- `hermod pair` sends this computer's public key; the phone shows its fingerprint and asks for your
  PIN before trusting it. This is the same idea as adb's "Allow USB debugging?" prompt.
- On PantheonOS, SSH listens only on the USB link until you turn on SSH over Wi-Fi in the phone's
  developer settings.
- hermod is developer access for the phone's owner. It is not a way for the phone's assistant to be
  controlled from the network: PantheonOS keeps phone control local.
- Commands that write to the phone's partitions (`sideload`, `restore`) show the exact action and ask
  first.

Report security problems privately through
[GitHub's advisory form](https://github.com/n1th1n-19/hermod/security/advisories/new).

## Install

There are no release binaries yet. Build from source with a current Rust toolchain:

```sh
git clone https://github.com/n1th1n-19/hermod
cd hermod
cargo build --release
./target/release/hermod help
```

Releases for Linux, macOS and Windows will be published from the `stable` channel once the transport
works.

## Development

```sh
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
```

- Write the failing test first. Command-line behaviour is tested in `tests/cli.rs`.
- Work on a branch (`feat/*`, `fix/*`, `docs/*`, `ci/*`) and open a pull request into `main`. The
  `ci` check (Linux, macOS and Windows builds, plus commit checks) must pass.
- Sign off commits with `git commit -s`. AI attribution lines in commits are rejected by CI.
- Releases go through `dev`, `test` (tags like `v0.1.0-rc1`) and `stable` (tags like `v0.1.0`,
  approved by the maintainer).
- [CLAUDE.md](CLAUDE.md) holds the rules for people who work with Claude Code.

## Relationship to PantheonOS

hermod lives in its own repository because it is useful for any Linux phone, and because it runs on
your computer rather than on the phone. Changes to the link contract are made in both repositories
together: the contract file in PantheonOS, the code here. hermod checks the phone's protocol version
and refuses versions it does not know.

## License

GPL-3.0, see [LICENSE](LICENSE).
