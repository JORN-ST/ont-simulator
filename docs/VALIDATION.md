# Validation

Initial Rust migration checks on x86-64 Linux (WSL2; 3 virtual CPUs), 2026-12-27:

| Test target | Verified result |
| --- | --- |
| Native Rust/C11 | 4 unit + 2 loopback CLI integration tests, 6/6 PASS |
| Cargo fmt and Clippy | PASS |
| Static x86-64 Linux musl ELF | 2/2 loopback CLI integration tests PASS |
| Static AArch64 Linux musl ELF, QEMU 10.2.1 | 2/2 loopback CLI integration tests PASS; Cortex-A55 smoke PASS |

The model is read from the pinned C11 libtrModern 0.2.1, with 3,832 sorted paths. Rust version, compiler choice and runner details can be checked in CI logs.

## Release binaries
Built with Rust/Cargo on the development host using OpenWrt GCC 14.3.0 musl C toolchains, with position-independent C archive and statically linked Rust runtime:

| Target | Stripped file size | ELF |
| --- | ---: | --- |
| x86_64-unknown-linux-musl | 1,935,336 B | static PIE, no INTERP/DT_NEEDED |
| aarch64-unknown-linux-musl | 1,775,008 B | static EXEC, no INTERP/DT_NEEDED |

Both binaries executed the real CLI against an isolated mock ACS. The ARM64 binary ran under QEMU user-mode, which verifies application functionality and instruction architecture, not physical hardware performance.

Hosted CI independently verifies native lint and tests, x86-64 static ELF and AArch64 static cross-build plus QEMU. Consult Actions for the latest run. These tests do not demonstrate full CWMP compliance or interoperability with every physical ACS/ONT.
