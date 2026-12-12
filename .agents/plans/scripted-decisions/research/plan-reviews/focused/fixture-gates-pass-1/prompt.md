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

Companion contract: API entries kind/arg, max65,536; explicit Proceed0/0 or workload64..255 with24-bit arg. Active per-Run ScriptedFaultPlan stages decide; finish validates sticky error/exactly one decide/value, device requires exactly one matching PioAnswer trace, append succeeds and log_fault clear, commit advances, then exact4-byte IO. Malformed IN lengths fail before selection/latch/log/IO mutation. Context has segment+cumulative icount. Every exit clears entries/errors. Both RPCs forward the same owned validated script. ErrorDetail raw-prost contains optional entry_index, reason enum1 exhausted/2queryinvalid/3invalid/4nochannel/5toolong, exact code/status mapping. Query OUT may precede Run: accepted IN consumes new entry0. Replay INJECT logs require physical exact END, unmodified chain hash (no header substitution), exact regenerated timestamp/RIP/value tuples; no script on replay. Snapshot/hash/log formats unchanged. Future answer-later/tape outside scope. One new nanokernel inject+framebuffer regression fixture tests actual streaming RPC consumption and capture error after accepted query; shared SDK toy remains framebuffer-free. All new symbols/tests proposed.

# Current complete files for this split

## FILE 03-guest-fixture-and-cross-repo.md

# 03 — Reusable guest and cross-repository handoff

Work package G. Owner: guest-sdk maintainer (the organization lead). Execution contract: implement the narrow fixture below in a future writable SDK worktree on `feat/decision-tree-fixture`, then submit the SDK PR first. This file is a proposed local cross-repo request, not a claim that a Beans request exists or has been accepted. Do not edit the read-only sibling during this planning session.

## Dependency and request status

| Piece | Owner / canonical location | Consumer and evidence | Blocking status / unblock evidence |
| --- | --- | --- | --- |
| Proposed request SD-SDK-01 | guest-sdk; future canonical `bn request` in that repository. Until filing is authorized, this document is the local proposed request. | Hypervisor package T is a required planned consumer of the new guest. Existing SDK workloads, musl CI and image builder establish ownership precedent. | Ordered implementation package G, required before T: implement, verify and merge fixture/builder/docs, then deliver the actual clean merged commit and source/artifact checksums. Current evidence revision does not contain the fixture; this is work to execute, not a missing design choice. |
| Fixture source pin | Hypervisor, NEW `ci/scripted-decisions-guest-sdk.rev` | New KVM acceptance must consume exactly the SDK deliverable. | Cannot populate with the current baseline revision. Put the real delivered commit here after SD-SDK-01 completes; never a placeholder SHA. |
| Public API schema | Hypervisor `proto/hypervisor.proto`, generated by `dh-proto` | Worker is the demonstrated consumer. | Local work; no control-plane/determinism-proto schema change. `docs/decisions/proto-seam.md` forbids extending its placeholder. |
| Future consumers | Orchestrator, mergeable-histories and deterministic-LLM experiments | Operator-named prospective consumers; no claim that they already consume this fixture. | Non-blocking adoption; no new repository or deployment. |

Requested by: determinism-hypervisor scripted-decisions plan, 2026-12-12. Priority: the parent bean's routing acceptance. Decision owner: guest-sdk maintainer for delivery, hypervisor maintainer for consumer pin. Response should be recorded against the future canonical Beans request, with commit, accepted contract and gate evidence, then linked here by the authorized implementation operator. Creating or linking that request is deferred; this planning session performs no tracker writes.

Order: future authorized implementer uses a writable SDK worktree on `feat/decision-tree-fixture`, files SD-SDK-01 in SDK Beans, implements G and opens its SDK PR; SDK merges first and returns its actual clean merged commit and build evidence; hypervisor pins/rebuilds that merged commit and implements T. A review-branch SHA may be used for premerge testing only; final acceptance uses the merged SHA. Local C/D/W work can proceed against this contract without waiting, but full acceptance cannot. The SDK may build the fixture in its own CI; this plan requests no registry, binary hosting or release infrastructure.

Future implementation setup (from the hypervisor checkout; use only a writable SDK clone, never this session's read-only checkout):

```sh
git -C ../guest-sdk worktree add -b feat/decision-tree-fixture ../guest-sdk-decision-tree
```

Run G commands from the new `../guest-sdk-decision-tree` worktree. If the branch/worktree already exists, inspect its ownership and resume only the matching G work; do not overwrite unrelated work. The final consumer fixture checkout is separately `../guest-sdk-fixture`, at the actual merged pin.

## SDK change surface (all new unless marked existing)

- Add `decision-tree` bin in existing `tests/vm/workloads/Cargo.toml`, source `tests/vm/workloads/src/bin/decision_tree.rs`.
- Add `tests/vm/fixtures/decision-tree/boot.toml` under existing `tests/vm/`; create the `fixtures/decision-tree` directories.
- Add `image/build-decision-tree-fixture.sh <outdir>` under existing `image/`.
- Add `tests/vm/tests/decision_tree_roundtrip.rs` beside existing `m5_inject_roundtrip.rs`.
- Add `docs/workloads/decision-tree.md` under existing `docs/` (new `workloads` directory).
- Add `ci/check-decision-tree-test.py` (create `ci/` if absent) for exact ignored-test discovery.
- Extend existing `.github/workflows/ci.yaml` musl/KVM lanes to cover the fixture where appropriate.

No FaultPlan trait, SDK inject API, wire packing, agent protocol or generic workload launcher change. The guest uses current SDK region registration, plain autostart, `poll_input` and `frame_mark`.

## Guest contract

Use N=8 fixed points `decision-tree.step.0` through `decision-tree.step.7`, in that order regardless of the chosen branches. No dynamic strings, randomness, filesystem input, timers or host-derived values influence its path. Build a static x86_64 musl executable. Require `sdk::init().expect(...)` and `register_region(...).expect(...)`. The current inject_point API returns Proceed on publication/detcall failure, so the guest cannot distinguish that failure from explicit Proceed and takes branch 0. Detect it on the host by requiring eight ordered query names, eight accepted canonical answers, consumed=8, and all published packed values equal the supplied non-Proceed 0x40/0x140 values. A uses kind 64 so even an invisible failure changes the digest. No SDK API expansion is requested.

Publish a stable byte array as region `decision-tree.path`, layout_version 1. Hold its SDK RegionHandle for the entire lifetime; returning from main would unregister it. Encode explicitly in little endian without Rust struct padding. Field order is: version u32 (1), capacity u32 (8), completed u32, status u32, packed_answers [u32;8], branches [u8;8], node u32, digests [u64;9]. Total length is 132 bytes. All unused bytes start zero. Status is 0 waiting/running, 1 complete, 2 invalid workload answer. `digests[0]` is the FNV-1a64 offset basis; node starts zero.

Startup: initialize SDK, register the region, then repeatedly `poll_input(0)` until nonzero. **Do not call inject_point or frame_mark while waiting.** The boot manifest plain-autostarts this unit and requires region `decision-tree.path` at layout 1 before Ready. Agent Ready plus a zero pad value therefore gives a snapshot-safe pre-decision root without pausing at a pending question or adding a generic launch path. A test can pause on Ready, verify completed=0, and snapshot. A later deterministic PAD_SET releases the gate; it is only a start signal, not the source of branch choices.

At each point accept Proceed as branch 0 or Workload kind 64 with arg 0/1 as branch 0/1. Other workload answers set status=2 and park deterministically; tests fail on that status. The worker treats workload values opaquely and must not enforce this toy-specific restriction. Execute an actual if/else branch with 32 versus 96 fixed integer mixing iterations; use std::hint::black_box on the scratch accumulator so optimization cannot remove the work. Set `node = 2*node + 1 + branch`. Compute each next digest with state initialized to digests[i] (do NOT hash the prior digest as bytes). For each byte b of step_u32_le concatenated with packed_answer_u32_le and node_u32_le: state = (state XOR b) wrapping-multiplied by 0x00000100000001b3. Store digests[i+1]=state; digests[0]=0xcbf29ce484222325. Both consumers use explicit byte encoding/decoding; the u64 array may be unaligned in the 132-byte serialization, so never cast its bytes to a Rust repr(C) struct or u64 pointer. Write answer, branch, node and digest, then completed. Before the eighth frame marker set status=1. Emit exactly one `frame_mark` per completed decision; emit no more after completion. Keep the region mapped and the process alive in a deterministic spin loop; use no sleep or wall clock.

Tests read only at held frame boundaries, so they observe complete steps. The eight points stay fixed even though their branch work and state differ. This makes occurrence matching and decision-k comparisons transparent.

## Fixture production and consumption

Follow the real Linux build/staging pattern in `tests/vm/tests/m5_inject_roundtrip.rs`, not a game fixture. The new builder is invoked from the guest-sdk root. Its output argument is a caller-chosen directory outside source files. Build agent and workload separately so a `--bin` filter cannot omit the agent:

```sh
cargo build --release --target x86_64-unknown-linux-musl -p detguest-agent
cargo build --release --target x86_64-unknown-linux-musl -p detguest-workloads --bin decision-tree
./image/build.sh kernel
./image/build-decision-tree-fixture.sh "$DECISION_FIXTURE_OUT"
```

The last command is NEW and itself performs/checks the preceding build steps, so normal users run only the builder. It stages the agent, guest, and boot.toml, invokes existing `image/build.sh initramfs`, and copies the resulting kernel and initramfs to its output. Existing image/build is not concurrency-safe. The NEW builder must copy only the image build inputs/scripts/config/patches (excluding build outputs) into an output-owned private image workspace keyed by SDK revision, and invoke that copy of image/build.sh. Lock that private workspace for the entire stage/build/copy/digest interval. Existing image producers keep their original image/build and cannot overwrite the new fixture. Repeated acceptance builds can cache the private kernel build by source revision; do not modify existing image/build.sh or all its callers just for a new lock. Test two concurrent builder calls for serialization and a baseline image build for output isolation. Never build fixtures during cargo build.rs or ordinary unit tests. Do not check binary artifacts into either repository.

Output names: `bzImage`, `initramfs.cpio`, `fixture.json`. The JSON names fixture schema version, region layout, N, exact clean SDK source commit and SHA-256 for both artifacts, with relative filenames. Reject a dirty SDK tree in acceptance production. Include no machine-local paths, identity or timestamps in fixture metadata. A source revision identifies code provenance; artifact hashes identify what was actually booted, without assuming two separate builds must yield identical image bytes.

Hypervisor T creates NEW `ci/prepare-scripted-decisions.sh` and `ci/scripted-decisions-guest-sdk.rev`. Pin ONLY the fixture checkout. `DH_SCRIPTED_SDK_DIR` defaults to `../guest-sdk-fixture`; it must be clean and its HEAD equal the delivered revision pin. Keep existing `../guest-sdk` workspace path dependencies at CI's floating sibling HEAD, including hosted and nightly lanes. Add a separate SDK checkout at `guest-sdk-fixture` in kvm-intel, with ref read from the revision file after hypervisor checkout. Update ci.yaml's header comment to distinguish floating dependencies from pinned fixture source. No nightly-drift checkout is changed.

The preparation script invokes the pinned fixture builder with explicit `DECISION_FIXTURE_OUT=target/scripted-decisions-fixture`, then verifies fixture.json, schema/layout, revision and both artifact SHA-256s. Relative paths are resolved from the hypervisor root before changing directories; do not accidentally output into the SDK root. Acceptance rejects dirty source and a missing/mismatched pin. Do not force the floating SDK sibling back to the fixture revision. Source revision and artifact hashes establish provenance; identical code is not assumed to yield identical bytes across unrelated builds. A delivery failure blocks T execution and leaves qai9 open with SDK owner/action recorded; it does not license the fallback of duplicating the guest in this repository.

Use existing WorkerService BzImage CreateVm/Run/TakeSnapshot/RestoreSnapshot/ReadGuestMemory and real in-process snapshot-store test plumbing. A test-local MachineConfig uses 128 MiB RAM, one vCPU, clock 1/1, EPOCHS_ON and the current default epoch length; it enables detchannel, pv-clock, pv-pad, entropy, debug serial and a generated deterministic 4-KiB all-zero base block image. MachineConfig always has base_image_hash and build_bus can resolve pv-blk; provide the real harmless image rather than a conditional branch in the test setup. Cache kernel/initramfs/base bytes under their content keys using the current resolver. Do not call the game-specific M9 artifact/config helpers or require private payloads. Copy the generic real-store setup from `common::spawn_store_blocking` at tests/common/mod.rs:1042 and the content-cache/WorkerConfig patterns in tests/linux_worker_api.rs and common/mod.rs; do not call m9_linux_ready_snapshot or m9_linux_machine_config. Existing `common::input_log_payload` and `common::verify_replay_done` are reusable generic helpers, not application launch dependencies. A NEW `scripted_linux_ready_snapshot` helper in common/mod.rs factors only this plain boot/store setup. No public launch endpoint, worker manifest loader or DeviceEvent application is added.

## SDK acceptance and reuse documentation

NEW pure test `decision_tree_model_matches_published_state` recomputes known A/B paths and digest vectors. NEW ignored VM test `decision_tree_region_and_branches_roundtrip` uses the existing detguest-vmtest harness with `HarnessFaultPlan::Table(TableFaultPlan::new(rules))`; use eight `FaultRule { name_glob: format!("decision-tree.step.{i}"), occurrence: Some(0), decision: ... }` rules, each exact-name, no wildcard to prove eight real queries, eight frame markers, readable retained region and model-correct paths. No new production test harness in the hypervisor.

The SDK reuse doc must include build prerequisites/commands, minimal plain boot manifest, startup gate, point names, answer schema, 132-byte field sequence and version, digest algorithm, lifetime, and an independent example decoder. Explain how to read via region name/layout, never physical addresses. The hypervisor adds NEW `docs/guides/scripted-decisions.md` (create the `guides/` directory under existing `docs/`) with the request shapes, two sample scripts, typed errors, unused-entry resubmission, restore/run/log/replay commands or executable test walkthrough, fixture pin and gate commands. Link SDK doc by repository-relative identifier plus pinned revision. Describe prospective orchestrator, histories and LLM reuse without implementing their projects.

Golden vectors (actual planning-time pure arithmetic probe, not a guest/KVM test): script A's final node is 255 and final digest is 0x5b448a795c2972af; B differing only at zero-based k=4 has node 263 and digest 0xede6d494287538d6. The first four completed-step digests match. All intermediate vectors are in research/digest-probe.json. Both SDK and hypervisor pure models must assert these literal vectors independently; no private RAM offsets are needed to specify the field sequence. The SDK VM test releases the startup gate with existing `vm.pvpad().set_pad(0,1)` (harness/mod.rs:607 and harness/pio.rs:61) at a held boundary.

Require the VM test to assert TableFaultPlan.decisions, ordered InjectQuery names, eight observed FRAME_COUNTER writes, retained region and all model bytes. Test discovery must require the exact ignored `decision_tree_region_and_branches_roundtrip` name before execution; DETGUEST_VM_TESTS=1 turns missing KVM/build/artifacts into failure. Ready contains no region name: assert unit=0 and region_count>=1, then resolve `decision-tree.path` at layout 1 by named ReadGuestMemory. Initial 132 bytes must equal the pure initial model, including digests[0] and zeros elsewhere. If registration provenance is checked, join NameIntern/RegionRegister using Ready.manifest_generation; built-in detsdk.stats makes region_count==1 invalid.

## FILE 04-acceptance-and-gates.md

# 04 — Integration acceptance and quality gates

Package T. Prerequisites C/D/W, accepted SDK package G, a delivered clean SDK commit in the revision pin, and the builder's verified fixture output. All test/script names below marked NEW are proposed implementation deliverables, not commands already run or existing capabilities. No KVM-backed test can execute on this aarch64 planning host.

## Test target and setup

NEW `crates/dh-worker/tests/scripted_decisions.rs`, x86_64 gated, contains ignored live tests using WorkerService over the existing test API/store plumbing. Require `DH_SCRIPTED_FIXTURE_DIR`, default skip policy fail-closed (`DH_SCRIPTED_ALLOW_SKIP=0`); only an explicit developer value 1 permits a printed skip. CI always uses 0. Fail on missing/rw-inaccessible KVM, dirty-ring/counter capability, reserved slot core, fixture files, revision match or checksum mismatch. An ARM invocation must be rejected by the gate command before cargo can pass an empty cfg-gated target. Use file-level #![cfg(target_arch="x86_64")] and top-level test functions with the exact seven names below; no enclosing test module changes the focused name. Resolve a relative DH_SCRIPTED_FIXTURE_DIR against the workspace root derived from CARGO_MANIFEST_DIR/../.., never the cargo test process cwd (which is the package directory). For reserved cores reuse DH_M7_ACCEPT_SLOT_CORES and public slot_manager::parse_core_list plus the online/allowed-intersection check pattern in tests/m7_fork_verify.rs::acceptance_slot_cores. Require at least two permitted reserved cores and use two for this test worker; move the generic `acceptance_slot_cores` validation into `tests/common/mod.rs`, and update the two existing private duplicates in m7_fork_verify.rs:634 and m6_full_api_uds.rs:180 to use it. No new core environment or runner provisioning policy.

The NEW scripted_linux_ready_snapshot helper uses common::spawn_store_blocking for the real store and existing common::ensure_cache_entry for kernel/initramfs plus a generated deterministic 4-KiB zero base image. Construct plain BzImage MachineConfig locally, with SDK detchannel/pad/clock/entropy/serial/pv-blk devices; no application-specific M9 launch helper. Use the existing WorkerService/CreateVm patterns from linux_worker_api.rs, masked CPUID from KvmSystem, and two allowed reserved slot cores (one execution slot and capacity for replay). Keep an empty root script. Run(next_sdk_event stream=EventKind::Ready, hard_icount_cap=10_000_000_000), decode the actual returned Ready payload and require unit 0 and region_count>=1. Bound the ENTIRE Ready wait to 10_000_000_000 retired instructions from boot; for earlier nonmatching Ready use the remaining budget, never reset it. HardCap, halt, absent region or budget exhaustion fails. Resolve decision-tree.path by name/layout 1 using ReadGuestMemory, assert every initial byte against the 132-byte model including digests[0], completed=0/status=0, and verify no InjectQuery in root backlog. Take and seal root S; destroy its live lease.

Restore S afresh for each branch with omitted entropy_seed to continue its PRNG. service.rs:4639 initializes restored segment_icount=0 even though public cumulative icount continues from S. Release the startup gate by InjectInputsRequest with one ScheduledEvent: at=AtIcount(1), event=PadSet{port:0,buttons:1}. The existing queued_input_from_proto requires at_icount strictly greater than current SEGMENT icount; do not schedule at S's cumulative icount+1. Both branches use segment icount 1. This is the existing InjectInputs RPC, not a new guest event application path. All later decisions come from the script, not the pad start signal.

For each recording inject that same PAD_SET start signal, then Run(frame_budget=8, hard_icount_cap=2_000_000_000, script, CaptureSpec for the 132-byte path region). Require BUDGET_REACHED, exactly eight frames, status=1, completed=8, and usage total=8/consumed=8/unused=0. ReadGuestMemory of that named region must equal capture.feature_bytes. Seal via TakeSnapshot and extract that segment's actual DHILOG from the real snapshot-store. Check Run.state_hash.hash equals TakeSnapshotResponse.state_hash.hash; do not substitute snapshot identity or a toy digest. Reuse common::input_log_payload(store, response.input_log_id) to fetch/decode the store container into canonical DHILOG. Reuse common::verify_replay_done(svc, S, response.input_log_id), whose request is VerifyReplayRequest{base:Some(S), log:InputLogId(...), bisect_on_divergence:Some(false)}; require terminal VerifyDone.end_state_hash.hash equal the recorded hash, with no Divergence or missing Done. Its total_icount is the segment log axis, so compare it to recorded segment length (Run.icount minus S cumulative icount), not the cumulative Run.icount. Release recording leases before repeated replay or provision the second slot; every VerifyReplay invocation creates/releases its own replay runtime.

Scripts: A is eight kind-64/arg-0 entries. B equals A except decision k=4 (zero-based) has arg=1. Independently compute expected node/branch/digest vectors from the documented guest model. The guest must actually observe each packed answer; inspecting the supplied script alone proves nothing.

## Exact acceptance tests (NEW)

| Test | Required observable result |
| --- | --- |
| `linux_scripted_decisions_two_scripts_diverge` | A/B from identical S produce different final state_hash and different region branches/node/final digest; each region matches the pure model and canonical PORT_INJECT answers. |
| `linux_scripted_decisions_dhilog_replays_20x` | Record A and B once; call VerifyReplay on each log/root pair 20 separate times, with a fresh replay runtime each time and no script input. All 40 completion hashes equal their own recorded Run hash and actual live counter equals parsed END. The strict engine contract in 02 forbids substitution and compares all eight regenerated INJECT tuples; assert exact ordered names/answers in the recording as well. No divergence/skips; save all 40 checks to evidence.json. Repeating the same two recording commands 20 times does not satisfy this test. |
| `linux_scripted_decisions_exhausted_fails_typed` | Three entries cause the fourth query to return FAILED_PRECONDITION, ErrorDetail.code DECISION_SCRIPT_EXHAUSTED, typed reason/index=3/consumed=3/total=3 and query/icount context. Slot Faulted; no successful RunResponse, and further Run, TakeSnapshot and ReadGuestMemory return FAILED_PRECONDITION; DestroyVm succeeds, then RestoreSnapshot(S) and script A succeeds. The public integration target asserts only those API-visible properties, including a zero-entry script. D proves zero rejected PIO_ANSWER records; the x86 service lib sentinel test in 02 proves untouched IO on the fourth request; boundary.rs error propagation proves no following KVM_RUN. Do not add public runtime/log access or read a faulted slot to assert internals here. |
| `linux_scripted_decisions_unused_and_reset` | On one restored runtime run frame_budget=3 with eight entries: consumed=3/unused=5. On THAT same paused runtime an empty next script fails at its first subsequent query, index=0/consumed=0; this detects retention that a completed/spinning guest cannot expose. On a separate fresh execution stop after three frames, seal/snapshot S3 and verify that log from S; then continue the same runtime with the five-entry suffix, no new pad, seal and verify the second log from S3. Both region steps/final model and live hashes must match. Also keep nine-entry/eight-frame usage, restore-with-empty and a no-query short budget. Fork is a separate test specified below. |
| `linux_scripted_decisions_shared_prefix_before_k` | Canonical records strictly before the differing k-th answer (exclude enclosing header/trailer/AUX bookkeeping) are byte-identical, including icount stamps. Set cutoff to the seq number of the fifth PORT_INJECT answer in each FULL recording; compare canonical records with seq<cutoff, then separately compare EpochHash AUX records before that seq via records()/aux(). Empty epoch lists are allowed, never claimed as prefix-state proof. Prefix path/digests through k-1 match. For a direct public state_hash assertion, record both branches with identical two-Run segmentation: first frame_budget=k while supplying the full A/B scripts (which differ only in their UNUSED suffix), compare state_hash and region and unused=8-k, then seal/snapshot each branch at k, verify each first log from S, and explicitly resubmit the remaining suffix; seal and verify each second log from its own split snapshot; their post-k paths/hashes diverge. Do not compare hashes across different Run boundaries, which add final links. |
| `linux_scripted_decisions_same_branch_repeats` | Two fresh restores and the same A script produce identical final hashes, canonical inputs and region bytes; also repeat the changed B branch twice, as the fork-at-k research boundary requires. |
| `linux_scripted_decisions_frame_capture_error_before_first_frame` | The toy has no framebuffer: RunWithFrameCapture would fail on its first frame capture. Use an EMPTY script after startup release, so the first IN fails before any frame marker; require a typed terminal error and no Done. Successful capture neutrality/usage is covered by existing framebuffer service/stream fixtures, extended with new proto fields, nonempty unused usage and the actual positive-consumption nanokernel service test in 02. Do not add a framebuffer to the tiny guest or waive the renderer's current contract. |

The shared-prefix test is cheap on this guest because each answer already has a frame marker and digest. Script/cursor data must not enter snapshot/hash state: suffix-only differences would otherwise fail the prefix comparison before k. Record-only scripts are discarded before VerifyReplay to prove log ownership. Optionally delay a host-side test reader/servicer without guest timers and compare results; this is supplemental and cannot replace exact icount/canonical comparisons.

## Gate commands and execution locations

All commands are future execution gates. Sibling repositories required by cargo metadata remain control-plane, guest-sdk, snapshot-store. Use existing CI provisioning, not new ARM execution paths.

**Anywhere with the Rust toolchain and sibling dependencies; CI hosted x86 and ARM.** Scope fmt to workspace members exactly as the repository workflow intends. This Python wrapper propagates metadata failure and cannot silently format zero packages:

```sh
python3 - <<'PYFMT'
import json, subprocess
m=json.loads(subprocess.check_output(['cargo','metadata','--no-deps','--format-version','1']))
ids=set(m['workspace_members'])
names=[p['name'] for p in m['packages'] if p['id'] in ids]
assert names, 'empty workspace member set'
args=['cargo','fmt','--check']
for name in names: args.extend(['--package',name])
subprocess.run(args,check=True)
PYFMT
cargo test -p dh-proto
cargo test -p dh-worker --lib scripted_decisions
cargo test -p dh-devices detchannel
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
git diff --check
```

Do not run `cargo fmt --all` here: it also formats sibling path dependencies. `.github/workflows/ci.yaml` host matrix covers both architectures and installs nasm for cross-built nanokernel test guests. New pure script/device tests run in both lanes. Existing replay/service cfg-gated tests only run in x86 lanes.

**CI hosted x86 (no KVM needed for compilation); x86 KVM host for runtime regressions:**

```sh
cargo test -p dh-worker --lib replay_engine::tests
cargo test -p dh-worker --lib service::tests
cargo test -p dh-worker --test replay_engine
```

Retain workspace regression tests including arch_dependency_rule, frame capture neutrality, EVTC pending OUT/IN restoration, and previous inject source/classification tests. Runtime tests may self-skip without KVM on hosted runners; the following explicit KVM gate must not.

**x86_64 KVM host and self-hosted kvm-intel CI.** Add a named step to existing `.github/workflows/ci.yaml` after floating workspace sibling checkouts and the separate pinned guest-sdk-fixture checkout. Set rust-toolchain targets to x86_64-unknown-linux-musl and components rustfmt,clippy. Use a native x86 toolchain: preprovision build-essential, musl-tools, flex, bison, bc, libelf-dev, libssl-dev, cpio, xz-utils, kmod, curl, patch, util-linux (flock) and nasm. On managed Ubuntu provisioning use `sudo apt-get update` then `sudo apt-get install -y build-essential musl-tools flex bison bc libelf-dev libssl-dev cpio xz-utils kmod curl patch util-linux nasm`; do not run privileged installation from untrusted PR payloads. Fail preflight if any tool is absent. Native mode is selected to avoid Docker's shared named temporary container; no Docker requirement. Allow HTTPS downloads from cdn.kernel.org plus Rust/dependency hosts. Cache only the fixture output-owned private image workspace with key `scripted-fixture-${runner.os}-${runner.arch}-${sdk_sha}-${image_input_sha256}` where image_input hashes sorted relative image scripts/config/patch bytes. Exact cache miss is a cold build, never skip; validate metadata/digests even on a hit. Set prepare step timeout-minutes:60 and acceptance step timeout-minutes:60; timeout fails with evidence. New CI script/variables must be documented in the guide. Use the same DH_M7_ACCEPT_SLOT_CORES list already used by this lane and export it before this command block. Before running either command, the NEW ci/check-scripted-decisions-tests.py must list the target tests, require the nine exact top-level acceptance names for the full target and the one exact focused replay name, and fail on zero tests or a changed name; it also rejects non-x86 execution. This small test-presence check invokes cargo test --release -- --ignored --list, not KVM or the acceptance body. Then:

```sh
test "$(uname -m)" = x86_64
test -c /dev/kvm && test -r /dev/kvm && test -w /dev/kvm
command -v nasm
python3 ci/check-scripted-decisions-tests.py
DH_SCRIPTED_SDK_DIR=../guest-sdk-fixture DECISION_FIXTURE_OUT=target/scripted-decisions-fixture ./ci/prepare-scripted-decisions.sh
cargo build --workspace
cargo test --workspace
DH_SCRIPTED_REQUIRE_KVM=1 cargo test -p dh-worker --lib --release scripted_stream_ -- --nocapture --test-threads=1
DH_SCRIPTED_REQUIRE_KVM=1 cargo test -p dh-worker --lib --release scripted_unary_capture_error_discards_suffix -- --nocapture --test-threads=1
DH_SCRIPTED_ALLOW_SKIP=0 DH_SCRIPTED_FIXTURE_DIR=target/scripted-decisions-fixture cargo test -p dh-worker --test scripted_decisions --release -- --ignored --nocapture --test-threads=1
rm -f target/scripted-decisions-evidence/evidence.json
DH_SCRIPTED_ALLOW_SKIP=0 DH_SCRIPTED_FIXTURE_DIR=target/scripted-decisions-fixture cargo test -p dh-worker --test scripted_decisions --release linux_scripted_decisions_dhilog_replays_20x -- --ignored --exact --nocapture --test-threads=1
python3 ci/check-scripted-decisions-evidence.py target/scripted-decisions-evidence/evidence.json
```

The focused 20x command is independently reproducible and its body fixes the repeat count at 20 per log; do not expose a lower-count acceptance override. The implementation session must archive the focused replay invocation once. It may run the other eight live tests with --skip linux_scripted_decisions_dhilog_replays_20x to avoid duplicating 40 replays in that session; the unfiltered CI target always includes it. The presence checker guarantees both forms select real tests.

**guest-sdk hosted x86 / its musl lane**, run from the accepted guest-sdk checkout:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
cargo test -p detguest-workloads --bin decision-tree
cargo build --release --target x86_64-unknown-linux-musl -p detguest-agent
cargo build --release --target x86_64-unknown-linux-musl -p detguest-workloads --bin decision-tree
DECISION_FIXTURE_OUT=target/decision-tree-fixture
./image/build-decision-tree-fixture.sh "$DECISION_FIXTURE_OUT"
```

SDK's own workflow currently uses fmt --all; do not copy that flag to the hypervisor. On SDK's ARM lane preserve its existing subset of wire/host/SDK pure tests, not an invented whole-workspace KVM build.

**guest-sdk x86 KVM CI/host:**

```sh
python3 ci/check-decision-tree-test.py
DETGUEST_VM_TESTS=1 cargo test -p detguest-vmtest --test decision_tree_roundtrip --release decision_tree_region_and_branches_roundtrip -- --ignored --exact --nocapture --test-threads=1
```

The new VM test must fail when DETGUEST_VM_TESTS=1 and KVM/artifacts/build prerequisites are missing, following existing m5_inject_roundtrip behavior.

## Evidence and stop/go conditions

Archive test names/counts, fixture source revision/artifact digests, selected core and capability checks, root snapshot identity, script lists, both recorded hashes and 40 replay comparisons as clean test evidence. Hashes may appear; private payloads, physical RAM addresses and host-local paths may not. Missing artifact/SDK pin, skipped live tests, failed required gate or untyped fallback is not acceptance. Proposed gates above have not been executed during planning. Static source inspection and source-tree integrity are the actual planning checks.

## Start-signal and segmentation rules

Inject the single PAD_SET start signal once after a fresh restore of S for full A/B, empty/three-entry exhaustion, the mid-path cleanup scenario and the frame-capture first-query error. Do not inject it on the second Run of a segmented execution: pad state is already nonzero. For the zero-query unused test, restore S and deliberately send NO pad, then use a short fixed icount budget; the guest stays in its wait loop. VerifyReplay receives only S plus the SEALED log, which must already contain exactly one canonical start PAD_SET and the accepted PIO answers. Never reinject pad or pass a script on replay.

For k=4, the common prefix is completed occurrences 0–3 and the first stop is frame_budget=4. Supplying the full A/B scripts to that stop proves unused suffixes do not influence the hash; both report unused=4. The second Run supplies only the remaining four entries and no additional pad. Mid-path cleanup uses a separate three-frame stop so an immediately following empty Run definitely encounters a fourth query. These are new test scenarios over existing Run boundaries, not pending-question pause operations.

## Fork cleanup test and replayable continuation

Add eighth top-level ignored test `linux_scripted_decisions_fork_starts_empty`: restore S; send start once; Run three frames with eight entries and require 3/5 usage. TakeSnapshot(seal_input_log=true) to S3, verifying the first log from S after releasing slots as needed. Restore S3 as parent (segment_icount=0), ForkRequest { parent, count:1, entropy_seeds:[] }; keep exactly two slots for parent+child. Run child with an empty script and no new pad; require FAILED_PRECONDITION/EXHAUSTED index=0/consumed=0. Destroy child first, then frozen parent. Replay happens after both leases are released. Cleanup in error paths is mandatory. Fork directly at a dirty three-frame segment is invalid and is not tested as script cleanup. No pending-question fork is introduced.

The same-runtime 3+empty test deliberately does NOT snapshot, so reset cannot be hidden by a restore factory. Successful 3+5 replay and shared-prefix continuation use a seal/snapshot at each split. Two successful Runs and one later seal are explicitly outside this slice's replay guarantee because runctl pushes final links per stop and DHILOG does not encode those intervening Run boundaries. Documentation examples must show both segment bases and logs. This avoids a general Run-boundary logging redesign.

## Gate identity, evidence and prerequisites

Primary implementation host is x86_64 Linux with KVM. ARM authors may perform C/D pure work but must compile the x86 surfaces before handoff: `rustup target add x86_64-unknown-linux-gnu` and, with nasm available, `cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`. If cross C dependencies require a linker/sysroot, provision the distro x86 cross toolchain first; otherwise use hosted x86 CI. ARM workspace tests alone cannot satisfy W.

Before any Cargo command, provide the same sibling path dependencies as ci.yaml: control-plane, guest-sdk and snapshot-store. This planning checkout lacks control-plane. A future implementation session clones missing siblings from the same owner's repositories and checks expected directories exist; it must not attempt cargo tests against absent metadata. `test -f ../control-plane/crates/determinism-proto/Cargo.toml`, `test -f ../guest-sdk/crates/detguest-host/Cargo.toml`, `test -f ../snapshot-store/crates/snapstore-client/Cargo.toml` are preflight assertions. These dependency checkouts float; the fixture copy alone is pinned.

Name the kvm-intel CI steps `Prepare scripted decisions fixture`, `Scripted decision service regressions`, `Scripted decisions acceptance`, `Scripted decisions replay 20x`, and `Upload scripted decisions evidence`. Future authorized implementation opens its hypervisor PR after local gates so `ci / host` (both matrix lanes) and `ci / kvm-intel` run; this session opens none. The required artifact is `scripted-decisions-evidence`, uploaded using actions/upload-artifact@v4 with `if: always()` and `if-no-files-found: error` from `target/scripted-decisions-evidence/`. Add the new gates and fixture-dependent GS-7 classification to docs/ops/test-partitioning.md. Optional artifact-dependent old live suites remain explicitly unrun if unavailable, never reported passed; required new plain-fixture gates cannot be skipped.

The focused 20x test writes `target/scripted-decisions-evidence/evidence.json` atomically on success, plus a separate sanitized failure record on failure. Schema: `schema_version`, `sdk_revision`, artifact relative filenames/SHA256s, root_snapshot_id, scripts A/B, and `recordings:[{script_id,log_id,recording_hash,end_icount,replays:[{ordinal,observed_hash,observed_icount}]}]`. Two recordings exactly; ordinals 1..20 exactly once per log; each observed hash/counter equals that log's actual live hash and parsed END. Store exact query names and expected/regenerated tuple equality results; never physical addresses or host paths. A NEW `ci/check-scripted-decisions-evidence.py` rejects missing/invalid/incomplete evidence, mismatch or duplicate ordinal. Run it immediately after the focused 20x command; archive its successful CI log with the upload. The unfiltered acceptance test may write a separate `suite-evidence.json`; do not let a stale focused file pass: remove only evidence.json before the focused invocation using `rm -f`.

The test-presence checker also lists and requires exact service names `scripted_stream_nonempty_usage_and_consumption`, `scripted_stream_capture_error_faults_after_consumption`, `scripted_unary_capture_error_discards_suffix` and exact ignored wrong-END test `linux_scripted_decisions_resealed_wrong_end_diverges` (the ninth top-level acceptance name), which invokes the KVM engine negative described in 02. Thus the final integration target has NINE tests; its required-name set includes all seven original names, fork_starts_empty and resealed_wrong_end_diverges. The checker requires nine names. SDK NEW `ci/check-decision-tree-test.py` uses `cargo test -p detguest-vmtest --test decision_tree_roundtrip --release -- --ignored --list`, requires the exact `decision_tree_region_and_branches_roundtrip: test` entry and total=1, then the command above runs that exact ignored name. A zero-test success is failure.

## FILE 05-execution-handoff.md

# 05 — Execution handoff

Current status is Ready as an execution plan; package G delivery gates T in [00](00-overview.md). This is a planning deliverable, not implementation or approval to publish. The current operator will manage plan commits. Do not infer authorization to mutate the read-only sibling, file requests, push or open a PR from this document alone.

## Dependency-ordered work

| Package | Change surface | Prerequisite / gate |
| --- | --- | --- |
| C | proto/hypervisor.proto, dh-proto tests, dh-worker Cargo dependency gating, NEW worker scripted_decisions module/lib declaration, normative API docs, affected struct literals | 01; proto roundtrip + pure script tests on either architecture; check x86 literals compile |
| D | dh-devices detchannel checked answer path and normal/restored/fallback/log-once tests | C contract; device tests anywhere; SDK FaultPlan unchanged |
| W | service RuntimeDetChannel alias/build/downcasts, both Run RPCs, drive_recorded_run wrapper/exit handling/typed errors/cleanup, exact INJECT replay and narrow nanokernel capture fixture | C and D; x86 service/replay tests, no script in snapshot/hash state |
| G | guest-sdk bin/boot fixture/builder/VM test/reuse doc and owner response | Future implementation scope on writable SDK worktree `feat/decision-tree-fixture`; SDK PR merges first; actual merged revision/build evidence gates T |
| T | NEW hypervisor scripted_decisions test target, CI fixture prep/revision pin/test-presence check/workflow step, docs guide | W + usable G pin; all acceptance including 40 replay checks on x86 KVM |

Do not serialize G behind local routing unnecessarily, and do not start T's acceptance against an assumed artifact. One lead integrates shared proto/service files; no parallel edits to the same file. No subagent requirement is imposed on the implementation session by this plan.

First local implementation action: package C in [01](01-script-contract.md). First cross-repo action in future authorized execution: create a writable SDK worktree on the named branch, file local request SD-SDK-01 canonically and implement G per [03](03-guest-fixture-and-cross-repo.md). Merge SDK first, pin/rebuild its actual merged commit, then integrate T. This supersedes the earlier plan-only B1 owner wait; it does not claim a fixture already exists. No new product questions are required.

## Before coding

Read AGENTS/CLAUDE and run bn prime; use Beans for task tracking under that session's authorization. Recheck branch feat/scripted-decisions and recorded baseline/source inventory; preserve unrelated changes. Read the completed independent Fable/Astra reviews and every finding in research/plan-reviews/dispositions.md, including focused three-seat confirmation findings. If code has changed since this evidence snapshot, inspect the changed call paths rather than blindly applying line numbers.

Use [04](04-acceptance-and-gates.md) for the exact commands. Primary implementation host is x86_64 Linux with KVM. Local ARM can run pure contract/device gates and host workspace checks; it must additionally cross-clippy the x86 target or obtain hosted x86 CI compilation, and cannot prove KVM behavior. Provision all sibling dependencies before Cargo metadata (control-plane is absent here). The existing hosted x86/ARM CI gates and self-hosted KVM lane remain required. Do not spend long trying to emulate x86 KVM on the planning machine.

## Integration stop/go

Stop on a new required SDK API change: the selected design needs only a fixture addition, not a FaultPlan trait fork. Stop if script/cursor leaks into serialized/hash state, if any IO buffer/reentry accepts an error placeholder, if a script failure becomes DATA_LOSS, if the fixture needs generic launch beans, or if a mandatory live test skips. Record the concrete blocker and owner; do not add hidden defaults or expand excluded projects to make a gate pass.

A successful recording must have exactly one canonical INJECT answer per consumed entry and no script dependency on replay. The inner Err arm must map sticky decision failures before the generic mapper; the wrapper must extract report/context before clearing the plan on every exit, including a late capture error. Preserve unrelated error/cancellation lifecycle from the matrix in 02. Preserve existing log/replay failures as determinism errors. The normal runtime fault path requires Destroy/Restore for recovery; no answer-later retry is implemented.

Complete C/D/W host gates before wider KVM acceptance. After G/T integration, run all fmt, clippy -D warnings, build and workspace tests in 04 and explicit x86 KVM acceptance once. Run the focused 20x replay command once for its mandatory acceptance artifact; do not repeat already-passing broad gates without a changed implementation or new concern.

## Definition of done for the future implementation

All requested outcomes map to the C/D/W/G/T tests in 04 and pass at their stated locations. SDK owner response, immutable source pin and generated artifact digests are recorded. Both A/B paths and all 40 replay hashes and physical END counters are verified without substitution, with exact regenerated INJECT tuples; changed B repeats twice; shared prefix passes under equal boundaries; exhausted/empty scripts produce typed faults with no fallback answer; unused entries and stream/restore/capture cleanup pass. Guest and consumer docs reproduce the workflow without private data or physical addresses.

The later implementation session then runs the requested review-gauntlet, with its two verified commit/push checkpoints and normal repository session close rules as authorized there. This planning session performs none of those actions. Do not close qai9 based on a plan or on ARM-only tests. Hand off actual commands, outcomes, pins and any unrun gate honestly.

Deferred beans remain lggp, jg6a, h4ti, o7fg, 2gna, orzy, 6e40, ydep and qw6s; do not create duplicates in this planning session. No unrelated follow-up work has been discovered beyond the explicit SDK dependency and listed non-goals.

Final planning delivery checklist: print Ready/Blocked, plan path, plain chosen design/reason, every proposal/refinement seat status including retries/splits/fallbacks, cross-repo pieces/delivery order, actual checks versus proposed gates, and any genuine open question for Matt. Verify --timeout 1800 manifests, independent same-packet seats and final reviewed snapshot hash before changing provenance from pending. No commit/push is authorized in this planning session.

## Required execution report

For every gate in 04, list `run locally`, `CI-run` with job/step/artifact, or `not run` with reason. Never present an artifact-dependent GS-7 or old framebuffer suite as passed merely because compilation passed. New acceptance/service tests require fail-on-missing prerequisites, test-presence checks and evidence validation. Archive `scripted-decisions-evidence` from `ci / kvm-intel`, including 40 per-replay rows, pin and artifact digests. Do not close qai9 until required new gates pass. The implementation PR (under later authorization) is how pull_request-only CI runs; no PR is opened during planning.

Continuation examples must snapshot/seal after each successful stop. Keep same-runtime no-snapshot 3+empty as the cleanup regression. A serviced IN accepts one entry only after exact trace validation and successful append, then copies exactly four IO bytes. Decisions not reaching an IN due to SDK failure are caught by toy query/answer/model counts, not by a worker guarantee. CLI source selection, platform kinds 1–63 and general multi-Run/one-seal replay remain outside scope.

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
