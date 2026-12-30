# Changelog

## 0.2.0 — 2026-12-27
- Migration from C++23 implementation to Rust + Cargo to improve portability.
- C11 libtrModern 0.2.1 pinned by commit, static C ABI linking, actual compact TR-181 model (3,832 paths).
- Removed machine-specific build paths and C++ source/build configuration.
- Rust HTTP client with timeouts, bounded response, status validation, and InformResponse ID validation.
- Deterministic pseudo values, JSON serialization, validated serial input, nondecreasing FEC telemetry.
- Native Rust unit/CLI integration tests and genuine hosted CI; static musl release script and ELF dependency checks.
- Added detailed architecture, rationale, how-to-build, validation and roadmap.
- Fix host CI Clippy compatibility by using the standard integer divisibility method; warnings remain errors.

## 0.1.0 — 2026-12-26
- Initial single ONT simulator with libtrModern, full model values and live telemetry.

## Unreleased
- Fault injection modes: `--fault truncated|no-serial|garbage|fault9005`.
- Queued ACS RPC handling: answers Get/SetParameterValues and acknowledges Reboot/Download with TransferComplete.
- Optional HTTPS client via rustls: `--tls` (add `--insecure` for self-signed test certificates).
