# Focused confirmation review: scripted-decisions plan (split 03/04/05)

## Requirement coverage map

| Request requirement | Plan location | Status |
| --- | --- | --- |
| Per-Run finite scripts through existing FaultPlan; empty LogFaultPlan replaced | 00 change model; companion (01/02) | Covered |
| Matching (strict sequence) and encoding (workload 64–255, 24-bit arg, explicit Proceed) | 00; companion | Covered |
| Reuse DHILOG inject replay; replay is log-only; bit-identical hashes | 00; 04 `dhilog_replays_20x`; companion exact-END/no-substitution | Covered (see F2 for evidence wording) |
| Fail closed on exhaustion with typed API error; no silent default | 04 `exhausted_fails_typed` (including zero-entry); 05 stop/go | Covered |
| Unused entries reported at run end; never leak across Run/restore/fork | 04 `unused_and_reset`, `fork_starts_empty` | Covered |
| Tiny static decision-tree guest owned by guest-sdk; both repos; how tests obtain the artifact | 03 SDK surface, builder, pin, prepare script | Covered |
| Reuse documentation for orchestrator, histories and LLM consumers | 03 SDK doc plus hypervisor guide | Covered |
| Two scripts from one snapshot give different hashes and paths | 04 `two_scripts_diverge` | Covered |
| 20× replay per log | 04 focused command, evidence checker | Covered (F1, F2) |
| Shared prefix before k; decisions at deterministic icount boundaries | 04 shared-prefix test with equal segmentation; canonical icount stamps | Covered |
| No generic launch; existing plain boot path | 03/04 `scripted_linux_ready_snapshot`, no M9 helpers | Covered |
| Gate location labels (anywhere / CI x86/ARM / x86 KVM) | 04 | Covered (F3, F4, F6 are mechanics) |
| Exact work order, test names, fmt, clippy -D warnings, build, workspace, KVM, 20× commands | 04/05 | Covered (F5, F7) |
| Cross-repo request, owner, order, blocking status, usable-pin evidence; SDK merges before pin/T | 03 table and order; 05 | Covered. G is correctly treated as ordered future scope, not as missing implementation. |
| Non-goals referenced only; 2gna boundary explained | 00 scope; 05 deferred beans | Covered |
| Clean-room: no private paths or identities | 03 fixture metadata; 04 evidence schema | Covered |
| Ready status distinguished from delivered implementation or passing gates | 00, 04, 05 | Covered |

**True external unknown (not a plan gap):** whether the self-hosted `kvm-intel` runner meets three conditions:
- it is preprovisioned with the listed toolchain packages;
- it can reach cdn.kernel.org;
- it exposes at least two permitted cores in `DH_M7_ACCEPT_SLOT_CORES`.

The plan correctly makes each of these a fail-on-absent preflight rather than assuming it.

The golden node values check out by hand: A gives 1, 3, 7, …, 255. B with k=4 gives 15→32→65→131→263. The 132-byte layout sums correctly to 16+32+8+4+72, and the unaligned u64 at the serialized digest position is acknowledged.

## Findings

**F1 — improvement — 04 "Gate identity, evidence and prerequisites" (upload/cache paths) and the evidence writer**

*Gap 1: CI path base.* ci.yaml checks the hypervisor out to `path: repo` (ci.yaml:93-95). `actions/upload-artifact` and `actions/cache` `with.path` values resolve against `GITHUB_WORKSPACE`, not a run-step working directory. So the planned `target/scripted-decisions-evidence/` upload path and the fixture cache path point outside the checkout.

*Gap 2: where the test writes evidence.* The plan never says where the test writes `evidence.json`. `cargo test` runs with cwd = `crates/dh-worker`, so a relative write lands in `crates/dh-worker/target/...`. Meanwhile `rm -f` and the checker operate at the workspace root.

*Gap 3: unimplementable sentence.* "The unfiltered acceptance test may write a separate `suite-evidence.json`" cannot be implemented. The same test function cannot tell whether it was invoked focused or unfiltered.

*Failure mode:* `if-no-files-found: error` fails CI, or the checker reads a stale or missing file.

*Correction:*
- Resolve the evidence directory from `CARGO_MANIFEST_DIR/../..` exactly like `DH_SCRIPTED_FIXTURE_DIR`.
- Use `repo/target/scripted-decisions-evidence/` and `repo/target/scripted-decisions-fixture/<private-workspace>` in the `uses:` step paths.
- Delete the `suite-evidence.json` sentence. The unfiltered run simply writes `evidence.json`, and the existing `rm -f` before the focused run handles staleness.

**F2 — improvement — 04 `dhilog_replays_20x` row, evidence schema (`observed_icount`, "regenerated tuple equality results"); 00 acceptance #2; 05 definition of done**

*Source:* replay_engine.rs:2261 returns `end_icount: header.end_icount`, not a live counter read. The public VerifyDone exposes no regenerated INJECT tuples.

*Failure mode:* the test records the header value as `observed_icount` and reports "live counter equals parsed END". That is tautological, and the evidence overstates what was independently observed.

*Correction:* state that live-counter == END and tuple equality are enforced fail-closed inside the engine (the companion 02 strict path) and proven by the `resealed_wrong_end_diverges` negative. In the evidence, record per replay:
- `observed_hash`;
- `verify_done_end_icount` (named as reported);
- `divergence: none`.

Do not claim independent tuple results. Alternatively, if 02 adds a live-counter field to VerifyDone, name it explicitly.

**F3 — improvement — 04 "Test target and setup" ("exact seven names below")**

This conflicts with the later "NINE tests" requirement, which adds `fork_starts_empty` and `resealed_wrong_end_diverges`.

*Failure mode:* an implementer reading top-down creates seven, and the presence checker fails.

*Correction:* change "seven" to "nine (the seven in the table plus fork_starts_empty and resealed_wrong_end_diverges)".

**F4 — improvement — 04 presence checker for service tests**

*Gap:* the checker is described as `cargo test --release -- --ignored --list`. But the service tests (`scripted_stream_*`, `scripted_unary_capture_error_discards_suffix`) are run with `DH_SCRIPTED_REQUIRE_KVM=1` and no `--ignored`, which implies they are non-ignored, self-skipping lib tests. `--ignored --list` will not list them.

*Failure mode:* the checker always fails, or it is "fixed" by dropping the service-name check.

*Correction:*
- Specify two listings:
  - `cargo test -p dh-worker --lib --release -- --list` for the three service names (`: test` entries);
  - `cargo test -p dh-worker --test scripted_decisions --release -- --ignored --list` for the nine.
- State that service tests must fail rather than skip when `DH_SCRIPTED_REQUIRE_KVM=1`.

**F5 — improvement — 03/04 shared `tests/common/mod.rs` additions (`acceptance_slot_cores`, `scripted_linux_ready_snapshot`)**

*Source:* `common/mod.rs` is compiled into every integration target, including on the ARM host lane. The moved helpers use KVM, x86 and slot APIs that their current callers (m7/m6) reach only from x86-gated files.

*Failure mode:* ARM `cargo clippy --workspace --all-targets -D warnings` fails on unresolved x86 items or on `dead_code` in targets that don't call them.

*Correction:* put both helpers under `#[cfg(target_arch = "x86_64")]`, matching their callers. Confirm that `common` already carries `#![allow(dead_code)]`, or add the allow on the new items.

**F6 — improvement — 04 kvm-intel preflight and cache**

*Gap 1:* the text says "Fail preflight if any tool is absent", but the command block checks only `nasm`.

*Gap 2:* the cache key uses `image_input_sha256`, but no step computes it.

*Failure mode:* a cold kernel build fails 40 minutes in on a missing `flex`/`bison`/`musl-gcc`, or the cache step has an undefined key.

*Correction:*
- Add `for t in musl-gcc flex bison bc cpio xz depmod curl patch flock nasm; do command -v "$t" >/dev/null || exit 1; done` to the prepare step.
- Add a step, before `actions/cache`, that hashes the sorted image input files in `../guest-sdk-fixture/image/` (excluding outputs) into `$GITHUB_OUTPUT`.
- Have the same step read `ci/scripted-decisions-guest-sdk.rev` into an output that feeds the fixture checkout's `ref:`.

**F7 — improvement — 03 "Golden vectors" / 04 hosted gates**

*Gap:* the plan requires a hypervisor-side pure model asserting the literal vectors, but gives it no test name, location or gate. The integration target is x86-gated and its listed tests are ignored/KVM. Similarly, the SDK builder concurrency/isolation test ("two concurrent builder calls…") has no name or command.

*Failure mode:* both are silently omitted.

*Correction:*
- Name a non-ignored hypervisor test, `scripted_decision_tree_model_golden_vectors`, in a non-arch-gated `tests/common` model module or in `dh-worker` lib `scripted_decisions` tests. It then runs under `cargo test -p dh-worker --lib scripted_decisions` in both host lanes.
- Name an SDK `ci/test-decision-tree-builder-lock.sh`, run on the SDK x86 lane after the builder.

**F8 — improvement (low) — 03/04 Ready assertion `region_count>=1`**

*Source:* the plan itself notes that the built-in `detsdk.stats` region makes `>=1` trivially true.

*Correction:* assert `region_count >= 2`. Keep the named `decision-tree.path` layout-1 read as the authoritative proof.

**F9 — improvement (low) — 04 fork test ("after releasing slots as needed")**

*Gap:* with exactly two cores, the recording runtime, Verify, parent and child cannot all coexist.

*Correction:* spell out the order:
1. TakeSnapshot S3.
2. VerifyReplay the first log from S (recording runtime plus one replay slot).
3. DestroyVm the recording runtime.
4. RestoreSnapshot(S3) as the parent.
5. Fork with count 1.

No blocking findings. The plan is internally complete for execution. G is properly modeled as an ordered future SDK package with a real-merge-SHA pin. All remaining issues are small CI-mechanics, evidence-accuracy or consistency corrections.
