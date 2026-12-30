# Roadmap

## 0.2 — Rust portability baseline
- [x] Cargo, C ABI, actual TR-181 model and static build script.
- [x] Replace placeholder CI with actual build/lint/test.
- [x] Test local mock ACS cycle and rejected Inform.
- [x] Static x86-64 and ARM64 build targets; ARM64 QEMU smoke and mock ACS tests.
- [ ] Extend validation to ARMv7 and MIPS where Rust/toolchains support them.

## 0.3 — protocol behavior
- [ ] Fault injection modes (issue #1): truncated envelopes, rejected serials, timeouts, retries.
- [ ] Get/SetParameterValues and firmware download simulation, constrained by real codec/model interfaces.
- [ ] Explicit session state and bounded reconnect/backoff.
- [ ] Validate TR-181 synthetic values by schema semantics rather than only path-derived heuristics.

## 0.4 — deployment and measurement
- [ ] TLS with explicit trust configuration for authorized ACS endpoints.
- [ ] Record static binary size and runtime memory across architectures.
- [ ] Integration CI with modern-acs using an isolated service; synthetic test data only.
- [ ] Investigate optional offline GPON logical state integration without proprietary SDK redistribution.

## Done
- [x] Fault injection modes
- [x] Queued RPC responses, HTTPS client
