# Daedalus — Architecture

## Document authority and status

This is the durable architecture record for the current Rust runtime repository. It describes the code that exists and the boundaries future work must preserve; it does not silently promote roadmap items to implemented functionality.

- [Agents_Context.md](./Agents_Context.md) contains current status and time-sensitive verification evidence.
- [AGENTS.md](./AGENTS.md) contains coding-agent rules.
- [CLAUDE.md](./CLAUDE.md) is the Claude Code entry point.
- [../README.md](../README.md) is the human-facing project and developer guide.
- [../docs/SYSTEM_DISCOVERY.md](../docs/SYSTEM_DISCOVERY.md) is the detailed hardware-discovery API reference.

Last reviewed: 2026-12-08. The established main workspace remains the canonical architecture target; the unmerged overnight branch is assessed separately in Section 11. The current workspace was reported by the project author as passing Windows 11 formatting, compilation, tests, and CLI smoke checks. Native testing on other platforms has not been reported as complete.

## 1. Product boundaries and repository state

Daedalus is intended to be a local-first, headless runtime for hardware discovery and future AI/workflow execution. The Rust runtime should be usable by CLI, headless, desktop, and future edge clients without requiring a web UI or marketplace connection for ordinary local operations.

The current repository contains the Rust workspace described below. The ecosystem is intended to keep separate product responsibilities:

| Product area | Responsibility |
|---|---|
| Daedalus Rust runtime | Portable contracts, host adapters, protocol, runtime dispatch, CLI, and daemon |
| Daedalus Desktop | Private desktop interface and application experience, including the Electron shell and visual workflow UI |
| Daedalus Marketplace | Private hosted storefront, creator services, distribution, commercial entitlements, payments, and payouts |

The repository is publicly visible on GitHub. Its checked-in LICENSE remains proprietary / All Rights Reserved. Public visibility does not grant permission to use, modify, or redistribute the software. Any Apache-2.0 licensing change still requires an explicit decision, the correct license text, contribution terms, and a review of the repository contents. A README statement or an architecture goal does not grant a license.

The Rust runtime must not absorb proprietary desktop UI or marketplace business logic. Interfaces to those systems should be explicit and should not make marketplace availability a prerequisite for local runtime operation.

## 2. Current workspace

The Cargo workspace is defined in the root `Cargo.toml`.

| Path / package | Responsibility | Runtime boundary |
|---|---|---|
| `crates/daedalus-system-info` / `daedalus-system-info` | Portable system-information types and `SystemInfoProvider` trait | `no_std`, no heap allocation |
| `crates/daedalus-system-discovery` / `daedalus-system-discovery` | Host discovery adapter using `sysinfo` | `std`, host APIs |
| `crates/runtime-protocol` / `daedalus-runtime-protocol` | JSON request and response structures | `std`, serde |
| `crates/runtime-engine` / `daedalus-runtime-engine` | Method dispatch and provider orchestration | `std` |
| `crates/runtime-ipc` / `daedalus-runtime-ipc` | Newline-delimited JSON stdio transport | `std` |
| `apps/daedalus-cli` / `daedalus-cli` | In-process command-line inspector; binary name `dae` | `std` |
| `apps/runtime-daemon` / `daedalus-runtime` | Standalone protocol process; binary name `daedalus-runtime` | `std` |
| `agents-files/` | Agent operating rules, working context, and architecture authority | Documentation |
| `docs/` | Focused technical references, including system discovery | Documentation |

### Dependency direction

```text
daedalus-cli --------------------------+
                                       |
daedalus-runtime -> runtime-ipc -> runtime-engine
                                       |
                              SystemInfoProvider
                                       |
                         daedalus-system-discovery
                                       |
                           daedalus-system-info
```

The runtime engine receives a `SystemInfoProvider` implementation and dispatches requests. The default constructor uses `SysinfoProvider`; tests and future board-specific targets can inject another provider. The portable contract does not depend on the host adapter.

## 3. Portable system-information contract

`daedalus-system-info` is the stable boundary between hardware providers and runtime consumers.

It is `#![no_std]`, uses fixed-capacity heapless strings/vectors, and makes no operating-system calls. The current contract contains normalized values for:

- OS family and name/version/kernel information.
- CPU architecture, model/vendor, logical processor count, physical core count, and reported frequency.
- RAM and swap total, available, and used byte counts.
- Product and motherboard manufacturer/model/version metadata.
- Storage kind, filesystem, capacity/free space, removable state, and read-only state.
- GPU vendor/model, memory, and utilization where provided.
- Thermal sensor label, current temperature, maximum, and critical temperature where provided.

The current fixed collection bounds are 16 storage entries, 8 GPU entries, and 32 thermal sensors. Text is held in fixed-capacity 96-byte heapless strings. Providers should preserve optionality and bounds rather than silently substituting invented values.

### Discovery status

A snapshot is marked `complete` when its baseline OS label, architecture label, logical processor count, and total RAM value are present. Otherwise it is `partial`. Complete does not mean every optional hardware category was detected.

For optional device collections:

- `None` serializes as JSON `null`: the category could not be queried.
- `Some(empty)` serializes as `[]`: the query ran and found no entries.
- A populated vector serializes as its bounded array of entries.

Unavailable scalar readings serialize as JSON `null`. Byte counts are bytes, CPU frequency is MHz, GPU utilization is a percentage, and thermal readings are degrees Celsius.

## 4. Host discovery adapter

`daedalus-system-discovery` is the `std` host adapter. It uses `sysinfo 0.40.1` and converts upstream readings into Daedalus-owned contract types.

The current adapter queries:
- CPU model/vendor, logical processor count, physical core count, and reported frequency.
- RAM and swap totals and usage.
- Product and motherboard model metadata when exposed.
- Storage entries and volume information without returning mount paths.
- GPU inventory where the upstream API and platform support it.
- Exposed thermal components and readings.

The adapter intentionally does not request process/user lists, host names, network interfaces, IP/MAC addresses, disk mount paths, serial numbers, UUIDs, asset tags, PCI addresses, or persistent hardware identifiers.

### Upstream coverage versus tested coverage

The upstream `sysinfo` support matrix documents Windows, Linux, macOS, Android, iOS, FreeBSD, NetBSD, and Raspberry Pi-class Linux systems. Individual information categories have narrower platform support and depend on OS permissions, kernel APIs, drivers, virtualization, and hardware exposure.

GPU inventory is available through the upstream API on Windows, Linux, and macOS. Product/motherboard and thermal information have platform gaps. Containers, WSL, VMs, and sandboxes can expose incomplete or guest-scoped results.

These are upstream capability statements, not proof that this repository has been natively tested on every listed platform. As of this review, Windows 11 is the only platform with reported workspace and CLI validation. Other targets require native validation before being described as tested or supported by this project.

## 5. Runtime protocol and method dispatch

The wire envelope uses protocol version 1:

```json
{
  "protocolVersion": 1,
  "requestId": "hardware-001",
  "method": "hardware.discover",
  "params": {}
}
```

The current methods are:

| Method | Behavior |
|---|---|
| `runtime.ping` | Reports that the in-process runtime dispatcher is responding |
| `runtime.getInfo` | Returns runtime identity, version, protocol version, and implemented capabilities |
| `hardware.discover` | Returns a hardware/system snapshot from the configured provider |

The transport protocol version is independent of the hardware snapshot `schemaVersion`. A future incompatible wire change must update the protocol version and corresponding tests/documentation. Snapshot-shape evolution must be handled deliberately and documented separately.

Current failure codes include `INVALID_REQUEST`, `PROTOCOL_VERSION_UNSUPPORTED`, `METHOD_NOT_FOUND`, `UNSUPPORTED_PLATFORM`, `PROVIDER_INITIALIZATION_FAILED`, and `SYSTEM_DATA_UNAVAILABLE`.

## 6. CLI and daemon

The `dae` CLI directly creates and dispatches a `RuntimeEngine` in its own process. Its current commands are `hardware`, `info`, `ping`, `help`, `--help`, and `--version`. Runtime command responses are pretty-printed JSON. The CLI does not start or contact the separate daemon.

The `daedalus-runtime` binary uses `runtime-ipc` to process newline-delimited JSON on stdin and write one response per non-empty request line to stdout. It can process multiple requests in one process. Malformed JSON yields an `INVALID_REQUEST` response and does not stop subsequent input. Stdout is reserved for protocol output; diagnostics go to stderr.

## 7. Security and privacy boundaries

- Discovery is local capability inspection, not telemetry collection.
- The default provider omits stable or sensitive identifiers and unrelated host/user data.
- Device information is machine-specific. Clients must obtain owner consent before sending it off-device.
- Keep bounded strings and bounded device collections; do not allow host data to drive unbounded allocations in the portable contract.
- Treat protocol input and future package/workflow input as untrusted.
- Keep ordinary discovery and runtime dispatch functional without a network connection.
- Keep marketplace authorization, payment secrets, creator data, and DRM/business rules outside the core runtime.
- Do not describe a Rust implementation or cryptographic dependency as FIPS-validated. Any future compliance claim must identify the validated module, exact operating environment, and deployment boundary.

## 8. Embedded boundary

The portable `daedalus-system-info` crate can be compiled for a `no_std` target and exposes a provider trait that firmware can implement using a board-support package, HAL, or RTOS.

The current host adapter, engine, protocol, JSON serialization, CLI, and daemon use `std`. This repository does not currently contain a complete bare-metal runtime or a board-specific embedded provider. A microcontroller integration needs its own provider, target-specific resource model, transport/in-process profile, and physical-board tests.

## 9. Testing and evidence

The workspace contains unit tests in the portable contract, host adapter, runtime protocol, runtime engine, and stdio transport crates.

The project author reported the following successful Windows 11 checks on 2026-11-02:
- `cargo fmt --all -- --check`
- `cargo check --workspace`
- `cargo test --workspace -- --test-threads=1`
- CLI smoke checks for `hardware`, `info`, `ping`, `--help`, and `--version`

This is user-reported local evidence. No result in this document implies that tests were run by GitHub Actions. Native tests on Linux, macOS, Android/iOS, BSD, and Raspberry Pi hardware are still pending. Cross-compilation and upstream crate support do not prove native runtime behavior.

## 10. Future architecture (not implemented)

The intended direction may include the following capabilities. They are plans, not existing APIs or guarantees:

1. **Cross-platform validation:** native test coverage and CI for agreed target OS/version/hardware combinations.
2. **Richer capability discovery:** GPU driver versions, CUDA/ROCm/Metal/Vulkan/OpenCL capability queries, accelerator memory/topology, battery, power, and firmware information where safe and available.
3. **Workflow runtime:** portable workflow/DAG definitions, validation, deterministic state/lifecycle, execution scheduling, cancellation, resource budgets, and observability.
4. **Text generation beyond tensor inference:** the main baseline already contains optional in-process ONNX f32 tensor inference through ModelRunner, SessionCache, and the onnx.infer runtime method. Tokenizer-backed language-model generation, logits sampling, iterative decoding, KV-cache handling, and text detokenization remain future work.
5. **Sandboxed components:** a capability-restricted WASI Component Model execution path, likely using a Wasmtime-based runtime after threat modeling and resource isolation design.
6. **Package and signature format:** a documented `.dea` package format, bounded parsing, integrity checks, signatures, and caller-controlled trust roots. No package parser or signature verification is implemented today.
7. **Developer and platform integrations:** stable interfaces and SDKs for desktop/headless clients and potential Rust, TypeScript, Python, or Go integrations.
8. **Embedded and edge profiles:** board-specific providers, HAL/BSP/RTOS integration, in-process runtime profiles, and target-specific transports.

Each item requires an explicit design, threat model where applicable, implementation, tests, and updated docs before it can be described as complete.


## 11. Agentic coding branch review and integration boundary

**Review date:** 2026-12-08  
**Candidate branch:** `ai/overnight-2026-12-05-1041` at `ec49c60a925b74e26ce1ed5511e3f5b426bc2f1d`  
**Status:** Unmerged prototype; not part of the canonical architecture.

The established architecture above is the target baseline. The candidate branch must not redefine the architecture through its reduced root workspace manifest.

### 11.1 Existing ONNX tensor inference

The `main` baseline already contains optional in-process ONNX tensor inference in `crates/daedalus-onnx`:

- `ModelRunner` loads an ONNX model from bytes and runs named `f32` tensor inputs.
- `ExecutionProviderChoice` selects CPU or the feature-gated DirectML provider.
- `SessionCache` caches model runners.
- `runtime-engine` handles `onnx.infer` when built with the `onnx` feature. The feature is optional and is not part of the default capability set.

This is tensor inference. It does not implement tokenizer-backed generation, logits sampling, an autoregressive decode loop, KV-cache handling, or detokenization.

### 11.2 Candidate branch conflicts

The candidate root `Cargo.toml` reduces the workspace to three new top-level packages and removes the established member list and shared `[workspace.package]` metadata. The branch contains duplicate packages with the same names at different paths:

- Existing `crates/daedalus-onnx` versus new `daedalus-onnx`, with different `ort` and `ndarray` versions.
- Existing `crates/daedalus-system-info` versus new `daedalus-system-info`.
- Existing `apps/daedalus-cli` versus new `daedalus-cli`.

The new CLI creates its own ONNX session rather than using the established runtime engine. The new inference protocol competes with `runtime-protocol`. These duplicates are not accepted architecture changes.

### 11.3 Actual generation status in the candidate

The candidate `TokenStreamer::stream_inference` performs one tensor inference, formats the output shape as a debug string, and passes that string to the thinking-tag parser. The candidate CLI also converts raw prompt bytes to `f32` values. Neither operation performs model tokenization or language-model generation.

The inspected source does not provide the full tokenizer/model contract, logits sampling, iterative decoding, KV-cache handling, stop-token logic, text detokenization, or demonstrated interruption of an active inference call. The parser may be reused as a text-chunk classifier, but it must receive actual generated text chunks from a real generation implementation.

### 11.4 Integration rules

- Preserve the root workspace and canonical `apps/` and `crates/` paths listed in Section 2.
- Keep one ONNX backend in `crates/daedalus-onnx`; compare candidate session/loading code with `ModelRunner` and `SessionCache` before adopting it.
- Integrate useful lifecycle and error handling into `apps/daedalus-cli`.
- Keep protocol ownership in `crates/runtime-protocol` and daemon transport in `runtime-ipc`.
- Preserve the portable `crates/daedalus-system-info` contract.
- Design text generation separately from tensor inference; do not relabel the prototype as token streaming.
- Port code selectively on a new integration branch created from refreshed intended `origin/main`; keep the candidate branch and tags intact.
- Require workspace, feature-specific, CLI, model, parser, cancellation, and no_std verification before merge.

This review is based on manifests and source inspection. No build/test result is implied. The active sequence and checklist are in [INTEGRATION_PLAN.md](./INTEGRATION_PLAN.md).
