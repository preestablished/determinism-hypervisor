# Focused confirmation of revised scripted-decisions implementation plan

You are an independent read-only plan reviewer. No tools, delegation, skill invocation or file edits. All evidence is embedded. Improve the selected design, preserving finite per-Run scripts through existing FaultPlan, canonical DHILOG and log-only replay, strict fail-closed exhaustion, and shared tiny SDK guest. No feature flag/back-compat. Prefer concrete small corrections. Do not require that planned code already exist. Current session may only edit the plan; source edits/commit/push/PR and questions are prohibited. A future SDK plan/PR is explicit original scope; G is now a work package in a writable worktree, SDK merges before the consumer pin/T. Distinguish a complete plan from delivered implementation or successful gates. Verify this choice against the supplied request; flag a true external unknown rather than treating every future package as missing implementation.

Return requirement coverage map, then numbered findings F1..Fn: priority blocking/improvement, plan location, source evidence or exact gap, implementing-agent failure mode and smallest concrete correction. If none say No material findings. Inspect final consistency, test mechanics and CI/run locations, signatures, hash/timing proof and split continuation. This is a focused confirmation after independently verified review corrections; earlier model outputs are intentionally excluded.

This packet is one of TWO splits necessitated by the 96-KiB CLI bound. Every seat receives each split in a fresh session. Evaluate the files embedded here; companion contracts are summarized below. Do not infer a missing contract solely from the split if the companion summary addresses it.


# Verbatim original request

# Operator request — scripted-decisions

PLANNING ONLY for determinism-hypervisor, branch feat/scripted-decisions off main. Create .agents/plans/scripted-decisions/. Do not modify source, sibling repos, commit, push, open a PR, ask questions, or mutate Beans. Use implementation-plan's full three-seat proposals and refinement workflow: Opus via claude, Sol via codex, Grok via grok. Use panel.py with --timeout 1800 from the start; background/poll without an outer timeout shorter than 1830 seconds. Retry a Grok timeout/internal CLI error once in a fresh output directory. Split packets if necessary. Non-usage-exhaustion seat failures block readiness; no native-agent substitutions for those failures.

Goal (operator-supplied bean determinism-hypervisor-qai9): make workload-defined guest decisions real end to end. SDK inject_point(name) emits InjectQuery over detchannel; FaultPlan already answers workload choices, but production constructs empty LogFaultPlan. Supply per-Run scripted choices via existing FaultPlan. Decide entry location, matching (strict sequence vs keyed names/kinds), encoding (workload kinds 64–255 and 24-bit arg). Reuse existing DHILOG inject replay; replay consumes log only and reproduces bit-identical hashes. Fail closed on exhausted script or keyed mismatch with typed API error, never a guest-visible silent default. Decide/report unused entries at run end.

Tiny reusable static decision-tree guest: N inject_points sequentially, branches on answers, publishes decisions and running digest through an SDK region. Prefer guest-sdk ownership if appropriate; describe both repos and exactly how tests obtain the artifact. Short reuse doc for orchestrator, mergeable-histories research, deterministic-LLM experiments. No private/game-specific data. No generic manifest/launch expansion: use existing integration-test boot path if needed.

Acceptance: same snapshot plus two scripts yields different final hashes AND published paths; each DHILOG replays to its final hash 20 times; exhausted script fails with typed API error; guest documented for reuse. If cheap, test scripts differing only at decision k have bit-exact shared prefix before k. Decisions land at deterministic instruction-count/virtual-time boundaries independent of host wall clock. Research context: guest request/response boundary should support future fork-at-k, but interactive answer-later is excluded.

Non-goals, refer only: lggp interactive pause/snapshot/fork/answer-later; jg6a categorical input synthesis; h4ti orchestrator decision scheduling; o7fg apply DeviceEvent payloads; 2gna tape ingestion; orzy/6e40/ydep generic launch; qw6s reference LLM; ARM/non-x86 backends. Explain how existing canonical decision record could serve 2gna without implementing it.

Application context confirmed by Matt (Dec 10, 2026), reaffirmed with this request: has_active_users=false; backward_compatibility_required=false; feature_flags=not-applicable. Ship directly with no flag. Proto/DHILOG/API formats may break; explicitly state actual surfaces affected. Follow skill cross-repository-requests; proposed sibling plan/PR guest-sdk permitted as future execution scope, current checkout read-only. Canonical Beans request creation prohibited in this session; include concrete local proposed requests, owners, order, blocking status, usable-pin evidence instead.

Planning machine is aarch64. x86_64 KVM acceptance unavailable here. Read code freely; avoid long builds. Each proposed gate must say anywhere, CI host (x86/ARM), or x86 KVM host/CI, following ci/ and workflows. Exact package work order, test names, fmt, clippy -D warnings, build, workspace tests, KVM integration, and 20x replay commands required. Independent read-only Fable/Astra reviews arrive later and later implementation runs review-gauntlet; DO NOT run gauntlet now.

AGENTS/CLAUDE: bn prime is authoritative; bn is the sole issue tracker. Use noninteractive file operations. General close/commit/push protocol is overridden by explicit current planning-only authorization. Clean-room artifacts only: no ROM/game identity, RAM addresses/offsets, private or absolute host paths, usernames, or secrets. Only project/public/operator evidence. No panel seat uses tools, delegates, edits files, or invokes skills.

# Current overview (provenance omitted)

# Scripted decisions

Status: Ready

Planning only. Implementation has not occurred. This plan is grounded at hypervisor `39f9b1a52166978d257043dc9b797b3d1ac94bb3` on `feat/scripted-decisions`, with read-only guest-sdk evidence `e76ced716e04d94eee9274fa838360aa4e4c99df`. Both source trees started clean. All authorized writes are in this plan directory. No Beans mutations, source edits, commits, pushes or PRs are part of this session.

## Application context

```json
{
  "application_context": {
    "has_active_users": false,
    "backward_compatibility_required": false,
    "feature_flags": "not-applicable",
    "confirmation_digest": "39a820601829d4da0d567d73eaccfdc879107491c431f91a4b7da654efbafda7",
    "confirmed_at": "2026-12-12T05:20:50Z"
  }
}
```
The user supplied these answers in this planning request, citing Matt's Dec 10 confirmation; confirmed_at records this session's context-record timestamp. There are no active users, no compatibility requirement and no rollout flag. The selected API behavior intentionally breaks old omitted-script silent defaults; Rust proto literals change. DHILOG/EVTC/snapshot formats need no change.

## Outcome and change model

Change type: feature crossing API, devices and worker lifecycle, plus an SDK fixture dependency. The caller supplies an ordered list of decisions on each Run or RunWithFrameCapture. The next guest inject query takes the next entry. Each entry is an explicit Proceed or a workload kind/24-bit argument. A checked detchannel answer path rejects exhaustion/protocol bypass before recording or returning a placeholder. Unused entries are counted and discarded on normal stop. Decision exhaustion and query-protocol failures have typed API detail and fault the slot. Unrelated errors retain the existing lifecycle and always clear the script.

Before: Run has no caller decision source -> production empty LogFaultPlan -> query silently receives Proceed. After: validated per-Run script -> actor-owned ScriptedFaultPlan -> existing InjectResponder -> checked commit -> canonical PIO_ANSWER -> guest branch. Replay remains DHILOG -> ReplayInjectPlanSource -> existing replay plan -> the same IN answer, with no script dependency. Instruction count determines canonical timing; host wall time never chooses answers. The fail-closed guarantee begins at a serviced IN; SDK publication can fail before any IN, so the fixture independently requires eight query/answer pairs.

The toy is a static SDK program with eight fixed points, a named published path/digest region, a deterministic pre-decision start gate and one frame marker per completed choice. Tests boot through the existing plain Linux path and restore the same root for all branches. SDK source and builder live in guest-sdk; this repo owns request routing, pinning and consumer tests. No generic launch surface is needed.

## Why this design

[Selection record](research/decision.md) compares three complete independent designs against predeclared criteria. The checked device commit boundary won because it preserves the SDK FaultPlan contract and replay source, keeps state owned by the existing actor/device, and prevents rejected placeholder decisions becoming logged answers. Pure occurrence order is simpler than optional/mandatory name maps; query identity stays diagnostic. See the decision record for rejected legacy mode, SDK trait expansion and binary publication alternatives.

## Measurable acceptance

1. Same root snapshot + scripts A/B differing only at decision 4 produce different public final state hashes and different SDK region paths/digests, each matching the reference model.
2. Each sealed A/B log replays from that root 20 times with no script; all 40 independently computed live hashes and physical end counters match their recording, with exact INJECT timing.
3. Exhaustion, including an empty script, stops before the unanswered IN is committed or the guest resumes; API returns FAILED_PRECONDITION with structured exhausted detail; slot becomes Faulted.
4. Unused entries are reported and never leak into another Run, restore or fork. Invalid encodings fail before slot mutation.
5. Shared prefix inputs, region digests and identically segmented state hashes match before the differing choice. Changed branch repeats twice identically.
6. SDK fixture and consumer guide give exact build, launch, region-read and replay steps for prospective orchestrator/history/LLM users.

[04](04-acceptance-and-gates.md) maps these to exact named tests/commands and locations. Proposed gates are not test passes.

## Scope and non-goals

C/D/W implement only finite upfront scripts, typed failure, existing logging/replay routing and lifecycle. G/T provide the tiny reusable fixture and acceptance. No runtime model sampling, script service, live answer RPC, pending-answer snapshot/fork workflow, generic manifests, or non-x86 execution.

Reference existing follow-ups only: lggp interactive pause/fork/answer-later; jg6a categorical input synthesis; h4ti orchestrator scheduling; o7fg DeviceEvent payload application; 2gna response-tape ingestion; orzy/6e40/ydep generic launch; qw6s reference LLM. Current canonical ordered answer records provide 2gna's platform boundary without adding that ingester.

## Dependency ownership and execution gates

No unresolved design or product blocker remains. G is explicit future implementation work in guest-sdk, followed by its immutable fixture pin and consumer T. The original operator request permits a future SDK sibling plan/PR; the current sibling stays read-only. This Ready status describes a complete executable plan, not a delivered SDK fixture, a successful KVM gate, or permission to implement in this planning session. Treat the earlier B1 delivery blocker as replaced by ordered package G, not satisfied by an invented commit.

The future implementer creates a writable SDK worktree on `feat/decision-tree-fixture`, implements and verifies G, and submits the SDK PR first; record its actual reviewed commit and build evidence. Merge SDK first, then pin the resulting merged commit in hypervisor T and run acceptance before the hypervisor PR can merge. A changed merge commit requires a rebuild/re-pin, not an assumed equivalent artifact. If SDK delivery or a required gate fails, stop T, leave qai9 open, record the owner/action, and mark execution Blocked. C/D/W are independently finishable local packages.

No control-plane schema change, SDK API change, registry or new repository is needed. [03](03-guest-fixture-and-cross-repo.md) is the concrete local proposed request; only a separately authorized implementation session may file its canonical Beans request. No tracker write, source edit, commit, push or PR is authorized now.

Risk gates: exact log-owned replay for INJECT logs, no rejected IO completion, fresh script cleanup on every exit, isolated SDK fixture pin and explicit fail-on-skip x86 KVM acceptance. The aarch64 planning host cannot execute those live gates. Open questions needing Matt: none.

## Reading order

- [01](01-script-contract.md): proto, validation, sequence matching, script/error/usage ownership.
- [02](02-recording-worker-and-replay.md): checked device answer, actor lifecycle, typed stop and exact replay of recorded answers.
- [03](03-guest-fixture-and-cross-repo.md): SDK deliverable/request, fixture contract/build/pin/reuse docs.
- [04](04-acceptance-and-gates.md): exact tests and anywhere/CI/x86 KVM gates.
- [05](05-execution-handoff.md): dependency order, stop/go and completion handoff.
- [Research brief](research/brief.md), [source supplement](research/source-supplement.md), and [decision record](research/decision.md): source excerpts, assumptions and rationale.


# Companion contract summary

Companion contract: G is future writable SDK worktree feat/decision-tree-fixture, new bin tests/vm/workloads/src/bin/decision_tree.rs, image/build-decision-tree-fixture.sh and shared retained132-byte region, N8 fixed point names, kind64 args0/1 (Proceed0 allowed in toy). SDK init/register must expect; inject failure returns Proceed invisibly so host requires eight actual named queries, nonzero answer values, consumed8, golden node/digest. Ready unit0/count>=1, name/layout read plus all initial bytes, total boot cap. TableFaultPlan eight exact-name occurrence0 FaultRules in SDK VM harness; vm.pvpad().set_pad(0,1). SDK merges first; pin its actual merged revision only in separate guest-sdk-fixture checkout; workspace/nightly siblings float. Builder private locked output-owned image workspace, native kernel/musl prerequisites, validated metadata/digests, no binary commits. Consumer uses plain Linux/store APIs; scripts A/B differ at k4. Public40 replays (20per log) traverse strict engine checks. Split continuation snapshots/seals at each successful Run: 3+5 and k4 prefix each replay from their own bases; single later seal for multiple successful Runs is excluded. Same-runtime3+empty remains no-snapshot cleanup test. Fork three frames→snapshot→restoreS3 parent→one child/no seed→empty child exhaustion→destroy child then parent. Exact ignored-test discovery, fail-on-missing KVM, per-replay evidence JSON + validator/upload and x86host/ARMpure/KVM gates required. Existing GS7 compile-only migration/fixture-blocked. No current source/SDK publication.

# Current complete files for this split

## FILE 01-script-contract.md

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
- `DecisionScriptError` with exhausted/query-invalid variants and context; API conversion belongs to worker, not dh-devices or guest-sdk.
- `begin_run`, `begin_inject_in`, `finish_inject_in`, `latch_query_invalid(context)`, `finish_run` and `abort_run` (all proposed interfaces). latch_query_invalid records the external trace/protocol failure only when no sticky failure already exists. Default/restore construction is inactive with no retained entries or error.

Expose the pure module/types and its lifecycle/validation methods as pub, with private state fields, so ARM non-test builds do not produce dead_code under -D warnings. Do not suppress that lint or gate the pure module away. The worker actor is the only owner/mutator. No Arc/Mutex shared cursor is needed: the runtime regains the bus before final error mapping, and `with_inject_plan_mut` already exposes the plan. `decide` is necessarily infallible; a rejected attempt latches an error and returns an internal placeholder. Package D prevents that placeholder being committed or returned to the guest. An active plan stages at most one candidate per IN. `decide` never advances the accepted cursor. It marks the attempt before checking exhaustion; an exhausted attempt latches Exhausted without advancing. `finish_inject_in` first returns any sticky error, then validates exactly one decide and the candidate value. Only `commit_inject_in`, after a successful canonical append and log-fault check, advances the cursor. Missing/duplicate decide, invalid trace or malformed IO never consumes an entry. A resolved name is not required. The worker faults on failed attempts, so no same-slot retry is offered.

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

Consumption is at the IN, not query OUT/publication. A query pending across a Run stop is answered by the next Run's entry 0; OUT/latch/guest query state can survive while script state cannot. Add `checked_pending_out_new_run_uses_entry_zero` for same-runtime OUT → end old script → install new script → IN, separate from EVTC restore. For replayable successful continuation, seal/snapshot at each Run stop and replay each segment from its own base (04). Multiple successful Runs under one later seal are not claimed replayable by this slice; representing intermediate final hash links is separate work.

Unused entries are **reported, not errors**: successful stop boundaries (budget, matching event, external pause, hard cap, guest halt or capture cancellation) are legitimate before the last choice. `unused=total-consumed`; discard unused entries and all cursor/error state on every Run exit. A continuing caller sends the unused suffix explicitly in the next Run. Nothing is implicitly requeued or inherited by fork/restore. Decision exhaustion/query failure returns typed status and usage context in the failure detail, not a successful response. Unrelated errors keep their existing details; usage on those errors is not guaranteed, but cleanup is. An inactive plan encountered during execution fails closed as QueryInvalid.

## Compatibility and telemetry

Application context permits breaks: no active users, no compatibility requirement, no rollout flag. Additive proto tags still break Rust struct literals; fix every in-repo construction of RunRequest, RunResponse, RunWithFrameCaptureRequest and ErrorDetail. Search with `rg -n 'RunRequest \{|RunResponse \{|RunWithFrameCaptureRequest \{|ErrorDetail \{' crates tests tools`. Ordinary non-inject fixtures use an empty list. Inject-bearing fixtures must supply explicit entries, including the existing `crates/dh-worker/tests/gs7_inject_replay.rs::linux_gs7_inject_points_verify_replay_from_dhilog`. Use a small explicit list of two kind-64 entries (args 0 and 1) and assert usage matches the actual query/answer count, total and unused. This is a compile-only migration here: the baseline fixture lacks both required inject traffic and its special decision LogLine, so the existing GS-7 live gate remains fixture-blocked and is not claimed passed. Correct its replay counter assertion to parsed DHILOG END and `run.icount - ready.ready_snapshot.icount`. If a future GS-7 fixture emits more than two queries it must supply an appropriately explicit finite script; do not introduce a 65,536-entry speculative default. Audit post-Ready Run and streaming callers in `frame_capture_stream.rs`, `capture_engine_real_image.rs` and `tests/common/mod.rs`; empty scripts are valid only when no INJECT traffic occurs. Record fixture-dependent gates as unrun if unavailable.

Update the existing normative API sections in `.agents/docs/determinism-hypervisor/API.md` together with `proto/hypervisor.proto`. Also add the reuse guide in G. No data migration is required: DHILOG, EVTC and snapshot encodings remain unchanged by the selected design. Rebuild clients against the schema; older inject callers now receive FAILED_PRECONDITION instead of defaults. Rollback is a coordinated API/code revert; successful logs remain replayable through the unchanged log format. Destroy any faulted live slots before rerunning an older worker.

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

## FILE 02-recording-worker-and-replay.md

# 02 — Checked answers, worker lifecycle and replay

Packages D then W. Prerequisite C defines validated script/error types and proto. Package D remains independent of worker-specific error types. Package W uses the finished D seam. Existing source evidence and line references are in research/brief.md and source-supplement.md; all interfaces below are proposed except named existing symbols.

## D: Check the answer before logging it

In existing `crates/dh-devices/src/detchannel.rs`, add a checked IN method (proposed `pio_in_checked<E>`) with this signature sketch: `pub fn pio_in_checked<E>(&mut self, port: u16, ctx: &mut DevCtx, validate: impl FnOnce(&mut P, u32) -> Result<(), E>) -> Result<u32, CheckedPioError<E>>`. It accepts a validator over `&mut P` and the candidate answer. Preserve current `pio_in` for replay/device callers using its current direct CtxSink behavior and u32 return. Factor only candidate/query dispatch into a shared internal helper; only the new checked method stages operations and returns Result. This avoids a new fallible-trace branch, panic or default in old callers. No guest-sdk trait change.

Refactor current `inject_answer` candidate calculation to take a sink rather than directly committing via CtxSink. Keep the existing InjectResponder as the sole normal query/name lookup and FaultPlan dispatch. Route all four paths through this implementation: normal pending query, EVTC-restored pending query, no OUT/no attached channel, and unmatched query. Checked recording stages answer sink operations using SDK `RecordingSink`/`SinkOp`, requires the staged trace to be exactly `[SinkOp::PioAnswer { port: PORT_INJECT, value: candidate }]`, then calls the validator; only on success does it append one PIO_ANSWER through `DevCtx::log_pio_answer` and return the value. Current responder.answer emits only one pio_answer; it does not push rings or bump consumers. Reject unexpected/multiple sink operations as a typed checked-answer protocol error rather than dropping them. Keep non-inject reads' existing logging behavior.

Use a small new `CheckedPioError<E>` (Plan(E) / InvalidAnswerTrace) to represent both validator rejection and invalid sink trace. Its purpose is local typed propagation, not an alternative FaultPlan. Never buffer unrelated ring drains or duplicate the query cache. The pending query may be consumed on failure because the worker faults the slot; no retry-in-place is promised. The OUT path still drains rings and logs those real mutations as today.

Log-write failure is still `ctx.log_fault()`/DATA_LOSS and must be checked before returning a successful IN. Package W fills the KVM IO result only after both plan validation and log-fault check pass. Thus a plan/trace rejection cannot receive the SDK's internal placeholder or create a canonical answer record. A failed log append is not assumed transactional: retain DATA_LOSS, no IO completion/reentry and no successful seal/publication; do not add log rollback. A diagnostic valid log prefix may remain in the faulted runtime; never seal/advertise it as a successful recording.

NEW dh-devices tests in existing detchannel test module use a test-local FaultPlan plus validator/commit counter; dh-devices cannot depend on worker ScriptedFaultPlan. Add `checked_trace_rejects_duplicate_wrong_port_and_value` using an internal test seam for trace validation; validate the staged vector without fabricating responder side effects. Tests:

- `checked_inject_commits_one_answer`: nonzero Workload answer produces exactly one canonical PORT_INJECT PIO_ANSWER.
- `checked_inject_rejection_commits_no_answer`: rejection returns error, does not emit PIO_ANSWER, and leaves no reusable accepted value.
- `checked_inject_fallback_is_rejected`: no OUT, no attached channel and unmatched query reach the validator and fail when no decide occurred.
- `checked_restored_pending_inject_uses_current_plan`: EVTC OUT/restore/IN consumes a freshly installed post-restore Run script entry once; no active script/cursor is expected to survive a device restore; preserve existing pending query/name restoration behavior.
- Preserve `inject_flow_answers_via_plan_and_logs_once`, `evtc_restore_between_inject_out_and_in_preserves_pending_query`, and `inject_latch_survives_across_exits`.

Run `cargo test -p dh-devices detchannel` anywhere with the sibling dependencies. D must not change EVTC versions, serialization, metrics semantics for existing pio_in callers, or replay log bytes.

## W: Wire the per-Run plan into production

Existing service.rs RuntimeDetChannel is `DetChannelDevice<RuntimeVmMem, LogFaultPlan, fn()->LogFaultPlan>`. Replace its recording plan parameter/factory with the new `ScriptedFaultPlan` and inactive/default constructor. Update the recording arm of `build_bus_with_replay_inject_source` and all construction/downcast test sites. Keep the Some(replay_source) arm calling existing `replay_detchannel_device`; it has a separate concrete ReplayDetChannel type. Do not unify recording and replay into a mode enum.

Run and RunWithFrameCapture validate scripts before starting blocking lifecycle work or spawning a stream thread. Pass an owned validated script to `drive_recorded_run`. Before `mark_running`/first KVM_RUN, reject a nonempty script when the configured detchannel device is absent with FAILED_PRECONDITION and code `DECISION_SCRIPT_NO_DETCHANNEL`; leave slot Paused. An empty list is valid for a machine without detchannel. Install a fresh active script in the recording device only while its actor owns the runtime.

Make `drive_recorded_run` an outer script-lifecycle wrapper around its existing body (extract proposed `drive_recorded_run_inner` if necessary). The wrapper installs the script, invokes the body, then captures its typed failure/usage, finalizes/aborts and clears the plan before returning the result. Retain the inner Err arm's already-built Status in a local value; read usage while the plan is installed, clear the plan, then return that same Status. Never map the error again after cleanup. The body already moves runtime.bus into DeviceRail and restores it before matching run_result; preserve that unwind path. Ensure setup errors, capture errors after a successful boundary, hard cap, external pause, stream cancellation, ordinary completion and runtime failure all reach wrapper cleanup. No RAII borrow of the bus may prevent moving it into the rail; an enclosing result-producing scope or small inner function is sufficient. Do not create another shared cursor or lifecycle service.

The existing IoIn branch covers the whole detcall window. Use `if port == PORT_INJECT` for the following checked sequence; IDENT/INIT/other ports retain existing pio_in. Never reset/validate an inject attempt on those other ports. Add `empty_script_boots_through_channel_init` to protect this dispatch rule.

At service_exit_with_detchannel's PORT_INJECT IoIn branch:

1. Capture both icount axes in InjectInContext. If `data.len() != 4`, latch QueryInvalid and return BoundaryError BEFORE any decide, latch removal, log append or IO write. Empty, 1/2/3-byte and oversized/repeated IN buffers are rejected; the SDK emits exactly one 32-bit IN. Then call `begin_inject_in(context)` on the active plan.
2. Call the checked device method, validating with the plan's `finish_inject_in`.
3. On plan/protocol failure (including CheckedPioError::InvalidAnswerTrace), call latch_query_invalid(context) for an InvalidAnswerTrace, or preserve the plan's already-sticky Exhausted/QueryInvalid error and return BoundaryError to stop the run **before writing data or another KVM_RUN**.
4. On log failure, stop through the existing determinism-error path before writing data/reentry.
5. After successful append and no log_fault, call the plan's infallible `commit_inject_in()` once. Copy exactly four little-endian bytes to the now-known-four-byte buffer. Every failure leaves all IO bytes untouched and accepted cursor unchanged. Do not apply the old min(4,len) behavior to INJECT; other detcall ports retain their existing policy.

The plan's sticky failure remains reachable through `with_inject_plan_mut` after the rail restores the bus. In the existing inner body's Err(run_result) arm, immediately after restoring bus/log ownership, inspect/copy the sticky decision failure BEFORE calling run_error_to_status. If present, build its typed FAILED_PRECONDITION status; otherwise call the existing mapper. This is a specific change to that Err arm, not a wrapper around an already-mapped DATA_LOSS status. The outer wrapper receives the final Status, extracts any usage needed before cleanup, clears the plan and returns that Status unchanged. Setup/capture errors already expressed as Status remain their existing type; do not invent a broad RunError conversion. Set RuntimeThreadState::Faulted and mark the manager slot Faulted; do not return a successful RunResponse or make snapshots available from it. Exhaustion -> FAILED_PRECONDITION / `DECISION_SCRIPT_EXHAUSTED`; bypassed/invalid query -> FAILED_PRECONDITION / `DECISION_QUERY_INVALID`. Encode the structured DecisionScriptFailure via existing tonic Status details/ErrorDetail convention, not by parsing exception strings. ErrorDetail.icount uses cumulative API icount, while its nested segment_icount uses the segment counter; obtain both from the same IN exit using the existing conversion. Invalid request encoding is INVALID_ARGUMENT, not a slot fault. Existing determinism faults retain DATA_LOSS.

Success sets decision_script_usage after all entries actually consumed are counted, including normal early stop. Clear it from runtime state after constructing the report. On a late capture error after the VM is already Paused, keep the existing capture error/lifecycle behavior and still clear the script; report consumption in structured diagnostics if available, without resuming or replaying the Run. Restore factories always create inactive fresh plans. The device regression snapshots a pending OUT, restores into an inactive device, explicitly begins a NEW script and only then answers the pending IN. Production drive_recorded_run performs no restore/re-execution of its live bus; epoch bisection code captures checkpoints only. Replay owns separate fresh restore buses. No shared active cursor or capturing recording factory is required. A future active-run import would need a separately defined contract and is not introduced here. Fork and checkpoints serialize only existing guest/device state, so the caller must supply a fresh script to each future Run. No interactive pending-answer operation is added.

Update `.agents/docs/determinism-hypervisor/API.md` and the new guide for typed failure, recovery by Destroy/Restore, per-call lifetime, streaming terminal errors and discarded leftovers. RunWithFrameCapture must stream the typed terminal error on script failure without a done success event. No new counters/labels are required beyond usage/error details and current slot-fault reporting.

## Replay stays log-owned

Existing replay_engine.rs `ReplayInjectPlanSource::from_reader` reads canonical detchannel PIO_ANSWER records, preserving occurrence/seq/icount/boundary_rip/value. `ReplayInjectFaultPlan` serves them and existing replay exit checks classify missing/mismatched answers. Keep this ownership and the separate restore factory. Replay and VerifyReplay receive no request script, names map or fixture-derived decisions. Scripts and usage counters are excluded from device snapshot/hash preimages; otherwise different unused suffixes would perturb state and break the shared-prefix property.

Do not add a DHILOG record kind or schema version. A successful script choice is already a logged input at the IN's deterministic segment icount with the normal context boundary metadata. Preserve the existing recording context's RIP policy rather than inventing a new one. Virtual time is a function of icount; script parsing/lookups cannot advance it. No runtime network/model calls or waits.

Future 2gna can map each response to a workload choice/index in this upfront occurrence list and use the same canonical answer records; response payload storage remains that follow-up's responsibility. For future lggp, only the accepted-answer logging boundary is reusable: current failure consumes the latch/pending query and faults the slot. Interactive work must separately define consume-on-accept (possibly an SDK peek seam) and a resumable unanswered-IN snapshot/pause policy. This package implements neither feature and must not rely on either bean.

## Worker and replay tests

NEW host-pure script tests are in C. NEW x86 service tests (in existing service tests) are `run_script_invalid_preserves_paused_slot`, `run_script_failure_has_typed_details_and_faults`, `run_script_lifetime_covers_early_returns`, `run_script_no_detchannel_rejected_before_running`, and `frame_capture_script_error_is_terminal`. Typed status details must use the existing raw-prost convention: `service::slot_error_to_status` at service.rs:1122 constructs ErrorDetail, calls prost::Message::encode_to_vec, and passes those bytes to Status::with_details. Existing service::tests::runtime_status_detail decodes Status::details directly as ErrorDetail. Use that same encoding for all new statuses, not google.rpc.Status/Any. Use the complete table in 01, including optional entry_index and TOO_LONG/NO_DETCHANNEL reasons; exhaustion/query errors carry actual context. No new public decoder is needed. Assert script errors never become DATA_LOSS.

NEW x86 lib test `checked_inject_exhaustion_leaves_io_buffer_untouched` builds a synthetic IoIn with sentinel bytes, exercises service_exit_with_detchannel after three accepted queries, and checks Err, unchanged IO bytes and sticky typed exhaustion. Do not reuse the empty 4-KiB `service_test_rail`. Build NEW `scripted_service_test_rail` in service::tests by adapting `replay_engine.rs:2405-2515` channel-memory initialization, ring-W NameIntern/InjectQuery encoding, attach OUTs and bus registration to RuntimeVmMem. Allocate CHANNEL_SIZE-aligned channel-capable RAM; use SDK header/ring constants without publishing physical addresses in docs. Publish unique queries by advancing W producer offsets (do not overwrite prior records with seq zero), dispatch matching OUT/IN pairs, and install a fresh script via with_inject_plan_mut. Add sentinel cases for lengths 0,1,2,3,5,8 and assert unchanged bytes, cursor and answer count. This rail uses shared mock memory/counter-free exit dispatch, so it runs on hosted x86 without KVM; do not expose runtime internals publicly. NEW `checked_inject_log_failure_never_completes_io` injects LogWriter failure and proves DATA_LOSS/log_fault, untouched IO and no success publication, without asserting rollback of partial bytes. Inject log failure can be tested without production hooks using the existing ctx.rs::log_failures_stick_in_log_fault pattern: pre-log a later icount, then dispatch the accepted answer at a lower icount to trigger IcountRegressed. Existing boundary.rs uses on_exit(exit)?/break Err on handler failure, statically proving no following KVM_RUN on that path.

The first lifecycle test should inject failures at setup/capture/end paths through existing test seams, not build a second runtime. Keep the architecture rule in tests/arch_dependency_rule.rs.

On x86, extend existing replay_engine tests with NEW `scripted_recording_replays_without_script` and `unused_script_suffix_does_not_change_log_or_hash_input`: record via the checked plan; decode canonical answers into the current replay source; replay with no live plan; compare exact packed values and generated canonical record bytes. Include nonzero kind/arg, arg max and explicit Proceed. Preserve existing tests `log_backed_replay_detchannel_answers_nonzero_inject`, `replay_detchannel_reports_missing_inject_answer_as_divergence`, `replay_detchannel_consumes_unmatched_zero_before_nonzero_inject`, and `reseal_classifier_labels_pio_answer_mismatch`. Existing replay tests are x86-gated; do not claim ARM exercises them.

Commands and KVM behavioral acceptance are centralized in [04-acceptance-and-gates.md](04-acceptance-and-gates.md). No live tests were run in this planning session.

## Lifecycle matrix (applies to both Run entry points)

| Condition | Status/result | Slot state and script cleanup |
| --- | --- | --- |
| Invalid encoding/list | INVALID_ARGUMENT, DECISION_SCRIPT_INVALID, raw-prost ErrorDetail | No actor mutation, remains Paused; no installed script |
| Nonempty script without detchannel | FAILED_PRECONDITION, DECISION_SCRIPT_NO_DETCHANNEL | Remains Paused; no execution; clear any installation |
| Exhausted/query-invalid | FAILED_PRECONDITION, typed DecisionScriptFailure | Faulted, no IO completion/reentry; clear script |
| Log/determinism failure | Existing DATA_LOSS | Existing Faulted behavior; clear script; no successful recording |
| Successful normal/early stop | RunResponse plus exact usage | Existing Paused behavior; discard unused suffix |
| Unary CaptureSpec error after a successful held boundary | Existing capture Status, no guaranteed usage detail | Existing Paused behavior; clear script; next empty Run cannot use old suffix |
| Streaming framebuffer extraction error in frame hook after an accepted answer | Existing BoundaryError → DATA_LOSS, no Done | Faulted; clear script; Destroy then Restore for recovery |
| Stream receiver cancel/watchdog stop | Existing frame-boundary cancellation behavior | Preserve existing flow/status; clear script; do not guarantee delivery to a disconnected receiver |

Streaming terminal ownership is already service.rs:5589–5599: only the result returned by drive_recorded_run becomes a Done or Err terminal item. Build usage/typed status before returning to that emitter. A decision failure produces Err and no Done. Preserve unrelated setup errors and cancellation behavior rather than reclassifying them as decision failures.

## Exact replay verification for decision logs (package W)

Source inspection confirms two acceptance holes: `replay_engine.rs:2102-2118` can replace a live chain value with the recorded END hash, and `:759-783` normalizes generated output positions. Correct these narrowly for any log containing canonical PORT_INJECT PIO_ANSWER records. Presence is derived from the log, not a feature flag or API option. No format/version change or script on replay.

1. Extend `ReplayInjectFaultPlan::finish_inject_in` to receive `(value: u32, segment_icount: u64, boundary_rip: u64)` and compare the consumed record's exact `(icount, boundary_rip, value)` before IO completion. Keep existing occurrence ordering and missing/unmatched-zero behavior. Call it before filling the replay IO buffer. Both recording and replay DevCtx currently use boundary_rip 0; preserve that policy. Add a typed replay position mismatch mapped through existing Divergence, distinct from a value mismatch. Reject malformed INJECT lengths before reading the plan. The generated-record comparator must also retain positions for PORT_INJECT PIO_ANSWER while retaining existing normalization for unrelated detchannel outputs.
2. For logs with INJECT answers, require the physical `counter.read()` at completion to equal header.end_icount, require live end vns, and use the actual `chain.value()` as the compared/returned hash. Make recorded-end-hash substitution ineligible for these logs. A genuine same-counter HLT recomputation may remain only if it recomputes the live chain at that exact counter; it cannot supply a recorded hash. Failure is Divergence, not success stamped with header values. Other log families keep their existing replay behavior; no attempt to redesign terminal-SDK handling generally.
3. For INJECT logs populate existing ReplayOutcome.end_icount from the checked physical counter and end_state_hash from the unmodified chain. Before returning success, decode expected and ReplayOutcome.resealed INJECT records into ordered `(icount,boundary_rip,packed_value)` tuples and require exact equality. Thus every successful public VerifyReplay call proves both live hash and landing; no evidence-only RPC, callback or duplicated 40-run driver is necessary. Keep the public VerifyDone check and parsed END comparison.
4. NEW x86 host-pure `inject_replay_rejects_position_drift` moves one INJECT timestamp or RIP while preserving order/value in a validly resealed synthetic log and drives the replay rail at the original position; require typed divergence before IO copy. NEW `inject_reseal_retains_answer_positions` proves normalization cannot hide it. Preserve the four existing replay classification tests listed above.
5. NEW x86 KVM `scripted_replay_rejects_resealed_wrong_end_hash` re-encodes a real toy recording with LogWriter, preserving header identity and every record/flag/position, changes the END hash in both header/seal metadata and END, and reseals so parse/body-hash validation passes. Require an end-state Divergence, not parse failure or Done. Never patch raw bytes without fixing the container/body identity. Store the altered DHILOG in a new input-log container via the existing store helper.

All 40 public acceptance VerifyReplay calls now execute those strict engine checks. The negative engine tests and resealed wrong-END live test establish that the public success cannot be header substitution. Each returned live end counter/hash is recorded in evidence. No extra 40-call internal run or production observability hook is required.

## Capture and lifetime regression construction

Use NEW x86 KVM service::tests `scripted_stream_nonempty_usage_and_consumption`. Add a narrow nanokernel service fixture `tests/nanokernel/asm/scripted_capture_fixture.asm`, register it in existing build.rs and expose `scripted_capture_fixture_elf()` beside `capture_fixture_elf()` in src/lib.rs. Reuse the framebuffer/manifest setup from `asm/capture_fixture.asm`, the ring-W FrameMark/pv-pad sequence from `asm/detchannel_frames.asm`, and SDK wire constants pinned by existing nanokernel interop tests. Publish one NameIntern and InjectQuery (iseq=1), doorbell, OUT/IN on PORT_INJECT, store the returned word, then publish one FrameMark and write FRAME_COUNTER, then spin without further queries/frames. Do not change the shared decision-tree guest. Use its normal two-entry script (kind64 args 0,1), an icount budget bounded past that frame, and actual RunWithFrameCapture RPC. Require one captured frame, packed observed answer 0x40, exactly one canonical answer, then terminal Done usage 2/1/1. This tests positive request forwarding through the separate streaming path without inventing a model-only test. Also pass two entries to the existing no-query framebuffer fixture and require Done usage 2/0/2. Missing KVM is a failure under the explicit CI gate, not a passing skip.

NEW `scripted_unary_capture_error_discards_suffix`: give the new nanokernel fixture a second query after a pad-controlled held continuation gate (the initial gate value is zero); perform unary Run until its first frame with two entries and a deliberately wrong CaptureSpec region. The entry was accepted before the held-boundary capture failure, slot remains Paused; set the pad through InjectInputs at current segment icount+1, Run with empty script, and require the second IN to exhaust at index 0. The successful streaming leg leaves this gate closed, so has only one query/frame. NEW `scripted_stream_capture_error_faults_after_consumption`: use the same fixture with framebuffer layout 2 selected through its cmdline (existing capture fixture parsing pattern); first checked query succeeds, then frame extraction fails with existing DATA_LOSS, no Done, Faulted slot. Destroy then Restore the pre-execution snapshot with layout 1 for a successful fresh-script recovery (use a separate known-good snapshot; do not mutate the failed snapshot's machine config). The fixture accepts a cmdline layout argument and exports the same capture constants; it is a focused service regression fixture, not another reusable workload.

Run the new service tests explicitly on x86 KVM CI with a new `DH_SCRIPTED_REQUIRE_KVM=1` guard whose only effect is test prerequisite failure; this is not a production feature flag. Synthetic rail/sentinel/error-detail tests run hosted x86 without KVM. Keep the toy's pre-first-frame empty-script terminal-error case separate.
## Scope clarifications

`tools/dh-cli/src/linux.rs:543` keeps its existing unchecked LogFaultPlan recording path and silent Proceed; CLI decision sourcing is explicitly outside this worker-API slice. The accepted-IN boundary is the future reusable point; Exhausted identifies a future decision-required stop, but lggp must change fault to pause and preserve unanswered query state before implementing answer-later. A consumed/faulted pending query is not a resumable checkpoint. The only durable scripted-choice record is the existing ordered PIO_ANSWER stream: it intentionally contains neither point name, iseq, script index nor response-tape payload. Future 2gna correlates by occurrence and stores payloads separately.

# Verified source evidence

# Additional verified source evidence

Hypervisor baseline 39f9b1a52166978d257043dc9b797b3d1ac94bb3; guest-sdk e76ced716e04d94eee9274fa838360aa4e4c99df. Source read directly during revision. New interfaces/tests in the plan remain proposed. No build/test evidence.

## crates/dh-worker/src/replay_engine.rs:209
```text
209:     fn consume_expected(
210:         &mut self,
211:         iseq: Option<u32>,
212:         name_id: Option<u32>,
213:         name: Option<&str>,
214:     ) -> Result<RecordedInjectAnswer, ReplayInjectPlanError> {
215:         let Some(answer) = self.source.answers.get(self.cursor).copied() else {
216:             return Err(ReplayInjectPlanError::Missing {
217:                 occurrence: u32::try_from(self.cursor).unwrap_or(u32::MAX),
218:                 iseq,
219:                 name_id,
220:                 name: name.map(str::to_owned),
221:             });
222:         };
223:         self.cursor += 1;
224:         Ok(answer)
225:     }
226: 
227:     fn validate_answer(
228:         &self,
229:         answer: RecordedInjectAnswer,
230:         got_value: u32,
231:     ) -> Option<ReplayInjectPlanError> {
232:         (got_value != answer.value).then_some(ReplayInjectPlanError::Mismatch { answer, got_value })
233:     }
234: 
235:     fn finish_inject_in(&mut self, got_value: u32) -> Option<ReplayInjectPlanError> {
236:         let consumed = self.consumed_current_in.take();
237:         if let Some(error) = self.last_error.take() {
238:             return Some(error);
239:         }
240:         let answer = match consumed {
241:             Some(answer) => answer,
242:             None => match self.consume_expected(None, None, None) {
243:                 Ok(answer) => answer,
244:                 Err(error) => return Some(error),
245:             },
```

## crates/dh-worker/src/replay_engine.rs:641
```text
641: fn terminal_sdk_recorded_end_hash_substitution_allowed(
642:     tail: Option<&dh_vmm::runctl::SegmentOutcome>,
643:     observed_terminal_event_icount: Option<u64>,
644:     end_icount: u64,
645:     expected_reason: StopReason,
646: ) -> bool {
647:     matches!(
648:         (tail, observed_terminal_event_icount),
649:         (Some(out), Some(observed_icount))
650:             if expected_reason == StopReason::BudgetReached
651:                 && out.reason == StopReason::GuestHalted
652:                 && (observed_icount..end_icount).contains(&out.boundary.icount)
653:     )
654: }
```

## crates/dh-worker/src/replay_engine.rs:759
```text
759:             let normalize_position = normalize_generated_detchannel_outputs
760:                 && match rec.body() {
761:                     RecordBody::SdkEvent { .. } => true,
762:                     RecordBody::DevEvent {
763:                         device_id,
764:                         event_type,
765:                         ..
766:                     } => detchannel_exit_generated_event(device_id, event_type),
767:                     _ => false,
768:                 };
769:             ComparableReplayRecord {
770:                 kind: rec.kind(),
771:                 rflags: rec.rflags(),
772:                 icount: if normalize_position { 0 } else { rec.icount() },
773:                 boundary_rip: if normalize_position {
774:                     0
775:                 } else {
776:                     rec.boundary_rip()
777:                 },
778:                 payload: rec.payload().to_vec(),
779:             }
780:         })
781:         .collect()
782: }
783: 
```

## crates/dh-worker/src/replay_engine.rs:2083
```text
2083:     // requires `tail == Some(_)` — so skipping the link here would
2084:     // manufacture a spurious Divergence rather than avoid one. The link
2085:     // is pushed exactly when the recording pushed it: counter at end and
2086:     // no epoch link already on that boundary.
2087:     let replay_counter_at_end = counter
2088:         .read()
2089:         .map_err(|e| ReplayError::Run(format!("{e:?}")))?
2090:         == header.end_icount;
2091:     if tail.is_none() && replay_counter_at_end && last_epoch_icount.get() != Some(header.end_icount)
2092:     {
2093:         let device_sections = {
2094:             let rail_ref = rail.borrow();
2095:             runtime_hash_device_sections(&rail_ref.bus, &rail_ref.lapic)
2096:         };
2097:         chain
2098:             .push_final_link(slot, &device_sections, header.end_icount, header.end_vns)
2099:             .map_err(|e| ReplayError::Run(format!("{e:?}")))?;
2100:     }
2101:     let mut live_end = chain.value();
2102:     if live_end != header.end_state_hash
2103:         && terminal_sdk_target.is_some()
2104:         && terminal_sdk_recorded_end_hash_substitution_allowed(
2105:             tail.as_ref(),
2106:             observed_terminal_sdk_target_icount.get(),
2107:             header.end_icount,
2108:             expected_reason,
2109:         )
2110:     {
2111:         // Linux can regenerate the same terminal detchannel output sequence
2112:         // at a different icount inside the final epoch, then halt before the
2113:         // snapshot-sealed BudgetReached boundary. Epoch hashes already proved
2114:         // the prefix, and the reseal comparison below still requires the same
2115:         // generated detchannel outputs after position normalization. Keep this
2116:         // accommodation out of exact-end tails so a real final-state
2117:         // divergence is not hidden by a terminal SDK marker.
2118:         live_end = header.end_state_hash;
```

## crates/dh-worker/src/replay_engine.rs:2259
```text
2259:         records_applied,
2260:         epoch_hashes_verified: verified as u64,
2261:         end_icount: header.end_icount,
2262:         end_state_hash: live_end,
2263:         resealed,
2264:     })
```

## crates/dh-worker/src/service.rs:2937
```text
2937:         kvm_ioctls::VcpuExit::IoIn(port, data)
2938:             if (dh_vmm::kvm::PIO_DETCALL_BASE..detcall_end).contains(&port) =>
2939:         {
2940:             let host = runtime_detchannel_mut(&mut rail.bus).ok_or_else(|| {
2941:                 dh_vmm::boundary::BoundaryError::Exit(
2942:                     "detchannel PIO without DetChannelDevice".into(),
2943:                 )
2944:             })?;
2945:             let value = host.host_mut().pio_in(port, &mut ctx);
2946:             data.fill(0);
2947:             let bytes = value.to_le_bytes();
2948:             let n = data.len().min(4);
2949:             data[..n].copy_from_slice(&bytes[..n]);
2950:             if host.host().metrics.any_anomaly() {
2951:                 return Err(dh_vmm::boundary::BoundaryError::Exit(
2952:                     "detchannel drain anomaly".into(),
2953:                 ));
2954:             }
2955:             Vec::new()
2956:         }
```

## crates/dh-worker/src/service.rs:3751
```text
3751:             metrics.record_exit(lease.slot_id, vcpu_exit_reason_label(&exit));
3752:             let icount = counter_ref.read().map_err(|e| {
3753:                 dh_vmm::boundary::BoundaryError::Exit(format!("counter read: {e:?}"))
3754:             })?;
3755:             let event_icount =
3756:                 cumulative_event_icount(start_segment_icount, start_cumulative_icount, icount);
3757:             let events =
3758:                 service_exit_with_detchannel(&mut rail.borrow_mut(), icount, event_icount, exit)?;
```

## crates/dh-worker/src/service.rs:4694
```text
4694:                             .map_err(|e| kvm_error_to_status("freeze parent RAM", e))?;
4695:                         let sys = dh_vmm::kvm::KvmSystem::open()
4696:                             .map_err(|e| kvm_error_to_status("open KVM", e))?;
4697:                         if parent_runtime.position.segment_icount != 0 {
4698:                             return Err(Status::failed_precondition(
4699:                                 "Fork requires the parent at its segment base; take a snapshot before forking a dirty segment",
4700:                             ));
4701:                         }
4702:                         let parent_base = parent_runtime.base_snapshot.clone();
4703:                         let parent_boundary =
4704:                             parent_runtime.boundary_state(parent_runtime.queued_inputs.is_empty());
```

## crates/dh-worker/src/service.rs:5104
```text
5104:                             e,
5105:                         ));
5106:                     }
5107:                     runtime.base_snapshot = Some(out.snapshot_ref.clone());
5108:                     runtime.log = Some(next_log);
5109:                     runtime.position.segment_icount = 0;
```

## crates/dh-worker/src/service.rs:5585
```text
5585:                     let terminal = match result {
5586:                         Ok(done) => Ok(proto::FrameCaptureEvent {
5587:                             msg: Some(proto::frame_capture_event::Msg::Done(done)),
5588:                         }),
5589:                         Err(e) => Err(e),
5590:                     };
5591:                     let _ = send_terminal_frame_event(&tx, terminal, FRAME_STREAM_STALL_WATCHDOG);
5592:                 });
5593:             if let Err(e) = spawn {
5594:                 return Err(Status::internal(format!(
5595:                     "start RunWithFrameCapture thread: {e}"
5596:                 )));
5597:             }
5598:             let stream = tokio_stream::wrappers::ReceiverStream::new(rx);
5599:             Ok(Response::new(
```

## crates/dh-vmm/src/runctl.rs:975
```text
975:     frames_elapsed: u64,
976:     hash_final_stop: bool,
977: ) -> Result<SegmentOutcome, RunError> {
978:     // Every segment ends with a hash link at its stop boundary (§8.5: "at
979:     // every final pause") — exactly ONE link per boundary: a stop point
980:     // that is also an epoch-hash point was linked in the walk already.
981:     if hash_final_stop && !already_hashed {
982:         let device_sections = hash_device_sections(seg);
983:         seg.chain
984:             .push_final_link(seg.slot, &device_sections, boundary.icount, vns)
985:             .map_err(|e| RunError::Kvm(format!("{e:?}")))?;
986:     }
987:     Ok(SegmentOutcome {
988:         reason,
989:         boundary,
990:         vns,
991:         state_hash: seg.chain.value(),
```

## crates/dh-devices/src/detchannel.rs:693
```text
693:             // accidentally match a real pending query).
694:             self.metrics.inject_in_without_out += 1;
695:             ctx.log_pio_answer(PORT_INJECT, 0);
696:             return 0;
697:         };
698:         let Some(channel) = self.channel.as_mut() else {
699:             // INJECT before CHANNEL_INIT: deterministic Proceed.
700:             self.metrics.inject_in_without_out += 1;
701:             ctx.log_pio_answer(PORT_INJECT, 0);
702:             return 0;
703:         };
704:         if let Some(pending) = self.restored_pending_injects.remove(&iseq) {
705:             self.pending_injects.remove(&iseq);
706:             let live_name = channel.intern_name(pending.name_id).map(str::to_owned);
707:             let name = live_name.as_deref().or(pending.name.as_deref());
708:             let value = self
709:                 .responder
710:                 .plan_mut()
711:                 .decide(iseq, pending.name_id, name)
712:                 .pack();
713:             let mut sink = CtxSink { ctx };
714:             sink.pio_answer(PORT_INJECT, value);
715:             return value;
716:         }
717:         let mut sink = CtxSink { ctx };
718:         let value = self.responder.answer(channel, iseq, &mut sink);
719:         self.pending_injects.remove(&iseq);
720:         value
721:     }
722: 
```

## ../guest-sdk/crates/detguest-sdk/src/inject.rs:25
```text
25:     ///    iseq → name_id and matches the OUT's eax against that map).
26:     ///
27:     /// Every error path — invalid name, intern-table exhaustion, ring-W
28:     /// publication failure with the Critical retry discipline exhausted,
29:     /// detcall failure — deterministically returns `Proceed`.
30:     pub(crate) fn inject_point(&mut self, name: &'static str) -> FaultDecision {
31:         let Some(name_id) = self.intern_name(name, 0) else {
32:             return FaultDecision::Proceed;
33:         };
34:         let iseq = self.next_iseq;
35:         self.next_iseq = self.next_iseq.wrapping_add(1);
36:         let ev = EventPayload::InjectQuery { iseq, name_id };
37:         if self
38:             ._channel
39:             .emit_w_event_with_doorbell(vnanos(), 0, &ev, EventClass::Critical)
40:             .is_err()
41:         {
42:             return FaultDecision::Proceed;
43:         }
44:         if pio::detcall_out(PORT_INJECT, iseq).is_err() {
45:             return FaultDecision::Proceed;
46:         }
47:         match pio::detcall_in(PORT_INJECT) {
48:             Ok(packed) => FaultDecision::unpack(packed),
49:             Err(_) => FaultDecision::Proceed,
```

## ../guest-sdk/crates/detguest-wire/src/events.rs:155
```text
155:     /// The deterministic READY point (kind 14; ARCHITECTURE.md §4.1).
156:     Ready {
157:         /// Autostart unit started (`0xFFFF_FFFF` if none).
158:         unit: u32,
159:         /// Live regions in the manifest at emit time.
160:         region_count: u32,
161:         /// Manifest seqlock generation (even).
162:         manifest_generation: u64,
163:     },
164: }
```

## ../guest-sdk/tests/vm/src/harness/mod.rs:127
```text
127: pub enum HarnessFaultPlan {
128:     /// Name/occurrence rule table used by a live record leg.
129:     Table(TableFaultPlan),
130:     /// Cursor over decoded decisions used by a replay leg.
131:     Log(LogFaultPlan),
132: }
```

## ../guest-sdk/tests/vm/src/harness/mod.rs:180
```text
180:     mem: MemSlot,
181:     pio: PioState,
182:     /// Attached after the guest's CHANNEL_INIT (INIT_GO).
183:     pub channel: Option<Channel<MemSlot>>,
184:     /// Answers inject queries (drain-matched).
185:     pub responder: InjectResponder<HarnessFaultPlan>,
186:     /// The input-log trace of every host channel mutation.
187:     pub sink: RecordingSink,
188:     /// Everything observed so far.
189:     pub observed: Observed,
190:     /// Guest retired-instruction counter (perf, guest-only).
```

## ../guest-sdk/tests/vm/src/harness/mod.rs:605
```text
605: 
606:     /// The pv-pad latch stub (schedule pad values for `poll_input` tests).
607:     pub fn pvpad(&mut self) -> &mut PvPad {
608:         &mut self.pio.pvpad
609:     }
```

## ../guest-sdk/crates/detguest-host/src/inject.rs:13
```text
13: /// Recording mode: implemented over the input-synthesizer-provided fault
14: /// plan for the burst; the hypervisor records `(iseq, decision)` into the
15: /// input log. Replay mode: implemented over the input log itself.
16: pub trait FaultPlan {
17:     /// Decide for inject point `iseq` with interned name `name_id`
18:     /// (`name` resolved when the intern table has it).
19:     fn decide(&mut self, iseq: u32, name_id: u32, name: Option<&str>) -> FaultDecision;
20: }
```

## ../guest-sdk/crates/detguest-host/src/inject.rs:69
```text
69: pub struct FaultRule {
70:     /// Glob over the inject point name (`*` matches any run of characters).
71:     /// Unresolvable names (intern not yet seen) never match a non-`*` glob.
72:     pub name_glob: String,
73:     /// Match only the n-th occurrence (0-based) of this rule's glob;
74:     /// `None` matches every occurrence.
75:     pub occurrence: Option<u32>,
76:     /// The decision to return on match.
77:     pub decision: FaultDecision,
78: }
79: 
80: /// Test-oriented plan: a rule table matched by name glob + occurrence index
81: /// (first matching rule wins; no match ⇒ Proceed).
```

## crates/dh-inputlog/src/reader.rs:350
```text
350: 
351:     /// Canonical records only — the minimal-replay view (AUX skipped,
352:     /// END excluded since it is AUX-flagged).
353:     pub fn canonical(&self) -> impl Iterator<Item = Record<'a>> {
354:         self.records().filter(|r| !r.is_aux())
355:     }
356: 
357:     /// AUX records only (END included) — the verification view.
358:     pub fn aux(&self) -> impl Iterator<Item = Record<'a>> {
359:         self.records().filter(|r| r.is_aux())
360:     }
```

## .github/workflows/ci.yaml:2
```text
2: on:
3:   # pull_request covers PR branches; push is limited to main (post-merge
4:   # verification) so every PR commit isn't built twice.
5:   pull_request:
6:   push:
7:     branches: [main]
```

## .github/workflows/ci.yaml:19
```text
19: # path deps on ../control-plane (determinism-proto), ../guest-sdk
20: # (detguest-host, detguest-wire), and ../snapshot-store (snapstore-client).
21: # Sibling HEAD wins — there is no rev pinning.
22: jobs:
23:   # Host-runnable lane: fmt, clippy, build, and the unit-layer tests. Runs on
24:   # x86_64 and aarch64 — Spark-side devs touch shared code, so the shared
25:   # crates must build/run on arm. KVM-requiring tests guard on /dev/kvm at
```

## .github/workflows/ci.yaml:91
```text
91:     runs-on: [self-hosted, kvm-intel]
92:     steps:
93:       - uses: actions/checkout@v4
94:         with:
95:           path: repo
96:       - uses: actions/checkout@v4
97:         with:
98:           repository: ${{ github.repository_owner }}/control-plane
99:           path: control-plane
100:       - uses: actions/checkout@v4
101:         with:
102:           repository: ${{ github.repository_owner }}/guest-sdk
103:           path: guest-sdk
104:       - uses: actions/checkout@v4
105:         with:
106:           repository: ${{ github.repository_owner }}/snapshot-store
107:           path: snapshot-store
108:       - uses: dtolnay/rust-toolchain@stable
109:       # rw, matching what Kvm::new() and the test guards need — a read-only
110:       # grant would silently skip every live leg while the lane stays green.
```

Other read/verified seams: service.rs:3858 framebuffer hook error, :4012/:4030 paused-before-unary-capture, :4053 runtime fault, :5835 empty service rail, :8307 real nanokernel capture RPC test. replay_engine.rs:2405-2515 channel/rail/publisher helpers; :2288 terminal SDK selection. SDK image/build.sh:25-27 pinned kernel download, :85-115 native/Docker choice; :207-230 native cache/build. SDK harness/pio.rs:61 PvPad setter and harness/mod.rs:607 accessor. tests/nanokernel/build.rs:15 programs list, asm/capture_fixture.asm framebuffer manifest/cmdline layout, asm/detchannel_frames.asm ring-W FrameMark + counter pattern. These are existing parents/patterns, not an existing inject+capture fixture. Workspace Cargo.toml:24 control-plane path dependency, :28 SDK paths; crates/dh-worker/Cargo.toml:28 target-specific SDK dependencies. ci.yaml:19 floating siblings and nightly-drift.yaml:81,113,147,194,246 unaffected. No fixture pin exists yet: G implements it in the future writable worktree before T.
