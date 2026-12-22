# agent-office

[![build](https://github.com/will-molloy/agent-office/actions/workflows/build.yml/badge.svg?branch=main&event=push)](https://github.com/will-molloy/agent-office/actions/workflows/build.yml)
[![codecov](https://codecov.io/gh/will-molloy/agent-office/branch/main/graph/badge.svg)](https://codecov.io/gh/will-molloy/agent-office)

Watch your agents working in a lightweight TUI.

The binary is a stub so far. It prints its version and help, and does nothing else.

## Install

Install from source with Cargo. It needs the [Rust toolchain](https://rustup.rs) 1.88 or later.

```sh
cargo install --git https://github.com/will-molloy/agent-office --locked
```

Or from a clone, `cargo install --path .`.

## Usage

```sh
agent-office --version  # print the version
agent-office --help     # print the options
```

## License

[GPL-2.0](LICENSE)
