# SigmaOS-xreader

Document / eBook & comic reader

- **Category:** Creative
- **Engine:** xreader
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

`sigmaos-xreader` — Document reader with extension handler registry.

- `assoc/unassoc/list/get/which/open`
- `path` — print state file location

State persists as JSON under `$XDG_STATE_HOME/sigmaos/`.
