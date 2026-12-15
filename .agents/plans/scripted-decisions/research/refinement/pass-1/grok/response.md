The plan stays **Blocked** only for **B1** (no usable guest-sdk pin). That classification, the prospective orchestrator/history/LLM consumers, and the “gates are not yet run” wording are consistent. The corrections below are fully determined; none of them is a Matt question.

## Coverage map

| # | Requirement | Plan location | Acceptance criterion |
| --- | --- | --- | --- |
| 1 | Route production injects through caller-controlled `FaultPlan` (today’s empty `LogFaultPlan`) | 00 outcome; 01 `ScriptedFaultPlan`; 02 W bus arm | 00 #1; `linux_scripted_decisions_two_scripts_diverge` |
| 2 | Per-Run script on `Run` and `RunWithFrameCapture` only; no `MachineConfig` / snapshot / DHILOG script | 01 field table | `decision_script_message_roundtrip`; `linux_scripted_decisions_frame_capture_parity` |
| 3 | Strict occurrence match; names/`iseq` diagnostic only | 01 Matching | `consumes_occurrences_not_names_or_iseq`; 00 #5 |
| 4 | Wire encoding: explicit Proceed `(0,0)` or workload kind 64–255 and 24-bit arg; reject lossy `pack` | 01 validation; `FAULT_ARG_MAX` | `validates_workload_bounds_and_explicit_proceed`; `rejects_lossy_encoding_and_oversized_script` |
| 5 | Record canonical `PIO_ANSWER`; replay from DHILOG only; bit-identical hashes | 02 replay | 00 #2; `linux_scripted_decisions_dhilog_replays_20x`; `scripted_recording_replays_without_script` |
| 6 | Keep prior inject-replay behavior; fill only the recording gap | 02 preserved tests | Existing `log_backed_replay_*`, `reseal_classifier_labels_pio_answer_mismatch`, `inject_flow_answers_via_plan_and_logs_once` |
| 7 | Exhaustion fails closed with a typed API error; slot Faulted; no placeholder commit | 01–02 codes; checked IN | 00 #3; `linux_scripted_decisions_exhausted_fails_typed`; `exhaustion_and_missing_decide_latch_first_error`; `checked_inject_rejection_commits_no_answer` |
| 8 | Unused entries reported and discarded; invalid encoding before slot mutation | 01 lifecycle; 02 cleanup | 00 #4; `reports_unused_and_resets_between_runs`; `linux_scripted_decisions_unused_and_reset`; `run_script_invalid_preserves_paused_slot` |
| 9 | Toy static guest, published path/digest, reusable doc, SDK-owned image, hypervisor pin | 03 contract, builder, docs; 05 G then T | 00 #6; SDK `decision_tree_model_matches_published_state` and `decision_tree_region_and_branches_roundtrip`; guide `docs/guides/scripted-decisions.md` |
| 10 | Same root, two scripts, different hashes and published paths | 04 setup + diverge row | `linux_scripted_decisions_two_scripts_diverge` |
| 11 | Each log replays 20× from the root with no script | 04 replay row | `linux_scripted_decisions_dhilog_replays_20x` (40 hashes) |
| 12 | Shared prefix through decision k, then identical repeat of the changed branch | 02 hash exclusion; 04 prefix and repeat rows | 00 #5; `linux_scripted_decisions_shared_prefix_before_k`; `linux_scripted_decisions_same_branch_repeats` |
| 13 | Pre-decision snapshot; no pending-question pause; plain Linux boot, not generic-launch beans | 03 start gate and BzImage helper | Root S at Ready, `completed=0`, empty script |
| 14 | Break omitted-script Proceed; no flag; migrate in-repo literals including GS-7 | 00 context; 01 compatibility | `run_script_*`; GS-7 usage assertion; `rg` of struct literals |
| 15 | lggp/2gna extension notes only; other beans out of scope | 00 non-goals; 02 last section; 05 deferred list | No new RPCs, record kinds, or launch surface |
| 16 | Cross-repo: SDK owner delivers G; hypervisor owns the pin; no control-plane proto | 03 table; 00 B1 | Pin file `ci/scripted-decisions-guest-sdk.rev` only after a real commit |
| 17 | Gates labeled anywhere / hosted CI / x86 KVM / SDK CI, and not claimed as already run | 04; 00; 05 | Commands in 04, including fmt wrapper, clippy `-D warnings`, workspace tests, ignored KVM tests |
| 18 | Clean-room artifacts | 03 `fixture.json`; 04 evidence | No host paths, identities, or physical addresses in plan, metadata, or archived evidence |

## Findings

### 1. Blocking — mid-run restore drops the script the new test requires

**Plan:** 01 “Default/restore construction is inactive”; 02 “Restore factories always create inactive fresh plans” and `checked_restored_pending_inject_uses_current_plan`; 00 “snapshot formats need no change” and script state stays out of the hash.

**Evidence:** Recording construction is a non-capturing `fn() -> LogFaultPlan` (`crates/dh-worker/src/service.rs` around 101–106 and 2590–2594). Replay already uses a capturing factory because plan state is external (`crates/dh-worker/src/replay_engine.rs` around 279–296). Device snapshots serialize channel/latch/pending only. `evtc_restore_between_inject_out_and_in_preserves_pending_query` rebuilds that serialized state through the factory.

**Failure mode:** The implementer installs `ScriptedFaultPlan::default` as the factory. The new EVTC test then sees an inactive plan and returns `DECISION_QUERY_INVALID`, or they stuff the cursor into the EVTC blob, bump the snapshot version, and break the shared-prefix hash.

**Correction:** Split the two restores in 02.

- New bus, snapshot load, and fork call the inactive constructor. The snapshot still has no script bytes.
- The live import used by `evtc_restore_between_inject_out_and_in_preserves_pending_query` must come back with the same entries, cursor, and sticky error the active run had. Change the recording factory type from `fn()` to `Box<dyn FnMut() -> ScriptedFaultPlan + Send>`, matching replay. Put entries, cursor, per-IN marker, and sticky error in one `Arc<Mutex<…>>` created in `new` and cloned by the factory. `begin_run` / `finish_run` / `abort_run` mutate that body. Import calls the factory and keeps the same `Arc`.
- Narrow the “no shared cursor” rule to: no process-global or cross-request queue. The device the actor already owns is the only locker. Replay’s factory stays a cursor reset from the log source.

### 2. Blocking — exhaustion is easy to report as the wrong code, then commit

**Plan:** 01 `decide` latches and returns a placeholder; missing `decide` is `QueryInvalid`; exhaustion does not advance. 02 maps sticky failure before `run_error_to_status`, and writes the KVM buffer only after validation.

**Evidence:** `FaultPlan::decide` is infallible and unmatched/`Proceed` never calls it (`../guest-sdk/crates/detguest-host/src/inject.rs` 46–63). `inject_answer` also returns 0 without `decide` when no OUT or channel is latched (`crates/dh-devices/src/detchannel.rs` 686–720). The service writes `data` before the anomaly check (`crates/dh-worker/src/service.rs` 2937–2955). `RunError::Boundary` becomes `DATA_LOSS` (`service.rs` 2398–2408).

**Failure mode:** On an empty script, `decide` latches `Exhausted` and does not set the decide marker. `finish_inject_in` treats “no marker” as `QueryInvalid` and the fourth query returns `DECISION_QUERY_INVALID`. Separately, `unmatched_injects` / `any_anomaly()` still turns the exit into `BoundaryError("detchannel drain anomaly")`, and the wrapper maps that to `DATA_LOSS`. A success path that only “copies the answer” can also leave stale bytes in a wider IN buffer.

**Correction:** Specify this order in 01 and 02, and lock it in `exhaustion_and_missing_decide_latch_first_error` plus `run_script_failure_has_typed_details_and_faults`:

1. `begin_inject_in`.
2. `decide` on exhaustion sets the marker, latches `Exhausted`, does not advance, and returns a placeholder only as an uncommitted candidate.
3. `finish_inject_in` returns the sticky error if one exists. Missing, duplicate, or mismatched `decide` becomes `QueryInvalid` only when no sticky error exists.
4. If a sticky script error exists, the status is `FAILED_PRECONDITION` with `DECISION_SCRIPT_EXHAUSTED` or `DECISION_QUERY_INVALID`, including when anomaly counters also moved.
5. On success, `data.fill(0)` then copy `min(4, data.len())` little-endian bytes, then the guest may run. On failure, leave the buffer untouched and do not reenter. `log_fault` stays `DATA_LOSS` and is checked before that copy.

### 3. Blocking — the live tests do not actually reach the boundary they assert

**Plan:** 04 setup (“for each recording inject PAD_SET”, stop at Ready via `next_sdk_event`) and the exhaustion, unused, prefix, and 20× rows. 03 start gate.

**Evidence:** `NextSdkEvent.stream` unset matches any kind (`proto/hypervisor.proto` 207–209). The agent breadcrumbs and emits region evidence before `emit_ready`, and it starts the unit before that (`../guest-sdk/crates/detguest-agent/src/runtime.rs` 268–277). The guest publishes the region and then waits in `poll_input(0)` with no `inject_point`. After eight frame marks it emits no further injects. `VerifyReplay` is named but the pad record is not.

**Failure mode:**

- Root capture stops on a breadcrumb, or before the region exists, so S is the wrong snapshot.
- The preamble injects `PAD_SET` on every recording, so the “zero-query” run still injects and the segmented second Run logs a second pad.
- The zero-entry case that omits the pad never queries, the empty script succeeds, and the exhaustion assertion is rewritten.
- After nine entries and eight frames the guest has no ninth inject, so “a later Run on the parked slot cannot see the suffix” passes even if the suffix stayed queued.
- Replay injects the pad again, or the sealed log has no pad, and the 20× guest sits in `poll_input`.

**Correction:** Write the harness steps in 04 as follows. `k = 4` means occurrence index 4; the shared prefix is occurrences 0..3; `frame_budget = 4`.

- Ready wait filters the existing Ready event kind used by current plain-autostart tests. An unset stream is incorrect. Assert region `decision-tree.path` layout 1, `completed = 0`, pad 0, then seal S.
- Diverge, both full-script records, and the exhaustion runs (3 entries and 0 entries): restore S, inject one nonzero pad (value 1) at the first valid future icount, then Run. The fourth or first query is `DECISION_SCRIPT_EXHAUSTED` with `index = consumed = total`.
- Zero-query unused case: restore S, do not inject the pad, stop on the Ready filter or a budget that ends before the first inject, expect `consumed = 0` and `unused = total`.
- Suffix leak: from S, pad once, `frame_budget = 4`, eight entries, expect `unused = 4` and slot Paused. Second Run on that same slot, empty script, no second pad, no restore: the next inject is `EXHAUSTED` at index 0 and has no `PIO_ANSWER`.
- Segmented prefix: first Run is the shared 4-entry script and `frame_budget = 4` after one pad. Second Run supplies only the remaining four entries and does not inject another pad.
- `VerifyReplay` gets the sealed log and root only. Assert the recording contains the original pad record. Do not pass a script or a second pad. Keep the 20× count inside the test.

KVM status, `ErrorDetail`, and Faulted are the public assertions. Sentinel buffer and “no fourth `PIO_ANSWER`” stay on the service seam `run_script_failure_has_typed_details_and_faults`.

### 4. Blocking — the path-region oracle is not closed

**Plan:** 03 field list and “FNV-1a64”; 04 “matches the pure model”.

**Evidence:** The field list sums to 132 only if `digests` is packed at offset 60. A Rust `repr(C)` struct inserts 4 bytes before `[u64; 9]` and is 136 bytes. The plan never says which digest slot a step writes, nor the FNV prime and offset. G and T are different repos and both recompute the vector.

**Failure mode:** The guest and `decision_tree_model_matches_published_state` agree with each other and disagree with the hypervisor test, or both pad to 136 and fail the 132-byte capture.

**Correction:** Put this layout in 03 and require both the SDK unit test and the hypervisor model to use it. Write bytes explicitly; do not publish a Rust struct.

| Offset | Field |
| --- | --- |
| 0 | `version` u32 = 1 |
| 4 | `capacity` u32 = 8 |
| 8 | `completed` u32 |
| 12 | `status` u32 (0 running, 1 complete, 2 invalid) |
| 16 | `packed_answers` `[u32; 8]` |
| 48 | `branches` `[u8; 8]` |
| 56 | `node` u32 |
| 60 | `digests` `[u64; 9]` |

`digests[0] = 14695981039346656037`. After step `i` (0-based), `node = 2*node + 1 + branch`, then `digests[i+1] = fnv1a64(digests[i], le(u32 step) || le(u32 packed) || le(u32 node))` with prime `1099511628211`, `hash ^= byte`, then `hash = hash.wrapping_mul(prime)`. Store `packed_answers[i]` and `branches[i]`, then set `completed = i+1`, then `frame_mark`. `status = 1` only after step 7’s stores and before that step’s frame mark. Final digest is `digests[8]`. Capture `region = "decision-tree.path"`, `layout_version = 1`, `offset = 0`, `len = 132`.

### 5. Improvement — name the frame-capture terminal message

**Plan:** 01 “terminal streaming done uses the same response”; 02 and 04 require usage and a typed stream error with no success done event.

**Evidence gap:** The embedded `FrameCaptureEvent` stops at `oneof msg` (`proto/hypervisor.proto` 398–399). Field 10 on `RunResponse` covers unary `Run` only if the stream’s done arm embeds that message.

**Failure mode:** Usage and the terminal script error land on `RunResponse` only, and `linux_scripted_decisions_frame_capture_parity` cannot see them on the stream.

**Correction:** In 01, cite the done variant’s message. If it is `RunResponse`, field 10 is enough. If it is another message, add the usage field and the same `ErrorDetail` there, and state that a script failure ends the stream on that error with no done success event.
