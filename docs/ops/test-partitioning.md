# Test partitioning: what runs where (bead b0h)

Two hardware classes run this repo's gates. Most Rust test entries are part
of `cargo test --workspace`; the live Rust legs self-skip when `/dev/kvm` is
not usable (open rw probe), so that command is correct everywhere. Rows
marked operator-run are explicit commands and may require lab-host-only tools
such as `stress-ng`.

## Host-runnable (any machine — Linux/aarch64/CI hosted runners; macOS
## is EXPECTED to work via the rust-lld linker fallback in
## tests/nanokernel/build.rs but is not exercised in CI)

| What | Where | Notes |
|---|---|---|
| All pure unit tests | `cargo test --workspace` | devices, dhilog, config/hash preimages, agenda/vt math, verify harnesses |
| CoW contract over the ws4 fixtures | `cargo test -p dh-vmm --test blk_fixture` | real PvBlk + FileBase, no KVM |
| Channel interop (real detguest-host attach/drain) | `cargo test -p nanokernel --test channel_interop` | mock guest memory |
| ELF shape + asm constant pins | `cargo test -p nanokernel` | needs `nasm` (build.rs assembles the guests; cross-assembles fine on arm) |
| Drift-check script logic | `bash ci/check-determinism-class.sh` | compares against the LIVE host — only meaningful on the lab box, but parses anywhere |
| R12 joint tests vs the REAL snapshot-store | `cargo test -p determinism-tests --test store_joint` | spawns `snapstore-server` in-process on a TempDir over UDS (decision: docs/decisions/snapstore-server-for-tests.md) — needs only the `../snapshot-store` checkout, no provisioning, no KVM |
| Phase-2 exit-gate reference | [`docs/phase-2-exit-gate.md`](../phase-2-exit-gate.md) | reference record, not a command: as-built snapshot/fork/replay notes, frozen-format anchors, measured perf numbers, and ownership split vs sibling repos |
| aarch64 build/clippy | `cargo clippy --workspace --all-targets --target aarch64-unknown-linux-gnu -- -D warnings` | KVM modules are `cfg(target_arch = "x86_64")`-gated. On an arm host this just works (CI's arm lane runs natively). On an x86 Linux box you need `rustup target add aarch64-unknown-linux-gnu` plus a cross C toolchain — see "aarch64 cross C toolchain on x86" below |

### aarch64 cross C toolchain on x86

The dep tree has C in it (blake3 NEON; zstd-sys via snapstore-client), so the
aarch64 cross-check needs a C compiler that can target aarch64:

- **With sudo**: `sudo apt install gcc-aarch64-linux-gnu`, then
  `CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc cargo clippy --target aarch64-unknown-linux-gnu ...`
- **Without sudo**: clang + user-extracted glibc headers work because clippy
  only *checks* — headers suffice, no cross linker needed:

  ```bash
  apt-get download libc6-dev-arm64-cross linux-libc-dev-arm64-cross
  dpkg -x libc6-dev-arm64-cross_*.deb  $HOME/.local/aarch64-cross
  dpkg -x linux-libc-dev-arm64-cross_*.deb $HOME/.local/aarch64-cross
  CC_aarch64_unknown_linux_gnu=clang \
  CFLAGS_aarch64_unknown_linux_gnu="--target=aarch64-unknown-linux-gnu -isystem $HOME/.local/aarch64-cross/usr/aarch64-linux-gnu/include" \
  AR_aarch64_unknown_linux_gnu=llvm-ar-18 \
  cargo clippy --workspace --all-targets --target aarch64-unknown-linux-gnu -- -D warnings
  ```

## M9 Linux artifact inputs

Linux acceptance tests do not commit large guest artifacts. Operators stage the
reference-workload outputs outside this repo and point tests at them with exactly
these environment variables:

| Env var | Required shape |
|---|---|
| `DH_M9_BZIMAGE` | Regular file: pinned Linux `bzImage` |
| `DH_M9_INITRAMFS` | Regular file: deterministic initramfs containing `/init` |
| `DH_M9_BASE_IMAGE` | Regular file: deterministic writable base image for the VM |
| `DH_M9_GAME_IMAGE` | Regular file: read-only game image exposed in-guest as `/dev/vdb` |
| `DH_M9_IMAGE_CACHE` | Existing directory: worker image cache keyed by lowercase BLAKE3 hex |

`DH_M9_INITRAMFS` must be the reference-workload guest image, not the M2
smoke/autostart image. Its baked `/etc/detguest/boot.toml` is part of the
artifact contract and must declare:

- `boot_toml_version = 1`
- `[autostart] unit = <reference-workload unit id>`
- the autostart unit's `[unit.control]` with
  `protocol = "refwork-ctl"`, `proto_version = 1`, and
  `game_dev = "/dev/vdb"`
- `[[expected_region]]` entries for `wram`, `framebuffer`, and `meta`, each
  with `layout_version = 1`

The host-only fixture probe and worker M9 acceptance both preflight this
manifest before creating KVM so a smoke initramfs fails as an artifact error
rather than as a replay mismatch:

```bash
DH_M9_ALLOW_SKIP=0 \
cargo test -p determinism-tests --test linux_fixture_contract -- --ignored --nocapture
```

Recommended staging layout on the `kvm-intel` box (epoch 0.2.3, bundle
`workload-image-0.2.0`; the versioned root replaces the old unversioned
`~/.cache/dh-m9/reference-workload/{bzImage,initramfs.cpio}` pair, which now
holds only the operator-cached `base.img`/`game.img`):

```bash
dist_version=0.2.0                      # reference-workload manifest meta.version
bundle="<reference-workload bundle dir>/workload-image-$dist_version"
dist_root="$HOME/.cache/dh-m9/dist-$dist_version"
install -d -m 0755 "$dist_root"
cp "$bundle/bzImage" "$bundle/initramfs.cpio.zst" "$bundle/workload-image.yaml" "$dist_root/"
( cd "$dist_root" && zstd -d -k initramfs.cpio.zst )        # DH_M9_INITRAMFS must be the DECOMPRESSED cpio
cpio -it < "$dist_root/initramfs.cpio" | grep -q usr/bin/refwork-harness   # reference-workload guest, not a smoke image
# staging-stamp.txt: manifest identity + per-file BLAKE3s (read by the image guard)
m9_artifact_root="$HOME/.cache/dh-m9/reference-workload"
export DH_M9_BZIMAGE="$dist_root/bzImage"
export DH_M9_INITRAMFS="$dist_root/initramfs.cpio"
export DH_M9_BASE_IMAGE="$m9_artifact_root/base.img"
export DH_M9_GAME_IMAGE="$m9_artifact_root/game.img"
export DH_M9_IMAGE_CACHE="$HOME/.cache/dh-m9/image-cache"
mkdir -p "$DH_M9_IMAGE_CACHE"
```

`staging-stamp.txt` (key=value, mode 0644, no private values) records
`bundle_version`, `manifest_git_rev`, `manifest_emu_version`,
`manifest_kernel_blake3`, `manifest_initramfs_zst_blake3`,
`staged_bzimage_blake3`, `staged_initramfs_cpio_blake3`,
`staged_initramfs_zst_blake3`, `staged_at`, `staged_by_host` (manifest values
via `grep` on `workload-image.yaml`, hashes via `b3sum`). `dh-m9-ready-handoff`
compares it and the four staged hashes against the corpus `expected.txt`
before any KVM work; `dh-workerd serve --staging-stamp` re-checks it at start
(`docs/ops/rom-bridge-o73-ready-snapshot.md`).

M9 test helpers in `tests/determinism/tests/common/mod.rs` and
`crates/dh-worker/tests/common/mod.rs` fail loudly when a Linux acceptance test
is requested and any required artifact is missing or has the wrong file type.
Final M9 gates must not accept `*_ALLOW_SKIP=1`; a missing artifact is a failed
gate, not a skip.

For worker-service tests, register artifacts into `DH_M9_IMAGE_CACHE` before
building `MachineConfig`: BLAKE3-hash each staged file and copy/link it to
`$DH_M9_IMAGE_CACHE/<lowercase-blake3-hex>`, matching
`dh_worker::image_resolver::cache_key`. The original staged paths are operator
inputs; the image-cache entries are the bytes the worker resolves for
`CreateVm`. Worker runtimes detach verified base-image bytes into owned
process memory before pv-blk reads them, so later cache-entry changes do not
affect an already-created runtime.

## M9 Linux gate classification

The legacy M9 Linux artifact gates listed below depend on staged `DH_M9_*`
artifacts, live KVM, and deliberate scheduling; they are not required CI.
Their 100-child Linux M7 canary runs in `nightly-drift.yaml`; the full M9
evidence commands remain operator-run. The separate scripted-decisions Linux
fixture is required in `ci / kvm-intel`; see [Scripted decisions](#scripted-decisions).

Every command in this section requires the staging block above, plus
`DH_M9_ALLOW_SKIP=0`. Commands using the worker service also require the
`DH_M9_IMAGE_CACHE` directory to exist and contain the artifact cache entries.

| Gate | Classification | Command |
|---|---|---|
| Linux fixture contract | Operator-run preflight | `DH_M9_ALLOW_SKIP=0 cargo test -p determinism-tests --test linux_fixture_contract -- --ignored --nocapture` |
| Linux boot-to-READY identity | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo test -p determinism-tests --test linux_ready --release -- --ignored --nocapture` |
| Linux Phase 1 CLI gate | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo run -p dh-cli -- gate --linux --runs 100 --bzimage "$DH_M9_BZIMAGE" --initramfs "$DH_M9_INITRAMFS" --base-image "$DH_M9_BASE_IMAGE" --game-image "$DH_M9_GAME_IMAGE"` |
| Linux landing/counting | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo test -p determinism-tests --test linux_landing_counting --release -- --ignored --nocapture` |
| Linux timer/IRQ determinism | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo test -p determinism-tests --test linux_timer_determinism --release -- --ignored --nocapture` |
| Linux M4 snapshot/restore/fork transparency | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 DH_M9_GUEST=linux cargo test -p dh-worker --test m4_transparency --release linux -- --ignored --nocapture` |
| Linux M5 frame scheduling | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 DH_M9_GUEST=linux cargo test -p dh-worker --test m5_frame_scheduling --release linux -- --ignored --nocapture` |
| Linux M5 guest-driven pv-blk loopback | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 DH_M9_GUEST=linux cargo test -p dh-worker --test m5_net_loopback --release linux -- --ignored --nocapture` |
| Linux M5 corpus reverify | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo test -p dh-worker --test m5_record_replay --release linux_m5_record_replay_post_ready_corpus_reverifies -- --ignored --nocapture` |
| Linux worker API | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo test -p dh-worker --test linux_worker_api --release -- --ignored --nocapture` |
| Linux GS-7 inject-point replay | Optional artifact-dependent acceptance; see [Scripted decisions](#scripted-decisions) for compile coverage | `DH_M9_ALLOW_SKIP=0 cargo test -p dh-worker --test gs7_inject_replay --release linux_gs7_inject_points_verify_replay_from_dhilog -- --ignored --nocapture` |
| Linux RunWithFrameCapture (capture-neutrality C5, cancel, watchdog, live inject) | Operator-run acceptance — REQUIRED before shipping any frame/capture/hash-path change: the normative C5 neutrality of the real framebuffer-reading hook is only exercised here | `DH_M9_ALLOW_SKIP=0 cargo test -p dh-worker --test frame_capture_stream --release -- --ignored --nocapture --test-threads=1` |
| Linux play-path perf smoke (streamed-vs-per-frame fps ratio) | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 cargo test -p dh-worker --test play_perf_smoke --release -- --ignored --nocapture` |
| Linux M7 nightly canary | Nightly | `DH_M9_ALLOW_SKIP=0 DH_M7_ACCEPT_GUEST=linux DH_M7_ACCEPT_JOBS=100 DH_M7_ACCEPT_SLOT_CORES=2-5 DH_M7_ACCEPT_ALLOW_SKIP=0 taskset -c "$DH_M7_ACCEPT_SLOT_CORES" cargo test -p dh-worker --test m7_fork_verify --release m7_accept_1000_seeded_forks_verify_replay_all -- --ignored --nocapture` |
| Linux M7 full fork/VerifyReplay | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 DH_M7_ACCEPT_GUEST=linux DH_M7_ACCEPT_JOBS=1000 DH_M7_CROSS_CHECKS=10 DH_M7_ACCEPT_SLOT_CORES=2-5 DH_M7_ACCEPT_ALLOW_SKIP=0 taskset -c 2-5 cargo test -p dh-worker --test m7_fork_verify --release -- --ignored --nocapture --test-threads=1` |
| Linux M7 cross-slot rerun determinism | Operator-run acceptance | `DH_M9_ALLOW_SKIP=0 DH_M7_ACCEPT_GUEST=linux DH_M7_ACCEPT_JOBS=1000 DH_M7_CROSS_CHECKS=10 DH_M7_ACCEPT_SLOT_CORES=2-5 DH_M7_ACCEPT_ALLOW_SKIP=0 taskset -c 2-5 cargo test -p dh-worker --test m7_fork_verify --release m7_accept_cross_slot_rerun_10_seeded_forks_identical_refs -- --ignored --nocapture` |

Producer evidence reviewed for this classification:

| Bead | Evidence summary |
|---|---|
| `4s9.22` | `dh-cli` Linux boot/run/gate entry points accepted with artifact-backed Linux gate runs; default `dh-cli gate` remained nanokernel. |
| `4s9.23` | `linux_ready` accepted with no-skip artifact-backed cold boot identity evidence. |
| `4s9.24` | Linux Phase 1 CLI gate accepted with `--runs 100`, identical READY identity, config hash, and post-READY budget hash. |
| `4s9.25` | `linux_timer_determinism` accepted across 100 cold Linux cases with identical delivered icount list, vector/source metadata, and final state hash. |
| `4s9.26` | `linux_landing_counting` accepted with 100 exact post-READY targets, identical tuples across cold boots, and timer-adjacent metadata. |
| `4s9.27` | Linux M5 post-READY record/replay corpus accepted; `linux_m5_record_replay_post_ready_corpus_reverifies` replaced the guard and passed with nonzero epoch verification. |
| `4s9.28` | Linux M4/M5 worker regressions accepted: M4 transparency, frame-budget/frame marks, and guest-driven pv-blk loopback all passed with no-skip staged artifacts. |
| `4s9.29` | Linux M7 full 1000-child acceptance and cross-slot rerun passed under `taskset -c 2-5`; nightly Linux 100-child canary was added while preserving the nanokernel canary. |
| `4s9.30` | Linux worker API accepted for CreateVm, Run-to-Ready, StreamGuestEvents, Snapshot, Restore, Fork, child Run, and VerifyReplay. |
| `determinism-hypervisor-bid` | Added the ignored Linux GS-7 inject-point replay gate. It requires sibling guest-sdk/reference-workload fixture traffic: multiple post-READY `InjectQuery` events, matching `PORT_INJECT` `PIO_ANSWER` DHILOG records, one workload-observed decision proof LogLine with prefix `gs7.inject_decisions=`, at least two distinct non-`Proceed` decisions, and VerifyReplay `Done` from the READY snapshot using only the DHILOG. |

## kvm-intel-gated (the lab box / self-hosted runner ONLY)

These legacy probes self-skip elsewhere; on the box they run for real.
The separate scripted-decisions gates below fail when prerequisites are missing:

| What | Command | ~Time |
|---|---|---|
| M0 boot acceptance + SSE probe | `cargo test -p dh-cli --test boot_hello` | <1s |
| Skid histogram gate | `cargo test -p dh-cli --test skid_gate` (or `dh-cli skid --samples N`) | ~1s |
| M3 run-twice regression (1e9 ×2) | `cargo test -p determinism-tests --test regression` | ~4s |
| Timer determinism battery (100 runs) | `cargo test -p determinism-tests --test timer_determinism` | ~95s |
| IF=0 deferral | `cargo test -p determinism-tests --test if0_deferral` | ~32s |
| §3.1 counting empirics (R2) | `cargo test -p determinism-tests --test counting_semantics --test counting_smoke` | <1s |
| M2 landing precision (10k targets + REP torture) | `cargo test -p determinism-tests --test landing_precision` | ~71s |
| M1 device-surface acceptance | `cargo test -p determinism-tests --test m1_acceptance` | <1s |
| Phase-1 gate (one command) | `cargo run -p dh-cli -- gate [--runs N]` | ~32s at 100 runs |
| M6 grpcurl + metrics smoke | [`docs/ops/m6-grpcurl-metrics-smoke.md`](./m6-grpcurl-metrics-smoke.md) | operator-run |
| M9 Linux acceptance gates | Export `DH_M9_BZIMAGE`, `DH_M9_INITRAMFS`, `DH_M9_BASE_IMAGE`, `DH_M9_GAME_IMAGE`, and `DH_M9_IMAGE_CACHE` as above, then run the exact commands in [M9 Linux gate classification](#m9-linux-gate-classification) | operator-run; no `*_ALLOW_SKIP=1` for final gates |
| M7 nightly fork/VerifyReplay canary, nanokernel/default | `DH_M7_ACCEPT_JOBS=100 DH_M7_ACCEPT_SLOT_CORES=2-5 cargo test -p dh-worker --test m7_fork_verify --release -- --ignored --nocapture` | scheduled in `nightly-drift.yaml`; preserves `pad_echo` coverage |
| M7 nightly fork/VerifyReplay canary, Linux | Export the `DH_M9_*` artifact variables above, then run `DH_M9_ALLOW_SKIP=0 DH_M7_ACCEPT_GUEST=linux DH_M7_ACCEPT_JOBS=100 DH_M7_ACCEPT_SLOT_CORES=2-5 DH_M7_ACCEPT_ALLOW_SKIP=0 taskset -c "$DH_M7_ACCEPT_SLOT_CORES" cargo test -p dh-worker --test m7_fork_verify --release m7_accept_1000_seeded_forks_verify_replay_all -- --ignored --nocapture` | scheduled in `nightly-drift.yaml`; boots M9 Linux to READY once and verifies 100 fork children |
| M7 fork/VerifyReplay acceptance, nanokernel/default | `DH_M7_ACCEPT_SLOT_CORES=2-5 cargo test -p dh-worker --test m7_fork_verify --release -- --ignored --nocapture` | long; `pad_echo` path |
| M7 fork/VerifyReplay acceptance, Linux | Export the `DH_M9_*` artifact variables above, then run `DH_M9_ALLOW_SKIP=0 DH_M7_ACCEPT_GUEST=linux DH_M7_ACCEPT_JOBS=1000 DH_M7_CROSS_CHECKS=10 DH_M7_ACCEPT_SLOT_CORES=2-5 DH_M7_ACCEPT_ALLOW_SKIP=0 taskset -c 2-5 cargo test -p dh-worker --test m7_fork_verify --release -- --ignored --nocapture --test-threads=1` | primary Linux M7 gate; 1000 fork children, zero Divergence, matching `VerifyReplay.Done.end_state_hash` |
| M7 cross-slot rerun determinism, nanokernel/default | `DH_M7_ACCEPT_SLOT_CORES=2-5 cargo test -p dh-worker --test m7_fork_verify --release m7_accept_cross_slot_rerun_10_seeded_forks_identical_refs -- --ignored --nocapture` | operator-run; 10 sampled jobs across all child slots |
| M7 cross-slot rerun determinism, Linux | Export the `DH_M9_*` artifact variables above, then run `DH_M9_ALLOW_SKIP=0 DH_M7_ACCEPT_GUEST=linux DH_M7_ACCEPT_JOBS=1000 DH_M7_CROSS_CHECKS=10 DH_M7_ACCEPT_SLOT_CORES=2-5 DH_M7_ACCEPT_ALLOW_SKIP=0 taskset -c 2-5 cargo test -p dh-worker --test m7_fork_verify --release m7_accept_cross_slot_rerun_10_seeded_forks_identical_refs -- --ignored --nocapture` | operator-run; same-seed snapshot refs, state hashes, input log ids, DHILOG payloads, frame marks, and meta checks must match across sampled slots |
| M7 throughput soak under housekeeping load | `DH_M7_SOAK_SLOT_CORES=2-5 DH_M7_SOAK_HOUSEKEEPING_CORES=0-1 DH_M7_SOAK_SECONDS=1800 ci/m7-throughput-soak.sh` | minimum 30 min |

`DH_M7_SOAK_SECONDS` is a minimum measured wall-clock window; the soak can run
past it to finish the in-flight batch before checking aggregate throughput.

## Intel-box runbook (condensed)

1. **Apply §7.4 host config** (root, then reboot):
   `sudo bash docs/ops/apply-host-config.sh` — isolation cmdline, governor,
   THP, perf_event_paranoid. Details: `docs/ops/host-config-intel-box.md`.
2. **Verify** (non-root): `bash docs/ops/apply-host-config.sh --verify`
   and `cargo run -p dh-worker --bin dh-workerd -- --preflight`.
3. **Confirm the determinism class**: `bash ci/check-determinism-class.sh`
   — must report 7/7 keys ok. Drift ⇒ the re-baseline procedure in
   `host-config-intel-box.md` (it is a procedure, not an incident).
4. **Run the gates**: `cargo test --workspace` for non-ignored workspace
   tests, plus the hardware-gated/ignored rows above with their explicit
   commands (for example the M7 `-- --ignored` acceptance command).
   For phase close-out context, keep
   [`docs/phase-2-exit-gate.md`](../phase-2-exit-gate.md) in sync with
   the fresh command evidence and any ownership split vs sibling repos.
5. CI wiring: pushes run `.github/workflows/ci.yaml` (hosted matrix +
   kvm-intel lane); nightly drift, canary, record/replay corpus, and
   scaled-down M7 100-fork VerifyReplay run via
   `.github/workflows/nightly-drift.yaml`. The kvm-intel job is a
   required merge check (see `CONTRIBUTING.md`).

## Scripted decisions

The independent plain decision-tree fixture is pinned only in the separate
`guest-sdk-fixture` checkout; workspace siblings remain floating. See
[the consumer guide](../guides/scripted-decisions.md) for native prerequisites,
request examples, segmentation, recovery and exact gate commands.

| Gate | Location | Prerequisites and evidence |
| --- | --- | --- |
| Pure contract/model and checked detchannel tests | ci / host, both architectures | `check-scripted-decisions-tests.py --host`, dh-proto, worker pure module, dh-devices; no KVM |
| Worker service/replay rail regressions | hosted x86 workspace tests | Synthetic channel memory; no KVM for rail tests |
| Prepare scripted decisions fixture | ci / kvm-intel | Clean pinned SDK, native build tools/musl, private image-workspace cache, verified fixture.json |
| Scripted decision service regressions | ci / kvm-intel | Four explicitly discovered capture/protocol tests, DH_SCRIPTED_REQUIRE_KVM=1; missing prerequisites fail |
| Scripted decisions acceptance | ci / kvm-intel | Nine explicitly discovered ignored Linux tests, DH_SCRIPTED_ALLOW_SKIP=0; two reserved slot cores |
| Scripted decisions replay 20x | ci / kvm-intel | Exact focused test; 20 independent replays of each A/B log; evidence validator requires all 40 rows |
| Upload scripted decisions evidence | ci / kvm-intel, always | `scripted-decisions-evidence`; missing files fail |
| Existing GS-7 inject replay | Optional artifact-dependent suite | Migrated to two explicit workload choices; existing baseline fixture lacks required inject traffic and decision LogLine. Compile coverage is not a live pass. |

For GS-7 compilation on native x86 without its staged traffic fixture, use
`cargo test -p dh-worker --test gs7_inject_replay --no-run`. This executes no
acceptance test. The live command above requires the matching fixture traffic.
