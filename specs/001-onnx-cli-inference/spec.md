# Feature Specification: Interactive ONNX CLI Inference

**Feature Branch**: `001-onnx-cli-inference`

**Created**: 2026-12-04

**Status**: Draft

**Input**: User description: "Build an interactive CLI inference experience for running local ONNX models end-to-end with real-time progress and streaming token output. Users can launch an inference session from the CLI against a local ONNX model, see clear lifecycle status feedback (loading model, initializing runtime session, generating), and watch tokens stream live to the terminal as they are produced. When a model emits explicit reasoning or chain-of-thought markers (such as <think> blocks), display that reasoning stream visually separated from the final response; when a model does not emit reasoning tokens, gracefully display standard streaming generation feedback without failing. Include clean cancellation on Ctrl+C and actionable error messages for missing models, invalid inputs, or runtime failures."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Launch Local Model Inference with Live Streaming & Lifecycle Feedback (Priority: P1)

A user launches an interactive inference session from the command line against a local ONNX model file and provides a prompt. The terminal immediately displays clear lifecycle status feedback as the system progresses through loading the model, initializing the runtime session, and generating output, followed by tokens streaming live to the terminal as they are produced.

**Why this priority**: This is the core end-to-end value proposition—running a local ONNX model from the CLI with real-time visibility into both setup progress and token generation.

**Independent Test**: Can be fully tested by invoking the CLI with a valid local ONNX model and prompt, verifying that lifecycle stages appear in order and generated tokens stream incrementally to the terminal until completion.

**Acceptance Scenarios**:

1. **Given** a valid local ONNX model file and a user prompt, **When** the user launches the CLI inference command, **Then** the terminal displays sequential lifecycle status indicators for loading the model, initializing the runtime session, and generating.
2. **Given** an active generation phase, **When** the model produces output tokens, **Then** each token is rendered to the terminal in real time as it is produced rather than waiting for the entire response to finish.
3. **Given** a completed generation, **When** the final token is emitted, **Then** the session cleanly concludes and returns control to the user with a normal exit status.

---

### User Story 2 - Reasoning Block Separation & Graceful Fallback (Priority: P2)

When a model emits explicit reasoning or chain-of-thought markers (such as `<think>...</think>` blocks), the CLI visually separates the reasoning stream from the final response in real time using the "Reasoning Block Separation" UI pattern. When a model does not emit reasoning markers, the CLI gracefully displays standard streaming generation feedback without errors or broken formatting.

**Why this priority**: Reasoning-capable models are common in local inference, and users need to distinguish internal chain-of-thought from the final answer without breaking compatibility with standard models.

**Independent Test**: Can be tested by running inference with (a) a model/stream that emits `<think>` blocks and (b) a standard model/stream without `<think>` blocks, verifying visual separation in (a) and clean standard output in (b).

**Acceptance Scenarios**:

1. **Given** a model that emits `<think>` and `</think>` markers during generation, **When** tokens stream to the terminal, **Then** the reasoning content inside the markers is visually separated from the final response content using the "Reasoning Block Separation" UI pattern.
2. **Given** a model that does not emit any reasoning markers, **When** tokens stream to the terminal, **Then** the CLI displays standard streaming generation output cleanly without warnings, errors, or missing text.
3. **Given** a model that emits an unclosed `<think>` block before generation ends or is cancelled, **When** the stream terminates, **Then** the CLI handles the partial block gracefully without hanging or corrupting terminal output.

---

### User Story 3 - Clean Cancellation & Actionable Error Handling (Priority: P3)

A user can cleanly cancel an in-progress inference session at any time using `Ctrl+C`, returning the terminal to a clean state. When errors occur—such as a missing model file, invalid input/prompt, or a runtime failure—the CLI presents a clear, actionable error message and exits with a non-zero status.

**Why this priority**: Local model loading and generation can be long-running or misconfigured; users need safe interruption and clear diagnostics to recover quickly.

**Independent Test**: Can be tested by sending `Ctrl+C` during model loading or token generation, and by invoking the CLI with a non-existent model path, malformed inputs, or a corrupted model file.

**Acceptance Scenarios**:

1. **Given** an active inference session (during loading, initialization, or token generation), **When** the user presses `Ctrl+C`, **Then** the session stops promptly, releases resources, restores normal terminal state, and exits cleanly.
2. **Given** a path to a missing or unreadable ONNX model file, **When** the user launches inference, **Then** the CLI displays an actionable error message identifying the missing path and exits with a non-zero status.
3. **Given** invalid user input or a runtime failure during session initialization or generation, **When** the failure occurs, **Then** the CLI displays a clear, human-readable error message explaining what failed and exits with a non-zero status.


---

### Edge Cases

- What happens when the model file exists but is empty, corrupted, or not a valid ONNX model? The CLI reports an actionable runtime/format error and exits with a non-zero status.
- What happens when the user provides an empty prompt or invalid CLI flags? The CLI rejects the input before loading the model and displays usage guidance.
- What happens when `Ctrl+C` is pressed repeatedly during cancellation? The CLI does not hang or panic and exits cleanly.
- What happens when output is piped or redirected to a non-interactive terminal? Status/progress indicators do not corrupt the final response stream.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Users MUST be able to launch a local ONNX model inference session from the CLI by specifying a local model path and a prompt.
- **FR-002**: The CLI MUST display clear, sequential lifecycle status feedback covering at least: loading the model, initializing the runtime session, and generating.
- **FR-003**: The CLI MUST stream generated tokens to the terminal in real time as they are produced.
- **FR-004**: When a model emits explicit reasoning markers (such as `<think>...</think>`), the CLI MUST visually separate the reasoning stream from the final response in the terminal output using the "Reasoning Block Separation" UI pattern.
- **FR-005**: When a model does not emit reasoning markers, the CLI MUST gracefully display standard streaming generation output without failing or emitting spurious errors.
- **FR-006**: The CLI MUST support clean cancellation on `Ctrl+C` during any lifecycle phase (loading, initializing, generating), restoring terminal state and exiting cleanly.
- **FR-007**: The CLI MUST provide actionable, human-readable error messages and a non-zero exit code for missing model files, invalid inputs, and runtime failures.
- **FR-008**: All inference execution MUST operate locally against the provided ONNX model without requiring network connectivity.

### Key Entities *(include if feature involves data)*

- **Inference Session**: Represents a single CLI run against a local ONNX model, tracking its lifecycle state (`Loading`, `Initializing`, `Generating`, `Completed`, `Cancelled`, `Failed`).
- **Token Stream**: The sequence of output chunks produced during generation, classified as either `Reasoning` (inside explicit markers such as `<think>`) or `Response` (standard output).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users see initial lifecycle status feedback within 500ms of invoking the CLI inference command.
- **SC-002**: Generated tokens appear in the terminal incrementally as they are produced, with no artificial buffering of the full response.
- **SC-003**: 100% of tested models with `<think>` markers display reasoning visually separated from the final response using the "Reasoning Block Separation" UI pattern, and 100% of tested models without `<think>` markers complete standard streaming without error.
- **SC-004**: Pressing `Ctrl+C` during any phase terminates the session and returns control to the shell within 2 seconds without leaving the terminal in a corrupted state.
- **SC-005**: Missing model paths, invalid inputs, and runtime failures produce actionable error messages (identifying the cause and next step) in 100% of failure cases.

## Assumptions

- Users provide a valid local ONNX model file (and any required companion tokenizer/config files expected alongside it) on the local filesystem.
- Inference runs locally on the host machine without requiring remote APIs or marketplace connectivity.
- `<think>` and `</think>` are the primary explicit reasoning markers supported in v1, with graceful fallback when absent.

The "Reasoning Block Separation" UI pattern follows these rules:
- Reasoning blocks are prefixed with `[REASONING]`.
- Each line within the reasoning block is indented by 2 spaces.
- Reasoning blocks are visually separated from the standard final response stream.
