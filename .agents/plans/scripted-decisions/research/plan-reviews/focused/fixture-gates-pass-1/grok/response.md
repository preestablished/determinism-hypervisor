The selected design holds. Finite per-Run scripts stay on the existing `FaultPlan`, replay stays log-only, exhaustion stays fail-closed, and the shared guest stays a tiny SDK fixture. Package G is future SDK work on `feat/decision-tree-fixture`, merged before the hypervisor pin and T. That matches the operator request. Ready here means the plan is complete, not that G, the pin, or any KVM gate has been delivered.

Node arithmetic in 03 checks out: all-zero branches end at 255; branch 1 only at zero-based k=4 ends at 263. The region layout is 132 bytes (60-byte head, then nine `u64` digests at the serialized digest position). Kind 64 / arg 0 and arg 1 pack as `0x40` and `0x140` (kind in the low 8 bits, arg in the high 24).

## Requirement coverage

| Requirement | Where | Status |
| --- | --- | --- |
| Per-Run script through existing `FaultPlan`; strict sequence; kinds 64–255 and 24-bit arg | Overview plus companion contract; 03 uses `0x40`/`0x140` and `TableFaultPlan` only as the SDK harness | Covered |
| Canonical DHILOG, log-only replay, bit-identical hashes, 20 replays per log | 04 `linux_scripted_decisions_dhilog_replays_20x`; companion exact-END / no header substitution | Specified; archived proof is circular (F4) |
| Fail-closed exhaustion, typed API error, no guest-visible Proceed | 04 `exhausted_fails_typed`, mid-run empty script, fork-starts-empty; companion commit-before-IO | Unary path covered; stream test can pass on the wrong error (F2) |
| Unused entries counted and dropped; no leak across Run, restore, or fork | 04 `unused_and_reset` and `fork_starts_empty` | Covered; split-log assertions need a tighter referent (F5) |
| Same root plus two scripts: different final hashes and published paths | 04 `two_scripts_diverge`; models locked to node 255 / `0x5b448a795c2972af` and node 263 / `0xede6d494287538d6` | Covered if the recording Run stays on `ReadGuestMemory` (F1) |
| Shared prefix before decision k, equal Run boundaries | 04 `shared_prefix_before_k`; cutoff is the seq of the fifth `PORT_INJECT` answer | Covered; equality at the k=4 stop should be stated as equality (F5) |
| Icount / virtual time, not wall clock | 03 spin with no sleep; clock 1/1; prefix records byte-identical including icount | Recording-side proof covered; replay-side tuple proof is not what today’s comparator returns (F4) |
| Tiny reusable 8-point guest, SDK-owned, pinned artifact, reuse docs, no game data, no new launch API | 03 builder, `guest-sdk-fixture` pin, `docs/workloads/decision-tree.md`, `docs/guides/scripted-decisions.md`; 04 plain `BzImage` boot | Covered as work package G, not as an existing fixture. Golden-vector tests are not presence-checked (F6) |
| Fork-at-k remains possible later; answer-later stays out | 04 sealed continuation plus `fork_starts_empty` | Covered |
| 2gna uses the existing ordered answer record; other beans are references only | Overview | Covered |
| No flag; surfaces that break are stated | Overview: omitted-script silent Proceed and Rust proto literals; DHILOG/EVTC/snapshot unchanged | Covered |
| Gate places and commands: anywhere, hosted x86/ARM, x86 KVM, 20× | 04 command blocks; 05 order C → D → W, G in parallel, T after the merged pin | Commands are present; the presence checker does not see the tests it requires (F3) |
| aarch64 planning host does not claim KVM passes | 04 and 05 | Covered |

Companion contracts (script bounds, checked commit, sticky errors, `ErrorDetail` reasons, both RPCs, replay tuple rules, nanokernel capture fixture) are treated as specified. The ninth acceptance test `linux_scripted_decisions_resealed_wrong_end_diverges` is specified in 02; this split only needs to keep its name in the nine-name set.

## Findings

**F1. Blocking.** 04, “Test target and setup,” the recording `Run(...)`.

The success path passes `CaptureSpec` for the 132-byte region and requires `capture.feature_bytes`. Neither this split nor the companion defines that field. The same file says the toy has no framebuffer and that `RunWithFrameCapture` fails on first frame capture. The companion puts real capture on the new nanokernel inject+framebuffer fixture. MachineConfig for this guest is detchannel, pv-clock, pv-pad, entropy, serial, and a 4 KiB zero disk.

An agent will invent a region-capture response, or route the Linux runs through framebuffer capture, and the diverge / 20× / prefix tests will fail before any hash is checked.

Correction: record with unary `Run { frame_budget: 8, hard_icount_cap: 2_000_000_000, script }` and take region bytes only from named `ReadGuestMemory` of `decision-tree.path` layout 1. Compare those bytes to the pure model. Leave framebuffer capture on the nanokernel service tests already named in 04.

**F2. Blocking.** 04 table row `linux_scripted_decisions_frame_capture_error_before_first_frame`.

The row requires “a typed terminal error and no Done” after an empty script. Any `Status` satisfies that, including a missing-framebuffer failure at stream setup (`service.rs` framebuffer hook is a separate path from script exhaustion). The stream can fail without ever issuing the first IN, and the test still passes.

Correction: require `FAILED_PRECONDITION`, `ErrorDetail.code = DECISION_SCRIPT_EXHAUSTED`, reason exhausted, `entry_index = 0`, `consumed = 0`, `total = 0`, and a terminal event that is not `Done`. If this `MachineConfig` cannot open the capture stream before the guest runs, delete this Linux test and keep the pre-frame exhaustion case on unary `Run` inside `linux_scripted_decisions_exhausted_fails_typed`. Keep capture-after-accepted-query on the nanokernel fixture. If the test is removed or renamed, update the nine-name checker in the same edit.

**F3. Blocking.** 04 opening paragraph (“exact seven names”) and the `ci/check-scripted-decisions-tests.py` command.

The table lists seven tests. Later text requires nine: those seven, `linux_scripted_decisions_fork_starts_empty`, and `linux_scripted_decisions_resealed_wrong_end_diverges`. The checker is specified as `cargo test --release -- --ignored --list`. That listing omits the non-ignored lib tests it must also require (`scripted_stream_nonempty_usage_and_consumption`, `scripted_stream_capture_error_faults_after_consumption`, `scripted_unary_capture_error_discards_suffix`). A filter that matches nothing exits 0, which is the footgun the SDK checker already closes for the VM test. The anywhere gate `cargo test -p dh-worker --lib scripted_decisions` has the same zero-match success.

An agent can ship the table’s seven tests, leave the lib names unbuilt, and still see a green list step, or the checker can fail forever because those lib names never appear in `--ignored` output.

Correction: make the 04 table the single inventory of nine ignored tests. Implement the checker as three exact lists, each failing on count mismatch:

- `cargo test -p dh-worker --test scripted_decisions --release -- --ignored --list` equals the nine names.
- `cargo test -p dh-worker --test scripted_decisions --release linux_scripted_decisions_dhilog_replays_20x -- --ignored --exact --list` equals that one name.
- `cargo test -p dh-worker --lib --release scripted_ -- --list` contains the three service names.

Add a host-side list (both CI architectures) that `cargo test -p dh-worker --lib scripted_decisions -- --list` contains the pure script tests, with count greater than zero.

**F4. Blocking.** 04 `linux_scripted_decisions_dhilog_replays_20x` and the `evidence.json` schema. Source: `replay_engine.rs:2261`, `:759-777`, `:641-654`, `:2102-2118`.

`VerifyDone.end_icount` is assigned `header.end_icount`. `common::verify_replay_done`’s total icount is that header field. Writing it into `replays[].observed_icount` and checking it against the log END passes even when the live counter diverged. On the reseal path, `normalize_generated_detchannel_outputs` stores icount 0 and `boundary_rip` 0 for detchannel events, and `terminal_sdk_recorded_end_hash_substitution_allowed` can replace `live_end` with `header.end_state_hash` when a BudgetReached log halts inside the last epoch. Reusing those helpers unchanged does not prove the eight raw INJECT tuples.

An agent will archive forty copies of the log header and call the timing gate passed.

Correction: after each `VerifyReplay`, read the replay runtime counter with the same `counter.read` the engine uses and store that value as `observed_icount`. Compare it to the log’s parsed END. Store `observed_hash` from the pre-substitution chain value. For each of the eight answers, store raw regenerated `(icount, rip, value)` next to the log tuple, taken before detchannel normalization. `ci/check-scripted-decisions-evidence.py` must reject a row whose `observed_icount` was copied from `VerifyDone.end_icount`, a missing tuple array, or a tuple whose icount/rip is the normalized zero. 02 remains the place that makes the engine return an error instead of substituting; this test must observe the live values the engine compared.

**F5. Improvement.** 04 “Start-signal and segmentation rules,” `unused_and_reset`, and `shared_prefix_before_k`.

“Exactly one canonical start PAD_SET” is written so it covers every sealed log. Suffix logs from S3 / the k=4 snapshot correctly contain zero pad events. “Both region steps/final model and live hashes must match” and “compare state_hash” do not say equal-to-what. `runctl.rs:975-991` pushes one final link per stop, so a 3+5 or 4+4 final hash differs from a monolithic eight-frame hash.

An agent will inject a second pad into the suffix, or “fix” a hash mismatch by deleting final links.

Correction: full logs sealed from S contain one `PAD_SET` at segment icount 1. Suffix logs contain zero `PAD_SET` records and only the later PIO answers. At `frame_budget = 4`, A and B `state_hash` values are equal, region bytes match the model through completed step 3, and `unused = 4`. After the suffix Run, each segment’s live hash equals only its own sealed log, and the final region bytes equal the full A or B model. They are not compared to the single-Run hash.

**F6. Improvement.** 03 “Fixture production” and 04 SDK gate commands.

`fixture.json` has no key names, so the SDK builder and `ci/prepare-scripted-decisions.sh` can disagree. `decision_tree_model_matches_published_state` is not in `ci/check-decision-tree-test.py`. `cargo test -p detguest-workloads --bin decision-tree` exits 0 with zero tests, so the golden vectors can be dropped while the SDK gate stays green. The hypervisor pure model has the same hole on the anywhere `scripted_decisions` filter (F3).

Correction: fix the JSON keys as `schema_version`, `layout_version`, `n`, `sdk_revision`, `artifacts[{filename, sha256}]` with filenames `bzImage` and `initramfs.cpio` only. Extend `ci/check-decision-tree-test.py` to require exact test `decision_tree_model_matches_published_state` via `--lib`/`--bin --list`, and run it with `--exact`. Assert the inline finals and every intermediate vector in `research/digest-probe.json` on both sides.

**F7. Improvement.** 03 “Fixture production.”

The private workspace is described as both output-owned and keyed only by SDK revision. Two concurrent calls with different output directories would not share a lock, so the required serialization test does not match the path rule. That test is also absent from the SDK command list. Existing `image/build.sh:85-115` chooses native or Docker; the new builder must force the existing native selector and must not edit `image/build.sh`.

Correction: put the private tree at `$DECISION_FIXTURE_OUT/image-work`, `flock` that directory for stage, build, copy, and digest, and keep kernel cache inside it. Add an SDK test that runs two builders against one outdir and one baseline `./image/build.sh` in the original tree, and require the baseline output unchanged. Name the native-mode switch from `image/build.sh:85-115` in the builder comment and set it.
