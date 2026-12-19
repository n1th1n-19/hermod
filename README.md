# hermod

`hermod` is a command line tool for Linux phones that works like `adb`: `hermod devices`,
`hermod shell`, `hermod push`, `hermod logcat`, `hermod reboot download`. Instead of adb's protocol
it uses SSH over the phone's USB network link (or Wi-Fi), so it works with any Linux phone that runs
an SSH server.

It is built first for [PantheonOS](https://github.com/n1th1n-19/pantheonOS), where it also manages
models (`hermod models`), shows phone status (`hermod status`) and calls the PantheonOS system API
(`hermod apis`).

## Status

Skeleton. `hermod version` and `hermod help` work; the other commands print "not implemented yet".
The SSH transport arrives with PantheonOS phase 2. The link contract is
[docs/hermod-protocol.md](https://github.com/n1th1n-19/pantheonOS/blob/main/docs/hermod-protocol.md)
in the PantheonOS repository.

## Build

```sh
cargo build --release
./target/release/hermod help
```

## License

GPL-3.0, see [LICENSE](LICENSE).
