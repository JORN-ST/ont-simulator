# ont-simulator

![Rust](https://img.shields.io/badge/Rust-Cargo-orange) ![C ABI](https://img.shields.io/badge/libtrModern-C11-blue) ![License](https://img.shields.io/badge/License-PolyForm%20Noncommercial-red)
[![CI](https://github.com/JORN-ST/ont-simulator/actions/workflows/ci.yml/badge.svg)](https://github.com/JORN-ST/ont-simulator/actions/workflows/ci.yml)

A portable single-ONT simulator written in Rust. It links the C11 library [libtrModern](https://github.com/JORN-ST/libtrModern) statically via its C ABI and reads the actual generated TR-181 model (3,832 paths). No duplicate Rust model, no C++ implementation, and no Go/cgo.

## Why Rust and Cargo?

The principal objective of the migration is **portability**. Rust/Cargo provide a consistent build, a lockfile for dependencies and standard formatting, lint and test tools. The old machine-specific include/link paths are gone. A narrow, checked FFI adapter reuses the C ABI, preserving one source of truth for the model and CWMP parser. Static Linux release builds use musl to reduce target-device runtime dependencies.

## Quick start

Requirements: Rust stable, Cargo, CMake, a C11 compiler and Git.

```bash
bash scripts/fetch-libtrmodern.sh
cargo test --locked
cargo run --locked -- -host 127.0.0.1 -port 8080 -interval 5
```

The simulator sends a synthetic full model to `/api/model-values`, validates an InformResponse from `/cwmp` using libtrModern, and posts telemetry to `/api/telemetry`. Default serial: `000001-ONT-000000000001`. Use `--iterations 1` for one complete cycle. Plain HTTP is the default for an isolated test environment; `--tls` enables HTTPS (rustls), `--insecure` accepts self-signed test certificates. Fault injection: `--fault truncated|no-serial|garbage|fault9005`. Queued ACS RPCs (Get/SetParameterValues, Reboot, Download) are answered automatically; it does not connect to a real PON or claim full CWMP compliance.

For a fully static x86-64 Linux release (musl tools installed):
```bash
rustup target add x86_64-unknown-linux-musl
bash scripts/build-static.sh
```

See [HOW_TO_BUILD.md](HOW_TO_BUILD.md) for native, static and cross builds; [architecture](docs/ARCHITECTURE.md), [changelog](CHANGELOG.md), [roadmap](ROADMAP.md) and [validation](docs/VALIDATION.md).

The ACS companion is [modern-acs](https://github.com/JORN-ST/modern-acs). Integration tests use an isolated loopback mock; no live deployment is performed.

Verified locally: static x86-64 and AArch64 Linux ELF files, both passing loopback ACS integration tests (ARM64 under QEMU). See [validation details](docs/VALIDATION.md).
