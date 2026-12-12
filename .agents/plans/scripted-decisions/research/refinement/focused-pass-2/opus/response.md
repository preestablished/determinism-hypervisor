# Focused verification: scripted-decisions (corrected selected design)

## Coverage map

| Requirement | Plan location | Status |
|---|---|---|
| (1) Old `pio_in` preserved; only the new checked path stages answers | 02 §D | Covered. Non-INJECT ports and replay keep the direct path. All four answer paths (normal pending, EVTC-restored pending, no OUT/channel, unmatched) are routed through the checked helper. |
| (2) Sticky typed error is read in the inner `Err` arm before the generic mapper; the outer wrapper clears state | 02 §W, steps 3–5, and following paragraph | Covered. It matches the bus being returned before the `run_result` match and the `boundary.rs:157` `on_exit(exit)?` propagation. Script errors cannot reach `run_error_to_status`'s DATA_LOSS arm. |
| (3) Raw-prost `ErrorDetail` in `Status::with_details` | 02 worker tests, matrix | Covered for the encoding convention. Enum values are missing; see F1. |
| (4) Unrelated setup, capture and cancel lifecycle preserved | 02 lifecycle matrix, streaming paragraph (`service.rs:5585–5599`) | Covered. A decision failure produces `Err` and no `Done`. |
| (5) ARM SDK dependencies moved out of the x86 target gate | 01 "First move…" | Covered against `Cargo.toml:24–26`. There is a visibility side-condition; see F3. |
| (6) Public faulted-API tests split from x86 synthetic IO and device-log tests | 04 exhaustion row; 02 sentinel/log-failure tests; D device tests | Covered. The public target asserts only API-visible state. Untouched IO, zero rejected PIO_ANSWER records and no re-entry are each proven at their own layer. |
| (7) Ready root, start signal at segment icount 1 exactly once, no pad for zero-query, no reinjection on replay | 04 setup and start-signal sections | Coherent with `service.rs:4639` (segment_icount=0) and `:2136` (strictly greater). Segmented second Runs add no pad. The sealed log carries the single PAD_SET. |
| (8) Mid-path unused/reset; full-script unused-suffix prefix hash | 04 `unused_and_reset`, `shared_prefix_before_k` | Covered. The same-runtime empty follow-up detects retention. Equal two-Run segmentation with differing unused suffixes gives a direct hash comparison. |
| (9) 132-byte layout, seeded FNV, golden vectors | 03 guest contract | Consistent. Layout is 16 + 32 + 8 + 4 + 72 = 132 bytes. Node arithmetic gives 255 (A), and 15 → 32 → 65 → 131 → 263 (B). Packed answer is 64 + (1<<8) = 320. Unaligned digests are handled by explicit byte decoding. |
| (10) Output-owned image workspace | 03 production paragraph | Covered, with concurrency and isolation tests. |
| (11) Exact SDK pin on all lanes; test-presence, cwd and core validation | 03 consumption; 04 test target and KVM block | Covered. `--ignored --list` checks the seven names before execution, the fixture path is resolved from the workspace root, and the `DH_M7_ACCEPT_SLOT_CORES` pattern is reused. |
| Strict occurrence matching | 01 matching | Coherent. iseq and names are diagnostic only. A non-decided IN fails closed as QueryInvalid. |
| Explicit 20x per log | 04 replay row and focused command | Coherent. 2 logs × 20 VerifyReplay calls with fresh runtimes and no script. No count override. The unfiltered CI target always includes the test. |
| No-script replay | 02 "Replay stays log-owned" | Coherent. There is a separate `ReplayDetChannel`, and script/usage state stays out of EVTC and hash input. |
| Restore and fork | 02 W | Consistent with the stated source facts. Restore factories are inactive, there is no live restore in `drive_recorded_run`, and the device regression begins a NEW script after restore. No shared cursor is introduced. |
| Clean-room source-built fixture and cross-repo order | 03, 05 | Coherent. Order is SDK owner accepts → G delivers a commit and evidence → pin → T. C/D/W proceed independently. Fixture metadata has no binaries, paths or identity. |
| **B1: missing SDK fixture pin** | 00, 03, 05 | **Intentional external blocker, still blocking Ready and T.** This is not a local defect, and panel agreement cannot clear it. |

## Remaining local findings

**F1. P2. 01 API table, with dependent rows in 02 and 04.**
- **Evidence:** `slot_error_to_status` (`service.rs:1122–1126`) fills `ErrorDetail.code` via `slot_error_code(&e).into()`. That is the pattern of a prost enum converted into the `i32` field.
- **Gap:** The plan requires four stable codes: `DECISION_SCRIPT_INVALID`, `DECISION_SCRIPT_EXHAUSTED`, `DECISION_QUERY_INVALID` and `DECISION_SCRIPT_NO_DETCHANNEL`. The tests in 02 and 04 assert them. But 01's proto change list, which is the authoritative inventory of new symbols, never adds them to the error-code enum.
- **Failure mode:** If `code` is that enum, the tests cannot compile as written. The implementer would also have to guess numbering inside a shared, documented enum.
- **Smallest correction:**
  - Add a row to the 01 table: extend the existing `ErrorDetail.code` enum with these four values, appended after the current maximum tag.
  - Include them in the `decision_script_message_roundtrip` test and in the API.md update.

**F2. P3. 01 interface list against 02 §W step 3.**
- **Gap:** Step 3 says to "promote" a `CheckedPioError::InvalidAnswerTrace` into the plan's sticky QueryInvalid error. None of the five listed `ScriptedFaultPlan` interfaces can set the sticky error from outside: `begin_run`, `begin_inject_in`, `finish_inject_in`, `finish_run`, `abort_run`.
- **Why it matters:** This trace-rejection case is raised by the device, not by `decide`, and the validator may not have run.
- **Failure mode:** The implementer either invents a setter or the trace error reaches the inner `Err` arm with no sticky failure set. It would then fall through to `run_error_to_status`, returning DATA_LOSS for a query-protocol failure. That violates the "script errors never become DATA_LOSS" rule.
- **Smallest correction:**
  - Add a proposed `latch_query_invalid(context)` to the 01 interface list. It records QueryInvalid only if no failure is latched yet.
  - Have step 3 call it for `InvalidAnswerTrace`.
  - Assert this case in `run_script_failure_has_typed_details_and_faults` or the sentinel test.

**F3. P3. 01 module declaration, against the 04 ARM clippy gate.**
- **Gap:** The new ungated `scripted_decisions` module is driven only by the x86-gated `service.rs`. On the hosted ARM lane, `cargo clippy --workspace --all-targets -- -D warnings` also compiles the non-test lib.
- **Failure mode:** If the module is private or its items are `pub(crate)`, the lifecycle methods are dead code on ARM. They would fail the gate as `dead_code` errors.
- **Smallest correction:** Specify `pub mod scripted_decisions;` with `pub` items in 01. Do not use a crate-private declaration or `#[allow(dead_code)]`. This keeps the pure tests ungated as intended.

## Confirmed coherent, no change needed

- **Typed fail-closed flow.**
  1. The plan rejects before IO completion.
  2. `BoundaryError` propagates via `on_exit(exit)?`.
  3. The bus is restored.
  4. The sticky error is checked in the inner `Err` arm and mapped to FAILED_PRECONDITION.
  5. The slot is marked Faulted.
  6. The wrapper clears the script.

  This needs only F2 to cover the trace-rejection case.
- **The streaming capture test** uses an empty script, so the first IN fails before the framebuffer requirement at the first frame. This is consistent with the stated frame-sink behavior.
- **gs7 adaptation.** The alternating packed values 64 and 320 are distinct and non-Proceed, and a 65,536-entry request is well within transport limits.

No other unresolved local material findings. B1 remains the sole intentional external blocker. F1–F3 are local corrections that preserve the selected ownership, interfaces and architecture.
