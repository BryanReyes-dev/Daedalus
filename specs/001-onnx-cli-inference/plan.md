> **Integration amendment — 2026-12-08:** This feature specification records the desired interactive ONNX CLI behavior. Its initial technical plan and prototype task scaffold do not supersede the established Daedalus workspace architecture. Integrate this feature selectively into the existing `apps/daedalus-cli`, `crates/runtime-engine`, `crates/runtime-protocol`, `crates/runtime-ipc`, and `crates/daedalus-onnx` boundaries as appropriate. Do not retain the candidate branch's reduced root workspace or duplicate top-level crates. The current `TokenStreamer::stream_inference` formats a tensor shape; it is not real generated-token streaming. See [agents-files/INTEGRATION_PLAN.md](../../agents-files/INTEGRATION_PLAN.md) for the reviewed findings and integration sequence. Acceptance criteria remain open until tokenizer-backed generation and required tests are implemented and observed.

﻿# Technical Implementation Plan: ONNX CLI Inference

## Summary
Build an interactive CLI inference experience for running local ONNX models with real-time progress and streaming token output. Key features include lifecycle status feedback (loading, initializing, generating), visual separation of reasoning (CoT) blocks using `<think>` tags, and clean cancellation via `Ctrl+C`.

## Technical Context
- **Language/Version**: Rust 1.75+
- **Primary Dependencies**: `ort` (ONNX Runtime), `DirectML` (via `ort`), `serde_json` (for NDJSON IPC)
- **Storage**: Local filesystem (ONNX model files)
- **Testing**: `cargo test --workspace -- --test-threads=1`
- **Target Platform**: Desktop / Windows / Linux
- **Project Type**: CLI Tool
- **Performance Goals**: Real-time token streaming (minimal buffering)
- **Constraints**: Offline-capable, strict `no_std` isolation for system-info components
- **Scale/Scope**: Local inference session

## Constitution Check
- **`crates/daedalus-system-info`**: Verify `#![no_std]` isolation. No heap allocations, no OS APIs.
- **`crates/daedalus-onnx`**: Isolate `ort` (ONNX Runtime) and `DirectML` dependencies here.
- **`apps/daedalus-cli`**: Handles UI, terminal rendering, and `Ctrl+C` signal handling.

## NDJSON Stdio IPC Contract
Implement a versioned NDJSON protocol over `stdout` for communication between the CLI and the inference engine.
- **Events**:
    - `loading_model`: Model file being read and parsed.
    - `initializing_session`: Runtime environment setup.
    - `thinking_delta`: Chunk of reasoning/CoT tokens.
    - `token_delta`: Chunk of final response tokens.
    - `completed`: Success signal.
    - `cancelled`: Graceful shutdown signal.
    - `error`: Terminal failure.
- **Diagnostics**: All logging, warnings, and non-protocol information MUST be written strictly to `stderr`.
- **Protocol Versioning**: Include a `protocolVersion` field in all messages to ensure forward/backward compatibility.

## Streaming `<think>...</think>` State Machine
Implement a robust parser to handle fragmented tags across token boundaries.
- **States**: `OutsideThink`, `InsideThink`, `PartialTag`.
- **Logic**:
    - Scan incoming `token_delta` or `thinking_delta` chunks.
    - If `<think>` is detected, switch to `InsideThink` and route to the reasoning UI component.
    - If `</think>` is detected, switch back to `OutsideThink` and route to the response UI component.
    - **Chunk Boundary Handling**: If a tag is split (e.g., `<thi` and `nk>`), the state machine must buffer the partial tag until the next chunk arrives.
    - **Fallback**: If the stream ends without a closing `</think>` or without any tags, the UI must gracefully render the accumulated content in the default response view.

## Verification Strategy
- **Unit Tests**:
    - Parser tests: Provide mocked NDJSON streams with fragmented tags and verify correct state transitions.
    - IPC Framing: Verify that `stdout` messages are valid NDJSON and `stderr` does not contain protocol data.
- **Integration Tests**:
    - End-to-end "smoke test" running a small ONNX model.
- **Workspace Verification**:
    - Run `cargo test --workspace -- --test-threads=1` to ensure no regressions in hardware-facing or thread-sensitive components.
    - Verify `daedalus-system-info` remains `no_std` compatible via target check.

# Technical Implementation Plan: ONNX CLI Inference

## Summary
Build an interactive CLI inference experience for running local ONNX models with real-time progress and streaming token output. Key features include lifecycle status feedback (loading, initializing, generating), visual separation of reasoning (CoT) blocks using `<think>` tags, and clean cancellation via `Ctrl+C`.

## Technical Context
- **Language/Version**: Rust 1.75+
- **Primary Dependencies**: `ort` (ONNX Runtime), `DirectML` (via `ort`), `serde_json` (for NDJSON IPC)
- **Storage**: Local filesystem (ONNX model files)
- **Testing**: `cargo test --workspace -- --test-threads=1`
- **Target Platform**: Desktop / Windows / Linux
- **Project Type**: CLI Tool
- **Performance Goals**: Real-time token streaming (minimal buffering)
- **Constraints**: Offline-capable, strict `no_std` isolation for system-info components
- **Scale/Scope**: Local inference session

## Constitution Check
- **`crates/daedalus-system-info`**: Verify `#![no_std]` isolation. No heap allocations, no OS APIs.
- **`crates/daedalus-onnx`**: Isolate `ort` (ONNX Runtime) and `DirectML` dependencies here.
- **`apps/daedalus-cli`**: Handles UI, terminal rendering, and `Ctrl+C` signal handling.

## NDJSON Stdio IPC Contract
Implement a versioned NDJSON protocol over `stdout` for communication between the CLI and the inference engine.
- **Events**:
    - `loading_model`: Model file being read and parsed.
    - `initializing_session`: Runtime environment setup.
    - `thinking_delta`: Chunk of reasoning/CoT tokens.
    - `token_delta`: Chunk of final response tokens.
    - `completed`: Success signal.
    - `cancelled`: Graceful shutdown signal.
    - `error`: Terminal failure.
- **Diagnostics**: All logging, warnings, and non-protocol information MUST be written strictly to `stderr`.
- **Protocol Versioning**: Include a `protocolVersion` field in all messages to ensure forward/backward compatibility.

## Streaming `<think>...</think>` State Machine
Implement a robust parser to handle fragmented tags across token boundaries.
- **States**: `OutsideThink`, `InsideThink`, `PartialTag`.
- **Logic**:
    - Scan incoming `token_delta` or `thinking_delta` chunks.
    - If `<think>` is detected, switch to `InsideThink` and route to the reasoning UI component.
    - If `</think>` is detected, switch back to `OutsideThink` and route to the response UI component.
    - **Chunk Boundary Handling**: If a tag is split (e.g., `<thi` and `nk>`), the state machine must buffer the partial tag until the next chunk arrives.
    - **Fallback**: If the stream ends without a closing `</think>` or without any tags, the UI must gracefully render the accumulated content in the default response view.

## Verification Strategy
- **Unit Tests**:
    - Parser tests: Provide mocked NDJSON streams with fragmented tags and verify correct state transitions.
    - IPC Framing: Verify that `stdout` messages are valid NDJSON and `stderr` does not contain protocol data.
- **Integration Tests**:
    - End-to-end "smoke test" running a small ONNX model.
- **Workspace Verification**:
    - Run `cargo test --workspace -- --test-threads=1` to ensure no regressions in hardware-facing or thread-sensitive components.
    - Verify `daedalus-system-info` remains `no_std` compatible via target check.

# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: 2026-12-04 | **Spec**: [link]

**Input**: Feature specification from `/specs/[###-feature-name]/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command; its definition describes the execution workflow.

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: [e.g., Python 3.11, Swift 5.9, Rust 1.75 or NEEDS CLARIFICATION]

**Primary Dependencies**: [e.g., FastAPI, UIKit, LLVM or NEEDS CLARIFICATION]

**Storage**: [if applicable, e.g., PostgreSQL, CoreData, files or N/A]

**Testing**: [e.g., pytest, XCTest, cargo test or NEEDS CLARIFICATION]

**Target Platform**: [e.g., Linux server, iOS 15+, WASM or NEEDS CLARIFICATION]

**Project Type**: [e.g., library/cli/web-service/mobile-app/compiler/desktop-app or NEEDS CLARIFICATION]

**Performance Goals**: [domain-specific, e.g., 1000 req/s, 10k lines/sec, 60 fps or NEEDS CLARIFICATION]

**Constraints**: [domain-specific, e.g., <200ms p95, <100MB memory, offline-capable or NEEDS CLARIFICATION]

**Scale/Scope**: [domain-specific, e.g., 10k users, 1M LOC, 50 screens or NEEDS CLARIFICATION]

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

[Gates determined based on constitution file]

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
â”œâ”€â”€ plan.md              # This file (/speckit.plan command output)
â”œâ”€â”€ research.md          # Phase 0 output (/speckit.plan command)
â”œâ”€â”€ data-model.md        # Phase 1 output (/speckit.plan command)
â”œâ”€â”€ quickstart.md        # Phase 1 output (/speckit.plan command)
â”œâ”€â”€ contracts/           # Phase 1 output (/speckit.plan command)
â””â”€â”€ tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```text
# [REMOVE IF UNUSED] Option 1: Single project (DEFAULT)
src/
â”œâ”€â”€ models/
â”œâ”€â”€ services/
â”œâ”€â”€ cli/
â””â”€â”€ lib/

tests/
â”œâ”€â”€ contract/
â”œâ”€â”€ integration/
â””â”€â”€ unit/

# [REMOVE IF UNUSED] Option 2: Web application (when "frontend" + "backend" detected)
backend/
â”œâ”€â”€ src/
â”‚   â”œâ”€â”€ models/
â”‚   â”œâ”€â”€ services/
â”‚   â””â”€â”€ api/
â””â”€â”€ tests/

frontend/
â”œâ”€â”€ src/
â”‚   â”œâ”€â”€ components/
â”‚   â”œâ”€â”€ pages/
â”‚   â””â”€â”€ services/
â””â”€â”€ tests/

# [REMOVE IF UNUSED] Option 3: Mobile + API (when "iOS/Android" detected)
api/
â””â”€â”€ [same as backend above]

ios/ or android/
â””â”€â”€ [platform-specific structure: feature modules, UI flows, platform tests]
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
