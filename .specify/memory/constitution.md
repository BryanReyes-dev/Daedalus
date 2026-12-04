<!--
Sync Impact Report
- Version change: template (unratified) -> 1.0.0
- Modified principles: Initial ratification of Core Principles I-V
- Added sections: Architectural & Workspace Constraints, Development & Verification Workflow, Governance
- Removed sections: None
- Follow-up TODOs: None
-->

# Daedalus Constitution

## Core Principles

### I. Portable no_std Core & Strict Crate Boundaries

`crates/daedalus-system-info` MUST remain `#![no_std]`, allocation-free, and free of operating-system APIs or host-only dependencies (`sysinfo`, OS bindings). It owns normalized types, fixed-capacity heapless collections (16 storage entries, 8 GPU entries, 32 thermal sensors, 96-byte strings), and the `SystemInfoProvider` trait.

Host-specific API calls MUST reside inside `crates/daedalus-system-discovery` or a dedicated target-specific provider crate. Protocol structures (`crates/runtime-protocol`), method dispatch and provider orchestration (`crates/runtime-engine`), stdio transport (`crates/runtime-ipc`), the in-process CLI (`apps/daedalus-cli`), and the daemon (`apps/runtime-daemon`) MUST preserve the acyclic dependency direction. Desktop UI, Electron integration, marketplace business logic, payment processing, and hosted creator services MUST remain outside this Rust runtime workspace.

### II. Versioned NDJSON Stdio IPC & Data Contracts

`daedalus-runtime` (`crates/runtime-ipc`) MUST process newline-delimited JSON (NDJSON) on `stdin` and write one response per non-empty request line to `stdout`. `stdout` is strictly reserved for protocol responses; diagnostics MUST be written to `stderr`. Malformed JSON MUST yield an `INVALID_REQUEST` response without terminating subsequent input processing.

The transport `protocolVersion` MUST remain independent of the hardware snapshot `schemaVersion`. Any wire-format change is a compatibility decision requiring protocol tests, API documentation, and README examples to be updated together. Unknown or unsupported readings MUST be represented as unavailable (`null`); providers MUST NEVER invent default hardware values. Optional device collections MUST preserve the semantic distinction between `None` (`null`, category could not be queried) and `Some(empty)` (`[]`, query succeeded with no entries).

### III. Local-First Privacy & Security Boundaries

Discovery is local capability inspection, not telemetry collection; ordinary discovery and runtime dispatch MUST function without a network connection. Default discovery MUST omit serial numbers, product UUIDs, asset tags, persistent hardware IDs, PCI addresses, host names, user accounts, process data, network interfaces, IP/MAC addresses, and disk mount paths. Clients MUST obtain explicit owner consent before transmitting machine-specific discovery results off-device.

Protocol input and future package or workflow inputs MUST be treated as untrusted. Fixed-capacity strings and bounded collections MUST be preserved so host data cannot drive unbounded allocations in the portable contract. FIPS 140-3 validation, security certification, or compliance MUST NOT be claimed based solely on Rust, cryptographic dependencies, or source availability.

### IV. Verification & Testing Gates (NON-NEGOTIABLE)

Every Rust workspace change MUST pass `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo build --workspace`, and `cargo test --workspace -- --test-threads=1` (serial execution for hardware-facing tests). CLI changes MUST be smoke-tested (`hardware`, `info`, `ping`, `--help`, `--version`); daemon or protocol changes MUST be tested with NDJSON `stdin` requests and malformed-input cases.

`daedalus-system-info` `no_std` portability MUST remain independently verifiable via `cargo check -p daedalus-system-info --target thumbv7em-none-eabihf`. Build, test, platform, CI, or hardware results MUST NOT be claimed unless actually observed; cross-compilation or upstream crate support does not prove native runtime behavior.

### V. Repository Hygiene & Licensing Integrity

Secrets, API keys, machine identifiers, private hardware identifiers, local environment files, and model weights MUST NOT be added to the repository. Hosted CI workflows (e.g., GitHub Actions) MUST NOT be added silently, and repository visibility or licensing (proprietary / All Rights Reserved) MUST NOT be altered without an explicit, separately scoped task.

## Architectural & Workspace Constraints

The Rust workspace is organized into strict runtime boundaries:
- `crates/daedalus-system-info` (`no_std`, no heap allocation): Portable system-information types and `SystemInfoProvider` trait.
- `crates/daedalus-system-discovery` (`std`, host APIs): Host discovery adapter using `sysinfo`.
- `crates/runtime-protocol` (`std`, `serde`): Versioned JSON request and response structures.
- `crates/runtime-engine` (`std`): Method dispatch and provider orchestration via `SystemInfoProvider`.
- `crates/runtime-ipc` (`std`): Newline-delimited JSON stdio transport.
- `apps/daedalus-cli` (`std`): In-process CLI (`daedalus`); does not contact the daemon.
- `apps/runtime-daemon` (`std`): Standalone protocol process (`daedalus-runtime`).

## Development & Verification Workflow

- **Branching & Git Safety**: Work on focused feature or documentation branches; do not commit directly to `main` unless explicitly requested. Preserve unrelated local modifications and avoid destructive git commands (`restore`, `reset`, `clean`, force-push, history rewriting) without explicit authorization.
- **Documentation Alignment**: Keep `README.md`, `docs/SYSTEM_DISCOVERY.md`, and `agents-files/ARCHITECTURE.md` aligned with implemented code. Do not document roadmap items as implemented functionality.

## Governance

This Constitution supersedes all other practices. Amendments require documented rationale, review approval, and a migration plan where existing contracts are affected.

**Canonical Architecture Reference**: All future specifications (`/speckit-specify`) and implementation plans (`/speckit-plan`) MUST consult `agents-files/` (specifically `agents-files/ARCHITECTURE.md` and `agents-files/AGENTS.md`) as the canonical source for crate-level architecture, dependency boundaries, and security/privacy invariants.

**Versioning Policy**: Constitution versions follow Semantic Versioning (`MAJOR.MINOR.PATCH`):
- `MAJOR`: Backward-incompatible governance or principle removals or redefinitions.
- `MINOR`: New principle or section added, or materially expanded guidance.
- `PATCH`: Clarifications, wording, typo fixes, or non-semantic refinements.

**Compliance Review**: All pull requests and reviews MUST verify compliance with crate boundaries, privacy rules, and testing gates.

**Version**: 1.0.0 | **Ratified**: 2026-12-04 | **Last Amended**: 2026-12-04
