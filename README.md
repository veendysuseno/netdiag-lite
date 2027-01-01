# NetDiag Lite

A small command-line utility for basic network troubleshooting on Windows, Linux, and macOS.

NetDiag Lite currently provides:
- **DNS lookup** — resolve a hostname into IP addresses.
- **TCP connectivity check** — test whether a specific host and port accept a TCP connection.

This tool is intended for systems and networks you own or are authorized to troubleshoot. It does not scan port ranges, exploit services, or attempt authentication.

## Requirements

- Rust stable toolchain
- Internet or network access for the destination being tested

Install Rust from [rustup.rs](https://rustup.rs/).

## Build

```bash
git clone https://github.com/veendysuseno/netdiag-lite.git
cd netdiag-lite
cargo build --release
```

The executable is created at `target/release/netdiag-lite.exe` on Windows.

## Usage

### DNS lookup

```bash
cargo run -- dns example.com
```

### TCP connectivity test

```bash
cargo run -- tcp example.com 443
```

Set a custom timeout in seconds:

```bash
cargo run -- tcp example.com 443 --timeout 5
```

## Example output

```text
DNS results for example.com:
  93.184.216.34
```

The returned addresses can vary depending on DNS, network configuration, and the destination.

## Project structure

```text
netdiag-lite/
├── src/
│   └── main.rs
├── docs/
├── Cargo.toml
├── README.md
└── .gitignore
```
## Feature documentation

### `dns` — DNS lookup

Resolves a hostname to its associated IP addresses (IPv4 and/or IPv6, depending on your system resolver and DNS configuration).

**Syntax**

```bash
netdiag-lite dns <HOSTNAME>

```

## Roadmap

- [ ] Add unit tests for argument parsing and endpoint handling.
- [ ] Add JSON output for automation.
- [ ] Add configurable connection timeout.
- [ ] Add GitHub Actions CI for Windows, Linux, and macOS.

## Responsible use

Only test systems and services that you own or have explicit permission to troubleshoot. A successful TCP connection only confirms that a connection was accepted; it does not prove that an application is secure or healthy.

## License

MIT
