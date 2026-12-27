# How to build

## Prerequisites
Rust stable + Cargo, rustfmt, Clippy, CMake >= 3.20, a C11 compiler, Git, and network access for the initial pinned libtrModern checkout and Cargo dependencies. No C++ compiler, no Go, no vendor SDK is required for a native Linux build.

## Reproducible dependency
```bash
bash scripts/fetch-libtrmodern.sh
```
The script checks out the C branch commit `e82ea9e2ad85b62da6e8e978a54d0fe46a8c1505` (libtrModern 0.2.1). An existing checkout can be supplied using `LIBTRMODERN_DIR`; run the fetch script to verify its revision. Repository paths are computed relative to the project, never a developer's home path. Dependency source and build outputs are not committed.

## Native debug and local tests
```bash
cargo test --locked -- --nocapture
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
cargo run --locked -- --help
```
The default Cargo host build links libtrModern as a static archive. Host libc linkage depends on the selected Rust target; it is not guaranteed fully static.

## All-static Linux release
Install a matching musl C toolchain on your development system, or provide an existing unprivileged toolchain path. For x86-64:
```bash
rustup target add x86_64-unknown-linux-musl
bash scripts/build-static.sh
```
For a custom compiler set `LIBTRMODERN_CC=/path/to/musl-gcc`. The script sets the matching Cargo target linker, enables static CRT and uses CMake to build `libtrmodern.a` with that same compiler. It verifies ELF headers for absent INTERP and DT_NEEDED entries. The product is `target/x86_64-unknown-linux-musl/release/ont-simulator`.

## ARM64 target
```bash
rustup target add aarch64-unknown-linux-musl
TARGET=aarch64-unknown-linux-musl LIBTRMODERN_CC=/path/to/aarch64-linux-musl-gcc bash scripts/build-static.sh
qemu-aarch64 target/aarch64-unknown-linux-musl/release/ont-simulator --help
```
Use a matching target C compiler (e.g. OpenWrt ARM64 musl toolchain), not the host GCC. The build script accepts this target; actual CI validation is reported separately. An ELF for one CPU architecture cannot execute natively on another. Static linking reduces user-space library requirements but still requires a compatible Linux kernel and CPU ISA.

## CMake integration
Cargo invokes build.rs for the dependency, with `TRM_CPP=OFF`, `TRMODERN_WITH_SQLITE=OFF`, `TRM_MODEL=FULL`, `BUILD_SHARED_LIBS=OFF`. CMake builds only target `trmodern`, not C++ wrappers, SQLite backup or unrelated tooling. Linker metadata is emitted by build.rs; the model count and pool length are generated from the pinned C header.

## Run
```bash
./target/x86_64-unknown-linux-musl/release/ont-simulator -host 127.0.0.1 -port 8080 -interval 5 --iterations 1
```
Use an authorized ACS on an isolated test network. All tests are against loopback mocks; production deployment and real optical hardware are out of scope.

The C archive is compiled with position-independent code (CMAKE_POSITION_INDEPENDENT_CODE=ON) so it can be linked into Rust's static PIE executable. Rust's musl target supplies its self-contained static C runtime and unwind library; the matching C compiler is used to compile the native archive and drive the linker.
