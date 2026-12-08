# Agentic Branch → Main Integration Plan

**Status:** Active integration plan. No code integration or merge has been performed by this review.  
**Last reviewed:** 2026-12-08  
**Source branch:** `ai/overnight-2026-12-05-1041`  
**Reviewed source baseline:** `ec49c60a925b74e26ce1ed5511e3f5b426bc2f1d`
**Documentation status:** This runbook was committed and refined after the source review. Obtain the current branch tip with `git rev-parse HEAD`.  
**Target:** the established Daedalus workspace on `main`

## 1. Objective

Selectively integrate useful, reviewed work from the agentic/overnight coding branch into the existing Daedalus runtime on `main`. Preserve the established workspace, crate boundaries, request protocol, runtime engine, ONNX backend, CLI, daemon, and portable system-information contract.

This is **not** a plan to merge the candidate branch wholesale. Treat it as a source of prototype code and feature requirements, not as a replacement architecture. Interactive text generation is a separate acceptance goal from tensor inference; do not claim token streaming until a real tokenizer-to-generation-to-detokenization path has been implemented and tested.

## 2. Git state observed

The project author supplied this local Git evidence:

- Working tree was clean.
- Current branch was `ai/overnight-2026-12-05-1041`.
- HEAD was `ec49c60` and matched the displayed remote-tracking branch at the time.
- Local `main` was an ancestor of HEAD; `git merge-base --is-ancestor main HEAD` returned success and printed `FAST-FORWARD POSSIBLE`.
- Three commits were shown after local `main`: `ac59e7e` (feature specification), `31ae705` (streaming/parser prototype), and `ec49c60` (CLI lifecycle/error handling).

A possible local fast-forward is only a Git graph fact, not a merge-safety result. The supplied graph showed `origin/main` at a different commit from local `main`. Refresh and compare the remote before creating an integration branch. No merge has been performed by this review.

## 3. Canonical architecture to preserve

The established `main` root workspace contains eight members:

| Path | Package | Responsibility |
|---|---|---|
| `crates/daedalus-system-info` | `daedalus-system-info` | Portable `no_std` hardware/system-information contract |
| `crates/daedalus-system-discovery` | `daedalus-system-discovery` | Host discovery adapter |
| `crates/runtime-protocol` | `daedalus-runtime-protocol` | Versioned request/response contract |
| `crates/runtime-engine` | `daedalus-runtime-engine` | Runtime method dispatch and orchestration |
| `crates/runtime-ipc` | `daedalus-runtime-ipc` | NDJSON stdio transport for the daemon |
| `crates/daedalus-onnx` | `daedalus-onnx` | Existing in-process ONNX tensor inference |
| `apps/daedalus-cli` | `daedalus-cli`, binary `dae` | CLI that invokes RuntimeEngine in-process |
| `apps/runtime-daemon` | `daedalus-runtime` | Standalone runtime process using runtime IPC |

Important existing behavior:

- The CLI calls `RuntimeEngine` in-process; it does not start or contact the daemon.
- The daemon uses `runtime-ipc` and `runtime-protocol` for newline-delimited JSON requests and responses.
- `runtime-engine` dispatches existing methods and conditionally exposes `onnx.infer` when built with the `onnx` feature.
- `crates/daedalus-onnx` already contains `ModelRunner`, execution-provider selection, and `SessionCache`. CPU execution is available; DirectML is feature-gated for the applicable Windows build.
- Existing ONNX support is `f32` tensor inference, not tokenizer-backed autoregressive text generation.
- `crates/daedalus-system-info` is the portable contract. Host discovery belongs in `crates/daedalus-system-discovery`.

The root workspace manifest and original crate paths are architectural boundaries, not disposable scaffolding.

## 4. Candidate branch inventory and findings

The reviewed branch changes 21 paths. The important groups are:

| Candidate changes | What exists | Integration assessment |
|---|---|---|
| `specs/001-onnx-cli-inference/` | Feature requirements, plan, tasks, checklist | Preserve useful requirements; correct technical plan and task status |
| `daedalus-onnx/src/model_loader.rs` | Local model-file loading into bytes | Review for reuse; do not keep as a second package |
| `daedalus-onnx/src/session.rs` | Direct `ort::Session` wrapper using `Array4<f32>` | Compare with `ModelRunner`; do not replace without a design reason |
| `daedalus-onnx/src/session_factory.rs` | Two nearly identical session constructors | Consolidate or discard |
| `daedalus-onnx/src/parser.rs` | `ThinkParser` for fragmented `<think>` tags, with tests | Potentially reusable after API and boundary-test review |
| `daedalus-onnx/src/streaming.rs` | `TokenStreamer` and parser adapter | Parser adapter is a prototype; inference method does not stream generated model tokens |
| `daedalus-cli/src/main.rs` and `error.rs` | Separate interactive CLI, lifecycle messages, Ctrl+C flag, error formatting | Selectively review and integrate into `apps/daedalus-cli` |
| `daedalus-system-info/` | Separate minimal `no_std` driver/sensor traits | Not a replacement for the established portable system-info contract |
| `crates/daedalus-onnx/src/protocol.rs` | Additional inference request/response enums | Must not compete with `runtime-protocol`; verify usage/export |
| Root `Cargo.toml` and `Cargo.lock` | Replaced workspace configuration and dependency resolution | Do not carry over wholesale |

### 4.1 Workspace and duplicate-package conflict

The candidate root `Cargo.toml` declares only:

~~~toml
[workspace]
members = ['daedalus-system-info', 'daedalus-onnx', 'daedalus-cli']
~~~

This removes the established runtime crates and applications from the workspace member list. It also removes the original `[workspace.package]` values (`version`, `edition`, and `publish`) inherited by existing members through `*.workspace = true`.

The candidate tree contains two packages named `daedalus-onnx`:

- `crates/daedalus-onnx` — established package using `ort 2.0.0-rc.15` and `ndarray 0.17`.
- `daedalus-onnx` — new package using `ort 2.0.0-rc.2` and `ndarray 0.15`.

The new CLI depends on the top-level package, while the existing runtime engine still points to `crates/daedalus-onnx`. The branch also duplicates the system-info crate and CLI at the repository root.

**Decision:** retain the original workspace, package metadata, and canonical paths. Do not merge the reduced manifest, duplicate packages, or lockfile wholesale.

### 4.2 Streaming is not yet text generation

The candidate `TokenStreamer::stream_inference` currently:

1. Runs one synchronous ONNX tensor inference.
2. Reads the output tensor's shape.
3. Formats the shape as a debug string.
4. Feeds that string to `ThinkParser`.

The candidate CLI's `prompt_to_tensor` converts raw UTF-8 bytes directly to `f32` values. This is not model-specific tokenization and does not establish that input tensors match a language model's contract.

The inspected source does not implement:

- Model/tokenizer/config compatibility resolution.
- Text tokenization into model token IDs.
- Correct model-specific input tensors, masks, and position inputs.
- Logits extraction and next-token selection/sampling.
- A repeated decode loop with stop conditions.
- KV-cache input/output handling where required.
- Token-to-text decoding and incremental text chunks.
- Cooperative cancellation inside an active generation loop.

The parser can classify text chunks containing `<think>` and `</think>` markers. It cannot create those chunks from ONNX tensor shapes. The current code therefore does **not** meet real-time generated-token streaming acceptance criteria.

### 4.3 Other review notes

- `InferenceSession` overlaps the established `ModelRunner` and `SessionCache` responsibilities.
- `SessionFactory` contains two methods with effectively duplicated session-construction bodies.
- The new `crates/daedalus-onnx/src/protocol.rs` is a separate protocol definition; it is not the established wire contract.
- The new system-info crate is not equivalent to the established normalized, bounded `SystemSnapshot` and `SystemInfoProvider` contract.
- The CLI's Ctrl+C flag is polled around input/segment processing; interruption of a blocking inference call has not been demonstrated.
- The candidate error middleware maps otherwise-unclassified failures to an I/O error; error categories need review.
- No candidate-branch build, test, profiling, model smoke-test, or cancellation result was supplied during this review. Static source inspection is not runtime verification.

## 5. Integration decisions

1. **Keep `main` as the architecture baseline.** Refresh from the latest intended `origin/main` before starting.
2. **Do not merge the candidate branch wholesale.** Transfer reviewed code selectively or apply narrow patches.
3. **Keep one ONNX crate.** Extend `crates/daedalus-onnx` and reuse `ModelRunner`, `SessionCache`, typed errors, and provider selection unless a documented and tested alternative is justified.
4. **Keep one CLI.** Integrate useful interactive behavior into `apps/daedalus-cli` and preserve its in-process `RuntimeEngine` entry path.
5. **Keep protocol ownership centralized.** Use `crates/runtime-protocol` for wire contracts and `crates/runtime-ipc` for daemon stdio transport. Do not add a competing protocol for the same boundary.
6. **Keep the portable system-info contract.** Do not replace `crates/daedalus-system-info` with the top-level prototype crate.
7. **Separate tensor inference from generation.** Specify a generation API/backend separately, including tokenizer/model compatibility, tensor shapes, decode semantics, cache behavior, and cancellation.
8. **Adopt only reviewed code.** The parser and CLI lifecycle/error ideas may be reused after tests and API review. Avoid copying duplicate session abstractions or unused message types.
9. **Preserve local-first operation.** Model assets and inference remain local; do not add hosted inference as a runtime dependency.
10. **Keep documentation evidence-based.** Task checkboxes, README claims, and architecture diagrams must describe observed behavior and completed tests.

## 6. Execution sequence

### Stage 0 — establish a safe integration baseline

- Confirm the working tree is clean and preserve the candidate branch and tags.
- Refresh `origin/main`.
- Compare local `main` with `origin/main`; do not assume they are identical.
- Create a new integration branch from the intended latest `origin/main`.
- Record the baseline commit and test output before applying candidate code.

### Stage 1 — restore and verify workspace integrity

- Retain the established root workspace members and inherited package metadata.
- Do not include the duplicate top-level packages as workspace members.
- Review `Cargo.lock` after manifests/features are settled; regenerate it from the canonical workspace.
- Run Cargo metadata and workspace checks before integrating application logic.
- Confirm the original runtime, IPC, protocol, CLI, daemon, discovery, and ONNX packages remain members and build targets.

### Stage 2 — integrate safe parser and CLI improvements

- Review `ThinkParser` tests for fragmented open/close tags, false positives, empty chunks, UTF-8 boundaries, and unfinished tags at end-of-stream.
- Decide whether the parser belongs in the ONNX backend, a generation/output module, or a shared text-stream module.
- Port lifecycle presentation and reviewed error handling into `apps/daedalus-cli`, not a new top-level CLI.
- Preserve stderr for diagnostics and stdout for machine-readable protocol output.
- Test Ctrl+C before, during, and after work. Distinguish a signal flag from interruption of a blocking operation.

### Stage 3 — design and implement real text generation

Before coding, choose a concrete ONNX text-generation model/export contract and record:

- Model family/version and expected ONNX graph layout.
- Tokenizer format and required companion files.
- Input/output names, types, ranks, and dynamic dimensions.
- Attention masks, position IDs, past/present key-value tensors, and cache semantics.
- Logits processing, sampling strategy, stop tokens, maximum output length, and deterministic test controls.
- Execution-provider behavior and memory/resource reporting.
- Error categories and cooperative cancellation points.

Then add a generation abstraction rather than treating raw f32 tensor output as text. Test tokenization, tensor construction, one decode step, repeated decoding, cache updates, stop conditions, detokenization, and streaming independently before CLI integration.

### Stage 4 — integrate through the existing runtime

- Decide whether generation is a new `RuntimeEngine` method, an in-process service used by the CLI, or both.
- Keep the existing CLI's in-process runtime model unless a daemon/IPC use case requires a protocol operation.
- If the daemon exposes generation, specify/version the request/event contract in `runtime-protocol` and implement framing through `runtime-ipc`.
- Avoid an ad hoc, unversioned side channel for model tensors or token streams.
- Keep `runtime.getInfo` capabilities synchronized with features actually compiled and available.

### Stage 5 — verify, document, and only then merge

Run formatting, workspace check/build/test, feature-specific ONNX tests, CLI smoke tests, daemon protocol tests if changed, and no_std verification for the portable system-info crate. Use a real small model for an end-to-end tensor test and a tokenizer-compatible generative model for a generation test. Record model provenance; do not commit model weights.

The final review must include a branch diff against refreshed `main`, workspace/dependency review, proof that duplicate packages are gone, exact test commands/platform/features, limitations, and updated context/architecture/README/task status.

Merge only after these checks pass. A successful fast-forward calculation alone is not a merge gate.

## 7. Required verification checklist

- [ ] `origin/main` refreshed and local/remote divergence recorded.
- [ ] Integration branch created from intended current `origin/main`.
- [ ] Root workspace retains the established eight-member architecture.
- [ ] No duplicate top-level `daedalus-onnx`, `daedalus-system-info`, or `daedalus-cli` packages remain.
- [ ] Existing `SessionCache`, `ModelRunner`, runtime dispatch, CLI, daemon, and protocol tests remain green.
- [ ] Parser tests cover chunk boundaries and malformed/unfinished tags.
- [ ] Tensor inference is verified separately from generative text streaming.
- [ ] Tokenizer/model contract is explicit and tested for the selected model.
- [ ] Generation loop, KV cache, stopping, detokenization, and streaming are verified.
- [ ] Ctrl+C cancellation is tested during active generation.
- [ ] Portable system-info no_std boundary is preserved and target-checked.
- [ ] Documentation and task checkboxes match implementation and test evidence.
- [ ] Final integration review is complete before merge.

## 8. Learning and interview-readiness requirement

For each adopted subsystem, maintain a short explanation of its responsibility, why it belongs in that crate, inputs/outputs/state transitions, callers/dependencies, important Rust concepts, tests, tradeoffs, alternatives, and limitations.

Do not treat AI-generated code or an AI summary as proof of understanding. The project author should be able to trace an execution path end to end, explain important functions and data types without the source open, make a small change, and defend the architectural choices in an interview.
