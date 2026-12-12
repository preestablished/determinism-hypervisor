# 01 — Request contract and script state

Work package C. Prerequisites: the source revisions in research/brief.md remain the execution baseline, or the implementer has inspected and reconciled drift. This is a proposed contract, not implemented API.

## API ownership and shape

Change the canonical `proto/hypervisor.proto`; `dh-proto/build.rs` generates Rust into OUT_DIR. Do not edit generated files or the control-plane placeholder. Existing RunRequest fields 1–8 and RunResponse fields 1–9 remain unchanged. Proposed new fields/messages:

| New symbol | Fields and meaning |
| --- | --- |
| `DecisionScriptEntry` | `uint32 kind=1`, `uint32 arg=2` |
| `RunRequest.decision_script=9` | repeated DecisionScriptEntry; list applies to this Run invocation only |
| `RunWithFrameCaptureRequest.decision_script=5` | same list, because both RPCs use the same recording core |
| `DecisionScriptUsage` | `uint32 total=1`, `uint32 consumed=2`, `uint32 unused=3` |
| `RunResponse.decision_script_usage=10` | Usage for every successful Run, including zero/zero/zero; terminal streaming done uses the same response (FrameCaptureEvent.msg::Done(RunResponse), proto field 2) |
| `DecisionScriptFailure` | `Reason reason=1`, `optional uint32 entry_index=2`, `uint32 total=3`, `uint32 consumed=4`, optional uint32 iseq=5, optional uint32 name_id=6, string point_name=7, uint64 segment_icount=8 |
| `DecisionScriptFailure.Reason` | `DECISION_SCRIPT_FAILURE_REASON_UNSPECIFIED=0`, `_EXHAUSTED=1`, `_QUERY_INVALID=2`, `_INVALID=3`, `_NO_DETCHANNEL=4`, `_TOO_LONG=5` (each suffix uses the full DECISION_SCRIPT_FAILURE_REASON prefix) |
| `ErrorDetail.decision_script_failure=4` | structured runtime failure; retain existing slot_id/icount/code fields; code remains a STRING, with literal stable values defined below, not an enum |

No script field in MachineConfig, CreateVm, RestoreSnapshot, DHSNAP or DHILOG. No script files, mutable service-global queue, hash-derived choice, name map or workload-kind scheduler.

Validate all entries before actor checkout/state mutation. Maximum 65,536 entries per request. Valid values are explicit Proceed `(kind=0,arg=0)`, or Workload `(64<=kind<=255, 0<=arg<=FAULT_ARG_MAX)`. Reject platform kinds 1–63, kinds above 255, arg above the SDK's 24-bit maximum, nonzero arg with kind 0 and an oversized list with INVALID_ARGUMENT and stable `ErrorDetail.code=DECISION_SCRIPT_INVALID`; the diagnostic identifies entry index/reason. Do not call `FaultDecision::pack` until validation succeeds; it masks oversized args and debug assertions are insufficient. Kind 0 is useful as an explicit normal branch and still consumes one entry. Platform kinds 1–63 are deliberately excluded: this slice provides workload choices; platform synthesis stays in jg6a, even though the wire/replay encoding supports it.

Use `detguest_wire::FaultDecision` and `ports::FAULT_ARG_MAX`; the SDK owns the layout. Packed answers have kind in the low eight bits and arg in the high 24 bits. No duplicate encoding enum in DHILOG and no strings/base64/prepacked words in the request.

## Matching and lifecycle

Pick **strict occurrence sequence without keyed matching**. Each valid InjectQuery answered by IN consumes the next entry, regardless of name_id, resolved name or boot-local iseq. The query contains iseq/name_id, not a decision-kind key. Names and iseq are diagnostic context, never cursor indices. Nonzero guest iseq after a restore is valid. This is the smallest deterministic rule, preserves a clear decision-k boundary and allows repeated point names without per-name counters. Wrong scripts fail on exhaustion; detecting a reordered but same-length sequence by name is deliberately not part of this contract. Future name guards can extend entry metadata without changing canonical answer recording.

An absent or empty list is a zero-entry script. A run with no queries succeeds. Its first valid query fails exhausted. There is no legacy/default mode and no feature flag. This intentionally breaks the old silent-Proceed behavior for callers omitting choices.

First move detguest-host and detguest-wire from the existing x86-only dependencies to normal dependencies in `crates/dh-worker/Cargo.toml`; remove their redundant target-specific dev-dependency entries. Both SDK crates are host-pure. Then add NEW ungated module `crates/dh-worker/src/scripted_decisions.rs`, declared as `pub mod scripted_decisions;` in existing lib.rs, owns:

- `ValidatedDecisionScript`, constructed only by a total validation function; immutable validated entries.
- `ScriptedFaultPlan: detguest_host::FaultPlan`, owning optional active entries, cursor, a per-IN decide marker and the first sticky `DecisionScriptError`.
- `DecisionScriptError` variants `Invalid { index, total }`, `TooLong { total }`, `NoDetchannel { total }`, `Exhausted { context, entry_index, total, consumed }`, `QueryInvalid { context, entry_index, total, consumed }`; context also carries optional query identity/name. API conversion belongs to worker, not dh-devices or guest-sdk. Provide public `DecisionScriptError::no_detchannel(total: u32) -> Self`; all five variants use the one pure error_to_status table.
- `begin_run`, `begin_inject_in`, `finish_inject_in`, `latch_query_invalid(context)`, `finish_run` and `abort_run` (all proposed interfaces). latch_query_invalid records the external trace/protocol failure only when no sticky failure already exists. Default/restore construction is inactive with no retained entries or error.

Expose the pure module/types and its lifecycle/validation methods as pub, with private state fields, so ARM non-test builds do not produce dead_code under -D warnings. Do not suppress that lint or gate the pure module away. The worker actor is the only owner/mutator. No Arc/Mutex shared cursor is needed: the runtime regains the bus before final error mapping, and `with_inject_plan_mut` already exposes the plan. `decide` is necessarily infallible; a rejected attempt latches an error and returns an internal placeholder. Package D prevents that placeholder being committed or returned to the guest. An active plan stages at most one candidate per IN. `decide` never advances the accepted cursor. It marks the attempt before checking exhaustion; an exhausted attempt latches Exhausted without advancing. `finish_inject_in` first returns any sticky error, then validates exactly one decide and the candidate value. Every error it returns is latched first unless a sticky error already exists; returning Err without latching is forbidden because the service Err mapper reads take_failure. Only `commit_inject_in`, after a successful canonical append and log-fault/health checks, advances the cursor and clears the tentative attempt/query identity. Missing/duplicate decide, invalid trace or malformed IO never consumes an entry. A resolved name is not required. The worker faults on failed attempts, so no same-slot retry is offered.

Proposed public signatures in the ungated module (all state private):

```rust
pub struct InjectInContext { pub segment_icount: u64, pub cumulative_icount: u64 }
// Query identity/name is captured by decide; context comes from the exit.
pub fn validate(entries: &[proto::DecisionScriptEntry]) -> Result<ValidatedDecisionScript, DecisionScriptError>;
// Methods on ScriptedFaultPlan:
pub fn begin_run(&mut self, script: ValidatedDecisionScript);
pub fn begin_inject_in(&mut self, context: InjectInContext);
pub fn finish_inject_in(&mut self, value: u32) -> Result<(), DecisionScriptError>; // validate only
pub fn commit_inject_in(&mut self); // infallible; called exactly once after append succeeds
pub fn latch_query_invalid(&mut self, context: InjectInContext);
pub fn take_failure(&mut self) -> Option<DecisionScriptError>;
pub fn finish_run(&mut self) -> DecisionScriptUsage; // returns accepted counts, clears everything
pub fn abort_run(&mut self); // clears everything
pub fn usage_to_proto(usage: DecisionScriptUsage) -> proto::DecisionScriptUsage;
pub fn error_to_status(error: DecisionScriptError, slot_id: u64) -> tonic::Status;
```

These are sketches, not standalone Rust items. Put validation, usage conversion and raw-prost Status/ErrorDetail mapping here as public functions, not private service helpers called only by x86 code. They have pure tests on ARM and x86 with `-D warnings`. `take_failure` is used once in the inner Err mapper before outer cleanup; it must not clear accepted counts. Preserve the first sticky error across invalid trace handling.

Consumption is at the IN, not query OUT/publication. A query pending across a Run stop is answered by the next Run's entry 0; OUT/latch/guest query state can survive while script state cannot. W owns hosted-x86 service-rail test `checked_pending_out_new_run_uses_entry_zero` (not a pure C/device-worker dependency test) for same-runtime OUT → end old script → install new script → IN, separate from EVTC restore. For replayable successful continuation, seal/snapshot at each Run stop and replay each segment from its own base (04). Multiple successful Runs under one later seal are not claimed replayable by this slice; representing intermediate final hash links is separate work.

Unused entries are **reported, not errors**: successful stop boundaries (budget, matching event, external pause, hard cap, guest halt or capture cancellation) are legitimate before the last choice. `unused=total-consumed`; discard unused entries and all cursor/error state on every Run exit. A continuing caller sends the unused suffix explicitly in the next Run. Nothing is implicitly requeued or inherited by fork/restore. Decision exhaustion/query failure returns typed status and usage context in the failure detail, not a successful response. Unrelated errors keep their existing details; usage on those errors is not guaranteed, but cleanup is. An inactive plan encountered during execution fails closed as QueryInvalid.

## Compatibility and telemetry

Application context permits breaks: no active users, no compatibility requirement, no rollout flag. Additive proto tags still break Rust struct literals; fix every in-repo construction of RunRequest, RunResponse, RunWithFrameCaptureRequest and ErrorDetail. Search with `rg -n 'RunRequest \{|RunResponse \{|RunWithFrameCaptureRequest \{|ErrorDetail \{' crates tests tools`. Ordinary non-inject fixtures use an empty list. Inject-bearing fixtures must supply explicit entries, including the existing `crates/dh-worker/tests/gs7_inject_replay.rs::linux_gs7_inject_points_verify_replay_from_dhilog`. Use a small explicit list of two kind-64 entries (args 0 and 1) and assert usage matches the actual query/answer count, total and unused. This is a compile-only migration here: the baseline fixture lacks both required inject traffic and its special decision LogLine, so the existing GS-7 live gate remains fixture-blocked and is not claimed passed. Correct its replay counter assertion to parsed DHILOG END and `run.icount - ready.ready_snapshot.icount`. If a future GS-7 fixture emits more than two queries it must supply an appropriately explicit finite script; do not introduce a 65,536-entry speculative default. Audit post-Ready Run and streaming callers in `frame_capture_stream.rs`, `capture_engine_real_image.rs` and `tests/common/mod.rs`; empty scripts are valid only when no INJECT traffic occurs. Record fixture-dependent gates as unrun if unavailable.

Update the existing normative API sections in `.agents/docs/determinism-hypervisor/API.md` together with `proto/hypervisor.proto`. Also add the reuse guide in G. No data migration is required: DHILOG, EVTC and snapshot encodings remain unchanged by the selected design. Rebuild clients against the schema; older inject callers now receive FAILED_PRECONDITION instead of defaults. Rollback is a coordinated API/code revert; the log format remains unchanged, but INJECT-bearing replay now succeeds only after exact live counter/vns/hash/answer-position checks. Old INJECT logs relying on normalized timing or recorded hash substitution may diverge; no compatibility mode is provided. Non-INJECT logs retain their existing replay rules. Destroy any faulted live slots before rerunning an older worker.

Expose usage through response fields and stable failure codes. Reuse existing worker fault/slot reporting; do not add dynamic labels containing point names or decision values, or a new metrics service. Diagnostic errors may include point name, query identity and both icount axes. Never use wall time to choose an answer or canonical stamp.

## Package C tests

NEW `scripted_decisions::tests::validates_workload_bounds_and_explicit_proceed`: accept kinds 64/255, arg 0/max, and Proceed; exact pack/unpack round trips.

NEW `rejects_lossy_encoding_and_oversized_script`: reject each prohibited kind/arg combination and 65,537 entries without panics or truncation.

NEW `consumes_occurrences_not_names_or_iseq`: repeated names, unresolved diagnostic names and nonzero iseq still consume the exact next entry.

NEW `exhaustion_and_missing_decide_latch_first_error`: exhaustion does not advance; error remains sticky; missing/duplicate decide calls reject the attempt.

NEW `reports_unused_and_resets_between_runs`: early finish reports unused entries, the next empty Run cannot consume the old suffix, and abort/default construction resets all state.

NEW dh-proto `decision_script_message_roundtrip`: all new request/response/error fields survive prost roundtrip including optional query identity; preserve existing `full_surface_message_shapes` coverage. Run `cargo test -p dh-proto` and `cargo test -p dh-worker --lib scripted_decisions` on either host architecture. These tests are pure and must not disappear behind x86 cfg.

## Error-detail contract (normative)

All rows carry raw prost-encoded ErrorDetail in Status.details. Nested failure is present in every decision-specific row. `entry_index` is optional to distinguish list-level errors from entry 0. At pre-execution failures ErrorDetail.icount and nested segment_icount are 0 (no execution observed), query identity absent and point_name empty. Runtime rows use the same observed IN's cumulative and segment axes and actual query identity when known; malformed width/no OUT may have none. Inactive use is QUERY_INVALID. Counts describe accepted answers, never tentative selections.

| Case | gRPC / code | Reason | entry_index / total / consumed | Slot |
| --- | --- | --- | --- | --- |
| Bad entry encoding | INVALID_ARGUMENT / DECISION_SCRIPT_INVALID | INVALID (3) | Some(bad index) / request length / 0 | unchanged |
| More than 65,536 entries | INVALID_ARGUMENT / DECISION_SCRIPT_INVALID | TOO_LONG (5) | None / request length / 0 | unchanged |
| Nonempty list, absent detchannel | FAILED_PRECONDITION / DECISION_SCRIPT_NO_DETCHANNEL | NO_DETCHANNEL (4) | None / list length / 0 | Paused |
| Next entry absent | FAILED_PRECONDITION / DECISION_SCRIPT_EXHAUSTED | EXHAUSTED (1) | Some(consumed) / total / consumed | Faulted |
| Invalid query/trace/width/inactive plan | FAILED_PRECONDITION / DECISION_QUERY_INVALID | QUERY_INVALID (2) | Some(consumed) / total / consumed | Faulted |

Add pure `decision_error_status_table_roundtrips`, `staged_choice_advances_only_after_commit` and `duplicate_decide_preserves_accepted_count` tests. Test optional index None versus Some(0), every reason/code, both counter axes, no panic and no DATA_LOSS remapping. Test trace rejection after decide and a failed append leave consumed unchanged.

NEW pure `finish_errors_are_sticky_and_first_wins`: missing/duplicate decide and wrong candidate value all latch their returned error; prior Exhausted wins; error_to_status maps all five error variants. NEW ungated `scripted_decision_tree_model_golden_vectors` in scripted_decisions::tests independently implements the guest node/FNV model and asserts both literal vectors and shared first four step digests; runs with the existing pure-module command on x86 and ARM. The pure test uses literal byte encoding, no guest execution.

Private state sketch (all proposed, no serialization/Hash impl): `ValidatedDecisionScript { entries: Vec<FaultDecision> }`; `ScriptedFaultPlan { active: Option<ActiveScript>, failure: Option<DecisionScriptError> }`; `ActiveScript { entries: Vec<FaultDecision>, consumed: u32, attempt: Option<InjectAttempt> }`; `InjectAttempt { position: InjectInContext, query: Option<QueryIdentity>, decide_calls: u8, candidate: Option<u32>, validated: bool }`; `QueryIdentity { iseq: u32, name_id: u32, point_name: String }`. Saturate decide_calls so duplicate calls cannot wrap to one. Error context combines the position with optional QueryIdentity; malformed width/missing OUT has position and no query. `finish_inject_in` marks a valid tentative attempt but keeps the cursor fixed; only the straight-line post-append/post-health-check branch may call commit. No Clone/serialization of an active plan into a snapshot/fork factory; factories construct inactive defaults.
