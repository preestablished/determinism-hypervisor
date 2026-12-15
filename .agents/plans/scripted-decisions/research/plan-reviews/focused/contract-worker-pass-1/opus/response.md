# Focused confirmation: scripted-decisions plan, split 1 (01 + 02)

## Requirement coverage map

| Request requirement | Where addressed | Status |
| --- | --- | --- |
| Per-Run scripts through existing FaultPlan; production stops using empty LogFaultPlan | 01 API/ownership; 02 W (RuntimeDetChannel → ScriptedFaultPlan) | Covered |
| Entry location | 01: `RunRequest.decision_script=9`, `RunWithFrameCaptureRequest.decision_script=5`; not in MachineConfig, snapshot or DHILOG | Covered |
| Matching rule | 01: strict occurrence sequence; names and iseq are diagnostic only | Covered |
| Encoding: kinds 64–255, 24-bit arg | 01 validation, SDK `FaultDecision`/`FAULT_ARG_MAX`, no lossy `pack` before validation | Covered |
| Reuse DHILOG replay; replay uses the log only | 02 "Replay stays log-owned" plus the strict INJECT replay checks | Covered |
| Bit-identical hashes on replay; 20× per log | 02 strict end-counter/hash rules; the 40-call evidence is in the companion | Covered (one evidence gap, F5) |
| Fail closed with typed error; no guest-visible default | 01 error table; 02 D checked commit; W steps 1–5 | Covered (gaps F2, F3) |
| Report unused entries at run end | 01 `DecisionScriptUsage`; 02 lifecycle matrix | Covered |
| Instruction-count timing, independent of wall clock | 02 per-answer `(icount, rip, value)` replay check; no wall time used | Covered |
| Shared prefix before decision k; split continuation | 01 seal at each Run stop; companion covers 3+5 and k4 per-base replay | Covered |
| Tiny SDK guest, both repos, how tests get the artifact | Companion (G, pin, builder) | Covered by companion |
| Explain 2gna's use of the decision record without implementing it | 02 replay section and scope clarifications | Covered |
| Exact affected surfaces; no feature flag; breaks allowed | 01 compatibility section (proto/API only; DHILOG/EVTC/snapshot unchanged) | Covered |
| Gate locations (anywhere / CI host / x86 KVM) | 01/02 per-test notes; full map in 04 (companion) | Covered (F6 has one unplaced test) |
| Planning only; Ready ≠ delivered | Overview "Dependency ownership" | Covered |

**External unknowns** (correctly not treated as missing work):
- Whether the self-hosted `kvm-intel` runner is available.
- When the SDK owner reviews and merges G.

Both are outside this session's control. The plan already says to stop T and mark execution Blocked if either fails.

## Findings

**F1: improvement.** `01` "Matching and lifecycle", the `DecisionScriptError` bullet and the signature block.
- **Gap:** The text gives `DecisionScriptError` only exhausted and query-invalid variants. But `validate(...) -> Result<_, DecisionScriptError>` must report INVALID (with an index) and TOO_LONG. The worker must also report NO_DETCHANNEL, and `error_to_status` must pick INVALID_ARGUMENT for some reasons and FAILED_PRECONDITION for others.
- **Failure mode:** The implementer adds a second, ad-hoc error type for validation or for the missing-channel case. That case's status then gets built outside the pure table test, and the codes drift.
- **Correction:** List all five variants:
  - `Invalid { index, total }`
  - `TooLong { total }`
  - `NoDetchannel { total }`
  - `Exhausted { context, … }`
  - `QueryInvalid { context, … }`

  Add a public `DecisionScriptError::no_detchannel(total)` constructor. Require `decision_error_status_table_roundtrips` to cover every variant through `error_to_status`.

**F2: improvement.** `01` description of `finish_inject_in`; `02` W step 3.
- **Gap:** Step 3 assumes any `CheckedPioError::Plan(e)` is "already sticky". But 01 only says that `decide` latches on exhaustion. `finish_inject_in` *returns* errors for a missing or duplicate decide and for a wrong candidate value, but the plan never says it latches them. These errors come from the no-OUT, no-channel and unmatched paths.
- **Failure mode:** `take_failure()` returns `None` in the Err arm. `run_error_to_status` then maps the BoundaryError to DATA_LOSS, which breaks "script errors never become DATA_LOSS". The device-level fallback test cannot catch this.
- **Correction:**
  - State that `finish_inject_in` latches every error it returns, unless a sticky error already exists.
  - Rename or extend the C test to `finish_errors_are_sticky_and_first_wins`.
  - Add a W hosted-x86 rail case `inject_in_without_out_maps_query_invalid_not_data_loss`, using `scripted_service_test_rail` (IN with no prior OUT).

**F3: improvement.** `02` W steps 4–5, against existing `service.rs:2945-2954`.
- **Evidence:** Today `data` is written first, and `metrics.any_anomaly()` is checked afterwards and may return Err.
- **Gap:** The plan says "every failure leaves all IO bytes untouched and accepted cursor unchanged", but it does not move the anomaly check.
- **Failure mode:** An anomaly after `commit_inject_in` and the IO write produces a failed run with bytes written and a counted entry. The plan's own invariant and the sentinel test then disagree.
- **Correction:** On the PORT_INJECT branch, use this order: checked call → `log_fault` check → `any_anomaly` check → `commit_inject_in` → write 4 bytes. Add an anomaly case to the sentinel test, or explicitly argue that this path cannot raise one.

**F4: improvement.** `02` "Exact replay verification", step 2.
- **Evidence:** `replay_engine.rs:2102-2118` and `:641-654`. Recorded-hash substitution exists because Linux may regenerate terminal detchannel output and then halt before a BudgetReached seal.
- **Gap:** The plan makes substitution ineligible for INJECT logs. It does not require the acceptance recordings to avoid that tail, and the companion summary does not fix the A/B stop reason. The toy boots on plain Linux and goes idle after choice 8.
- **Failure mode:** A budget-stopped A/B recording diverges on replay because of the existing Linux idle/HLT quirk rather than any decision. The implementer then "fixes" this by re-allowing substitution.
- **Correction:**
  - Add one sentence: acceptance recordings stop on the 8th FrameMark matching event or frame target, so `tail == None` and the counter is at the end, not on a budget that runs into idle.
  - Any `tail = GuestHalted` mismatch on an INJECT log is a Blocked gate failure. Substitution must not be re-enabled to pass it.

**F5: improvement.** `02` "All 40 public acceptance VerifyReplay calls…" and "Each returned live end counter/hash is recorded in evidence". This also bears on acceptance item 2 in the overview.
- **Gap:** The plan sets `ReplayOutcome.end_icount` from the physical counter but never names the public VerifyReplay/VerifyDone field that carries the counter to the caller. No supplied source shows such a field.
- **Failure mode:** The evidence JSON records `header.end_icount` taken from the parsed log and calls it the live physical counter.
- **Correction:** Name the exact VerifyDone fields for live hash and icount. If no icount field exists, either add one to VerifyDone (proto breaks are allowed; list it in 01's affected surfaces) or say the in-engine equality check is the proof and evidence records only the live hash plus pass/fail.

**F6: improvement.** `01` "Consumption is at the IN", test `checked_pending_out_new_run_uses_entry_zero`.
- **Gap:** The test sits in package C, whose tests are pure and run on any architecture. But it needs a detchannel device plus `ScriptedFaultPlan` across two Run lifecycles. dh-devices cannot depend on worker, and C has no device.
- **Failure mode:** The test is either dropped, or written as a pure plan test that never exercises the OUT/IN device path.
- **Correction:**
  - Move the test to the W list as a service-test on `scripted_service_test_rail`: OUT → `finish_run` → `begin_run(new)` → IN, asserting entry 0 of the new script is consumed.
  - Mark it hosted x86, no KVM.
  - Add it to 04's command map.

**F7: improvement (small consistency).** `02` D signature and the D test list.
- **Gap 1:** `pio_in_checked` takes a `port` argument, yet only the inject path is defined.
- **Gap 2:** The test `checked_restored_pending_inject_uses_current_plan` says "freshly installed post-restore Run script". dh-devices cannot use the worker's Run script.
- **Failure mode:** A caller passes a non-INJECT port and gets undefined behavior. The test also reads as requiring a worker dependency.
- **Corrections:**
  - Either drop the `port` parameter, or return `CheckedPioError::InvalidAnswerTrace` for `port != PORT_INJECT`.
  - Reword the test as "a fresh test-local plan installed after restore". The worker-level equivalent is F6.

**Confirmed with no finding:**
- Error table and status mapping:
  - The raw-prost Status/ErrorDetail convention is the existing one.
  - The `0x40` packing arithmetic is correct.
- Lifecycle:
  - Streaming terminal ownership (`:5585-5591`) is handled.
  - Fork requires the parent at segment base (`:4697`).
  - The log resets at each snapshot (`:5107-5109`).
- Dependencies and constraints:
  - Order is C → D → W, then G, then the merged-SDK pin, then T.
  - Dependency moves are lint-safe on ARM.
  - The 65,536-entry bound is enforced before `pack`.
  - The CLI exclusion is explicit.
  - Ready is not claimed as delivery.
