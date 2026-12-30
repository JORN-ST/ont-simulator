# Architecture and portability rationale

The Rust executable owns the CLI, HTTP client, deterministic synthetic values, telemetry, and session loop. Cargo.lock pins Rust dependencies and build.rs invokes CMake to compile the external C11 libtrModern as a static archive. The C library remains a separate project, fetched at a pinned revision; its model is not regenerated or reimplemented in Rust.

## FFI boundary

The adapter uses repr(C) for the compact descriptor (8 bytes: offsets, lengths, access and type) and bounded C message layout. Rust obtains descriptor count and path pool size from the pinned C header at build time. It validates offsets, NUL termination, UTF-8, and duplicate paths before generating JSON. The C codec parses bounded response bytes and the Rust layer verifies RPC type InformResponse and the expected message ID. Borrowed C name slices are not dereferenced outside the call. FFI reads are isolated in model.rs.

## Transport and error handling
The Rust HTTP client manages full writes and HTTP framing, applies request and connection timeouts, disables redirects/proxy routing and rejects non-success HTTP statuses. Responses are capped at one MiB. The simulator validates CLI serial format to avoid inserting unexpected characters into XML. JSON is serialized using serde_json. The synthetic model is deterministic for the chosen seed; telemetry counters increase monotonically until saturation.

## Why musl?
musl provides a small libc suitable for static Linux executables and embedded/OpenWrt. Static linking incorporates Rust dependencies and the native libtrModern archive into one ELF; no shared libraries should be required, verified mechanically with ELF program/dynamic headers. A static binary remains architecture- and kernel-dependent. The native development build can use the host libc. The migration avoids machine-specific CMake paths rather than promising every platform without tests.

## Limitations
The current ACS simulation uses plain HTTP and a bounded subset of CWMP; no TLS, complete RPC session engine, physical GPON MAC/PHY or standards-conformance claim. Generated values are synthetic strings derived from model paths, not guaranteed to match every TR-181 property's semantic constraints. Real devices and production traffic are not involved.

## Fault injection, queued RPC, HTTPS

`--fault` modes corrupt the Inform on purpose for ACS robustness tests. Queued Get/Set/Reboot/Download RPCs from the ACS are answered in the cycle. `--tls`/`--insecure` enable the rustls HTTPS client.
