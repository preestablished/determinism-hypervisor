# Plan review: scripted decisions (bean qai9)

Reviewed `00`–`05` plus `research/decision.md`, `research/verification.md` and `research/digest-probe.json`. Citations were checked against hypervisor `39f9b1a` and guest-sdk `e76ced7`. Nothing was built or run; this host is aarch64 with no rustup, nasm or x86 linker.

## What checked out

- **Proto tags are free.** `RunRequest` uses 1–8, `RunResponse` 1–9, `RunWithFrameCaptureRequest` 1–4, `ErrorDetail` 1–3, and `FrameCaptureEvent.done` is field 2 (`proto/hypervisor.proto:187-243, 387-402, 465-469`).
- **The worker seam is as described.** The `RuntimeDetChannel` alias is at `service.rs:102-106` and the empty-plan construction at `service.rs:2590-2594`. The IoIn branch is at `service.rs:2937-2954`, and the `Err` arm that maps to `run_error_to_status` at `service.rs:4053-4057`.
- **The device seam is as described.** `pio_in` and `inject_answer` have exactly the four paths the plan lists (`detchannel.rs:625-722`), and `with_inject_plan_mut` exists (`detchannel.rs:535`).
- **Replay is already log-owned.** `ReplayInjectPlanSource::from_reader` and `finish_inject_in` exist (`replay_engine.rs:89, 235, 497-510`), and all four replay tests named for preservation exist (`replay_engine.rs:2560-2633`).
- **Rejecting kind 0 with a nonzero arg is necessary.** Replay's `unpack().pack()` check (`replay_engine.rs:270-274`) would flag such an answer as a mismatch.
- **The golden vectors are correct.** I recomputed them in memory: A gives node 255 and `0x5b448a795c2972af`; B gives node 263 and `0xede6d494287538d6`. They match only if `node` is hashed after its update. The 132-byte layout sums correctly.
- **The start gate works.** The pv-pad latch changes immediately on PAD_SET (`pad.rs:73-80`), a restored segment starts at `segment_icount: 0` (`service.rs:4639`), and scheduling requires `icount > current` (`service.rs:2135-2141`), so `AtIcount(1)` is valid.
- **Fail-closed will not break other live tests.** `reference-workload` has no `inject_point` calls, and the agent has none. Only `m4_regions.rs` and `testload.rs` in guest-sdk call it.

## Findings

### F1 — blocker — the plan cannot reach the bean's acceptance (00 "Blockers", 03, 05)

- **Evidence:** `00` says "Status: Blocked" and B1 requires the "guest-sdk maintainer" to deliver "a clean immutable commit". `05` says "Do not infer authorization to mutate the read-only sibling, file requests, push or open a PR". Package T and all four bean acceptance items depend on G.
- **Effect:** an implementer who cannot ask questions can land only C/D/W, with no toy guest, no two-script divergence and no 20x replay.
- **Fix:** choose one path and write it into `00` and `05`.
  - **Recommended:** authorize the implementer to do G in a writable guest-sdk worktree on a named branch (for example `feat/decision-tree-fixture`) and open a PR there. Pin that commit SHA, and replace "reachable from the owner-approved default branch" with a post-merge re-pin follow-up bean. State the merge order: guest-sdk PR first, then the hypervisor PR.
  - **Fallback, if guest-sdk must stay untouched:** put the guest in this repo as a musl bin crate that path-depends on `../guest-sdk/crates/detguest-sdk`, built with a private copy of the SDK `image/` directory.
  - Either way, state what "done" means if the chosen path fails.

### F2 — high — no executable verification route for the x86 code (04 gates, 05 "Before coding")

- **Evidence:** nearly all of W is `#[cfg(target_arch = "x86_64")]` (`service.rs:101, 2532, 2811, 3631`; `lib.rs:4-26`). On an aarch64 host, `cargo build/clippy/test --workspace` compiles none of it. CI runs only on `pull_request` and pushes to main (`ci.yaml:2-7`), and the plan forbids opening a PR.
- **Fix:**
  - State the implementation host.
  - If it is not x86, add a cross-check gate: `cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`, with nasm as a prerequisite.
  - Explicitly authorize a draft PR so the `kvm-intel` lane runs, and name the job and step whose log is the acceptance artifact.
  - Require the handoff to list every gate as run, CI-run or not run.

### F3 — high — the SDK pin contradicts repo CI policy and is over-scoped (03 "Fixture production and consumption")

- **Evidence:** `ci.yaml:19-22` says "Sibling HEAD wins — there is no rev pinning." The plan says "All hypervisor CI lanes must use the same SDK pin, including hosted dependency builds" and that the prepare script "requires the sibling checkout to equal it".
- **Effect:** this pins the workspace's `detguest-host`/`detguest-wire` path dependencies for every lane. Local preparation breaks whenever guest-sdk main advances.
- **Fix:** scope the pin to the fixture only.
  - In the KVM step, check out guest-sdk at the pin into a separate path such as `guest-sdk-fixture/`.
  - Have `prepare-scripted-decisions.sh` take `DH_SCRIPTED_SDK_DIR`, defaulting to that path.
  - Leave the workspace sibling floating, and update the `ci.yaml` header comment.
  - Alternatively, drop the pin and record the built SDK revision in `fixture.json`; the tests are model-driven by golden vectors, not by image bytes.

### F4 — medium — the GS-7 change is unverifiable and over-built (01 "Compatibility and telemetry")

- **Evidence:** the test boots `common::m9_linux_ready_snapshot` (`gs7_inject_replay.rs:234`). It requires at least two queries and exactly one `gs7.inject_decisions=` LogLine (`gs7_inject_replay.rs:25-27, 203-212, 318-323`). The reference workload has no `inject_point`, so the test cannot pass at baseline. The "65,536-entry alternating kind-64 script" and its new assertions can never be exercised.
- **Fix:** make the minimal compile-only change — add a small explicit script and a `decision_script_usage` consistency assertion. State that the test stays fixture-blocked and unrun. Optionally file a bean to retarget it at the toy guest.

### F5 — medium — proposed interfaces lack signatures (01 "Matching and lifecycle", 02 D/W)

- **Evidence:** `begin_inject_in`, `finish_inject_in`, `latch_query_invalid(context)` and `pio_in_checked<E>` are named only. The failure detail needs `segment_icount` plus cumulative `ErrorDetail.icount`, but `FaultPlan::decide(iseq, name_id, name)` receives neither. Both values exist only at `service.rs:3753-3758`.
- **Fix:** specify the signatures, for example:
  - `begin_inject_in(&mut self, segment_icount: u64, cumulative_icount: u64)`
  - `finish_inject_in(&mut self, value: u32) -> Result<(), DecisionScriptError>`
  - `finish_run(&mut self) -> DecisionScriptUsage`
  - `take_failure(&mut self) -> Option<DecisionScriptError>`
  - `pio_in_checked<E>(&mut self, port: u16, ctx: &mut DevCtx, validate: impl FnOnce(&mut P, u32) -> Result<(), E>) -> Result<u32, CheckedPioError<E>>`
  - Also state that D's tests need a test-local fallible plan, because dh-devices cannot see `ScriptedFaultPlan`.

### F6 — medium — error detail gaps (01 table, 02 lifecycle matrix)

- **Evidence:** `DECISION_SCRIPT_NO_DETCHANNEL` has no `Reason` value, and the plan does not say whether `decision_script_failure` is set for it. "entry_index (zero for a list-level limit)" is indistinguishable from a bad entry 0. Code naming is mixed (`DECISION_QUERY_INVALID` versus `DECISION_SCRIPT_*`).
- **Fix:** add `_NO_DETCHANNEL=4` and `_TOO_LONG=5`, or make `entry_index` optional. Give one table mapping every case to gRPC code, `code` string, `Reason` and populated fields. Have the tests assert that table.

### F7 — medium — ARM `-D warnings` hazard outside the new module (01 "Matching and lifecycle")

- **Evidence:** the plan makes `scripted_decisions` pub to avoid dead code. But the proto-to-script conversion and error-to-`Status` helpers would naturally land in `service.rs`, where their callers are x86-gated. That fails ARM clippy.
- **Fix:** specify that `validate(&[proto::DecisionScriptEntry])`, the usage-to-proto mapping and the error-to-`Status`/`ErrorDetail` mapping live as `pub fn` in `scripted_decisions.rs` (tonic, prost and dh-proto are ungated dependencies). Give them host-pure tests there.

### F8 — medium — the service-level sentinel tests need a fixture the plan does not describe (02 "Worker and replay tests")

- **Evidence:** `service_test_rail()` has 0x1000 bytes of RAM and an empty bus (`service.rs:5835-5852`). Three accepted queries need an attached 2 MiB channel and ring-W InjectQuery records. The helpers that do this are private to other test modules (`replay_engine.rs:2434 publish_inject_query`, `2464 replay_rail`; `detchannel.rs:1034, 1104`).
- **Fix:** name the pattern to copy (`replay_engine::tests` at 2405-2630, adapted to `RuntimeVmMem`). Or relocate the two tests to `replay_engine::tests`-style rails that drive a small `pub(crate)` checked-IN helper extracted from the IoIn branch.

### F9 — medium — incorrect or loose citations (03, 04)

- **Ready payload:** 04 says "decode the actual returned Ready payload and require unit 0 plus the expected named region". Ready carries only `unit`, `region_count` and `manifest_generation` (`guest-sdk/crates/detguest-wire/src/events.rs:156-163`). Fix: assert unit 0 and `region_count >= 1`, then prove the region by `ReadGuestMemory`.
- **Pad helper:** `VmHarness::set_pad(0,1)` is not a `VmHarness` method; `set_pad` is at `tests/vm/src/harness/pio.rs:61`. Cite the real path.
- **Harness plan:** a "test-local scripted FaultPlan" cannot be plugged in. The responder is `InjectResponder<HarnessFaultPlan>`, a Table/Log enum (`harness/mod.rs:127-131, 185`). Use `TableFaultPlan` rules with glob `decision-tree.step.N`, as `m5_inject_roundtrip.rs:203` does.
- **Slot cores:** `acceptance_slot_cores` is a private fn in `m7_fork_verify.rs:634`, duplicated in `m6_full_api_uds.rs:180`. Say "move into `tests/common/mod.rs`".
- **Guide directory:** `docs/guides/` does not exist; say it is created.

### F10 — medium — the guest cannot "reject publication errors" for inject queries (03 "Guest contract")

- **Evidence:** every `inject_point` failure path returns `Proceed` with no error (`detguest-sdk/src/inject.rs:24-49`; `lib.rs:236-243`). `m4_regions.rs:39` even ignores the `init()` result.
- **Fix:** have the guest `expect()` on `sdk::init()` and `register_region`. State that a failed query is indistinguishable in-guest from Proceed and therefore maps to branch 0. Require host-side detection: `consumed == 8`, eight PORT_INJECT answers, and `packed_answers[i] == 0x40/0x140`. Keep A as kind 64 (not Proceed) so a silently failed query changes the digest.

### F11 — medium — the Fork leg of `unused_and_reset` is underspecified (04 table)

- **Evidence:** Fork freezes the parent and needs a free slot per child (`proto:140-146`), and the test worker is specified with "two allowed reserved slot cores". The Fork request, child Run and cleanup order are not given. Because the script is never device state, the leg adds little over restore-with-empty.
- **Fix:** move it to its own test with explicit slot count and sequence (fork count=1, run the child with an empty script, expect exhausted at index 0, destroy child then parent). Or drop it and rely on the same-runtime and restore legs.

### F12 — medium — faulted-slot assertions are partly unverified (04 `exhausted_fails_typed`)

- **Evidence:** "further Run/TakeSnapshot/introspection requests are rejected". `ReadGuestMemory` does go through `with_paused_runtime_mut` (`service.rs:~5172`). `StreamGuestEvents` and `GetFramebuffer` behaviour on a Faulted slot was not established.
- **Fix:** enumerate the calls: Run, TakeSnapshot and ReadGuestMemory return FAILED_PRECONDITION; DestroyVm succeeds; a fresh RestoreSnapshot of S then runs script A correctly. Drop the word "introspection".

### F13 — medium — KVM CI step prerequisites are hand-waved (04 "x86_64 KVM host")

- **Evidence:** "Install the existing SDK musl/kernel build prerequisites using its established CI conventions". The hypervisor lane runs on `[self-hosted, kvm-intel]` with plain `dtolnay/rust-toolchain@stable` (`ci.yaml:91-110`). The SDK's VM lane is a different label, `[self-hosted, intel, kvm]` (guest-sdk `ci.yaml:143`). `image/build.sh` downloads a kernel tarball from cdn.kernel.org and may use Docker `ubuntu:24.04` (`image/build.sh:25-27, 77`).
- **Fix:** give exact steps: toolchain with `targets: x86_64-unknown-linux-musl`, native toolchain or Docker requirement, network requirement, a cache keyed on the SDK pin plus `image/` hash, a step timeout, and behaviour on a cold cache. Also update `docs/ops/test-partitioning.md` (it lists the GS-7 gate at line 150).

### F14 — low — a second recording path stays fail-open (02 W)

- **Evidence:** `tools/dh-cli/src/linux.rs:33, 543` builds the same device with `LogFaultPlan::default()`, and the plan keeps unchecked `pio_in`.
- **Fix:** state that dh-cli is out of scope and keeps silent Proceed, or switch it to a checked always-fail plan. Do not leave it for the review gauntlet to discover.

### F15 — low — a query can straddle a Run boundary; say so in the contract (01, API doc)

- **Evidence:** icount, vns, hard-cap and Pause stops can land between `OUT 0xD384` and its `IN`; the latch is designed to survive exits (`detchannel.rs:119-124`). The next Run's entry 0 then answers a query raised in the previous Run.
- **Fix:** document "consumption is counted at the IN; a query pending at a stop boundary consumes the next Run's first entry". Add a host-pure device test for same-runtime OUT → new script → IN. D currently covers only the EVTC-restore variant.

### F16 — low — platform kinds 1–63 are rejected without stated reason (01 "API ownership and shape")

- **Evidence:** the SDK defines `PLATFORM_FAIL_GENERIC`, `PLATFORM_SHORT_COUNT` and `PLATFORM_DELAY_VIRTUAL` (`ports.rs:62-66`). They round-trip through replay unchanged, and the bean says "wiring the existing FaultPlan".
- **Fix:** allow 1–63, or add one sentence saying the rejection is deliberate and deferred to jg6a, so reviewers do not reopen it.

### F17 — low — extensibility notes (02 "Replay stays log-owned")

- **Answer-later (lggp):** the plan is honest that only the accepted-answer boundary is reusable. Add that `Exhausted` is the future "decision required" stop point, so lggp can turn that one branch from fault into pause.
- **Tape ingestion (2gna):** no blocker. The canonical PIO_ANSWER stream is the only durable record of a script, and names or indices are not logged. Say explicitly that this is intended.

## Verdict

**Not executable as written; fixable without a redesign.** The core design is sound and matches the code: per-Run script, checked commit before PIO_ANSWER, occurrence-order matching, unchanged DHILOG, log-only replay. Decisions sit at the IN exit's segment icount like every other PIO answer, and the script never enters hashed state.

Two things stop an unattended implementer:

1. **F1:** the plan is self-declared Blocked and forbids the cross-repo work that every bean acceptance item depends on.
2. **F2:** there is no stated way to compile or run the x86/KVM gates.

Resolve those two plus the pin scope (F3), then tighten the signatures and tables (F5–F8) and the citations (F9–F13). After that the plan is ready to hand off.
