# Daedalus — Working Context

> Current status, verified source findings, test evidence, and immediate work. The durable architecture authority is [ARCHITECTURE.md](./ARCHITECTURE.md); the branch integration sequence is [INTEGRATION_PLAN.md](./INTEGRATION_PLAN.md).

**Last reviewed:** 2026-12-08  
**Current review branch:** `ai/overnight-2026-12-05-1041`  
**Reviewed source baseline:** `ec49c60a925b74e26ce1ed5511e3f5b426bc2f1d`
**Documentation status:** Context and architecture updates were committed after this source review. Obtain the current branch tip with `git rev-parse HEAD`.  
**Integration target:** the established Daedalus workspace on `main`

## 1. Immediate direction

The next engineering task is to **selectively integrate useful, reviewed code from the agentic/overnight coding branch into the established `main` architecture**.

Do not merge the current branch wholesale. It contains a prototype ONNX CLI implementation and a reduced/duplicated Cargo workspace that conflicts with the existing runtime structure. Preserve the branch as a source of candidate code, restore the canonical workspace on a separate integration branch, and port only reviewed functionality.

The target is not merely a compiling CLI. It is a coherent implementation that preserves Daedalus's runtime boundaries and can be explained by the project author from the CLI/API entry point through inference execution and result handling.

Read [INTEGRATION_PLAN.md](./INTEGRATION_PLAN.md) before starting integration work.

## 2. Git evidence supplied during review

The project author supplied the following local output:

- Working tree reported clean.
- Current branch: `ai/overnight-2026-12-05-1041`.
- Current HEAD and displayed remote-tracking branch: `ec49c60`.
- `git merge-base --is-ancestor main HEAD` succeeded and printed `FAST-FORWARD POSSIBLE`.
- Three commits appeared after local `main`:
  - `ac59e7e` — ONNX CLI inference feature specification, plan, tasks, and checklist.
  - `31ae705` — parser/token-streaming prototype.
  - `ec49c60` — CLI lifecycle and error handling.

The fast-forward result is not proof of integration safety. The supplied graph showed `origin/main` at a different commit from local `main`. Refresh and compare the remote before creating the integration branch. Documentation-only commits were added to this candidate branch after the source review; no code merge into `main` has been performed.

## 3. Established `main` baseline to preserve

The original root workspace on `main` has eight members:

- `crates/daedalus-system-info` — portable `no_std`, heapless system-information contract and `SystemInfoProvider`.
- `crates/daedalus-system-discovery` — host-side `sysinfo` adapter.
- `crates/runtime-protocol` — versioned request/response types.
- `crates/runtime-engine` — method dispatch and provider orchestration.
- `crates/runtime-ipc` — NDJSON stdin/stdout transport for the daemon.
- `crates/daedalus-onnx` — existing ONNX tensor-inference backend.
- `apps/daedalus-cli` — existing CLI application; binary name `dae`; calls `RuntimeEngine` in-process.
- `apps/runtime-daemon` — standalone `daedalus-runtime` process using `runtime-ipc`.

The original root `Cargo.toml` also defines shared `[workspace.package]` values and dependencies. Preserve the original workspace structure and package inheritance.

### Existing ONNX capability on `main`

The existing `crates/daedalus-onnx` includes:

- `ModelRunner` for in-process ONNX model loading and `f32` tensor execution.
- `ExecutionProviderChoice` with CPU selection and feature-gated DirectML selection.
- `SessionCache` for reuse of loaded model sessions.
- Typed ONNX error handling.
- Runtime-engine handling for `onnx.infer` when the `onnx` feature is enabled. DirectML is available through the relevant feature on supported Windows builds.

This is tensor inference, not a general text-generation system. It does not establish tokenizer support, autoregressive decoding, KV-cache generation, or text detokenization.

## 4. What the candidate branch adds

The branch introduces a separate top-level workspace:

- `daedalus-onnx/` — new ModelLoader, InferenceSession, SessionFactory, ThinkParser, and TokenStreamer.
- `daedalus-cli/` — separate interactive CLI and error middleware.
- `daedalus-system-info/` — separate minimal `no_std` driver/sensor traits.
- `crates/daedalus-onnx/src/protocol.rs` — additional inference protocol types.
- `specs/001-onnx-cli-inference/` — feature requirements and prototype task documentation.

Potentially reusable work:
- The fragmented `<think>...</think>` parser and its unit tests.
- CLI lifecycle/status presentation and some error-formatting ideas.
- Model-loading/session code as reference material, after comparison with the existing backend.
- The feature specification's desired interactive local-inference behavior, after correcting its technical plan and task status.

## 5. Findings that block a wholesale merge

### 5.1 The root workspace was replaced

The candidate root `Cargo.toml` declares only `daedalus-system-info`, `daedalus-onnx`, and `daedalus-cli`. It drops the established workspace members and omits the original `[workspace.package]` metadata inherited by existing manifests through `version.workspace`, `edition.workspace`, and `publish.workspace`.

### 5.2 Duplicate packages and dependency divergence

The branch contains both `crates/daedalus-onnx` and top-level `daedalus-onnx`, each defining package name `daedalus-onnx`. The established crate uses `ort 2.0.0-rc.15` and `ndarray 0.17`; the new package uses `ort 2.0.0-rc.2` and `ndarray 0.15`.

It also duplicates `daedalus-system-info` and the CLI at top level. The existing runtime engine still depends on `crates/daedalus-onnx`, while the new CLI depends on the top-level crate and bypasses the established runtime engine.

### 5.3 The streaming path does not generate text tokens

The inspected `TokenStreamer::stream_inference` runs one tensor inference, formats `output.shape()` as a debug string, and feeds that string to `ThinkParser`. The parser can classify text chunks, but this path does not produce chunks from model token generation.

The candidate CLI's `prompt_to_tensor` casts raw prompt bytes to `f32`. It does not invoke a model tokenizer or establish the correct input tensor contract.

The inspected code does not show tokenizer loading, model-specific tensor construction, logits sampling, an iterative decode loop, KV-cache updates, stop-token handling, detokenization, or demonstrated cancellation inside an active generation loop. Interactive text generation therefore remains incomplete.

### 5.4 Additional review notes

- `InferenceSession` overlaps existing `ModelRunner` and `SessionCache` responsibilities.
- `SessionFactory` has duplicated session-construction logic.
- The new inference `protocol.rs` competes with `runtime-protocol` and was not observed being exported/used by the candidate library.
- The new system-info crate does not replace the established normalized, bounded snapshot/provider contract.
- Ctrl+C sets an atomic flag, but cancellation during synchronous inference has not been demonstrated.
- The error middleware maps otherwise-unclassified failures to an I/O error; categories need review.
- No candidate-branch build, test, profile, or model-run output was supplied. No test result is claimed here.

## 6. Immediate next actions

1. Run the candidate diagnostics from the current branch:
   `cargo test --workspace`  
   `cargo check --manifest-path crates/runtime-engine/Cargo.toml`  
   `git rev-list --left-right --count origin/main...main`

   These checks have been requested but their output has not yet been supplied.
2. Refresh `origin/main` and confirm local/remote divergence.
3. Create a separate integration branch from the intended latest `origin/main`; keep `ai/overnight-2026-12-05-1041` intact.
4. Restore the established root workspace and canonical members first.
5. Port the parser and reviewed CLI lifecycle/error behavior into the existing crate paths.
6. Reuse/extend `ModelRunner` and `SessionCache`; do not introduce a second ONNX package.
7. Specify a concrete model/tokenizer contract before implementing real autoregressive generation.
8. Add tests at each layer, then run full workspace and feature-specific validation.
9. Update task status, README, and architecture only as the corresponding behavior is verified.

See [INTEGRATION_PLAN.md](./INTEGRATION_PLAN.md) for the staged procedure and acceptance checklist.

## 7. Code-understanding and interview goal

For every integrated component, the project author should be able to explain:

- What problem it solves and why it belongs in that crate.
- Its public types/functions, input data, output data, and state transitions.
- The caller/callee path and dependencies.
- Relevant Rust concepts: ownership, borrowing, references, traits, generics, error propagation, and async/concurrency where used.
- What the tests demonstrate and what they do not prove.
- Why the architecture was chosen over plausible alternatives.
- What is implemented, partially implemented, and planned.

Use a repeatable study loop: inspect one function/type, trace callers and tests, explain it without looking, implement a simplified version, make a small controlled change, run tests, and practice defending the design. Generated code or an AI summary is not proof of understanding.

## 8. Documentation authority

- [AGENTS.md](./AGENTS.md) — coding-agent rules and mandatory workflow.
- [ARCHITECTURE.md](./ARCHITECTURE.md) — durable architecture and crate-boundary authority.
- [INTEGRATION_PLAN.md](./INTEGRATION_PLAN.md) — active integration runbook and branch findings.
- [../README.md](../README.md) — human-facing overview, setup, usage, and status.
- [../docs/SYSTEM_DISCOVERY.md](../docs/SYSTEM_DISCOVERY.md) — hardware-discovery API reference.
- [../specs/001-onnx-cli-inference/](../specs/001-onnx-cli-inference/) — desired CLI behavior; implementation status must follow this context and its task list.

Refresh this file when branch state, implementation status, or verified test evidence changes. Put permanent design decisions in `ARCHITECTURE.md`, not only in this working context.
