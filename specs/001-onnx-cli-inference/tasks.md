---
description: "Task list for ONNX CLI Inference system"
---

# Tasks: ONNX CLI Inference

> **Implementation status (2026-12-08):** This task file originally recorded prototype progress on `ai/overnight-2026-12-05-1041`; checkmarks are not proof that user-visible acceptance criteria are satisfied. Source review found that `stream_inference` formats a tensor shape rather than generated tokens, the prototype CLI is a duplicate outside the canonical workspace, and no candidate-branch workspace/test/profile/model-run output has been supplied. Reopened tasks must be completed in the established workspace. See [agents-files/INTEGRATION_PLAN.md](../../agents-files/INTEGRATION_PLAN.md).

**Input**: Design documents from `/specs/001-onnx-cli-inference/`

**Prerequisites**: plan.md (required), spec.md (required for user stories)

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Create workspace and crate structure per plan.md
- [x] T002 Initialize Rust workspace with `daedalus-system-info`, `daedalus-onnx`, and `daedalus-cli` crates
- [ ] T003 [P] Configure and verify workspace linting (clippy) and formatting (rustfmt) in the canonical workspace
- [ ] T004 [P] Verify the portable `no_std` contract in canonical `crates/daedalus-system-info` for the required target
- [x] T005 Create CLI error types and diagnostic logging (stderr) in the CLI prototype
- [ ] T006 Decide whether inference needs a new wire event; if required, add it to existing `runtime-protocol` and use `runtime-ipc` for daemon transport (prototype protocol module is not integrated)





---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete
- [x] T006 Create NDJSON protocol definition for `stdout` IPC in `daedalus-onnx`

- [x] T007 [P] Implement `<think>` tag state machine parser in `daedalus-onnx`
- [x] T008 Create base session models and lifecycle state enums in `daedalus-onnx`
- [x] T009 Implement core error handling and diagnostics middleware in `daedalus-cli`

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Launch Local Model Inference (Priority: P1) 🚀 MVP

**Goal**: Launch inference with live streaming and lifecycle status.

**Independent Test**: Invoke CLI with valid ONNX model; verify lifecycle stages (Loading -> Initializing -> Generating) and real-time token streaming.

### Implementation for User Story 1

- [x] T010 [P] [US1] Create Model Loader in `daedalus-onnx` (T008, T006)
- [x] T011 [P] [US1] Implement `ort` session initialization in `daedalus-onnx`
- [ ] T012 [US1] Implement real generated-token streaming from model token IDs through detokenized text chunks (prototype currently formats the output tensor shape)
- [x] T013 [US1] Implement Lifecycle status UI in `daedalus-cli`
- [ ] T014 [US1] Integrate the generation backend into existing `apps/daedalus-cli` and verify end-to-end text generation (do not create a competing top-level CLI)

---

## Phase 4: User Story 2 - Visual Reasoning Separation (Priority: P2)

**Goal**: Visually separate `<think>` blocks from final output.

**Independent Test**: Run inference with a model emitting `<think>` blocks; verify visual separation from standard output.

### Implementation for User Story 2

- [x] T015 [P] [US2] Implement Reasoning UI component in `daedalus-cli`
- [x] T016 [US2] Integrate state machine parser (T007) with CLI UI to route tokens
- [x] T017 [US2] Implement graceful fallback for models without `<think>` tags

---

## Phase 5: User Story 3 - Cancellation & Error Handling (Priority: P3)

**Goal**: Clean `Ctrl+C` handling and actionable error messages.

**Independent Test**: Send `Ctrl+C` during generation; verify prompt exit. Provide missing model path; verify actionable error message.

### Implementation for User Story 3

- [x] T018 [P] [US3] Implement `Ctrl+C` signal handler in `daedalus-cli`
- [x] T019 [US3] Implement actionable error message formatter in `daedalus-cli`
- [x] T020 [US3] Integrate error handling across all lifecycle phases

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T021 [P] Create and validate a quickstart for the integrated implementation
- [x] T022 Code cleanup and refactoring
- [ ] T023 Profile actual generated-token streaming latency after the generation path works
- [ ] T024 Final verification of the restored canonical workspace (`cargo test --workspace -- --test-threads=1`)
- [ ] T025 Run and record quickstart validation against the integrated workspace

---

## Dependencies & Execution Order

### Phase Dependencies
- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies
- **User Story 1 (P1)**: Can start after Foundational (Phase 2)
- **User Story 2 (P2)**: Can start after Foundational (Phase 2)
- **User Story 3 (P3)**: Can start after Foundational (Phase 2)

### Within Each User Story
- Tests MUST be written and FAIL before implementation
- Models before services
- Services before endpoints
- Core implementation before integration

---

## Implementation Strategy
### MVP First (User Story 1 Only)
1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready
