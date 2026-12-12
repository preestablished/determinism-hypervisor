The central idea is to attach an ordered decision script to each `RunRequest`, answer guest `inject_point` calls through the existing `FaultPlan`, and record successful answers through the existing canonical DHILOG `PIO_ANSWER` path. Replay continues to derive answers exclusively from DHILOG.

This is an independent proposal based on the supplied excerpts. No tools, panel seats, filesystem writes, tracker operations, or implementation were performed. The plan directory and review workflow described below are prospective.

### Behavior and API

Use **strict sequence matching with an expected name on every entry**. Each query consumes exactly the next entry, including repeated names. Compare the resolved name byte for byte; never match on boot-local `name_id` or `iseq`.

There is no query kind in the supplied `FaultPlan::decide` interface. Consequently, kind is an **answer field**, not a matching key.

Proposed additions to the canonical `proto/hypervisor.proto`:

| NEW symbol or field | Definition and semantics |
|---|---|
| `RunRequest.decision_script = 9` | Optional `DecisionScript`; absent and empty both supply zero decisions. |
| `DecisionScript` | Ordered repeated `ScriptedDecision entries`. |
| `ScriptedDecision` | `string expected_name`, `uint32 kind`, `uint32 arg`. |
| `RunResponse.script_usage = 10` | `ScriptUsage`, present for successful recording Runs, including an empty script. |
| `ScriptUsage` | Total, consumed, and unused entry counts. |
| `ErrorDetail.script_failure = 4` | Optional structured `ScriptFailure`. |
| `ScriptFailure` | Failure reason, zero-based entry index, usage counts, and available expected/actual name, `iseq`, and `name_id`. |

Validate the whole request before changing runtime state:

- `expected_name` must be nonempty and must fit the SDK’s actual name limits. Those limits are an evidence gap.
- `kind` must be `64..=255`.
- `arg` must be `0..=0x00ff_ffff`.
- Reject oversized scripts explicitly; proposed limits are 65,536 entries and 1 MiB of aggregate UTF-8 name bytes. These are new policy choices, not existing limits.

Convert validated entries to `FaultDecision::Workload`; do not accept prepacked words or rely on `pack()` truncation.

An exhausted script, unresolved name, or name mismatch fails the Run with `FAILED_PRECONDITION` and structured `ErrorDetail`. Invalid request encoding uses `INVALID_ARGUMENT`. These failures are not determinism violations and must not use `DATA_LOSS`.

Unused entries are allowed and explicitly reported at every successful Run end, including budget stops, external pauses, hard caps, and guest termination. They are discarded rather than carried into another Run. Clients continuing after a budget stop supply the remaining entries themselves.

### Ownership and implementation boundaries

The worker actor owns each Run’s lifetime. Its production detchannel device owns the active validated script and cursor during that Run. Scripts are neither machine configuration nor snapshot state, and they are not needed to replay a recording.

Proposed NEW worker module:

`crates/dh-worker/src/scripted_decisions.rs`

Its proposed interfaces are:

```rust
ValidatedDecisionScript::try_from_proto(...)
ScriptedFaultPlan::inactive()
ScriptedFaultPlan::begin_run(script)
ScriptedFaultPlan::begin_inject_in()
ScriptedFaultPlan::finish_inject_in(candidate_value)
ScriptedFaultPlan::finish_run()
ScriptedFaultPlan::abort_run()
```

NEW types:

- `ValidatedDecisionScript`: immutable validated entries.
- `ScriptedFaultPlan`: active entries, cursor, per-IN invocation state, and latched failure.
- `ScriptFailure`: typed Rust failure mapped to protobuf details.
- `ScriptUsage`: internal consumption report.

`ScriptedFaultPlan` implements the existing, infallible `FaultPlan`. It resolves and consumes the next entry only on a successful match. On failure it latches a typed error and returns an internal placeholder.

**That placeholder must never be logged as a successful answer, copied into the KVM IO buffer, or delivered by another `KVM_RUN`.** Checking only after the existing `pio_in` returns is insufficient because that function currently logs the answer already.

To enforce this, add a checked answer path in `dh-devices`, without changing the guest-sdk `FaultPlan` trait:

```rust
// NEW; signature proposed
pub fn pio_in_checked<E>(
    &mut self,
    port: u16,
    ctx: &mut DevCtx,
    validate: impl FnOnce(&mut P, u32) -> Result<(), E>,
) -> Result<u32, E>;
```

Refactor the existing inject handling so it:

1. Calculates a candidate answer using the existing responder.
2. Stages its `pio_answer` sink call locally.
3. Runs the validation callback.
4. Commits exactly one canonical `PIO_ANSWER` only on success.
5. Returns the validated value.

The existing `pio_in` uses the same internal implementation with an infallible validator, preserving its existing callers and replay behavior.

For production scripted Runs, `begin_inject_in` resets a per-IN marker. `decide` marks that it was called. `finish_inject_in` rejects a missing call, duplicate call, or latched script error. This also catches the existing no-OUT, pre-initialization, and unmatched-query fallback paths before their candidate zero can reach the guest.

The complete `ChannelWriteSink` interface is not embedded. Implementing the staging sink without forwarding an answer prematurely is an execution-time inspection requirement.

### Exact existing change points

| Existing location | Proposed change |
|---|---|
| `proto/hypervisor.proto:187–206` | Add the Run script and NEW messages. |
| `proto/hypervisor.proto:228–243` | Add successful usage reporting. |
| `proto/hypervisor.proto:465–469` | Add structured script failure details; preserve fields 1–3. |
| `crates/dh-worker/src/service.rs`, existing `RuntimeDetChannel` alias | Replace the recording-side `LogFaultPlan` parameter with `ScriptedFaultPlan`. Its definition is not included in the evidence. |
| `service.rs:2514–2605` | Construct an inactive scripted recording device. Keep the replay-source branch distinct and log-backed. |
| `service.rs:2688`, `runtime_detchannel_mut` | Update the existing concrete downcast to the new recording device type. |
| `service.rs:2937–2955` | Begin the IN attempt, use checked handling, and propagate typed failure before copying bytes into `data`. |
| Existing `drive_recorded_run` | Accept validated script input; arm after preparation/restoration and before execution; finalize or abort on every exit. |
| `service.rs:3994–4056` | Populate usage on success and preserve script errors through the faulted-runtime path. |
| `service.rs:4834–4871` | Validate the request and pass the script into the actor-owned Run. |
| Existing `run_error_to_status` and underlying error propagation | Preserve structured script failures rather than converting them only to strings. Exact intermediate error types are an evidence gap. |
| `crates/dh-devices/src/detchannel.rs:625–721` | Add staged checked handling for ordinary, restored-pending, and fallback inject paths. |
| `crates/dh-worker/src/replay_engine.rs` | Preserve `ReplayInjectPlanSource`, its canonical-record decoding, answer comparison, and unused-answer diagnostics. |
| Worker module declaration and all affected Rust protobuf literals | Declare the NEW module and supply new fields or defaults. Enumerating all callers requires later source inspection. |

The canonical proto remains owned by local `dh-proto` and generated with vendored protoc. Do not expand the control-plane placeholder.

### Run, failure, snapshot, and replay flow

For recording:

1. Validate the request without mutating the slot.
2. Acquire the existing actor lifecycle ownership.
3. Finish existing preparation and EVTC restoration.
4. Install a fresh script in the recording detchannel device.
5. Let `OUT PORT_INJECT` drain the guest’s query as today.
6. At the answering IN, stage the result and validate the script decision.
7. Commit the existing canonical answer and fill the KVM buffer only on success.
8. Finalize usage and remove the script on every Run exit.

A runtime script failure faults the slot through the existing fault lifecycle. Do not resume it or implicitly advance to another entry. Recovery requires Destroy or Restore, then a fresh Run script. Preserve the diagnostic and any valid recording prefix, but do not advertise that prefix as a successfully completed Run.

EVTC restores continue to create fresh plans. An explicitly restored slot remains inactive until its next Run attaches a script; no script cursor leaks across restores or slot reuse.

**Assumption requiring verification:** recording does not silently replace the detchannel plan during an active Run. If an internal restore can do that, reattach the same Run’s entries and cursor before further execution. A reset or inactive plan during execution must fail closed.

For replay, keep the current implementation: read canonical DHILOG answers, construct `ReplayInjectFaultPlan`, regenerate device outputs, and compare them. Replay receives neither a script nor a script-file dependency. Do not add script entries or script identities to replay inputs.

Decision timing remains the existing guest OUT/IN exit timing, with virtual time derived from instruction count. Script lookup performs no host-clock scheduling, polling, or interactive wait. Wall-clock delays may affect throughput, never the chosen answer or guest boundary.

### Reusable guest and artifact

The sibling **guest-sdk** should own the guest because it owns SDK region registration, workload binaries, and Linux image staging.

Proposed NEW guest-sdk files:

- `tests/vm/workloads/src/bin/scripted_decision_tree.rs`
- `tests/vm/build-scripted-decisions.sh`
- `docs/scripted-decision-tree.md`

Add a `scripted-decision-tree` binary to the existing `tests/vm/workloads/Cargo.toml`.

Use eight sequential inject points with fixed names `tree/0` through `tree/7`. The guest’s documented workload schema accepts kind `64`, with argument `0` or `1`, as its two branches. The hypervisor remains opaque to those workload semantics and accepts the full workload-kind range.

Each answer selects a real branch and updates a fixed, documented wrapping-integer digest. Publish through a registered SDK region:

- Layout version and decision capacity.
- Completed decision count.
- Eight packed answer words.
- Eight branch/path bytes.
- Initial digest and each successive digest.
- Terminal success or invalid-workload-answer status.

Use an explicitly encoded little-endian byte layout with initialized bytes and no Rust struct padding. Keep its storage mapped and stable, and retain the region handle for the process lifetime. Publish the completed count after the corresponding entry and digest bytes. Inspect the region only at paused boundaries.

The guest contains no randomness, timers, private inputs, application identities, or game-specific content. SDK initialization, registration, or invalid workload answers produce explicit failure; they do not select an implicit branch.

Build and stage it using the existing `m5_inject_roundtrip.rs` pattern: agent, workload binary, minimal boot configuration, kernel, and initramfs. Do not introduce generic launch configuration.

Proposed NEW hypervisor files:

- `crates/dh-worker/tests/scripted_decisions.rs`
- `ci/prepare-scripted-decisions.sh`
- `tests/fixtures/scripted-decisions.pin.json`
- `docs/scripted-decisions.md`

The SDK deliverable should publish an immutable clean-room fixture archive containing kernel, initramfs, checksums, source revision, and the region-layout documentation. The hypervisor pin records the actual SDK deliverable commit, immutable artifact locator, and archive SHA-256. The preparation script verifies the archive and stages it under `target/scripted-decisions-fixture`.

The current SDK revision is a baseline evidence pin, **not** a usable pin for this new guest. The immutable artifact, its retention/access policy, and owner acceptance are readiness blockers.

### Acceptance setup and tests

Use the existing Linux integration boot path. First boot until the first `InjectQuery` for `tree/0`, pause after its OUT and before its answering IN, and snapshot that state. Existing pending OUT/IN restoration tests support this design.

**Evidence gap:** the excerpts do not prove that the production `NextSdkEvent` pause path leaves that exact boundary available without advancing through the IN. Verify this first. If it does not, the proposed common-snapshot setup needs refinement before readiness; do not assume the boundary exists.

Restore that same snapshot for:

- Script A: eight kind-64 answers with argument `0`.
- Script B: the same script except argument `1` at decision index 4.

Both Runs must terminate successfully with eight consumed entries, different published paths and final digests, and different final state hashes.

Proposed exact NEW tests:

| Location | Test names and checks |
|---|---|
| Worker script module | `script_validation_rejects_invalid_encoding`; `script_consumes_strict_sequence_with_repeated_names`; `script_exhaustion_latches_typed_failure`; `script_name_mismatch_does_not_advance`; `script_requires_resolved_name`; `script_finish_reports_and_discards_unused_entries` |
| Detchannel unit tests | `checked_inject_commits_one_answer_on_success`; `checked_inject_failure_commits_no_answer`; `checked_inject_rejects_fallback_before_commit`; `checked_restored_pending_inject_uses_script` |
| Worker service tests | `run_script_validation_preserves_paused_slot`; `run_script_error_has_typed_details_and_faults_slot`; `run_script_is_cleared_on_every_exit`; `run_reports_unused_script_entries` |
| NEW integration target | `scripted_decisions_kvm_acceptance`, ignored and artifact-dependent |

The KVM acceptance test must:

1. Verify fixture revision and archive digest.
2. Produce both recordings from the same snapshot.
3. Inspect published answers, paths, and all digest prefixes.
4. Replay each recording 20 times and compare each replay’s final hash with its recording.
5. Exercise exhaustion and name mismatch through the public Run API; inspect structured error details.
6. Confirm failure commits no placeholder answer and never resumes the guest afterward.
7. Confirm no script survives Restore or a later Run.
8. Exercise unused-entry reporting.
9. Compare raw encoded canonical record bytes strictly before the differing answer at decision 4, plus published decision/digest prefixes. Exclude container headers and trailers from this prefix assertion.
10. Repeat recording with injected host-side servicing delays and compare answer-boundary instruction counts, virtual times, canonical records, and final hashes.

The final check is empirical evidence of host-scheduling independence, not a proof.

### Dependency order and gates

1. **Finish planning artifacts and required panel refinement.** Prospectively create `.agents/plans/scripted-decisions/` with the proposal, evidence gaps, local requests, seat outputs, refinement record, and readiness report. Use Opus through claude, Sol through codex, and Grok through grok. Configure `panel.py --timeout 1800` from its first invocation; background and poll without an outer timeout below 1830 seconds. Retry a Grok timeout/internal CLI error once in a fresh output directory. Split packets if needed. Seats receive no-tool/no-delegation/no-edit instructions. Non-usage-exhaustion seat failures block readiness; no native-agent replacement. The panel’s remaining exact CLI arguments are not supplied and must come from its verified interface.

2. **Land guest-sdk work and publish the usable fixture.** Owner: guest-sdk maintainer. Build the guest, region contract, staging script, reuse documentation, and immutable artifact. This blocks final hypervisor acceptance and the fixture pin.

3. **Implement local proto and pure script logic.** Package order: `dh-proto`, then the pure script module in `dh-worker`. Keep pure validation and matching tests available on ARM.

4. **Implement checked device handling.** Package: `dh-devices`. Cover failure-before-log and restored-pending queries before integrating production execution.

5. **Integrate the worker actor.** Package: `dh-worker`. Update the bus type, downcasts, Run plumbing, structured errors, cleanup, and response construction. Compile all workspace callers after the protobuf change.

6. **Pin the SDK artifact and run KVM acceptance.** Update only the SDK checkout reference needed by the affected CI lanes to the delivered commit. Do not treat the present floating sibling-HEAD checkout as reproducible evidence.

7. **Complete reuse documentation and later independent reviews.** Incorporate the later Fable/Astra findings. The implementation run subsequently executes review-gauntlet; this planning session does not.

Concrete local proposed requests, with no Beans writes:

| Local request | Proposed owner | Order/blocking status |
|---|---|---|
| `SD-SDK-01`: reusable decision-tree fixture and immutable publication | Guest-sdk maintainer | First external deliverable; blocks usable pin and KVM acceptance |
| `SD-HV-01`: Run script API, checked answers, lifecycle | Hypervisor maintainer | Can begin against agreed SDK contract |
| `SD-CI-01`: fixture pin and KVM acceptance lane | Hypervisor CI maintainer, with SDK publisher | Blocked on `SD-SDK-01` publication |
| `SD-DOC-01`: reuse contract and research examples | Hypervisor maintainer | Must finish before readiness |

These are proposed work items, not claims about tracker existence or accepted ownership.

### Exact proposed verification commands

No commands below were executed.

**Anywhere:** review schemas, plans, and clean-room documentation; run `git diff --check` during implementation. No KVM claims follow from these checks.

**CI host, x86 or ARM — hypervisor host gates**, matching the supplied workflow:

```bash
cargo metadata --no-deps --format-version 1 |
  python3 -c 'import json,sys; m=json.load(sys.stdin); ids=set(m["workspace_members"]); print("\n".join(p["name"] for p in m["packages"] if p["id"] in ids))' |
  xargs -r -n 1 cargo fmt --check -p

cargo test -p dh-proto
cargo test -p dh-devices
cargo test -p dh-worker
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
```

The metadata-scoped formatting check deliberately avoids `cargo fmt --all`, which reaches sibling repositories. On ARM, production x86 paths remain untested.

**CI host, x86 — guest-sdk checks**, from that repository:

```bash
cargo metadata --no-deps --format-version 1 |
  python3 -c 'import json,sys; m=json.load(sys.stdin); ids=set(m["workspace_members"]); print("\n".join(p["name"] for p in m["packages"] if p["id"] in ids))' |
  xargs -r -n 1 cargo fmt --check -p

cargo test -p detguest-wire
cargo test -p detguest-host
cargo test -p detguest-sdk
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace

cargo build --release --target x86_64-unknown-linux-musl \
  -p detguest-agent -p detguest-workloads --bin scripted-decision-tree
bash tests/vm/build-scripted-decisions.sh
```

The fixture builder must also build `detguest-agent` explicitly if the selected `--bin` limits the preceding build to the workload. SDK workspace portability and exact image-build prerequisites are evidence gaps; verify its own CI before assigning broader host support.

**x86 KVM host/CI — hypervisor acceptance:**

```bash
test -r /dev/kvm
test -w /dev/kvm
command -v nasm

cargo build --workspace
cargo test --workspace
bash ci/prepare-scripted-decisions.sh

DH_SCRIPTED_ARTIFACT_DIR=target/scripted-decisions-fixture \
DH_SCRIPTED_REQUIRE_FIXTURE=1 \
DH_SCRIPTED_REPLAY_REPEATS=20 \
cargo test -p dh-worker --test scripted_decisions \
  scripted_decisions_kvm_acceptance -- --ignored --exact --nocapture
```

These environment variables and scripts are NEW interfaces. Missing artifacts, invalid pins, unavailable KVM, or a replay count below 20 must fail the explicit acceptance invocation rather than skip. The single acceptance command replays **each of the two logs 20 times**.

Retain the existing detchannel, pending OUT/IN restoration, and replay-engine tests in workspace coverage. Do not make the new fixture depend on the artifact contracts of the existing game-oriented fixtures.

### Compatibility, tradeoff, and remaining uncertainty

Ship directly without a feature flag. Actual affected surfaces are the local protobuf API, generated Rust message construction, structured error details, and production behavior when a guest requests a decision without a matching script. Such a request now fails rather than receiving the empty-plan default.

The SDK wire packing, `FaultPlan` signature, EVTC encoding, and canonical DHILOG answer format remain unchanged under this proposal. Existing log-backed replay behavior remains supported; no log migration is proposed.

The main tradeoff is strict sequencing: it makes consumption, failure location, and future decision-index research precise, but callers must resupply an appropriate suffix after stopping early. The credible rejected alternative is keyed lookup by name and occurrence. It tolerates reordered queries but needs additional duplicate, unused-key, and ordering rules and can hide workload control-flow drift.

The canonical `PIO_ANSWER` record already supplies a packed answer, sequence, instruction count, and boundary information. Future 2gna tape ingestion could use those records as its answer stream and correlate query events for names. That is an extension point, not an ingestion implementation.

The reuse documents should show common-snapshot scripted branches for orchestrators, prefix/digest comparisons for mergeable histories, and finite precomputed answer sequences for deterministic-LLM experiments. They should identify the request/response boundary as future fork-at-k groundwork while excluding interactive answer-later.

Readiness remains blocked on panel completion, guest-sdk owner acceptance, a usable immutable fixture pin, verification of the first-query snapshot boundary, and x86 KVM acceptance. Evidence that Run cannot pause between query OUT and answering IN, or that active recording restores replace plans without preserving cursor ownership, would materially change this recommendation. The listed interactive, synthesis, scheduling, device-payload, tape-ingestion, generic-launch, reference-LLM, and non-x86 execution projects remain outside scope.
