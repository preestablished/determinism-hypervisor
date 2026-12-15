The live detchannel should answer each `inject_point` from a per-`Run` script, log a packed workload decision only after that script entry matches, and leave replay on the existing DHILOG `PIO_ANSWER` stream.

This is a design proposal only. It does not modify either checkout, create Beans, or treat KVM behavior as observed. Snapshot evidence is hypervisor `39f9b1a52166978d257043dc9b797b3d1ac94bb3` and guest-sdk `e76ced716e04d94eee9274fa838360aa4e4c99df`. Those SHAs are evidence revisions, not deliverable pins.

## Central idea

`RunRequest` carries an optional `DecisionScript` for that segment only. At the start of the recorded run the worker installs it as the live `FaultPlan`. The plan consumes entries in order. Entry `i` must name the `i`th inject. On a match it returns `FaultDecision::Workload { kind, arg }` with `kind` in `64..=255` and `arg` in `0..=0x00FF_FFFF`, packed with the existing `FaultDecision::pack` layout (low 8 bits kind, next 24 bits arg).

`FaultPlan::decide` stays infallible. A new default method, `commit_decision`, is what the INJECT exit calls. `ScriptedFaultPlan` overrides it and returns `Err` on exhaustion or name mismatch. `InjectResponder` writes `DEV_EVENT` / `EVENT_PIO_ANSWER` only after `Ok`. The worker checks that error before it copies a word into the KVM IN buffer and before it resumes the vCPU. The `Run` RPC then returns `INVALID_ARGUMENT` with `ErrorDetail.code` set. The guest never retires a made-up `Proceed`.

Successful answers stay ordinary INJECT `PIO_ANSWER` records. `ReplayInjectPlanSource` / `ReplayInjectFaultPlan` stay the replay implementation and never see the script. Unused suffix entries are copied onto `RunResponse` when the run stops for a normal reason. They are not a run failure.

The reference guest asks four named points, `d0`..`d3`, branches on `arg & 1` with two different fixed-length instruction streams, and publishes the path and digest in an SDK region. Same snapshot, two scripts, two hashes and two published paths. Each resulting log replays to its hash 20 times from that snapshot.

## Data ownership

| Data | Owner | Lifetime |
| --- | --- | --- |
| Script entries | Caller, on `RunRequest.decision_script` | One recorded `Run` |
| Cursor | `ScriptedFaultPlan` inside the live detchannel | That `Run`, replaced on the next `Run` |
| Packed answers | Existing DHILOG `DEVICE_ID_DETCHANNEL` + `EVENT_PIO_ANSWER` + `PORT_INJECT` | The slot log |
| Replay answers | `ReplayInjectPlanSource`, built by `from_reader` | The replay segment |
| Published path | Guest RAM region `decision-tree` layout version 1 | Guest process |
| Machine-readable failure | Existing `ErrorDetail` (`slot_id`, `icount`, `code`) | The failed RPC |

Absence of `decision_script` keeps today's `LogFaultPlan::default()` construction in `build_bus_with_replay_inject_source`. Presence, including a present script with zero entries, installs `ScriptedFaultPlan`. Every `Run` reinstalls one or the other so a previous script cannot remain on the slot. The replay bus continues to be built only from `ReplayInjectPlanSource`.

`iseq` and `name_id` are diagnostic fields on the error. They are not match keys. The interned name is the key. A missing intern (`name == None`) is a name mismatch.

## Types and control flow

**guest-sdk, `crates/detguest-host/src/inject.rs` (future sibling PR).**

Additive default on the existing trait:

```rust
fn commit_decision(
    &mut self,
    iseq: u32,
    name_id: u32,
    name: Option<&str>,
) -> Result<FaultDecision, InjectPlanError> {
    Ok(self.decide(iseq, name_id, name))
}
```

`LogFaultPlan` and `ReplayInjectFaultPlan` inherit that default, so their `decide` cursor behavior stays on one call.

New symbols in that file:

- `InjectPlanError::Exhausted { occurrence, iseq, name_id, name }`
- `InjectPlanError::NameMismatch { occurrence, iseq, name_id, expected, observed }`
- `ScriptedDecision { name: String, kind: u8, arg: u32 }`
- `ScriptBuildError::{EmptyName, NameTooLong, KindOutOfRange, ArgOutOfRange, TooManyEntries}`
- `ScriptedFaultPlan::{try_new, from_shared, cursor, usage}`
- `ScriptUsage { consumed: u32, unused: Vec<ScriptedDecision> }`
- `InjectResponder::commit_answer(...) -> Result<u32, InjectPlanError>`

`try_new` rejects an empty name, a name longer than 64 bytes, `kind < 64`, `arg > FAULT_ARG_MAX`, and more than 1024 entries. The 64 and 1024 caps are **assumptions**. If guest-sdk already exports a name-intern limit, use that constant instead of 64.

`commit_decision` on `ScriptedFaultPlan`:

1. Let `occurrence = cursor`.
2. No entry at `cursor` → `Err(Exhausted)`, cursor unchanged.
3. `name != Some(entry.name)` → `Err(NameMismatch)`, cursor unchanged.
4. Otherwise increment `cursor` and return `Ok(Workload { kind, arg })`.

`decide` for this type calls `commit_decision` and, on `Err`, returns `Workload { kind: 255, arg: 0 }` with the error already stored. Production must not call `decide` for this type. `commit_answer` calls `commit_decision` and calls `pio_answer` only on `Ok`. An unmatched `iseq` stays the existing API.md §5 path: increment `unmatched_injects`, log `Proceed`, return `Ok(0)`. That is a transport miss, not a script miss. `replay_detchannel_consumes_unmatched_zero_before_nonzero_inject` depends on it.

**Hypervisor live plan.** New `LiveFaultPlan` in `crates/dh-devices/src/detchannel.rs`:

```rust
pub enum LiveFaultPlan {
    Log(detguest_host::LogFaultPlan),
    Scripted(detguest_host::ScriptedFaultPlan),
}
```

`impl FaultPlan for LiveFaultPlan` forwards `decide` and `commit_decision`. The runtime device alias becomes `DetChannelDevice<RuntimeVmMem, LiveFaultPlan, Box<dyn FnMut() -> LiveFaultPlan + Send>>`. **Assumption:** today's alias is monomorphic over `LogFaultPlan` plus a function-pointer factory, because `service.rs` passes `LogFaultPlan::default` as both the value and the factory, and `runtime_detchannel_mut` downcasts to `RuntimeDetChannel`. The boxed factory is required so a `Run` can capture an `Arc<[ScriptedDecision]>`.

`DetChannelHost` gains `script_error: Option<InjectPlanError>`, `take_script_error`, and `DetChannelDevice::set_live_plan(&mut self, plan, factory)`. `inject_answer` (both the restored-pending `decide` site and the `responder.answer` site) calls `commit_answer`. On `Err` it stores `script_error` and does not log. The discarded `u32` is never copied to the guest.

**Recorded-run flow.**

1. `run` validates `decision_script` before `checkout_write`. Failure is `INVALID_ARGUMENT` / `decision_script_invalid`. The slot stays paused.
2. `drive_recorded_run` receives `Option<ValidatedScript>`.
3. `install` on the live device:
   - `None` → `LiveFaultPlan::Log(LogFaultPlan::default())` and a factory that returns the same.
   - `Some` → `LiveFaultPlan::Scripted(...)` and a factory that clones the `Arc` at cursor 0.
4. Downcast failure on the recorded path is `INTERNAL` (`detchannel plan is not a live plan`). The replay device is a different concrete type and is not installed here.
5. On INJECT `IoIn`, the worker calls `take_script_error` before `data.copy_from_slice` and before the `any_anomaly` check. `Some` becomes `BoundaryError::DecisionScript` and does not resume the vCPU.
6. On a normal stop, `usage()` fills `RunResponse`. `LiveFaultPlan::Log` leaves `decisions_consumed = 0` and `unused_decisions` empty.

EVTC restore calls the factory. Cursor returns to 0 with the same entries. That matches the existing "fresh plan" contract on `DetChannelDevice::new`. A restore that re-asks a later name then fail-closes with `decision_script_name_mismatch` instead of answering with entry 0's decision.

**Error mapping.** New `dh_vmm::boundary::BoundaryError::DecisionScript { code: &'static str, message: String }` if that enum is a normal in-repo enum (**the variant list was not in the packet**). `run_error_to_status` builds `Status::invalid_argument` and attaches `ErrorDetail { slot_id, icount, code }`. `icount` is the icount the exit already stamps on detchannel records. Names stay in the status message. `ErrorDetail`'s field numbers stay 1, 2, 3.

Codes:

- `decision_script_invalid` — ingress validation, slot left paused
- `decision_script_exhausted` — guest asked past the last entry
- `decision_script_name_mismatch` — name missing or different at this index

The existing `Err` arm in the recorded run marks the slot faulted. Recovery is the existing Destroy/Restore path: discard the slot, restore the caller's snapshot, submit a new `Run`. The partial log is not a replay artifact. Exhaustion and mismatch are caller-contract failures, so they use `INVALID_ARGUMENT`, not `DATA_LOSS` and not `StopReason::FAULTED` as a successful `RunResponse`.

**Proto, `proto/hypervisor.proto` only.** Do not add these messages to control-plane `determinism-proto`.

```protobuf
message DecisionEntry {
  string name = 1;
  uint32 workload_kind = 2;
  uint32 arg = 3;
}
message DecisionScript {
  repeated DecisionEntry entries = 1;
}
```

`RunRequest` fields 1–8 are used. Add `DecisionScript decision_script = 9` only after a full-file check that 9 is free. `RunResponse` fields 1–9 are used. Add `uint32 decisions_consumed = 10` and `repeated DecisionEntry unused_decisions = 11` only after the same check. Prost already represents message fields as `Option`, which is what distinguishes an omitted script from a present empty one. Update the API.md that the proto comments already cite, once its path is located.

DHILOG is unchanged. No new record, no name stuffed into `PIO_ANSWER`, no version bump.

## Guest

guest-sdk owns the guest. New library module plus a bin, because the package today is bins only (`autostart-trivial`, `print-lines`, `testload`, `m9-refwork-contract`, `m4-regions`, `game-load-check`):

- `tests/vm/workloads/src/lib.rs` — new `[lib]`
- `tests/vm/workloads/src/decision_tree.rs` — layout and digest
- `tests/vm/workloads/src/bin/decision_tree.rs`
- `Cargo.toml` `[[bin]] name = "decision-tree"`
- `tests/vm/stage-decision-tree.sh` — copies the musl `detguest-agent` and `decision-tree` the same way `m5_inject_roundtrip.rs` stages `testload`, writes `boot_toml_version = 1` and `exec = "/opt/decision-tree"`, then runs existing `./image/build.sh initramfs`. No new boot schema and no launch-manifest work.

`inject_point`'s Rust signature was not in the packet. Use the existing SDK function the operator named; do not add a guest API. `register_region` is confirmed. Call it before the first inject, `layout_version = 1`, name `decision-tree`, and `mem::forget` the handle. Region flags: use the flag `m4-regions` already uses for a host-readable region.

Layout, little-endian, `repr(C)`:

| Offset | Field |
| --- | --- |
| 0 | `u32 layout_version = 1` |
| 4 | `u32 capacity = 4` |
| 8 | `u32 steps` |
| 12 | `u32 path_bits` (bit `i` = `arg & 1` of step `i`) |
| 16 | `u64 digest` |
| 24 | four records: `u8 kind`, 3 pad bytes, `u32 arg` |

Digest is FNV-1a 64-bit, offset basis `14695981039346656037`, prime `1099511628211`, folding bytes `(step as u8, kind, arg.to_le_bytes())` starting from the basis. After each answer the guest runs a 32-iteration add loop when `arg & 1 == 0` and a 96-iteration add loop otherwise, then stores the publish struct. No `RDTSC`, no wall clock, no extra I/O. The reference scripts use kind `64` and arg `0` or `1`.

The hypervisor KVM test does not build this inline. It reads `DH_DECISION_TREE_KERNEL` and `DH_DECISION_TREE_INITRAMFS`. Missing env when the ignored test is explicitly run is a failure. The x86 KVM job checks out sibling guest-sdk, builds `decision-tree` for `x86_64-unknown-linux-musl`, runs `./image/build.sh kernel` and `stage-decision-tree.sh`, then exports those two variables. There is no initramfs SHA today. The first green KVM run records guest-sdk SHA plus initramfs SHA-256. That pair is the usable pin. `e76ced7` is not it.

Canonical reuse doc: hypervisor `docs/reuse/decision-tree-guest.md`. Contents: region layout, FNV constants, script shape, "same snapshot, two scripts", replay-from-log, the fork-at-k boundary (the inject exit's icount / vns), and the excluded non-goals. No game identity, no host paths. The guest source comment names that doc; it does not duplicate it.

## How a later tape ingester would use the log

`ReplayInjectPlanSource::from_reader` already walks canonical records, keeps `DEVICE_ID_DETCHANNEL` + `EVENT_PIO_ANSWER`, and `decode_pio_answer` yields `(port, value)`. Port `PORT_INJECT` is the decision tape: occurrence order, `icount`, `boundary_rip`, and the packed word. `FaultDecision::unpack` recovers kind and arg. A future ingester can treat that sequence as the tape and feed the existing replay plan. This work adds no record and does not read or write a script during replay. The packed word contains no name. Name attribution stays on whatever `InjectQuery` event the log already stores. Whether that query body is in the DHILOG was not in the packet.

## Non-goals

Left untouched, and not designed here: interactive pause / snapshot / fork / answer-later; categorical input synthesis; orchestrator scheduling of decisions; applying `DeviceEvent` payloads; tape ingestion itself; generic launch or manifest expansion; a reference LLM; ARM or non-x86 VMM backends. Fork-at-k is a boundary property only: decision `k` is occurrence `k`, the first `k` packed answers are the shared prefix, and a later fork would restore the snapshot taken at the next inject query and pass the suffix script. The worker never blocks waiting for an answer that was not on the `RunRequest`.

## Change points and new files

Existing edits:

- `proto/hypervisor.proto` — `RunRequest`, `RunResponse`, `ErrorDetail` comment. Field numbers 9 / 10 / 11 only if free.
- Generated proto output via the existing dh-proto / vendored protoc seam. No hand-edited generated Rust.
- `crates/dh-devices/src/detchannel.rs` — `inject_answer` at both `decide` / `answer` sites (the restored-pending block and the responder block), `RuntimeDetChannel` alias, new `set_live_plan`, `script_error`.
- `crates/dh-worker/src/service.rs` — live arm of `build_bus_with_replay_inject_source` (about line 2590), `runtime_detchannel_mut`, the `IoIn` arm (about 2937) before the IN buffer fill, `RunResponse` construction (about 4035), `run` (about 4834) and the `drive_recorded_run` call.
- `dh_vmm::boundary::BoundaryError` plus `run_error_to_status`.
- The crate root that already declares `mod service` and `mod replay_engine`.
- The existing API.md that documents `RunRequest`, once its path is confirmed.
- guest-sdk `crates/detguest-host/src/inject.rs` and its public re-exports if `lib.rs` lists them explicitly (**re-export style was not in the packet**).
- guest-sdk `tests/vm/workloads/Cargo.toml`.

Explicit new files:

- hypervisor `crates/dh-worker/src/decision_script.rs` — validation and install helper
- hypervisor `crates/dh-worker/tests/scripted_decisions.rs`
- hypervisor `docs/reuse/decision-tree-guest.md`
- guest-sdk `tests/vm/workloads/src/lib.rs`
- guest-sdk `tests/vm/workloads/src/decision_tree.rs`
- guest-sdk `tests/vm/workloads/src/bin/decision_tree.rs`
- guest-sdk `tests/vm/stage-decision-tree.sh`

`replay_engine.rs` production code stays. One new unit test beside `log_with_inject_answer`. No feature flag. No change to `tests/nanokernel`, capture semantics, or the control-plane placeholder.

`commit_answer` replaces production use of `InjectResponder::answer` inside `inject_answer`. In-tree callers of `answer` are updated in the sibling PR. Unmatched injects remain `Ok(0)`.

## Work order

1. guest-sdk `detguest-host`: `commit_decision`, `ScriptedFaultPlan`, responder log-on-Ok, unit tests.
2. guest-sdk `detguest-workloads`: lib, bin, stage script, digest/layout tests.
3. Hypervisor proto regeneration, then `dh-vmm` error variant, then `dh-devices`, then `dh-worker` (`decision_script.rs`, `service.rs`).
4. Replay unit test and device tests.
5. Reuse doc and API.md.
6. Ignored KVM test.
7. KVM workflow step that builds the musl guest, stages the initramfs, and runs the ignored test.
8. Gates below.

CI checks out sibling guest-sdk **HEAD**, not a pin. The hypervisor crate path-depends on that sibling. The trait method has to be on guest-sdk `main` before the hypervisor PR's CI can compile. Develop them together locally; merge guest-sdk first.

Local requests to create in a later session (not created here; this host hub has no hypervisor rows, and `bn show` is not usable):

| Order | Repo | Title | Owner | Blocking |
| --- | --- | --- | --- | --- |
| 1 | guest-sdk | scripted fault plan and decision-tree guest | guest-sdk | blocks 2 |
| 2 | determinism-hypervisor | per-run decision script on FaultPlan | determinism-hypervisor | blocked on 1 being on guest-sdk main; KVM acceptance also blocked on an x86 KVM runner and on an initramfs pin that does not exist yet |

Usable pins: none. Evidence revisions only: `e76ced716e04d94eee9274fa838360aa4e4c99df`, `39f9b1a52166978d257043dc9b797b3d1ac94bb3`.

## Migration, failure, recovery

No snapshot or DHILOG migration. Old logs still replay. Old `RunRequest`s omit field 9 and keep `LogFaultPlan`. New fields are additive. Surfaces that actually change:

- `RunRequest` / `RunResponse` gain the fields above.
- `ErrorDetail.code` gains three strings. The message shape is unchanged.
- `InjectResponder::answer` production call path moves to `commit_answer`.
- `RuntimeDetChannel`'s plan type parameter becomes `LiveFaultPlan`.
- Live behavior changes only when `decision_script` is present.
- DHILOG byte format does not change.
- control-plane `determinism-proto` does not change.

Failures:

| Case | Result |
| --- | --- |
| Bad kind, arg, name, or length | `decision_script_invalid` before checkout; slot stays paused |
| Name mismatch or unresolved name | no `PIO_ANSWER`, IN buffer not filled, `decision_script_name_mismatch`, slot faulted |
| Guest injects past the last entry | same, with `decision_script_exhausted` |
| Script longer than the guest's asks | successful `RunResponse` listing `unused_decisions` |
| Replay byte mismatch | existing `DATA_LOSS` path, script not consulted |
| Process dies mid-run | existing lease recovery; the script is not durable; caller repeats from their snapshot |

## Tests and commands

**Anywhere, including this aarch64 machine and the ARM CI host** (no KVM):

guest-sdk:

```text
cargo fmt -p detguest-host -p detguest-workloads -- --check
cargo clippy -p detguest-host -p detguest-workloads --all-targets -- -D warnings
cargo test -p detguest-host -p detguest-workloads
```

Test names: `scripted_plan_matches_in_order_and_packs_workload`, `scripted_plan_exhausted_does_not_advance`, `scripted_plan_name_mismatch_does_not_advance`, `scripted_plan_rejects_kind_arg_and_empty_name`, `scripted_plan_reports_unused_suffix`, `commit_answer_omits_pio_answer_on_exhausted`, `decision_tree_digest_and_layout_size`.

hypervisor, member fmt only (the workflow must keep using metadata member packages; `fmt --all` reaches siblings):

```text
cargo fmt -p dh-proto -p dh-vmm -p dh-devices -p dh-worker -- --check
cargo test -p dh-proto
cargo test -p dh-devices scripted_inject
cargo test -p dh-worker decision_script::
```

**Assumption:** the proto crate name is `dh-proto`. Device tests: `scripted_inject_logs_once_on_match`, `scripted_inject_exhausted_logs_nothing`, `scripted_inject_mismatch_logs_nothing`, `scripted_set_live_plan_factory_survives_evtc_restore`, `scripted_evtc_restore_resets_cursor_and_fail_closes_on_later_name`. Worker tests: `decision_script_rejects_platform_kind`, `decision_script_distinguishes_absent_from_empty`, `replay_workload_kind_answer_replays_from_log_only` (pack `(64u32) | (1 << 8)` through existing `log_with_inject_answer`, assert `ReplayInjectPlanSource` returns that word with no script type involved).

**CI host, both `ubuntu-latest` and `ubuntu-24.04-arm`:**

```text
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
```

`drive_recorded_run` and the KVM service arm are `cfg(target_arch = "x86_64")`. On ARM those tests are absent; the x86 CI host runs them. `cargo test --workspace` on ARM still runs the plan unit tests and device tests.

**Musl artifact, CI host that has `x86_64-unknown-linux-musl` installed.** Not a KVM test. Not required on this planning machine:

```text
cargo build --release --target x86_64-unknown-linux-musl -p detguest-agent -p detguest-workloads --bin decision-tree
./image/build.sh kernel
./tests/vm/stage-decision-tree.sh
```

**x86 KVM host/CI only** (`/dev/kvm` rw, nasm already required by the kvm-intel lane):

```text
cargo test -p dh-worker --test scripted_decisions -- --ignored --test-threads=1
```

The 20-replay gate is inside the test, not a shell loop:

```text
cargo test -p dh-worker --test scripted_decisions scripted_each_log_replays_bit_identical_20x -- --ignored --exact --nocapture
```

Ignored tests in that file:

- `scripted_two_scripts_diverge_hash_and_path` — one snapshot, script A all args 0, script B arg 1 at index 2. `state_hash` differs. Published `path_bits` and digest differ. A and B's INJECT `PIO_ANSWER` sequences differ.
- `scripted_each_log_replays_bit_identical_20x` — each log restored from the same snapshot 20 times, `decision_script` unset, hash and icount and vns equal the recorded run every time.
- `scripted_repeat_live_run_matches_icount_vns` — two live runs of script A, equal `icount`, `vns`, and `state_hash`.
- `scripted_exhausted_is_invalid_argument` — one entry, guest asks four times, code `decision_script_exhausted`, exactly one INJECT `PIO_ANSWER`.
- `scripted_name_mismatch_logs_no_answer` — expected name `nope`, code `decision_script_name_mismatch`, zero INJECT `PIO_ANSWER`s.
- `scripted_prefix_before_k_matches_icount_vns_hash` — scripts that differ only at index 2, stopped at the `d2` inject-query SDK event. Equal `icount`, `vns`, `state_hash`, and `PIO_ANSWER` prefix.

Region assertion: prefer `RunRequest.capture` / `feature_bytes` once the implementation reads `CaptureSpec`. If that message already names an SDK region or a GPA range, pass the `decision-tree` region. If a region-registration guest event already carries the GPA, capture that range on the halt run. **`CaptureSpec`'s fields were not in the packet.** If it cannot address the region, add one read-only field, `sdk_region_name`, implemented in the existing capture engine, and keep the proto's current guarantee that capture does not touch the DHILOG or the state hash. Until that read path is confirmed, hash divergence plus the `PIO_ANSWER` sequence is the oracle that the guest took different branches; the region bytes are still a required assertion before the KVM bean is done.

Boot and snapshot helpers: reuse the GS-7 harness (`linux_gs7_inject_points_verify_replay_from_dhilog`) and the existing snapshot-ref Restore path. Do not add a snapshot or launch RPC. `NextSdkEvent.stream` filtering uses the existing inject-query kind constant once that constant is read from guest-sdk. If the stop boundary includes the answering IN, stop one event earlier and compare the prefix through decision `k-1`. That does not add an answer-later pause.

## Tradeoff

`commit_decision` with a default body is the seam. `decide` stays infallible because replay and `LogFaultPlan` already return a `FaultDecision` and the log-once path is built around that. The default body is `Ok(self.decide(...))`, so `ReplayInjectFaultPlan`'s cursor still advances once and `finish_inject_in` stays the verifier. `ScriptedFaultPlan` is the override that can refuse before `pio_answer`. The cost is a second entry point: any future caller that logs `decide()` directly can persist the kind-255 poison. `commit_answer` is the only logging door on the INJECT exit, and the new device tests cover "error implies zero new `PIO_ANSWER` records."

## Rejected alternative

A `HashMap<String, VecDeque<FaultDecision>>` answered by inject name, ignoring order. Occurrence `k` would no longer be "script index k". Two scripts that differ at index k would not define a shared DHILOG prefix once a branch asks names in a different order, and replay's cursor is already occurrence order (`ReplayInjectPlanSource` increments `occurrence` once per INJECT `PIO_ANSWER`). Exhaustion and unused entries would become per-key leftovers instead of one cursor the `RunResponse` can report. The reference guest asks `d0`..`d3` in order, so a map buys nothing this goal can test.

A separate `SetDecisionScript` RPC was the other place to hang the script. It would outlive the `Run` that produces the hash unless every `Run` cleared it, which is the per-`Run` install anyway.

## Evidence that would change this

- `LogFaultPlan::default().decide`'s body was not in the packet. If an empty plan already yields workload decisions from some other source, the absent-script arm should keep forwarding to it unchanged. The present-script arm stays `ScriptedFaultPlan`.
- If bisection or EVTC inside one `Run` re-executes inject `k` without re-executing `0..k-1`, the cursor-0 factory is wrong. The factory should then share an `Arc<AtomicU32>` advanced only after a successful `pio_answer`. The fail-closed name check is the safe behavior until that control flow is confirmed.
- If `RunRequest` field 9 or `RunResponse` fields 10–11 are taken, use the next free numbers. Nothing else depends on those numbers.
- If `intern_name` is always `None` at the INJECT exit, name matching cannot work. The key would become the query's own name bytes (`pending.name` on the restore path). Confirm `channel.intern_name` during implementation before keeping this key.
- If `commit_decision` on the replay plan double-advances because `decide` is also invoked by `finish_inject_in`, drop the default-method forwarding and call `decide` once inside `commit_answer` for non-script plans. The scripted override must still be the only path that can skip `pio_answer`.
- KVM stop ordering for `NextSdkEvent` versus the answering IN was not in the packet. The prefix test moves one event earlier if the answer is already inside the stop. It does not become an interactive pause.
- `CaptureSpec` and the GS-7 snapshot helper names were not in the packet. Bind the region read and the restore call to those existing APIs when their signatures are read. A new RPC is out of scope.
- Live KVM behavior, the new initramfs digest, and sibling-main acceptance are unobserved here. The KVM tests above are the acceptance gate, and they run on the x86 KVM lane after guest-sdk is on the HEAD that CI checks out.
