# Scripted Decisions: Implementation Proposal (Opus seat)

**Central idea.** A `RunRequest` can carry an optional, validated, strictly ordered `DecisionScript`. While that Run executes, a new worker-side `FaultPlan` mode answers each `inject_point` with the next scripted entry. Each entry may also assert the inject point's name. If an answer is wrong, a fail-closed check runs inside the same KVM `IoIn` exit, before the vCPU re-enters. It aborts the Run with a typed status and the guest never observes the answer.

Recording uses the existing `PIO_ANSWER` path, so the DHILOG already carries the canonical decisions. Replay stays unchanged and log-only (`ReplayInjectPlanSource` / `ReplayInjectFaultPlan`). guest-sdk owns the reusable guest, a new `decision-tree` workload. The hypervisor obtains it only as a prebuilt, hash-manifested artifact, never as a Cargo dependency.

---

## 1. Decisions

| Question | Decision |
|---|---|
| Entry location | NEW optional `RunRequest.decisions` (field 9). The script applies to **this Run only**. It is installed before the first `KVM_RUN` and removed at Run end. It never enters snapshots or EVTC. |
| Absent vs present | Field absent: current `LogFaultPlan` behaviour, unchanged. Field present (even with zero entries): strict scripted mode. Making "absent" strict would break GS-7 and incidental `inject_point` callers. This is a deliberate decision point (§9). |
| Matching | **Strict occurrence sequence** with an optional per-entry `expect_name` guard. A mismatch, or a name the intern table cannot resolve when `expect_name` is set, fails closed. Keyed per-name queues are rejected (§8). |
| Encoding | Each entry is `kind` and `arg`. Allowed kinds are `0` (explicit Proceed, `arg` must be 0) or `64..=255`, with `arg ≤ 0xFF_FFFF` (`FAULT_ARG_MAX`). Platform kinds 1–63 are rejected because they belong to the platform/jg6a scope. Validation happens before the slot is checked out, as `INVALID_ARGUMENT` with code `DECISION_SCRIPT_INVALID`. |
| Exhausted / mismatch / bypass | Status `FAILED_PRECONDITION` with `ErrorDetail{slot_id, icount=IN-exit icount, code}`. Codes are `DECISION_SCRIPT_EXHAUSTED`, `DECISION_SCRIPT_NAME_MISMATCH` and `DECISION_SCRIPT_BYPASSED`. The slot goes `FAULTED` through the existing Err path and needs Destroy/Restore. `DATA_LOSS` is not used; it stays reserved for determinism violations. |
| Bypass | Three paths answer without consulting the plan: an IN with no preceding OUT, an IN before `CHANNEL_INIT`, and an unmatched iseq. In scripted mode all three are failures, never silent Proceed. |
| Unused entries | These are reported, not treated as errors. NEW `RunResponse.decisions` (field 10) carries `consumed`, `unused` and `applied[]`. Stopping on a budget before the script finishes is legitimate and is needed for fork-at-k. |
| Determinism | Each answer is a pure function of (script, occurrence index), computed synchronously inside the IN exit. No timers or wall clock are involved. `AppliedDecision.icount` records the boundary, and vns remains a function of icount (ARCH §4). |

---

## 2. Data ownership

- **Caller** owns the script and the reading of `applied[]`.
- **Worker `SlotRuntime`**, through the detchannel device's plan, holds the script only for the duration of one Run.
  - A shared `Arc<Mutex<ScriptCursor>>` lets `drive_recorded_run` read the report or failure without relying on bus ownership in the Err branch.
  - The EVTC restore factory always returns Legacy mode, so a script cannot leak across Restore.
- **DHILOG** (dh-inputlog `DEV_EVENT/PIO_ANSWER` on port 0xD384) is the canonical decision record. Replay reads only this record.
- **guest-sdk** owns the `FaultDecision` ABI, the `FaultPlan` trait (unchanged) and the decision-tree guest plus its fixture builder.

---

## 3. Types and interfaces

### Proto (`proto/hypervisor.proto`; regenerate through dh-proto's vendored protoc per `docs/decisions/proto-seam.md`)

```proto
message RunRequest { ... DecisionScript decisions = 9; }   // presence ⇒ strict scripted Run
message RunResponse { ... DecisionScriptReport decisions = 10; } // set iff request.decisions present

message DecisionScript   { repeated ScriptedDecision entries = 1; }
message ScriptedDecision {
  uint32 kind = 1;                 // 0 (arg must be 0) or 64..=255
  uint32 arg  = 2;                 // <= 0xFFFFFF
  optional string expect_name = 3; // if set, inject_point name must equal exactly
}
message DecisionScriptReport {
  uint32 consumed = 1; uint32 unused = 2;
  repeated AppliedDecision applied = 3;
}
message AppliedDecision {
  uint32 index = 1; uint32 iseq = 2; uint32 name_id = 3; string name = 4;
  uint32 packed = 5;               // exact IN 0xD384 value == DHILOG PIO_ANSWER value
  uint64 icount = 6;               // same base as RunResponse.icount (cumulative)
}
```

The control-plane `determinism-proto` placeholder is not touched.

### NEW module `crates/dh-worker/src/decision_script.rs`

This module is **not** `cfg(x86_64)`-gated, so its logic is tested on both CI arches.

```rust
pub const MAX_DECISION_SCRIPT_ENTRIES: usize = 65_536;
pub const MAX_EXPECT_NAME_BYTES: usize = 255; // ASSUMPTION: align with SDK intern-name limit

pub struct ScriptedDecision { pub expect_name: Option<Box<str>>, pub decision: FaultDecision }
pub struct DecisionScript { entries: Arc<[ScriptedDecision]> }       // only via validate
pub fn validate_decision_script(p: &proto::DecisionScript)
    -> Result<DecisionScript, DecisionScriptInvalid>;               // index + reason

pub enum DecisionScriptFailure {
    Exhausted { index: u32, iseq: u32, name: Option<String>, icount: u64 },
    NameMismatch { index: u32, expected: String, got: Option<String>, icount: u64 },
    Bypassed { icount: u64, answered: u32 },          // IN answered without decide()
    AnswerMismatch { index: u32, planned: u32, answered: u32, icount: u64 }, // defensive
}
impl DecisionScriptFailure { pub fn code(&self) -> &'static str; pub fn to_status(&self, slot_id) -> Status; }

pub struct ScriptCursor { script, next: usize, pending: Option<PendingDecide>,
                          applied: Vec<AppliedDecision>, failure: Option<DecisionScriptFailure> }
pub type ScriptHandle = Arc<Mutex<ScriptCursor>>;

pub enum RuntimeFaultPlan { Legacy(detguest_host::LogFaultPlan), Scripted(ScriptHandle) }
impl FaultPlan for RuntimeFaultPlan { fn decide(..) -> FaultDecision }
impl RuntimeFaultPlan {
    pub fn install(&mut self, h: ScriptHandle);
    pub fn uninstall(&mut self);                       // back to fresh Legacy
    pub fn finish_inject_in(&mut self, icount: u64, answered: u32)
        -> Result<(), ()>;                             // Legacy ⇒ Ok
}
impl ScriptCursor { pub fn report(&self) -> proto::DecisionScriptReport; pub fn take_failure(&mut self) -> Option<..>; }
```

`Scripted::decide` behaves as follows:

1. If a failure is already recorded, return Proceed. This placeholder is never guest-visible.
2. If `next >= len`, record `Exhausted` and return Proceed.
3. If `expect_name` is set and the resolved name is `None` or different, record `NameMismatch`.
4. Otherwise set `pending = {index, iseq, name_id, name, packed}`, increment `next`, and return the decision.

`finish_inject_in` handles the result of `decide`:

- A recorded failure is stamped with the icount and returns `Err`.
- No `pending` means the answer bypassed the plan: record `Bypassed` and return `Err`.
- `pending.packed != answered` records `AnswerMismatch` and returns `Err`.
- Otherwise the entry is pushed to `applied` and the call returns `Ok`.

### Why fail-closed holds with the infallible `FaultPlan`

The worker copies the answer into the `kvm_run` IO buffer (`service.rs:2946–2949`). The guest only observes it on the next `KVM_RUN`. Returning a `BoundaryError` from the exit handler means the vCPU never re-enters.

The placeholder `PIO_ANSWER` that the sink logged before the check is left in a log that belongs to a slot that is now `FAULTED`.

---

## 4. Exact change points

### Existing hypervisor change points

- **`proto/hypervisor.proto:187` / `:228`:** add the fields and messages above. The comment block near `:459` gains the new `ErrorDetail.code` strings.
- **dh-proto generated output:** regenerate (`build.rs` or the committed output, per `proto-seam.md`).
- **Every workspace struct literal for `proto::RunRequest { … }` / `proto::RunResponse { … }`** (tests, `dh-cli` if present): add `decisions: None`, or switch to `..Default::default()`.
- **`crates/dh-worker/src/lib.rs`:** add `pub mod decision_script;`.
- **`service.rs` alias `RuntimeDetChannel`** (definition location not in the excerpts): change the plan type from `LogFaultPlan` to `RuntimeFaultPlan`, with factory `fn() -> RuntimeFaultPlan` (Legacy default).
- **`service.rs:2590–2594`:** construct `RuntimeDetChannel::new(mem.clone(), RuntimeFaultPlan::default(), RuntimeFaultPlan::default)`. The replay arm at 2586–2588 is unchanged.
- **`service.rs:4834` `run()`:**
  - Validate `request.decisions` before `blocking_lifecycle`; failures return `INVALID_ARGUMENT`.
  - Pass `Option<DecisionScript>` as a NEW parameter to `drive_recorded_run`.
  - Every other caller (frame-sink or streaming variants, if any) passes `None`.
- **`drive_recorded_run`:**
  - Before execution, if a script is present, `runtime_detchannel_mut(&mut runtime.bus)` must exist, else `FAILED_PRECONDITION` `DECISION_SCRIPT_NO_DETCHANNEL`. Then call `with_inject_plan_mut(|p| p.install(handle.clone()))`.
  - On the Ok path (around `4005–4035`), call `uninstall()` and set `RunResponse.decisions = handle.report()`.
  - On the Err path (`4053`), if `handle.take_failure()` is `Some`, return `failure.to_status(slot_id)` instead of `run_error_to_status(e)`. The existing `Faulted` and `mark_faulted` steps are kept.
- **`service.rs:2945` IoIn handler:** after `pio_in`, when the port is `PORT_INJECT`, call `host.host_mut().with_inject_plan_mut(|p| p.finish_inject_in(event_icount_cumulative, value))`. `Err` maps to `BoundaryError::Exit("decision script failure")`; the typed detail travels through the Arc.
- **API doc** (`API.md` §RunRequest/§2.9): document the semantics and the error codes.

dh-devices (`detchannel.rs`), dh-inputlog and `replay_engine.rs` need no source change.

### NEW hypervisor files

- `crates/dh-worker/src/decision_script.rs`
- `crates/dh-worker/tests/scripted_decisions.rs` (ignored KVM tests)
- `docs/guides/scripted-decisions.md` (short reuse doc)

### NEW guest-sdk files (future sibling PR, XR-1)

- **`tests/vm/workloads/src/bin/decision_tree.rs`**, plus a `[[bin]] name = "decision-tree"` entry in `tests/vm/workloads/Cargo.toml`.
- **`tests/vm/fixtures/decision-tree/boot.toml`**
- **`image/build-decision-tree-fixture.sh <outdir>`**
  - Builds the musl agent and workload, the kernel and the initramfs.
  - Writes `bzImage`, `initramfs-decision-tree.cpio` and `MANIFEST.sha256`, which includes the guest-sdk commit.
  - Follows the staging pattern of `m5_inject_roundtrip.rs:47–91`.
- **`tests/vm/tests/decision_tree_roundtrip.rs`:** a `VmHarness` test using a test-local scripted `FaultPlan`, which validates the guest without the hypervisor.
- **`docs/workloads/decision-tree.md`**

---

## 5. Decision-tree guest (guest-sdk owned)

The guest is static, has no game data, and uses `N = 8` steps.

1. Initialise the SDK and register region `"decision-tree"` with `layout_version = 1`, then `mem::forget` the handle.
2. For each step `i` in `0..8`, call `inject_point(NAMES[i][b_{i-1}])`, with `b_{-1} = 0`. There are 16 static names of the form `"dt/s{i}/L"` or `"dt/s{i}/R"`, so the name at each step depends on the previous answer.
3. Interpret the answer:
   - Proceed gives `b = 0`.
   - `Workload{kind, arg}` gives `b = arg & 1`.
   - A Platform kind sets `status = 2` and stops.
4. Update the tree node: `node' = 2*node + 1 + b`.
5. Do a branch-dependent busy loop of `256 << b` mixing iterations, so that execution paths really differ.
6. Update the digest: `digest[i+1] = fnv1a64(digest[i], le(i:u32) ‖ le(packed:u32) ‖ le(node':u32))`.
7. Set `status = 1` and emit the done signal (gap E5), then exit.

**Region layout** (`repr(C)`, little-endian):

| Field | Type / value |
|---|---|
| `magic` | `u32 = 0x4454_5245` |
| `version` | `u32 = 1` |
| `steps` | `u32` |
| `completed` | `u32` |
| `status` | `u32` |
| `_pad` | `u32` |
| `answers` | `[u32; 8]` |
| `branches` | `[u8; 8]` |
| `node` | `u32` |
| `digest` | `[u64; 9]` |

The doc specifies this pure model so that tests can recompute the expected path and digest from `applied[]`.

---

## 6. Dependency-ordered work, gates and commands

| # | Work | Gate location |
|---|---|---|
| P0 | Plan artifacts in `.agents/plans/scripted-decisions/` (proposals, refined plan, `cross-repo-requests.md`) | anywhere |
| P1 | dh-proto: proto edits and regeneration; fix all struct literals | anywhere (x86-gated literals need the CI x86 host) |
| P2 | dh-worker `decision_script.rs` and its unit tests | anywhere |
| P3 | `service.rs` wiring | **CI x86 host** (code is `cfg(x86_64)`); best-effort cross-check on aarch64 with `rustup target add x86_64-unknown-linux-gnu && cargo clippy --target x86_64-unknown-linux-gnu -p dh-worker --all-targets -- -D warnings` |
| P4 | Docs (guide and API) | anywhere |
| P5 | XR-1 guest-sdk guest, fixture and in-VM test (can run in parallel with P1–P4) | guest-sdk: musl build on CI x86 host; in-VM test on x86 KVM |
| P6 | `tests/scripted_decisions.rs` and a kvm-intel CI step that builds the fixture from the guest-sdk checkout and runs the ignored tests fail-closed | **x86 KVM host/CI** |

### Unit tests (anywhere): `crates/dh-worker/src/decision_script.rs`

- `validate_rejects_platform_kind`
- `validate_rejects_arg_over_24_bits`
- `validate_rejects_nonzero_arg_with_proceed`
- `validate_rejects_entry_cap_and_long_expect_name`
- `validate_accepts_proceed_and_workload_bounds` (64, 255, `0xFFFFFF`)
- `scripted_plan_answers_in_sequence`
- `scripted_plan_exhausted_fails_with_icount`
- `scripted_plan_expect_name_mismatch_fails`
- `scripted_plan_expect_name_unresolved_fails`
- `scripted_plan_finish_without_decide_is_bypass`
- `scripted_plan_report_counts_unused`
- `runtime_fault_plan_legacy_delegates_to_log_fault_plan`
- `failure_to_status_sets_error_detail_code`

### Detchannel round-trip tests: same module

These reuse the existing helper patterns from `replay_engine.rs`: `publish_inject_query`, `attach_detchannel`, `log_with_inject_answer`.

- `scripted_plan_through_detchannel_logs_pio_answer_once`
- `scripted_log_feeds_replay_source_identically`: record with the scripted plan, then run `ReplayInjectPlanSource::from_reader`, and check that the replay device returns the same packed values.
- `scripted_plan_answers_restored_pending_inject` (the `detchannel.rs:704` path)

These run anywhere if the helpers are not x86-gated; otherwise on the CI x86 host (gap E7).

### KVM tests (x86 KVM): `crates/dh-worker/tests/scripted_decisions.rs`

All tests are `#[ignore]`. They require `DH_DECISION_TREE_FIXTURE_DIR`, verify `MANIFEST.sha256`, and honour the same fail-closed "required artifacts" setting as `gs7_inject_replay.rs`.

**Fixture setup.** Boot, then Run with `next_sdk_event{stream: INJECT_QUERY kind}`. This stops at decision 0's OUT with the query pending. Then take snapshot **S**. This is fork-at-0 using the existing pending-inject EVTC path.

| Test | What it checks |
|---|---|
| `linux_decision_tree_two_scripts_diverge` | Restore(S)+A and Restore(S)+B: hashes differ, published `node`/`branches` differ, and each matches the reference model |
| `linux_decision_tree_same_script_is_reproducible` | Identical hash and `applied[].icount` across two runs |
| `linux_decision_tree_dhilog_replays_20x` | For A and B, 20 replays each via the existing replay RPC used by GS-7; every final hash equals the recorded one; no `DATA_LOSS` |
| `linux_decision_tree_exhausted_script_fails_typed` | 3 entries: `FAILED_PRECONDITION` with `code == DECISION_SCRIPT_EXHAUSTED`, `ErrorDetail.icount` set, slot `FAULTED` |
| `linux_decision_tree_name_mismatch_fails_typed` | Name mismatch produces the typed error |
| `linux_decision_tree_unused_entries_reported` | 10 entries: `unused == 2` |
| `linux_decision_tree_shared_prefix_before_k` | A and B differ only at k=3: `applied[0..3]` equal, region `digest[0..=3]` equal, DHILOG canonical bytes equal up to the k-th `PIO_ANSWER` and different at it |

### Commands

**Anywhere / both CI hosts:**

```
cargo fmt -p dh-proto -p dh-worker -- --check     # plus CI's metadata-scoped member fmt loop; never fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
cargo test -p dh-worker decision_script
```

**x86 KVM:**

```
./image/build-decision-tree-fixture.sh "$OUT"                  # in guest-sdk checkout
cargo test -p <guest-sdk vm-tests pkg> --test decision_tree_roundtrip -- --ignored
DH_DECISION_TREE_FIXTURE_DIR="$OUT" cargo test -p dh-worker --test scripted_decisions -- --ignored --test-threads=1
DH_DECISION_TREE_FIXTURE_DIR="$OUT" cargo test -p dh-worker --test scripted_decisions linux_decision_tree_dhilog_replays_20x -- --ignored --exact --nocapture
```

The kvm-intel lane should also keep running its existing `cargo build --workspace` and `cargo test --workspace`.

---

## 7. Surfaces, migration, failure and recovery

### Affected surfaces

| Surface | Change |
|---|---|
| hypervisor gRPC proto | Additive fields 9/10 and 4 new messages. Wire-compatible, but a Rust source break for struct literals. |
| `ErrorDetail.code` vocabulary | 4 new codes |
| `RuntimeDetChannel` concrete type | Internal |
| DHILOG, EVTC, snapshot formats | Unchanged |
| guest-sdk ABI and `FaultPlan` | Unchanged |

No flag is used (operator-confirmed: no active users, no backward-compatibility requirement).

### Failures and recovery

- A script failure leaves the slot `FAULTED`; recover by Destroy/Restore from the snapshot. The bogus placeholder record lives only in that faulted slot's log.
- A worker crash mid-Run loses only the ephemeral script; the caller re-runs from the snapshot.
- Rollback is a single revert, because there is no persisted state.

### Cross-repo requests (local proposals only; no Beans writes)

- **XR-1, guest-sdk** (owner: guest-sdk maintainers).
  - Scope: decision-tree workload, fixture script, in-VM test and doc.
  - Blocks P6 and acceptance only.
  - Usable-pin evidence: a guest-sdk main commit SHA containing `decision_tree.rs`, plus `MANIFEST.sha256` produced on an x86 host and recorded in the hypervisor PR.
  - CI checks out sibling HEAD, so a merge is required before the hypervisor kvm step can turn green.
- **XR-2, control-plane** (conditional).
  - Applies only if a grep of control-plane finds `RunRequest {` or `RunResponse {` literals from dh-proto.
  - If such literals exist, it blocks the host CI build at sibling HEAD and must merge alongside P1.
  - If none exist, it is dropped.

### Readiness

P1–P4 are implementable now. Acceptance is blocked on XR-1 being merged and on an x86 KVM run. The current evidence revisions are not deliverable pins.

### Reuse and 2gna

The guide explains the following:

- Orchestrator use: per-Run scripts, plus `applied[]` for audit.
- Mergeable-histories use: the shared-prefix property, plus a snapshot at the k-th InjectQuery OUT as a future fork-at-k point. Each Run still supplies its script up front, so interactive answer-later remains excluded.
- Deterministic-LLM use: decisions as token or branch choices in the 24-bit arg.

For 2gna, a tape is an ordered list of `(expect_name, kind, arg)`. It maps one-to-one onto `DecisionScript`. Conversely, the `PIO_ANSWER` records decoded the way `ReplayInjectPlanSource::from_reader` does, joined with `AppliedDecision` names, already form the canonical tape. Nothing is implemented for 2gna here.

---

## 8. Main tradeoff and rejected alternative

**Tradeoff.** Per-Run strict scripts with fault-on-error are simple, replay-exact and leak-free. The cost is that a bad script burns the slot (Restore required) instead of pausing for a corrected answer. Pausing for a corrected answer would be the excluded answer-later design.

**Rejected alternative: a fallible `FaultPlan::try_decide` in guest-sdk** that refuses to answer. It would make failure explicit in the trait. However, it puts a guest-sdk API change on the critical path for every phase, and it still needs worker-side Status mapping. The post-IN check gives the same guarantee, because IN data is not guest-visible until re-entry.

**Also rejected:**

- **Keyed per-name queues.** They tolerate reordering, which hides divergence, and they make "decision k" ill-defined for fork-at-k. The `expect_name` guard gives keyed safety without that.
- **Slot-scoped scripts at Restore.** These have ambiguous lifetimes across Runs and snapshots.
- **Nasm nanokernel as the primary guest.** It cannot publish an SDK region. If it already speaks detchannel, it could later add a non-ignored KVM smoke test for the exhaustion error.

---

## 9. Uncertain evidence that would change the recommendation

- **E1.** If exit servicing could resume the vCPU before the handler's `Result` is honoured (for example, a deferred or async IN fill), the post-IN check would not be fail-closed. The fallible-trait alternative would then be required.
- **E2.** `LogFaultPlan` semantics, i.e. whether its recorded decisions are consumed elsewhere. If they are, the Legacy arm must expose them.
- **E3.** Whether `event_icount` and the DHILOG `rec.icount()` are segment-relative or cumulative. This decides the conversion used for `AppliedDecision.icount`.
- **E4.** Whether control-plane or other crates build proto literals (the XR-2 trigger).
- **E5.** The SDK event used for "done" (a user event, or agent unit-exit) and the existing region-read surface (a region read RPC versus `CaptureSpec` feature ranges). This affects the test stop condition and how regions are read, not the design.
- **E6.** If names are often unresolved at `decide` time, `expect_name` would false-fail and should fall back to matching `name_id`.
- **E7.** Whether the `replay_engine` test helpers are x86-gated. This affects where the detchannel round-trip tests run.
- **E8.** If the operator prefers "absent script ⇒ strict," GS-7 and other incidental `inject_point` workloads need scripts. That would add work but would not change the architecture.
