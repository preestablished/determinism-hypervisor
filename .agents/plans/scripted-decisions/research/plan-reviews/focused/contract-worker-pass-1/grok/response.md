This split is a complete plan for packages C, D, and W. Ready means that plan is specified, not that the SDK fixture, pin, or KVM gates have been run. G stays ordered future work in a writable `feat/decision-tree-fixture` worktree; the SDK merge still precedes the consumer pin and T. Finite per-Run `FaultPlan` scripts, unchanged DHILOG records, log-only replay, fail-closed exhaustion, one shared SDK guest, and no feature flag all hold.

## Requirement coverage

| Requirement | Result | Where |
| --- | --- | --- |
| Per-Run script via existing `FaultPlan` | Met | `ScriptedFaultPlan` in 01; recording factory and `begin_run` in 02 |
| Strict occurrence order; names/iseq diagnostic only | Met | 01 Matching |
| Kinds 64–255, 24-bit arg, explicit Proceed `(0,0)`; reject 1–63, truncated pack, lists above 65,536 | Met | 01 validation |
| Fail-closed exhaustion, typed `FAILED_PRECONDITION`, slot `Faulted`, no guest-visible placeholder | Met for exhaustion at a 4-byte IN | 01 table; 02 steps 1–5. Query-invalid fallback/mismatch wiring is F1 |
| Silent Proceed removed on the worker Run path | Met | Empty script exhausts. Pre-IN SDK `Proceed` is acknowledged and gated by eight real queries. `dh-cli` `linux.rs:543` stays out of slice on purpose |
| Unused entries reported and discarded; no fork/restore inheritance | Met as a rule | 01 and 02 matrix. Same-runtime pending-OUT test is F3 |
| Canonical DHILOG; replay reads the log only | Met | 02. Format unchanged. Inject-log success rules get stricter (F4, F5) |
| Same snapshot, two scripts, different hashes; 20× replay | Specified, not run | Engine proof in 02; public 40 and commands live in 04 / the companion |
| Shared prefix before decision k; seal each successful Run | Met and consistent with the companion | 01 continuation; companion `3+5` and k4, each from its own base. One later seal for several Runs is excluded |
| Icount / virtual time, not wall clock | Met as a rule | F5 names the end-`vns` check |
| Tiny SDK guest, reuse doc, pin after SDK merge | Complete as future work, not delivered | Overview and companion. Not a missing C/D/W contract |
| No flag, no compatibility mode | Met | `DH_SCRIPTED_REQUIRE_KVM` is a CI prerequisite only |
| 2gna uses ordered `PIO_ANSWER`; lggp not implemented | Met | 02 scope clarifications |
| Gate locations | Met in this split | ARM/x86 pure: `dh-proto`, `scripted_decisions`. Anywhere: `dh-devices` `detchannel`. Hosted x86: rail and replay-engine tests. x86 KVM (`ci.yaml` `kvm-intel`): nanokernel stream/unary tests. Fmt/clippy/workspace/20× commands are 04’s |
| Planning boundaries | Met | No source, Beans, commit, push, or PR claimed |

No other external unknown turned up. C/D/W do not depend on an unnamed product choice. Two names in this packet are unresolved: `RecordingSink`/`SinkOp` (F7) and `InjectInputs` (F9).

## Findings

**F1. Blocking.** Plan-validation errors are dropped before status mapping.  
Location: 01 `finish_inject_in` / `take_failure`; 02 INJECT steps 2–3 and the inner `Err` arm.  
Evidence: `detchannel.rs:693–702` returns `0` without `decide`. Exhaustion latches inside `decide`, but a missing decide, a duplicate decide, and a candidate mismatch are only specified as `finish_inject_in`’s `Err`. The worker then keeps an already-sticky error or calls `latch_query_invalid` only for `InvalidAnswerTrace`. It later reads sticky state. The `Plan(e)` value does not cross `BoundaryError`.  
Failure mode: exhaustion gets `DECISION_SCRIPT_EXHAUSTED`. Fallback and candidate mismatch become the existing mapper’s status, including `DATA_LOSS`, while the device test still passes because it never checks gRPC details.  
Correction: every `finish_inject_in` rejection stores one sticky error before returning, and does not change `consumed`. `begin_inject_in` clears only the per-IN marker and stores `InjectInContext`; it does not clear that sticky error. The inner `Err` arm builds the typed status only from `take_failure()`. Add a pure assertion that a missing-decide `finish_inject_in` makes `take_failure()` return `QUERY_INVALID`. Add a worker assertion that the no-OUT fallback surfaces `DECISION_QUERY_INVALID` with the IO buffer unchanged.

**F2. Improvement.** The error type does not cover the status table.  
Location: 01, the `DecisionScriptError` bullet versus the normative table.  
Gap: the type is described as exhausted and query-invalid only. The table also requires `INVALID`, `TOO_LONG`, and `NO_DETCHANNEL`.  
Failure mode: validation and the absent-device check build one-off statuses that drift from `error_to_status`.  
Correction: one worker error covers all five `Reason`s, optional `entry_index` (`None` versus `Some(0)`), both icount axes, and the stable `code` strings. `error_to_status` is the only mapper, including pre-checkout `INVALID_ARGUMENT` (icount axes `0`, slot stays `Paused`) and `NO_DETCHANNEL`. `decision_error_status_table_roundtrips` encodes all five through that function in the ungated module.

**F3. Improvement.** `checked_pending_out_new_run_uses_entry_zero` has no owner.  
Location: 01 Matching. It is absent from the 01 pure-test list and the 02 D/W lists.  
Gap: the companion’s same-runtime `3+empty` case is a no-snapshot cleanup of a finished prefix. This test is the unanswered OUT.  
Failure mode: the pending query is dropped, or the finished script still answers the next Run.  
Correction: add a hosted-x86 `scripted_service_test_rail` test, with no KVM. Publish OUT, `begin_run` script A, `finish_run` or `abort_run` before IN, `begin_run` script B, then IN. The answer is B’s entry 0, A’s entries are gone, and `consumed` is 1. Keep the EVTC case as the separate device test: one `decide`, one `PIO_ANSWER`, on a test-local `FaultPlan`. Place `empty_script_boots_through_channel_init` on that same rail: IDENT/INIT with an empty script must not latch.

**F4. Improvement.** The strict inject replay proof is split across a W exit criterion and a T fixture.  
Location: 02 items 1 and 5; 01 “successful logs remain replayable”; overview “C/D/W are independently finishable.”  
Evidence: `replay_engine.rs:2101–2118` can replace `chain.value()` with `header.end_state_hash`; `:2259–2262` reports `header.end_icount`.  
Failure mode: W waits on the toy image, or the file 01 sentence keeps substitution for inject logs and the acceptance hole stays.  
Correction: leave `ScriptedFaultPlan::finish_inject_in(u32)` unchanged. Add icount and `boundary_rip` only to `ReplayInjectFaultPlan::finish_inject_in`, and compare them before any replay IO write; on mismatch leave the buffer unchanged. In W, add a hosted-x86 synthetic log that contains one canonical `PORT_INJECT` `PIO_ANSWER` and would pass `terminal_sdk_recorded_end_hash_substitution_allowed`; require `Divergence` and no `live_end = header.end_state_hash` assignment. Move `scripted_replay_rejects_resealed_wrong_end_hash` to T. In 01, state that inject-bearing logs succeed only under those live-counter and live-hash checks; non-inject logs keep current rules. GS-7 stays fixture-blocked under the stricter rule.

**F5. Improvement.** End virtual time has no comparison operand.  
Location: 02 replay item 2, “require live end vns.”  
Evidence: `push_final_link` already takes `header.end_vns` (`replay_engine.rs:2098`). The outcome struct in the excerpt carries `end_icount` and `end_state_hash`, not a second clock.  
Failure mode: the check is omitted, or a matching hash is treated as success when the stop clock differs.  
Correction: for logs that contain a canonical `PORT_INJECT` `PIO_ANSWER`, after the existing end-link logic, require `counter.read() == header.end_icount` and the same live virtual time that was sealed to equal `header.end_vns`. Either mismatch is `Divergence` even when the hashes match. Outcome icount and hash come from that counter and from `chain.value()`. Do not add a time source or a proto field.

**F6. Improvement.** The device commit test never logs a zero answer.  
Location: 02 `checked_inject_commits_one_answer`.  
Evidence: the fallback at `detchannel.rs:695–702` also returns `0`, and explicit Proceed packs to `0`.  
Failure mode: the success path treats `0` as “no answer,” drops the `PIO_ANSWER`, and replay of Proceed diverges.  
Correction: the same test commits kind `64` arg `0` and explicit Proceed. Packed `0` still appends exactly one `PORT_INJECT` `PIO_ANSWER`. The fallback test still appends nothing.

**F7. Improvement.** External unknown: `RecordingSink` / `SinkOp` are not shown as library exports.  
Location: 02 D, “stage answer sink operations using SDK `RecordingSink`/`SinkOp`.”  
Evidence: the only occurrence in this packet is the VM harness field `tests/vm/src/harness/mod.rs:187`. The device currently uses local `CtxSink` (`detchannel.rs:713–714`). `dh-devices` cannot depend on `tests/vm`.  
Failure mode: the device crate imports the SDK harness, or the staged-trace check is abandoned and `CtxSink` logs the placeholder before `finish_inject_in`.  
Correction: name the defining library path in 02 if it is `detguest-host`. If the types exist only on the harness, stage a private `Vec` of `{port, value}` inside `pio_in_checked`, require exactly one `PORT_INJECT` op, and append only after the validator returns. Keep replay callers on `pio_in`.

**F8. Improvement.** Script finalization has two writers.  
Location: 02 wrapper paragraph, then “Success sets `decision_script_usage`” and “Clear it from runtime state.”  
Failure mode: the inner `Ok` path calls `finish_run`, and the wrapper calls it again and writes `0/0/0` over a real count.  
Correction: only the wrapper calls `finish_run` on `Ok` and `abort_run` on `Err` or setup failure. The inner body never clears the plan. On `Ok`, the wrapper sets `decision_script_usage` from that `finish_run` result. On `Err`, it returns the status the inner arm already built.

**F9. Improvement.** The capture fixture is specified as two different programs, and `InjectInputs` is not in the evidence.  
Location: 02 `scripted_capture_fixture.asm`, then `scripted_unary_capture_error_discards_suffix`.  
Evidence: the first paragraph is one query, one `FrameMark`, then spin with no further queries. The unary test needs a second query behind a pad gate. The packet shows `queued_inputs` (`service.rs:4703`) and SDK `PvPad::set_pad`; it does not show `InjectInputs`.  
Failure mode: the asm fixture cannot reach the second IN, or the test calls a scheduler that does not exist.  
Correction: specify one program: query 1, `FrameMark`, pad wait with initial value `0`, query 2. Streaming leaves the pad closed and expects usage `2/1/1`. After the unary capture error, queue the existing pad write at `segment_icount+1`, `Run` with an empty script, and expect exhaustion at index `0` with the slot still `Paused`. Cite the existing queue function with a file location in the same style as the other seams.
