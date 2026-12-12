# 04 — Integration acceptance and quality gates

Package T. Prerequisites C/D/W, accepted SDK package G, a delivered clean SDK commit in the revision pin, and the builder's verified fixture output. All test/script names below marked NEW are proposed implementation deliverables, not commands already run or existing capabilities. No KVM-backed test can execute on this aarch64 planning host.

## Test target and setup

NEW `crates/dh-worker/tests/scripted_decisions.rs`, x86_64 gated, contains ignored live tests using WorkerService over the existing test API/store plumbing. Require `DH_SCRIPTED_FIXTURE_DIR`, default skip policy fail-closed (`DH_SCRIPTED_ALLOW_SKIP=0`); only an explicit developer value 1 permits a printed skip. CI always uses 0. Fail on missing/rw-inaccessible KVM, dirty-ring/counter capability, reserved slot core, fixture files, revision match or checksum mismatch. An ARM invocation must be rejected by the gate command before cargo can pass an empty cfg-gated target. Use file-level #![cfg(target_arch="x86_64")] and top-level test functions with the exact nine names in the table; no enclosing test module changes the focused name. Resolve a relative DH_SCRIPTED_FIXTURE_DIR against the workspace root derived from CARGO_MANIFEST_DIR/../.., never the cargo test process cwd (which is the package directory). For reserved cores reuse DH_M7_ACCEPT_SLOT_CORES and public slot_manager::parse_core_list plus the online/allowed-intersection check pattern in tests/m7_fork_verify.rs::acceptance_slot_cores. Require at least two permitted reserved cores and use two for this test worker; move the generic `acceptance_slot_cores` validation into `tests/common/mod.rs`, and update the two existing private duplicates in m7_fork_verify.rs:634 and m6_full_api_uds.rs:180 to use it. No new core environment or runner provisioning policy.

The NEW scripted_linux_ready_snapshot helper uses common::spawn_store_blocking for the real store and existing common::ensure_cache_entry for kernel/initramfs plus a generated deterministic 4-KiB zero base image. Construct plain BzImage MachineConfig locally, with SDK detchannel/pad/clock/entropy/serial/pv-blk devices; no application-specific M9 launch helper. Use the existing WorkerService/CreateVm patterns from linux_worker_api.rs, masked CPUID from KvmSystem, and two allowed reserved slot cores (one execution slot and capacity for replay). Keep an empty root script. Run(next_sdk_event stream=EventKind::Ready, hard_icount_cap=10_000_000_000), decode the actual returned Ready payload and require unit 0 and region_count>=2. Bound the ENTIRE Ready wait to 10_000_000_000 retired instructions from boot; for earlier nonmatching Ready use the remaining budget, never reset it. HardCap, halt, absent region or budget exhaustion fails. Resolve decision-tree.path by name/layout 1 using ReadGuestMemory, assert every initial byte against the 132-byte model including digests[0], completed=0/status=0, and verify no InjectQuery in root backlog. Take and seal root S; destroy its live lease.

Restore S afresh for each branch with omitted entropy_seed to continue its PRNG. service.rs:4639 initializes restored segment_icount=0 even though public cumulative icount continues from S. Release the startup gate by InjectInputsRequest with one ScheduledEvent: at=AtIcount(1), event=PadSet{port:0,buttons:1}. The existing queued_input_from_proto requires at_icount strictly greater than current SEGMENT icount; do not schedule at S's cumulative icount+1. Both branches use segment icount 1. This is the existing InjectInputs RPC, not a new guest event application path. All later decisions come from the script, not the pad start signal.

For each recording inject that same PAD_SET start signal, then Run(frame_budget=8, hard_icount_cap=2_000_000_000, script, CaptureSpec for the 132-byte path region). Require BUDGET_REACHED, exactly eight frames, status=1, completed=8, and usage total=8/consumed=8/unused=0. Use unary CaptureSpec.ranges with the named path region/layout 1 and length 132, framebuffer=false; this produces RunResponse.feature_bytes (proto/hypervisor.proto:240). ReadGuestMemory of that named region must equal run.feature_bytes. Region-only capture never requires a framebuffer; service.rs:3370-3442 gates framebuffer extraction separately. Seal via TakeSnapshot and extract that segment's actual DHILOG from the real snapshot-store. Check Run.state_hash.hash equals TakeSnapshotResponse.state_hash.hash; do not substitute snapshot identity or a toy digest. Reuse common::input_log_payload(store, response.input_log_id) to fetch/decode the store container into canonical DHILOG. Reuse common::verify_replay_done(svc, S, response.input_log_id), whose request is VerifyReplayRequest{base:Some(S), log:InputLogId(...), bisect_on_divergence:Some(false)}; require terminal VerifyDone.end_state_hash.hash equal the recorded hash, with no Divergence or missing Done. Its total_icount is the segment log axis, so compare it to recorded segment length (Run.icount minus S cumulative icount), not the cumulative Run.icount. Release recording leases before repeated replay or provision the second slot; every VerifyReplay invocation creates/releases its own replay runtime.

Scripts: A is eight kind-64/arg-0 entries. B equals A except decision k=4 (zero-based) has arg=1. Independently compute expected node/branch/digest vectors from the documented guest model. The guest must actually observe each packed answer; inspecting the supplied script alone proves nothing.

## Exact acceptance tests (NEW)

| Test | Required observable result |
| --- | --- |
| `linux_scripted_decisions_two_scripts_diverge` | A/B from identical S produce different final state_hash and different region branches/node/final digest; each region matches the pure model and canonical PORT_INJECT answers. |
| `linux_scripted_decisions_dhilog_replays_20x` | Record A and B once; call VerifyReplay on each log/root pair 20 separate times, with a fresh replay runtime each time and no script input. All 40 completion hashes equal their own recorded Run hash and actual live counter equals parsed END. The strict engine contract in 02 forbids substitution and compares all eight regenerated INJECT tuples; assert exact ordered names/answers in the recording as well. No divergence/skips; save all 40 checks to evidence.json. Repeating the same two recording commands 20 times does not satisfy this test. |
| `linux_scripted_decisions_exhausted_fails_typed` | Three entries cause the fourth query to return FAILED_PRECONDITION, ErrorDetail.code DECISION_SCRIPT_EXHAUSTED, typed reason/index=3/consumed=3/total=3 and query/icount context. Slot Faulted; no successful RunResponse, and further Run, TakeSnapshot and ReadGuestMemory return FAILED_PRECONDITION; DestroyVm succeeds, then RestoreSnapshot(S) and script A succeeds. The public integration target asserts only those API-visible properties, including a zero-entry script. D proves zero rejected PIO_ANSWER records; the x86 service lib sentinel test in 02 proves untouched IO on the fourth request; boundary.rs error propagation proves no following KVM_RUN. Do not add public runtime/log access or read a faulted slot to assert internals here. |
| `linux_scripted_decisions_unused_and_reset` | On one restored runtime run frame_budget=3 with eight entries: consumed=3/unused=5. On THAT same paused runtime an empty next script fails at its first subsequent query, index=0/consumed=0; this detects retention that a completed/spinning guest cannot expose. On a separate fresh execution stop after three frames, seal/snapshot S3 and verify that log from S; then continue the same runtime with the five-entry suffix, no new pad, seal and verify the second log from S3. Each segment Run hash equals only its own sealed log/replay hash; final region equals the full eight-choice model. Never compare segmented final hashes to a monolithic eight-frame Run hash. Also keep nine-entry/eight-frame usage, restore-with-empty and a no-query short budget. Fork is a separate test specified below. |
| `linux_scripted_decisions_shared_prefix_before_k` | Canonical records strictly before the differing k-th answer (exclude enclosing header/trailer/AUX bookkeeping) are byte-identical, including icount stamps. Set cutoff to the seq number of the fifth PORT_INJECT answer in each FULL recording; compare canonical records with seq<cutoff, then separately compare EpochHash AUX records before that seq via records()/aux(). Empty epoch lists are allowed, never claimed as prefix-state proof. Prefix path/digests through k-1 match. For a direct public state_hash assertion, record both branches with identical two-Run segmentation: first frame_budget=k while supplying the full A/B scripts (which differ only in their UNUSED suffix), require A.state_hash == B.state_hash and equal region bytes through completed step k-1 and unused=8-k, then seal/snapshot each branch at k, verify each first log from S, and explicitly resubmit the remaining suffix; seal and verify each second log from its own split snapshot; their post-k paths/hashes diverge. Do not compare hashes across different Run boundaries, which add final links. |
| `linux_scripted_decisions_fork_starts_empty` | Exact snapshot/Verify/destroy/restore-parent/fork1/empty-child/destroy sequence below; no inherited suffix. |
| `linux_scripted_decisions_resealed_wrong_end_diverges` | Re-encode/reseal a real decision log with changed END hash; parse/container valid, strict live replay returns end-state Divergence, never Done/substituted hash. |
| `linux_scripted_decisions_same_branch_repeats` | Two fresh restores and the same A script produce identical final hashes, canonical inputs and region bytes; also repeat the changed B branch twice, as the fork-at-k research boundary requires. |
| `linux_scripted_decisions_frame_capture_error_before_first_frame` | The toy has no framebuffer: RunWithFrameCapture would fail on its first frame capture. Use an EMPTY script after startup release, so the first IN fails before any frame marker; require FAILED_PRECONDITION with raw-prost ErrorDetail.code=DECISION_SCRIPT_EXHAUSTED, nested reason EXHAUSTED, entry_index=Some(0), consumed=0,total=0 and no Done. This exact assertion rejects a framebuffer/setup error. service.rs:5479-5515 opens the stream before any framebuffer access; the framebuffer hook is only called on a FrameMark, so the first IN reaches this exhaustion path. Successful capture neutrality/usage is covered by existing framebuffer service/stream fixtures, extended with new proto fields, nonempty unused usage and the actual positive-consumption nanokernel service test in 02. Do not add a framebuffer to the tiny guest or waive the renderer's current contract. |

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
python3 ci/check-scripted-decisions-tests.py --host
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
export DH_M7_ACCEPT_SLOT_CORES="${DH_M7_ACCEPT_SLOT_CORES:-2-5}"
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

The focused 20x command is independently reproducible and its body fixes the repeat count at 20 per log; do not expose a lower-count acceptance override. The implementation session must archive the focused replay invocation once. It may run the other eight live tests with --skip linux_scripted_decisions_dhilog_replays_20x to avoid duplicating 40 replays in that session; the unfiltered CI target always includes it. The presence checker guarantees both forms select real tests. Its commands are `cargo test -p dh-worker --test scripted_decisions --release -- --ignored --list` for nine ignored top-level names and `cargo test -p dh-worker --lib --release -- --list` for the three NON-ignored KVM service names. Require exact `: test` entries; the service listing must not use --ignored. With DH_SCRIPTED_REQUIRE_KVM=1 all three fail rather than skip if runtime_tests_available is false. Hosted-x86 W rail tests (including checked_pending_out_new_run_uses_entry_zero and inject_in_without_out_maps_query_invalid_not_data_loss) run via the existing `cargo test -p dh-worker --lib service::tests` command.

**guest-sdk hosted x86 / its musl lane**, run from the accepted guest-sdk checkout:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
python3 ci/check-decision-tree-test.py --pure
cargo test -p detguest-workloads --bin decision-tree decision_tree_model_matches_published_state -- --exact
cargo build --release --target x86_64-unknown-linux-musl -p detguest-agent
cargo build --release --target x86_64-unknown-linux-musl -p detguest-workloads --bin decision-tree
DECISION_FIXTURE_OUT=target/decision-tree-fixture
./image/build-decision-tree-fixture.sh "$DECISION_FIXTURE_OUT"
./image/test-decision-tree-fixture-builder.sh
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

Inject the single PAD_SET start signal once after a fresh restore of S for full A/B, empty/three-entry exhaustion, the mid-path cleanup scenario and the frame-capture first-query error. Do not inject it on the second Run of a segmented execution: pad state is already nonzero. For the zero-query unused test, restore S and deliberately send NO pad, then use a short fixed icount budget; the guest stays in its wait loop. For full recordings VerifyReplay receives S plus the SEALED log, which must contain exactly one canonical start PAD_SET at segment icount 1 and the accepted PIO answers. Suffix logs use their split snapshot (S3 or S4), contain ZERO PAD_SET records and only later accepted answers. Never reinject pad or pass a script on replay.

For k=4, the common prefix is completed occurrences 0–3 and the first stop is frame_budget=4. Supplying the full A/B scripts to that stop proves unused suffixes do not influence the hash; both report unused=4. The second Run supplies only the remaining four entries and no additional pad. Mid-path cleanup uses a separate three-frame stop so an immediately following empty Run definitely encounters a fourth query. These are new test scenarios over existing Run boundaries, not pending-question pause operations.

## Fork cleanup test and replayable continuation

The fork scenario is `linux_scripted_decisions_fork_starts_empty`: restore S; send start once; Run three frames with eight entries and require 3/5 usage. TakeSnapshot(seal_input_log=true) to S3. VerifyReplay the first log from S using recording runtime plus one replay slot, wait for replay cleanup, then DestroyVm the recording runtime. Restore S3 as parent (segment_icount=0), ForkRequest { parent, count:1, entropy_seeds:[] }; keep exactly two slots for parent+child. Run child with an empty script and no new pad; require FAILED_PRECONDITION/EXHAUSTED index=0/consumed=0. Destroy child first, then frozen parent. No replay runs while parent and child occupy both slots; prefix replay finishes before restoring/forking the parent. Cleanup in error paths is mandatory. Fork directly at a dirty three-frame segment is invalid and is not tested as script cleanup. No pending-question fork is introduced.

The same-runtime 3+empty test deliberately does NOT snapshot, so reset cannot be hidden by a restore factory. Successful 3+5 replay and shared-prefix continuation use a seal/snapshot at each split. Two successful Runs and one later seal are explicitly outside this slice's replay guarantee because runctl pushes final links per stop and DHILOG does not encode those intervening Run boundaries. Documentation examples must show both segment bases and logs. This avoids a general Run-boundary logging redesign.

## Gate identity, evidence and prerequisites

Primary implementation host is x86_64 Linux with KVM. ARM authors may perform C/D pure work but must compile the x86 surfaces before handoff: `rustup target add x86_64-unknown-linux-gnu` and, with nasm available, `cargo clippy --workspace --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`. If cross C dependencies require a linker/sysroot, provision the distro x86 cross toolchain first; otherwise use hosted x86 CI. ARM workspace tests alone cannot satisfy W.

Before any Cargo command, provide the same sibling path dependencies as ci.yaml: control-plane, guest-sdk and snapshot-store. This planning checkout lacks control-plane. A future implementation session clones missing siblings from the same owner's repositories and checks expected directories exist; it must not attempt cargo tests against absent metadata. `test -f ../control-plane/crates/determinism-proto/Cargo.toml`, `test -f ../guest-sdk/crates/detguest-host/Cargo.toml`, `test -f ../snapshot-store/crates/snapstore-client/Cargo.toml` are preflight assertions. These dependency checkouts float; the fixture copy alone is pinned.

Name the kvm-intel CI steps `Prepare scripted decisions fixture`, `Scripted decision service regressions`, `Scripted decisions acceptance`, `Scripted decisions replay 20x`, and `Upload scripted decisions evidence`. Future authorized implementation opens its hypervisor PR after local gates so `ci / host` (both matrix lanes) and `ci / kvm-intel` run; this session opens none. The required artifact is `scripted-decisions-evidence`, uploaded using actions/upload-artifact@v4 with `if: always()` and `if-no-files-found: error` from `repo/target/scripted-decisions-evidence/` (uses-step paths are relative to GITHUB_WORKSPACE; run steps use working-directory:repo). Add the new gates and fixture-dependent GS-7 classification to docs/ops/test-partitioning.md. Optional artifact-dependent old live suites remain explicitly unrun if unavailable, never reported passed; required new plain-fixture gates cannot be skipped.

All success/failure evidence paths resolve from the workspace root derived from `CARGO_MANIFEST_DIR/../..`, using the same helper as fixture paths; never resolve from the test process cwd. The focused 20x test writes `target/scripted-decisions-evidence/evidence.json` atomically on success, plus a separate sanitized failure record on failure. Schema: `schema_version`, `sdk_revision`, artifact relative filenames/SHA256s, root_snapshot_id, scripts A/B, and `recordings:[{script_id,log_id,recording_hash,end_icount,replays:[{ordinal,observed_hash,verify_done_end_icount,divergence}]}]`. Two recordings exactly; ordinals 1..20 exactly once per log; each observed_hash equals the recorded hash, each verify_done_end_icount equals parsed END, and divergence is null. VerifyDone.total_icount comes from the engine's checked physical counter for INJECT logs after W. Store exact recorded query names; mark tuple equality as `engine_enforced` based on successful strict replay, not a public tuple observation; never physical addresses or host paths. A NEW `ci/check-scripted-decisions-evidence.py` rejects missing/invalid/incomplete evidence, mismatch or duplicate ordinal. Run it immediately after the focused 20x command; archive its successful CI log with the upload. The same test always writes evidence.json in filtered and unfiltered invocations; it does not inspect invocation filters. Do not let a stale focused file pass: remove only evidence.json before the focused invocation using `rm -f`.

The test-presence checker also lists and requires exact service names `scripted_stream_nonempty_usage_and_consumption`, `scripted_stream_capture_error_faults_after_consumption`, `scripted_unary_capture_error_discards_suffix` and exact ignored wrong-END test `linux_scripted_decisions_resealed_wrong_end_diverges` (the ninth top-level acceptance name), which invokes the KVM engine negative described in 02. Thus the final integration target has NINE tests; its required-name set includes all nine table names. The checker requires nine names. SDK NEW `ci/check-decision-tree-test.py` uses `cargo test -p detguest-vmtest --test decision_tree_roundtrip --release -- --ignored --list`, requires the exact `decision_tree_region_and_branches_roundtrip: test` entry and total=1, then the command above runs that exact ignored name. A zero-test success is failure.

## CI preparation mechanics (future workflow edits)

All run steps below use `working-directory: repo`. First step `id: scripted_pin` reads `ci/scripted-decisions-guest-sdk.rev`, requires exactly one full 40-hex revision and writes `sdk_sha=<revision>` to GITHUB_OUTPUT. Use this run body for scripted_pin:

```sh
python3 - <<'PYPIN'
import os, pathlib, re
revision=pathlib.Path('ci/scripted-decisions-guest-sdk.rev').read_text().strip()
assert re.fullmatch('[0-9a-f]{40}',revision), 'invalid fixture revision pin'
with open(os.environ['GITHUB_OUTPUT'],'a') as out: out.write('sdk_sha='+revision+'\n')
PYPIN
```

Next use actions/checkout@v4 for the same-owner guest-sdk repository, `path: guest-sdk-fixture`, `ref: ${{ steps.scripted_pin.outputs.sdk_sha }}`. After that checkout, step `id: scripted_image` computes an output with this exact algorithm:

```sh
python3 - <<'PYIMAGE'
import hashlib, os, pathlib, subprocess
sdk=pathlib.Path('../guest-sdk-fixture')
files=subprocess.check_output(['git','-C',str(sdk),'ls-files','-z','image']).split(b'\0')
h=hashlib.sha256()
for name in sorted(x for x in files if x):
    h.update(name); h.update(b'\0'); h.update((sdk/os.fsdecode(name)).read_bytes()); h.update(b'\0')
with open(os.environ['GITHUB_OUTPUT'],'a') as out: out.write('image_sha256='+h.hexdigest()+'\n')
PYIMAGE
for t in gcc g++ make ar ld musl-gcc flex bison bc cpio xz depmod curl patch flock nasm sha256sum tar; do
  command -v "$t" >/dev/null || exit 1
done
```

Require libelf/libssl development headers/libraries in runner provisioning as listed above, before this preflight; do not use a many-minute kernel build as the first dependency probe. actions/cache@v4 uses `path: repo/target/scripted-decisions-fixture/image-workspaces/` and key `scripted-fixture-${{ runner.os }}-${{ runner.arch }}-${{ steps.scripted_pin.outputs.sdk_sha }}-${{ steps.scripted_image.outputs.image_sha256 }}`; no broad restore key may bypass source validation. Run prepare after this cache step, validate all metadata/digests even after a hit. Upload uses `repo/target/scripted-decisions-evidence/`, never a uses-step path relative to a run-step cwd.

Shared test helpers `acceptance_slot_cores` and `scripted_linux_ready_snapshot` belong in the existing x86-only common module. All current callers compile common only inside x86-gated integration crates; preserve that arrangement. Mark new helper items cfg(x86_64) and per-item allow(dead_code) to follow existing common helper practice (common/mod.rs:24), not a module-wide lint suppression. The pure golden model test belongs in ungated scripted_decisions::tests as `scripted_decision_tree_model_golden_vectors` and is run on both hosted architectures by the command in 01/04.

## Pure-test presence gates (C and G, both hosted architectures where supported)

Implement `--host` in the hypervisor checker as part of C; T extends its default KVM mode. `--host` invokes `cargo test -p dh-worker --lib scripted_decisions -- --list` and requires these exact ten `scripted_decisions::tests::` names: validates_workload_bounds_and_explicit_proceed, rejects_lossy_encoding_and_oversized_script, consumes_occurrences_not_names_or_iseq, exhaustion_and_missing_decide_latch_first_error, reports_unused_and_resets_between_runs, decision_error_status_table_roundtrips, staged_choice_advances_only_after_commit, duplicate_decide_preserves_accepted_count, finish_errors_are_sticky_and_first_wins, scripted_decision_tree_model_golden_vectors. Require each exactly once and at least ten selected tests; additional meaningful pure cases may be added. Run on hosted ARM and x86 before the pure filter test. The KVM mode lists all nine ignored integration names, separately lists the exact focused replay filter (one selected name), and lists non-ignored --lib tests for three exact service names; it rejects missing/duplicate names or zero matches. Do not use --ignored for the service or pure list.

SDK checker `--pure` requires exact top-level bin test decision_tree_model_matches_published_state and at least one selected pure test. Default SDK checker verifies both bin and ignored VM listings. Run the pure test with --exact as above. SDK hosted ARM uses its existing pure-crate subset; the new guest-bin model/test-discovery command runs on SDK hosted x86, while hypervisor's independent pure model runs on both architectures.

Set the new kvm-intel scripted steps env `DH_M7_ACCEPT_SLOT_CORES: "2-5"`, matching existing ci.yaml:122. Local hosts may override only with an actually reserved/allowed list; the shared validator rejects unavailable cores and the worker uses two.
