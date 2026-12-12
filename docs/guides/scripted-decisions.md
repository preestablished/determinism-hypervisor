# Scripted decisions

`Run` and `RunWithFrameCapture` accept a finite ordered `decision_script`.
Each serviced guest INJECT query consumes the next entry, independent of its
name or sequence number. This intentionally breaks omitted-script callers:
the first query with an empty script fails instead of silently Proceeding.
Rebuild clients against `proto/hypervisor.proto`.

Entries are `{kind:0,arg:0}` for explicit Proceed, or workload kinds 64..255
with arguments 0..16777215. Platform kinds 1..63 are excluded. Maximum length
is 65,536. Validation occurs before slot mutation. Successful responses,
including streaming Done, contain `decision_script_usage {total,consumed,unused}`.
Unused choices are discarded on every exit. After a successful stop, send the
remaining suffix explicitly from that boundary. After a fault, Restore the last
sealed snapshot and resubmit its script; aborted-attempt counts are diagnostic
and cannot serve as a continuation cursor for the restored guest.

Invalid encodings return INVALID_ARGUMENT / DECISION_SCRIPT_INVALID. A nonempty
script without detchannel returns FAILED_PRECONDITION /
DECISION_SCRIPT_NO_DETCHANNEL and leaves Paused. Exhaustion returns
FAILED_PRECONDITION / DECISION_SCRIPT_EXHAUSTED; invalid query protocol returns
FAILED_PRECONDITION / DECISION_QUERY_INVALID. Decode raw prost ErrorDetail from
Status.details, including DecisionScriptFailure (reason, optional entry index,
accepted counts, optional query identity, point name and segment instruction
count). ErrorDetail.icount is cumulative. Runtime decision failures fault the
slot before the unanswered IN completes. Destroy and Restore to recover.
Streaming emits Err without Done. Existing log/determinism errors keep DATA_LOSS;
unrelated capture errors and cancellation keep their existing lifecycle. A late
unary capture failure leaves the advanced slot Paused without guaranteed usage;
Restore a known sealed checkpoint before retrying an uncertain suffix.

## Plain decision-tree fixture

The fixture source is guest-sdk `docs/workloads/decision-tree.md` at
`40a2501449d799b08925f448d41834faee4ba5cf`. Its source pin is
`ci/scripted-decisions-guest-sdk.rev`. Workspace dependencies in `../guest-sdk`,
`../control-plane` and `../snapshot-store` float; only the separate fixture
checkout is pinned. The acceptance fixture needs no application image.

Use a clean separate checkout at that exact commit. Replace `OWNER` with the
same repository owner as this hypervisor:

```sh
git clone https://github.com/OWNER/guest-sdk ../guest-sdk-fixture
git -C ../guest-sdk-fixture checkout --detach "$(cat ci/scripted-decisions-guest-sdk.rev)"
DH_SCRIPTED_SDK_DIR=../guest-sdk-fixture \
  DECISION_FIXTURE_OUT=target/scripted-decisions-fixture \
  ./ci/prepare-scripted-decisions.sh
```

Run on native x86_64 Linux. Provision build-essential, musl-tools, flex, bison,
bc, libelf-dev, libssl-dev, cpio, xz-utils, kmod, curl, patch, util-linux, nasm
and pkg-config, plus Rust's x86_64-unknown-linux-musl target. The script fails
preflight if tools or development packages are missing. The pinned SDK builder
builds the agent and static guest, then Linux and initramfs in a locked,
output-owned image workspace. It downloads Linux from cdn.kernel.org. No Docker
is needed. It emits bzImage, initramfs.cpio and fixture.json with source revision
and SHA256s. Every preparation validates metadata and checksums even on cache hits.
CI caches only image-workspaces under the fixture output, keyed by OS,
architecture, SDK revision and the sorted relative image input bytes.

The guest publishes `decision-tree.path`, layout 1, length 132. Ready must have
unit 0 and at least two regions. Before release, the region is version 1, N=8,
completed=0, status=0, eight zero answers/branches, node=0 and the FNV basis.
After restoring the root snapshot, release its pad start gate once with
InjectInputs `{at_icount:1,pad_set:{port:0,buttons:1}}`. This is segment-relative,
not the snapshot's cumulative count. The guest then queries
`decision-tree.step.0` through `.7`, with one frame per completed choice.

Script A is eight `{kind:64,arg:0}` entries. Script B changes only entry 4
(zero-based) to `{kind:64,arg:1}`. Use Run with frame_budget=8,
hard_icount_cap=2000000000, and a region-only CaptureSpec for
`decision-tree.path`, layout 1, offset 0, len 132, framebuffer=false.
Run.feature_bytes must equal the named ReadGuestMemory region. The guest has
no framebuffer. Do not use successful framebuffer capture as its stop condition.

The serialized bytes are little-endian: version, N, completed, status (four
u32s), answers[8] (u32s), branches[8] (bytes), node (u32), digests[9] (u64s).
Decode bytes explicitly; the digest array is unaligned. The packed u32 answer is
`kind | (arg << 8)`, with kind in bits 0..7 and arg in bits 8..31; Proceed is zero. Start node=0 and
hash=0xcbf29ce484222325. For step i, branch is arg for kind 64 (0 or 1),
or 0 for Proceed. Set node=2*node+1+branch, then hash the little-endian u32
sequence i, packed answer, node using FNV-1a64 with wrapping multiply
1099511628211. Digests[0] is the basis. A finishes at node 255, digest
5b448a795c2972af; B at node 263, digest ede6d494287538d6. Completed is published
last and status becomes 1 before frame eight. The SDK guide contains a decoder;
the independent hypervisor model checks every intermediate digest.

## Record, split and replay

The executable walkthrough is `crates/dh-worker/tests/scripted_decisions.rs`.
Its shared `scripted_linux_ready_snapshot` helper builds a plain BzImage config
with 128 MiB RAM, SDK devices and a zero base block image, waits at most 10 billion
instructions for Ready, validates the initial named region, seals root S and
destroys its live lease. Each recording restores S with omitted entropy_seed,
releases the gate and supplies A or B. TakeSnapshot seals the successful Run;
its state_hash must equal Run.state_hash. VerifyReplay takes only S and the
sealed input_log_id. It takes no script. INJECT replay checks exact answer
positions, physical END counter, virtual time, live chain hash and regenerated
answer tuples. Recorded header hashes cannot stand in for live hashes.

For continuation, Run three frames, seal/snapshot S3, verify the first log from
S, then send the five-entry suffix with no new pad. Seal again and verify the
second log from S3. Compare each Run hash only to its own sealed log and replay.
Multiple successful Runs under one later seal are outside this slice's replay
guarantee. Fork only from a sealed split snapshot and send a fresh child script.
No interactive answer-later API is provided. A successful budget stop can leave
an OUT pending before its matching IN; entry zero of the next explicitly supplied
script answers that carried occurrence before any later query.

## Gates and evidence

On either host architecture, with workspace siblings provisioned:

```sh
python3 - <<'PYFMT'
import json, subprocess
metadata = json.loads(subprocess.check_output(
    ['cargo', 'metadata', '--format-version=1', '--no-deps'], text=True))
members = set(metadata['workspace_members'])
command = ['cargo', 'fmt', '--check']
for package in metadata['packages']:
    if package['id'] in members:
        command.extend(['--package', package['name']])
subprocess.run(command, check=True)
PYFMT
python3 ci/check-scripted-decisions-tests.py --host
cargo test -p dh-proto
cargo test -p dh-worker --lib scripted_decisions
cargo test -p dh-devices detchannel
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
```

The fmt wrapper selects workspace members only. Do not use cargo fmt --all,
which also formats sibling dependencies.
ARM can cross-clippy the x86 GNU target with a cross C toolchain and nasm.
ARM cannot execute Intel KVM acceptance.

On a provisioned x86 KVM host, reserve at least two online/allowed cores through
DH_M7_ACCEPT_SLOT_CORES (CI uses 2-5). Keep DH_SCRIPTED_ALLOW_SKIP=0. The default
acceptance behavior is to fail if KVM, dirty rings, counters, cores, fixture or
checksums are unavailable. Only an explicit developer value 1 permits skipping.

```sh
set -euo pipefail
export DH_M7_ACCEPT_SLOT_CORES="${DH_M7_ACCEPT_SLOT_CORES:-2-5}"
export DH_SCRIPTED_FIXTURE_DIR="${DH_SCRIPTED_FIXTURE_DIR:-target/scripted-decisions-fixture}"
python3 ci/check-scripted-decisions-tests.py
DH_SCRIPTED_REQUIRE_KVM=1 cargo test -p dh-worker --lib --release scripted_stream_ -- --nocapture --test-threads=1
DH_SCRIPTED_REQUIRE_KVM=1 cargo test -p dh-worker --lib --release scripted_unary_capture_error_discards_suffix -- --nocapture --test-threads=1
DH_SCRIPTED_ALLOW_SKIP=0 cargo test -p dh-worker --test scripted_decisions --release -- --ignored --nocapture --test-threads=1
rm -f target/scripted-decisions-evidence/evidence.json
DH_SCRIPTED_ALLOW_SKIP=0 cargo test -p dh-worker --test scripted_decisions --release linux_scripted_decisions_dhilog_replays_20x -- --ignored --exact --nocapture --test-threads=1
python3 ci/check-scripted-decisions-evidence.py target/scripted-decisions-evidence/evidence.json
```

`ci / kvm-intel` names the preparation, service regression, acceptance, replay
20x and upload steps explicitly. Preparation and acceptance have 60-minute
limits. The presence checker requires all nine ignored tests, the exact focused
replay test, and four non-ignored capture/protocol service tests. The focused test clears stale success/failure records before setup. On success it
writes evidence.json atomically with both scripts, source/artifact provenance,
root identity, recorded hashes and 40 per-replay hash/physical-counter rows.
Tuple equality is labeled engine_enforced, not exposed as a public tuple RPC.
A sanitized failure.json is written on replay-test failure. CI removes stale
success evidence before the focused invocation and rejects incomplete evidence.
The always-run artifact upload is `scripted-decisions-evidence`; missing files
fail. Retrieve it from the CI run, and retain the evidence validator's log.

Prospective orchestrator, history and LLM consumers can supply finite choices
and retain canonical answer logs using this API and fixture. Runtime model
sampling, response payload tapes, generic launchers and interactive decision
pauses are separate work.

For a custom fixture directory, export `DH_SCRIPTED_FIXTURE_DIR` for both Cargo
and the evidence checker. The test validates private staged artifact copies;
the checker requires the same fixture variable and independently re-hashes the
prepared fixture before comparing the reported provenance. Keep those published
artifacts unchanged between replay and validation; republishing requires new
replay evidence. The uploaded fixture.json describes the actual booted
artifacts.
