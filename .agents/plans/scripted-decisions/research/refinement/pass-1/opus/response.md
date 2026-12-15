# Review: scripted-decisions plan (snapshot at hypervisor 39f9b1a, guest-sdk e76ced7)

**Verdict.** The selected architecture holds up and needs no replacement:
- the checked device commit,
- the actor-owned `ScriptedFaultPlan`,
- strict occurrence order,
- log-only replay,
- the SDK-built fixture.

Status stays **Blocked** on the intentional B1 (no delivered SDK fixture pin).

There are four local blocking findings. Each is a document correction, not an external dependency. Three would make acceptance #3 ("exhausted fails with a typed error") impossible as written. The fourth leaves an ambiguous cross-repo contract. That one must be fixed before SD-SDK-01 is handed to the guest-sdk owner.

Blocking means one of two things here. Either the agent would build the wrong behavior, or a required acceptance criterion could not be implemented or verified without inventing a contract. Everything else is an improvement.

## Coverage map

| # | Explicit requirement | Plan location | Acceptance criterion (proposed, not run) | Status |
|---|---|---|---|---|
| R1 | Per-Run script accepted by API and wired into the existing FaultPlan path | 01 API table; 02 W | `decision_script_message_roundtrip`; `run_script_*` service tests; `linux_scripted_decisions_two_scripts_diverge` | Partial (K1, I1) |
| R2 | Decide where the script enters | 01 (`RunRequest=9`, `RunWithFrameCaptureRequest=5`; not MachineConfig/DHSNAP) | proto roundtrip | Covered |
| R3 | Matching rule, simplest deterministic, justified | 01 Matching (strict occurrence) | `consumes_occurrences_not_names_or_iseq` | Covered |
| R4 | Encoding: kinds 64–255 plus u24 arg, SDK contract | 01 validation; SDK `FAULT_ARG_MAX`/`pack` evidence | `validates_workload_bounds_and_explicit_proceed`, `rejects_lossy_encoding_and_oversized_script` | Covered (I3 for enum names) |
| R5 | Recorded in DHILOG; replay uses the log, not the script; bit-identical | 02 Replay; 04 | `scripted_recording_replays_without_script`, `linux_scripted_decisions_dhilog_replays_20x` | Partial (I6, I10) |
| R6 | Fill only the recording gap | 02 (no new record kind or version) | `unused_script_suffix_does_not_change_log_or_hash_input`; existing replay tests preserved | Covered |
| R7 | Exhausted script fails closed with a typed API error | 01, 02 W steps 1–5 | `checked_inject_rejection_commits_no_answer`, `run_script_failure_has_typed_details_and_faults`, `linux_scripted_decisions_exhausted_fails_typed` | **Partial (K1, K2, K3)** |
| R8 | Leftover entries: decide and justify | 01 (reported, discarded) | `reports_unused_and_resets_between_runs`, `linux_scripted_decisions_unused_and_reset` | Partial (I4) |
| R9 | Toy guest: N points, real branches, SDK-published path state | 03 Guest contract | SDK `decision_tree_model_matches_published_state`, `decision_tree_region_and_branches_roundtrip` | **Partial (K4)** |
| R10 | Where the guest lives and how this repo obtains it | 03 production/consumption; pin file | `ci/prepare-scripted-decisions.sh` checks | Blocked by B1; partial (I8) |
| R11 | Toy documented for reuse | 03 docs; 05 definition of done | Doc presence and walkthrough (no executable test) | Covered |
| R12 | State the minimal launch path | 03, 04 setup (plain BzImage, no M9 helpers) | Root creation in the 04 helper | Covered |
| R13 | Acceptance: two scripts give different hashes | 04 | `..._two_scripts_diverge` | Covered |
| R14 | Acceptance: 20x replay per log | 04; 05 | `..._dhilog_replays_20x` | Partial (I6, I7) |
| R15 | Decisions logged at deterministic, icount-based points | 02 Replay | `..._same_branch_repeats` | Covered |
| R16 | Shared prefix exact up to decision k (if cheap) | 04 | `..._shared_prefix_before_k` | Covered |
| R17 | Non-goals referenced; shape extensible for lggp; note 2gna | 00; 02 | None (design statement) | Partial (I9) |
| R18 | Breaking changes stated plainly | 00; 01 Compatibility | Struct-literal migration plus GS-7 | Partial (I5) |
| R19 | Cross-repo pieces per policy | 00 B1; 03 table | Unblock evidence list | Covered (B1 intentional) |
| R20 | Every gate with its run location | 04 | Gate blocks | Partial (I6) |
| R21 | Clean-room | 04 Evidence | None | Covered |
| R22 | Planning only; no beans, commits or source edits | 00; 05 | None | Covered |
| R23 | Executable package by package without questions | 05 | Stop/go list | Partial (findings below) |
| R24 | Final report: status, seat statuses incl. refinement | 00 provenance | None | Partial (I11) |

## Findings

### Blocking

**K1 — Typed failure mapping is placed where it cannot run** (02 W, "Map it in the wrapper … before run_error_to_status")
- **Evidence:** In `service.rs:4053-4056`, the existing body's `Err` arm already sets `Faulted`, calls `mark_faulted`, and returns `Err(run_error_to_status(e))`. That mapper turns `Boundary` errors into `DATA_LOSS` (`service.rs:2405`). So an outer wrapper only ever receives an already-mapped `Status`.
- **Failure mode:** The agent builds the wrapper as described. Exhaustion surfaces as `DATA_LOSS`, which the API reserves for paging a human (proto:461). Acceptance #3 fails, or the agent improvises a fix by matching on strings.
- **Correction:** State the seam explicitly.
  - `drive_recorded_run_inner` returns `Result<Outcome, RunError>`.
  - It still recovers bus and log, sets `RuntimeThreadState::Faulted`, and calls `mark_faulted` on `Err`.
  - It does **not** call `run_error_to_status`.
  - The wrapper then applies this precedence:
    1. If the plan's sticky `DecisionScriptError` is set, map it to `FAILED_PRECONDITION` with `DECISION_SCRIPT_*`.
    2. Otherwise, call `run_error_to_status`.
  - The wrapper then clears the plan and builds usage on `Ok`.
- **Test:** Add an assertion to `run_script_failure_has_typed_details_and_faults` that the code is never `DATA_LOSS` when a sticky error exists. This must hold even when `metrics.any_anomaly()` is also true (an unmatched query bumps `unmatched_injects`).

**K2 — "Existing tonic Status details/ErrorDetail convention" is unevidenced** (02 W; 01 `ErrorDetail.decision_script_failure=4`)
- **Evidence gap:** The only status constructors in the packet attach no details (`Status::failed_precondition(e.to_string())`, `Status::data_loss(...)`). `ErrorDetail` is defined (proto:465), but nothing shows how it is attached today.
- **Failure mode:** The agent invents one of three encodings: raw prost bytes, a `google.rpc.Status` with `Any`, or string codes. Tests and clients may disagree, or "typed" quietly degrades to parsing message text.
- **Correction:** Pin the encoding.
  - First search for existing uses: `rg -n 'with_details|ErrorDetail' crates`.
  - If a helper exists, reuse it and name it in the plan.
  - Otherwise, specify `Status::with_details(code, msg, Bytes::from(ErrorDetail{..}.encode_to_vec()))`, plus a new `dh_proto::decode_error_detail(&Status) -> Option<ErrorDetail>`.
  - Use that decoder in every typed-error test and document it in API.md and the guide.
  - Also cover the `INVALID_ARGUMENT`/`DECISION_SCRIPT_INVALID` path: same encoding, with `entry_index` populated.

**K3 — The exhaustion acceptance test asserts internals from an integration target** (04 `linux_scripted_decisions_exhausted_fails_typed`)
- **Evidence:** The test sits in `crates/dh-worker/tests/scripted_decisions.rs`. That is an integration test, so it only sees the public API. Yet it must prove "no fourth PIO_ANSWER" and "no further KVM_RUN" through "service test seams". The plan also says a faulted slot's log is never sealed or advertised and its memory cannot be read.
- **Failure mode:** The test cannot be written as specified. The agent either drops the assertions or adds production surface to expose internals.
- **Correction:** Split the assertion across three layers.
  1. **Device layer** (exists in D): `checked_inject_rejection_commits_no_answer` proves no `PIO_ANSWER`.
  2. **New x86 lib test** `service::tests::checked_inject_exhaustion_leaves_io_buffer_untouched`: build a `VcpuExit::IoIn(PORT_INJECT, &mut [0xAA; 4])`, drive `service_exit_with_detchannel` with a 3-entry plan after three accepted queries, and assert `Err`, the sentinel bytes unchanged, and the typed sticky error. Note that KVM is only needed if constructing the rail requires it; state which.
  3. **Live test**: keep only the API-visible checks — code, `ErrorDetail` fields (index=3, consumed=3, total=3, query/icount context), slot `Faulted`, no success response, and RPCs on the slot rejected until Destroy/Restore. Include the zero-entry case.

**K4 — The cross-repo digest contract is ambiguous** (03 Guest contract; must be fixed before SD-SDK-01 is sent)
- **Evidence:** "applying FNV-1a64 to the prior digest and the concatenated … bytes" reads two ways:
  - seed the FNV state with the prior digest, or
  - hash the prior digest's bytes starting from the offset basis.
- **Failure mode:** Each repo builds an "independent" model (SDK pure test, hypervisor T). The two can disagree. T then fails, and fixing it needs a cross-repo question.
- **Correction:**
  - Specify the algorithm: `state = digests[i]`; then for each byte `b` of `step_u32_le ‖ packed_answer_u32_le ‖ node_u32_le`, do `state ^= b; state = state.wrapping_mul(0x0000_0100_0000_01B3)`. Set `digests[i+1] = state`. `digests[0] = 0xcbf2_9ce4_8422_2325`.
  - Add an explicit offset table:

    | Field | Offset |
    |---|---|
    | version | 0 |
    | capacity | 4 |
    | completed | 8 |
    | status | 12 |
    | packed_answers | 16 |
    | branches | 48 |
    | node | 56 |
    | digests | 60 (unaligned; byte-serialized only) |
    | length | 132 |

  - Add two golden vectors to the contract: the final digest for script A, and for script B with k=4. Both repos test against those literals.

### Improvements

**I1 — RunWithFrameCapture terminal emission ownership** (02 W)
- **Evidence gap:** The packet does not show where the stream's `done` event is sent relative to `drive_recorded_run`.
- **Failure mode:** If the body sends `done` itself, the wrapper cannot attach usage or suppress `done` on a script failure.
- **Correction:** Require that the stream's terminal item (`done` with `RunResponse`, or `Err(Status)`) is emitted only from the wrapper's result. Assert in `frame_capture_script_error_is_terminal` that no `done` precedes the error.

**I2 — The "ungated" module may not compile on ARM** (01 `scripted_decisions.rs`)
- **Evidence gap:** `detguest_host` is visibly used only in x86-gated code (`service.rs:101`). The `dh-worker` Cargo.toml dependency gating is not in the packet.
- **Failure mode:** If `detguest-host`/`detguest-wire` are `[target.'cfg(target_arch="x86_64")'.dependencies]`, the ARM `cargo test --workspace` lane fails to compile.
- **Correction:** Package C's first step is to check that gating. If target-gated, move both crates to normal dependencies. They are host-pure, and the plan already requires these tests on both architectures.

**I3 — Unpinned contract and test constants** (01, 04)
- **Failure mode:** The agent picks arbitrary values, and the docs, guide and SDK doc drift apart.
- **Correction:** Pin each value in the plan:

  | Item | Value |
  |---|---|
  | Enum values | `DECISION_SCRIPT_FAILURE_REASON_UNSPECIFIED=0`, `_EXHAUSTED=1`, `_QUERY_INVALID=2` |
  | Start gate | `PAD_SET` value 1 on pad 0 |
  | Start icount | S's cumulative icount plus the smallest lead `InjectInput` accepts (name the existing constant or RPC); identical across all recordings |
  | `hard_icount_cap` | A literal, e.g. 2×10⁹ |
  | Frame-capture parity budget | `icount_budget = A_run.icount − start icount` taken from the recorded `frame_budget=8` run of A |

**I4 — The leftover-suffix check is vacuous after completion** (04 `linux_scripted_decisions_unused_and_reset`)
- **Evidence:** After eight decisions the guest spins with no further queries. A later empty Run never queries, so it cannot reveal a leaked suffix.
- **Correction:** Add a mid-path case. Run with `frame_budget=4` and 5 entries; expect total=5, consumed=4, unused=1. Then run an empty-list Run on the same parked runtime; it must fail `EXHAUSTED` at index 0 on the fifth query. Keep the restore-from-S variant and the zero-query variant.

**I5 — GS-7 migration is unverified** (01 Compatibility)
- **Evidence gap:** The test file isn't named, its query count within its budget is unknown, and it is unclear whether it asserts specific answer values.
- **Failure mode:** A 1,024-entry script exhausts, or alternating args break existing assertions.
- **Correction:**
  - Name the file and test.
  - Derive the entry count from GS-7's bounded budget, falling back to the 65,536 maximum.
  - Assert `consumed < total` and that usage matches observed queries.
  - Choose values to satisfy GS-7's existing expectations, inspected rather than assumed.
  - Add a stop condition if GS-7's query count is unbounded.

**I6 — Live gate commands can mis-resolve or pass silently** (04 x86 KVM block)
- **Evidence:** Cargo runs integration tests with the package directory as cwd, so `DH_SCRIPTED_FIXTURE_DIR=target/...` resolves under `crates/dh-worker/`. Also, `--exact` matches zero tests if the functions sit inside a cfg'd `mod`, and cargo then reports success.
- **Correction:**
  - Pass `"$PWD/target/scripted-decisions-fixture"`, or have the test resolve relative to `CARGO_MANIFEST_DIR/../..`.
  - Require a file-level `#![cfg(target_arch = "x86_64")]` with top-level test functions.
  - Pipe both commands through a check that fails unless the summary shows the expected passed count: 7 for the full target, 1 for the focused run.
  - Reuse CI's existing metadata-scoped fmt step verbatim rather than a new Python wrapper.
  - Reuse the existing `DH_M7_ACCEPT_SLOT_CORES` variable and helper instead of introducing `DH_SCRIPTED_SLOT_CORE`, which would need new runner provisioning.

**I7 — The handoff makes the required 20x gate optional** (05 "if separately requested")
- **Evidence:** The operator's handoff lists "the 20x replay check" as a gate. 04 calls the focused command the acceptance invocation.
- **Correction:** 05 must require the focused 20x command exactly once in the implementation session's acceptance evidence, with its 40 printed comparisons archived.

**I8 — Pin semantics and lane consistency** (03 consumption; 00 B1)
- **Failure mode:** Two problems.
  - Hosted lanes build against a floating SDK HEAD while the KVM lane uses the pin, so the two can diverge in `detguest-host`/`detguest-wire`.
  - A pinned commit later force-pushed away loses provenance.
- **Correction:**
  - "Hosted dependency builds may use the same pin" becomes **must**, across all hypervisor CI lanes.
  - `prepare-scripted-decisions.sh` also checks that the pin is reachable from guest-sdk's default branch or an immutable tag (`git merge-base --is-ancestor`).
  - B1's unblock evidence is clarified to mean: SDK commit plus its CI run with a successful builder. The SDK's artifact digests are provenance only. The hypervisor verifies source revision, a clean tree, and that `fixture.json` matches the artifacts it built itself.

**I9 — The lggp extensibility claim is overstated** (02 last section)
- **Evidence:** The checked path consumes the pending query and latch on failure (`inject_iseq.take()`, `take_pending_inject`). Failure is a slot fault taken mid-PIO-exit.
- **Failure mode:** lggp's implementer assumes "supply a single answer into the same boundary" works unchanged. It actually needs both of the following:
  - consume-on-accept, which may require an SDK peek API;
  - a policy for pausing or snapshotting at an unanswered IN exit.
- **Correction:** Replace the sentence with an explicit extension note covering both requirements. Optionally, structure D's staging so that latch and pending removal happen on accept only where that needs no SDK change. Either way, do not build it.

**I10 — Replay and log-extraction APIs are unevidenced** (04 setup and 20x test)
- **Evidence gap:** The packet does not show `VerifyReplay`'s request or response, or how a sealed segment's DHILOG is fetched from snapshot-store.
- **Correction:** Name the exact RPC and field paths the test uses: the root reference, the log reference, and the completion hash field. If `VerifyReplay` compares hashes internally and returns only pass or fail, say that, and have the test also read the snapshot hash for its own comparison. Add a stop condition if no public path exists.

**I11 — Stale provenance and IN dispatch scope** (00 provenance; 02 W step 1)
- **Provenance:** 00 still says refinement is "pending". The final delivery must replace this with seat statuses and the refinement packet hash, or the implementer reads stale metadata.
- **Dispatch scope:** `service.rs:2937` has one `IoIn` branch covering the whole detcall range. Calling `begin_inject_in` or `pio_in_checked` for IDENT/INIT ports would latch `QueryInvalid` and break every boot.
- **Correction:** State `if port == PORT_INJECT { checked path } else { existing pio_in }`. Add a service test that boots past `CHANNEL_INIT` with an empty script.

## Blocking classification consistency

- **B1** (missing delivered SDK pin) is the only external blocker. It gates Ready and package T. C, D and W stay executable now.
- **K1–K3** are local corrections to 01, 02 and 04. They do not change status, but must be fixed before handoff.
- **K4** must be fixed in 03 before SD-SDK-01 goes to the guest-sdk owner.
- No finding needs a product decision from Matt. With these corrections applied, the plan stays Blocked only on SD-SDK-01's delivered commit.
