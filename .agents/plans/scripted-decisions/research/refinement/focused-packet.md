Constructively verify the corrected selected design in this ONE focused follow-up. Do not use tools, delegate, edit, implement, or invoke skills. All needed source/request/plan is embedded. Preserve the selected ownership and interfaces. Identify concrete corrections only if a requirement cannot execute as written; omit style preferences and speculative platform work. Do not infer source facts omitted from the packet.

Return a CONCISE coverage map for corrected boundary/lifecycle/test/SDK handoff requirements, then either No unresolved local material findings or remaining findings with priority, plan location, source evidence/failure mode and smallest correction. Treat missing external SDK fixture pin B1 as intentional and still blocking, distinct from local design defects. Confirm typed fail-closed flow, no-script replay, strict occurrence matching, explicit 20x-per-log gates, clean-room source-built fixture and cross-repo order remain coherent. Do not reprint the full request or plan. Target under 1200 words. This is fresh constructive refinement, not defense of an earlier proposal.



# Verbatim operator request
Use $implementation-plan with plan name `scripted-decisions` for this repository (determinism-hypervisor; cwd is the repo root; branch feat/scripted-decisions off main). PLANNING ONLY: create the plan under `.agents/plans/scripted-decisions/`. Do not modify source code, do not commit or push (the operator will), do not open a PR. Do not ask questions; all context is below. Run the full skill workflow, including the three-seat panel (Opus via claude, Sol via codex, Grok via grok) for proposals and refinement, using the skill's panel.py helper. Pass --timeout 1800 to panel.py from the start, and run long panel calls in the background and poll (wait longer than the timeout plus the 30-second auth check). If Grok times out or hits an internal CLI error, retry once with a new output directory; if a packet is too large, split it. A seat failing for reasons other than explicit usage exhaustion is a blocker, not something to replace with a native subagent. At the end print: plan status (Ready or Blocked), plan path, chosen design summary in plain terms, seat statuses for proposals and refinement (with retries/splits), cross-repo pieces, and any open questions that truly need Matt.

## Goal (bean determinism-hypervisor-qai9)
Make workload-defined guest decisions real end to end. The guest SDK's inject_point(name) emits an InjectQuery over the detchannel and receives a replayable decision, and the host side already has a FaultPlan abstraction that can answer with workload-defined choices. But the production worker constructs an empty LogFaultPlan (crates/dh-worker/src/service.rs, around the detchannel host construction), so decision requests are never routed to anything a caller controls. This is the smallest change that makes non-pad branching real (LLM sampling choices, timeline choices), and the toy guest becomes the shared fixture for later LLM, orchestrator and history-merge work.

## Scope
- The worker/API accepts a scripted decision list per run and wires it into the existing FaultPlan path (reuse, do not reinvent). Decide the shape: where the script enters (the Run/launch request in proto/hypervisor.proto, a run config, or both), how a script entry is matched to a query (strict sequence vs keyed by inject_point name/kind; pick the simplest deterministic option and justify it), and the value encoding (the wire allows workload decision kinds 64-255 plus a 24-bit argument; check guest-sdk crates/detguest-wire and detguest-sdk for the exact contract).
- Decisions are recorded in DHILOG and replayed: replay must take decisions from the log, not from the script, and produce bit-identical state hashes. Check what dh-inputlog / recording already records for decisions (there is prior inject-replay work; see .agents/guest-sdk-unblock-dh6-inject-replay and the dh-devices detchannel tests) and fill only the gap.
- Fail closed: when the guest asks for a decision and the script is exhausted (or a script entry does not match the query, if the design keys entries), the run stops with a typed error surfaced through the API, never a silent default. Leftover unused script entries at run end: decide (error vs reported) and justify.
- A toy decision-tree test guest: a static program that hits N inject_points in sequence, branches on each answer, and publishes its path state (decisions taken, a running digest) in an SDK-published region so tests and external users can read it. Checked in as a reusable fixture with a short doc for reuse by the orchestrator and external users (a friend's mergeable-histories research and deterministic-LLM experiments). Decide where it lives: the guest program probably belongs in guest-sdk (which builds guest images/initramfs) while the routing lives here; if so, plan both and state how this repo's tests obtain the guest (build step, checked-in artifact, or test-only build). Keep it tiny and static.

## Acceptance (from the bean; make these concrete tests with exact commands)
- Same snapshot + two different decision scripts -> different final state hashes (and different published path state).
- Replaying each run's DHILOG reproduces its final hash 20x.
- An exhausted script fails closed with a typed error.
- Toy guest documented for reuse.

## Non-goals (follow-up beans already exist; reference them, do not plan them)
- Interactive pause/snapshot/fork/answer-later at a pending inject_point (bean lggp, blocked by this one). Design the script/recording shape so lggp can extend it, but don't build it.
- Categorical actions in input-synthesizer (jg6a) and decision-point scheduling in the orchestrator (h4ti).
- Applying DeviceEvent payloads to the guest (o7fg).
- Ingesting a recorded request/response tape as decision records (2gna). Note how the decision record format would serve it.
- Generic (non-game) manifest/launch path work (orzy, 6e40, ydep) and the reference LLM workload (qw6s). If the toy guest cannot launch without the generic path, state exactly what minimal launch path the tests use (e.g. the existing test-harness boot used by current detchannel/inject integration tests) rather than pulling those beans in.
- ARM / non-x86 backends.

## Research context to keep in mind (platform side only; do not duplicate)
A related research thread ("Replayable Minds") treats a recorded request/response tape at a fixed boundary as the replay boundary for agent and model runs: the guest blocks while virtual time stands still and takes the answer as a logged input at a fixed point; replay serves the log, and forking at step k with a changed answer must reproduce the same branch twice. inject_point decisions are exactly that boundary at the platform level. Make sure decisions are logged inputs at deterministic points (instruction count / virtual time independent of host wall-clock), and that a script that differs only at decision k reproduces the shared prefix bit-exactly up to decision k (add this as a test if cheap).

## Application context (confirmed by Matt, Dec 10, 2026)
- has_active_users=false; backward_compatibility_required=false.
- Feature-flag policy: not-applicable. No flag, just ship it. Proto, DHILOG and API changes may break old formats; say so plainly.
- If shared protos in other repos (control-plane / determinism-proto) or guest-sdk need changes, follow references/cross-repository-requests.md and record them as cross-repo pieces. guest-sdk is also owned by this org's lead, so a sibling plan/PR in guest-sdk is acceptable: describe exactly what goes there and the order. A read-only checkout of guest-sdk is at ../guest-sdk (read it; do not edit it).

## Environment notes
- This planning host is aarch64. The hypervisor is x86_64 KVM only, so KVM-backed tests cannot run here. Read code freely; cargo check/clippy for host-buildable crates is fine if it works, but do not spend long on builds. In the plan, state for each gate whether it runs in CI, on the x86_64 hypervisor host, or anywhere, using the repo's existing CI/test conventions (look at ci/ and the workflows).

## Constraints
- Follow AGENTS.md / CLAUDE.md and the .agents/ conventions. Issue tracking uses beans; do not run bn create/update/close (read-only bn show/list/prime is fine).
- Clean-room: only project docs, public docs and operator-supplied artifacts. Never put ROM or game identity, RAM offsets, private paths, absolute host paths, usernames or secrets in plan files.

## Handoff
After you finish, independent read-only reviews by Claude Fable and ChatGPT Astra will be added, and a later session will disposition them. Then a separate Codex session will implement the plan on this branch and run $review-gauntlet, and a PR will be opened. Write the plan so that session can execute it without questions, package by package, with exact acceptance criteria, test names, gates (cargo fmt, clippy -D warnings, build, workspace tests, the KVM integration tests and the 20x replay check) and where each gate runs.


# Focused follow-up source evidence and correction rationale

Source revisions remain hypervisor 39f9b1a52166978d257043dc9b797b3d1ac94bb3 and SDK e76ced716e04d94eee9274fa838360aa4e4c99df; source inventory verified unchanged. Confirmed context and hard constraints remain unchanged. All initial refinements complete; this is the single focused follow-up on the corrected SAME architecture, not a new competition. Earlier reports/provider identities are deliberately omitted.

Corrections to verify: (1) preserve old direct pio_in and only stage new checked path; (2) inspect typed sticky error in existing inner Err arm before generic mapper; outer wrapper clears state; (3) exact raw-prost Status details, matching existing slot_error_to_status/runtime_status_detail; (4) preserve unrelated setup/capture/cancel lifecycle; (5) ARM SDK deps moved out of target gate; (6) split public faulted API tests versus x86 synthetic IO and device log assertions; (7) Ready filter/start signal at restored segment icount1, exactly once, no pad for zero-query case, no pad/script reinjection on replay; (8) mid-path unused/reset and full-script unused-suffix prefix hash checks; (9) explicit 132-byte serialization and seeded FNV equation plus golden vectors; (10) output-owned image workspace isolates old builders; (11) exact source pin all lanes plus test-presence/cwd/core validation.

Rejected suggested architecture expansion: there is NO live restore/re-execution in drive_recorded_run. Its bisection callback captures snapshots only. Production RestoreSnapshot/fork build a new inactive recording device and next Run installs a fresh script. Existing/new pending-OUT device regression restores pending guest state then explicitly starts a NEW script before answering IN. It does not require an active Run cursor to survive restore. No Arc/Mutex/capturing recording factory required. Current snapshot hash excludes plan state. Replay retains a DIFFERENT concrete device/factory, seeded entirely from the log, not live script. If you identify an actual current active-run restore call, cite it; do not assume one from a device test name.

Existing source facts checked beyond snippets: DetChannelDevice::restore validates EVTC then calls restore_plan factory; EVTC holds channel/latch/pending cache only. Runtime bus/log are returned from rail before run_result match. Current ReadGuestMemory/capture resolves named regions and layout, and faulted slot introspection is forbidden. Existing frame sink requires REGION_FLAG_FRAMEBUFFER at first frame, so toy stream test now fails typed on its FIRST query before any frame. Existing actual framebuffer fixture regressions retain successful capture neutrality; no new framebuffer region/contract is added to the toy. FrameCaptureEvent.msg::Done embeds RunResponse, field2.

Exact generic test helpers: tests/common/mod.rs::spawn_store_blocking starts real snapshot-store; ::ensure_cache_entry verifies/caches source bytes; ::input_log_payload calls store.get_input_log(LogId), decodes InputLogContainer and returns payload; ::verify_replay_done sends base=Some(S), log=InputLogId(id), bisect_on_divergence=false and returns terminal VerifyDone or errors on Divergence/missing Done. verify_replay.rs:123 populates VerifyDone.total_icount from outcome.end_icount (SEGMENT axis), end_state_hash from replay final hash. Use these generic helpers without application-specific M9 launch. BzImage MachineConfig always has a base_image_hash; fixture helper generates 4KiB zeros. Masked CPUID and two reserved cores use existing WorkerService/slot patterns. The online/affinity validation in m7_fork_verify::acceptance_slot_cores is reusable as a pattern but needs no game fixtures.

Actual pure arithmetic probe (not guest execution): initialized digest to cbf29ce484222325; each byte XOR then wrapping multiply by 100000001b3; input step_u32_le || packed_u32_le || new_node_u32_le. Eight kind64 arg0 answers: final node255, digest5b448a795c2972af. Flip arg to1 only at index4 (packed320): final node263, digestede6d494287538d6. Both repos assert these literals; a byte field sequence with widths closes the layout without RAM offsets or repr(C) padding. No KVM claim from this probe.

CI conventions unchanged: hypervisor hosted x86+ARM metadata-member fmt, clippy --workspace --all-targets -- -D warnings, workspace build/test; x86 kvm-intel checks KVM rw/nasm then explicit no-skip live gate. SDK x86 hosted/musl and ARM wire-host-SDK subset remain. The new helper tests exactly seven top-level live tests before a focused --exact invocation can pass zero. Relative fixture paths resolve from workspace root, not cargo process cwd. SDK pin is required across all lanes. No complete fixture pin exists yet: B1 remains the only intentional external dependency blocker; panel agreement cannot clear it. No Beans writes, no source edits, no questions or publishing authorized. See complete request and plan below.

## crates/dh-worker/Cargo.toml:20
```
20: tonic.workspace = true
21: 
22: # The snapshot engine (src/snapshot_engine.rs) talks to the REAL store
23: # (R12) through the blocking facade; x86-only alongside the KVM seams.
24: [target.'cfg(target_arch = "x86_64")'.dependencies]
25: detguest-host.workspace = true
26: detguest-wire.workspace = true
27: kvm-ioctls.workspace = true
28: lz4_flex.workspace = true
29: postcard.workspace = true
30: serde.workspace = true
31: snapstore-client.workspace = true
32: snapstore-manifest.workspace = true
33: snapstore-server.workspace = true
34: snapstore-types.workspace = true
35: vm-memory.workspace = true
36: 
37: [dev-dependencies]
38: # Arch-independent unit tests (m9_epoch, preflight image-identity check).
39: tempfile.workspace = true
```

## crates/dh-worker/src/service.rs:1119
```
1119: }
1120: 
1121: pub fn slot_error_to_status(e: SlotError) -> Status {
1122:     let detail = proto::ErrorDetail {
1123:         slot_id: slot_error_id(&e).unwrap_or_default(),
1124:         icount: 0,
1125:         code: slot_error_code(&e).into(),
1126:     };
1127:     let message = format!("{e:?}");
1128:     let details = detail.encode_to_vec().into();
1129:     match e {
1130:         SlotError::NoFreeSlot | SlotError::NotEnoughCores { .. } => {
1131:             Status::with_details(Code::ResourceExhausted, message, details)
1132:         }
1133:         SlotError::ZeroChildFork { .. } => {
1134:             Status::with_details(Code::InvalidArgument, message, details)
1135:         }
1136:         SlotError::DuplicateCore { .. } => {
1137:             Status::with_details(Code::InvalidArgument, message, details)
1138:         }
1139:         SlotError::NoSuchSlot(_)
```

## crates/dh-worker/src/service.rs:2398
```
2398: #[cfg(target_arch = "x86_64")]
2399: fn run_error_to_status(e: dh_vmm::runctl::RunError) -> Status {
2400:     use dh_vmm::runctl::RunError;
2401:     match e {
2402:         RunError::Agenda(_) | RunError::ClockOverflow | RunError::MissingSdkEventFeed => {
2403:             Status::failed_precondition(e.to_string())
2404:         }
2405:         RunError::Boundary(_) | RunError::Inject(_) | RunError::Kvm(_) => {
2406:             Status::data_loss(e.to_string())
2407:         }
2408:     }
2409: }
2410: 
```

## crates/dh-worker/src/service.rs:2937
```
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
2957:         kvm_ioctls::VcpuExit::IoIn(_port, data) => {
2958:             data.fill(0);
2959:             Vec::new()
2960:         }
2961:         kvm_ioctls::VcpuExit::IoOut(_port, _data) => Vec::new(),
2962:         kvm_ioctls::VcpuExit::MmioRead(gpa, data) => {
2963:             rail.bus.read(gpa, data, &mut ctx).map_err(|e| {
2964:                 dh_vmm::boundary::BoundaryError::Exit(format!("bus read {gpa:#x}: {e:?}"))
2965:             })?;
```

## crates/dh-worker/src/service.rs:4050
```
4050:                 fb_info: capture.fb_info,
4051:             })
4052:         }
4053:         Err(e) => {
4054:             runtime.thread = RuntimeThreadState::Faulted(e.to_string());
4055:             let _ = manager.mark_faulted(lease.slot_id);
4056:             Err(run_error_to_status(e))
4057:         }
4058:     }
4059: }
4060: 
4061: #[cfg(target_arch = "x86_64")]
```

## crates/dh-worker/src/service.rs:4633
```
4633:                         entropy,
4634:                         config,
4635:                         outcome.chain,
4636:                         Some(snapshot_ref),
4637:                         crate::runtime::SlotPosition {
4638:                             cumulative_icount: outcome.cumulative_icount,
4639:                             segment_icount: 0,
4640:                             vns: outcome.vns,
4641:                             epoch_index: outcome.epoch_index,
4642:                             frame_counter,
4643:                         },
4644:                         requested_seed.unwrap_or([0; 32]),
4645:                     )
4646:                 })
```

## crates/dh-worker/src/service.rs:5585
```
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
5600:                 Box::pin(stream) as Self::RunWithFrameCaptureStream
```

## crates/dh-worker/src/service.rs:2098
```
2098: ) -> Result<QueuedInput, Status> {
2099:     use proto::scheduled_event::{At as WireAt, Event as WireEvent};
2100: 
2101:     let (at, frame_hint) = match event
2102:         .at
2103:         .as_ref()
2104:         .ok_or_else(|| Status::invalid_argument(format!("events[{index}].at is required")))?
2105:     {
2106:         WireAt::AtIcount(icount) => (
2107:             QueuedInputAt::Icount(*icount),
2108:             dh_inputlog::dhilog::FRAME_HINT_NONE,
2109:         ),
2110:         WireAt::AtVns(vns) => (
2111:             QueuedInputAt::Icount(config.clock.icount_for_vns_target(*vns).ok_or_else(|| {
2112:                 Status::invalid_argument(format!("events[{index}].at_vns overflows"))
2113:             })?),
2114:             dh_inputlog::dhilog::FRAME_HINT_NONE,
```

## crates/dh-worker/src/service.rs:2134
```
2134:     };
2135:     if let QueuedInputAt::Icount(icount) = at {
2136:         if icount <= current_icount {
2137:             return Err(Status::invalid_argument(format!(
2138:                 "events[{index}] must land after current segment icount {current_icount}, got {icount}"
2139:             )));
2140:         }
2141:     }
```

## crates/dh-devices/src/detchannel.rs:686
```
686:     /// Answer `IN 0xD384` for the latched iseq. The responder logs the
687:     /// PIO_ANSWER through the sink (guest-sdk inject.rs owns the unmatched
688:     /// → Proceed-plus-metric rule).
689:     fn inject_answer(&mut self, ctx: &mut DevCtx) -> u32 {
690:         let Some(iseq) = self.inject_iseq.take() else {
691:             // No OUT latched an iseq this boot — answer Proceed and log it
692:             // here (the responder is keyed by iseq; inventing one could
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

## ../guest-sdk/crates/detguest-host/src/inject.rs:13
```
13: /// Recording mode: implemented over the input-synthesizer-provided fault
14: /// plan for the burst; the hypervisor records `(iseq, decision)` into the
15: /// input log. Replay mode: implemented over the input log itself.
16: pub trait FaultPlan {
17:     /// Decide for inject point `iseq` with interned name `name_id`
18:     /// (`name` resolved when the intern table has it).
19:     fn decide(&mut self, iseq: u32, name_id: u32, name: Option<&str>) -> FaultDecision;
20: }
```

## ../guest-sdk/crates/detguest-host/src/inject.rs:39
```
39:     }
40: 
41:     /// Answer the INJECT detcall for `iseq`: look up the matching
42:     /// `InjectQuery` (drained just before, inside the same exit), ask the
43:     /// plan, pack the decision, and report it via
44:     /// [`ChannelWriteSink::pio_answer`]. An unmatched `iseq` answers `0`
45:     /// (Proceed) and bumps [`Channel::unmatched_injects`] (API.md §5).
46:     pub fn answer<M: GuestMem>(
47:         &mut self,
48:         channel: &mut Channel<M>,
49:         iseq: u32,
50:         sink: &mut dyn ChannelWriteSink,
51:     ) -> u32 {
52:         let value = match channel.take_pending_inject(iseq) {
53:             Some(name_id) => {
54:                 let name = channel.intern_name(name_id).map(str::to_owned);
55:                 self.plan.decide(iseq, name_id, name.as_deref()).pack()
56:             }
57:             None => {
58:                 channel.unmatched_injects += 1;
59:                 FaultDecision::Proceed.pack()
60:             }
61:         };
62:         sink.pio_answer(PORT_INJECT, value);
63:         value
64:     }
```

## ../guest-sdk/crates/detguest-wire/src/ports.rs:68
```
68: 
69: /// Maximum value of the packed 24-bit `arg` field.
70: pub const FAULT_ARG_MAX: u32 = 0x00FF_FFFF;
71: 
72: /// The host's answer to an `inject_point` query (API.md §1.4).
73: ///
74: /// Packed into 32 bits on the wire: bits 0..8 = kind, bits 8..32 = arg (u24).
75: #[derive(Debug, Clone, Copy, PartialEq, Eq)]
76: pub enum FaultDecision {
77:     /// kind 0 — no fault; take the normal path.
78:     Proceed,
79:     /// kinds 1–63: platform-defined (see the `PLATFORM_*` kind constants).
80:     Platform {
81:         /// Fault kind, 1..=63.
82:         kind: u8,
83:         /// 24-bit argument; semantics per kind.
84:         arg: u32,
85:     },
86:     /// kinds 64–255: workload-defined; semantics owned by the workload's
87:     /// fault-plan schema (the input-synthesizer treats them opaquely).
88:     Workload {
89:         /// Fault kind, 64..=255.
90:         kind: u8,
91:         /// 24-bit argument; semantics per the workload's schema.
92:         arg: u32,
93:     },
94: }
95: 
96: impl FaultDecision {
```

## crates/dh-vmm/src/boundary.rs:153
```
153:             counter
154:                 .arm_period(d - margins.skid_margin)
155:                 .map_err(BoundaryError::Counter)?;
156:             match guard.run() {
157:                 Ok(exit) => on_exit(exit)?,
158:                 Err(e) if e.errno() == libc::EINTR => {
159:                     // The PMI kick (or a stale queued kick): a stop
160:                     // REQUEST, not a boundary assertion — loop re-reads.
161:                     clear_immediate_exit(&mut guard);
```


# Revised plan file: 00-overview.md
# Scripted decisions

Status: Blocked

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

Before: Run has no caller decision source -> production empty LogFaultPlan -> query silently receives Proceed. After: validated per-Run script -> actor-owned ScriptedFaultPlan -> existing InjectResponder -> checked commit -> canonical PIO_ANSWER -> guest branch. Replay remains DHILOG -> ReplayInjectPlanSource -> existing replay plan -> the same IN answer, with no script dependency. Instruction count determines canonical timing; host wall time never chooses answers.

The toy is a static SDK program with eight fixed points, a named published path/digest region, a deterministic pre-decision start gate and one frame marker per completed choice. Tests boot through the existing plain Linux path and restore the same root for all branches. SDK source and builder live in guest-sdk; this repo owns request routing, pinning and consumer tests. No generic launch surface is needed.

## Why this design

[Selection record](research/decision.md) compares three complete independent designs against predeclared criteria. The checked device commit boundary won because it preserves the SDK FaultPlan contract and replay source, keeps state owned by the existing actor/device, and prevents rejected placeholder decisions becoming logged answers. Pure occurrence order is simpler than optional/mandatory name maps; query identity stays diagnostic. See the decision record for rejected legacy mode, SDK trait expansion and binary publication alternatives.

## Measurable acceptance

1. Same root snapshot + scripts A/B differing only at decision 4 produce different public final state hashes and different SDK region paths/digests, each matching the reference model.
2. Each sealed A/B log replays from that root 20 times with no script; all 40 final hashes equal their recorded hash.
3. Exhaustion, including an empty script, stops before the unanswered IN is committed or the guest resumes; API returns FAILED_PRECONDITION with structured exhausted detail; slot becomes Faulted.
4. Unused entries are reported and never leak into another Run, restore or fork. Invalid encodings fail before slot mutation.
5. Shared prefix inputs, region digests and identically segmented state hashes match before the differing choice. Changed branch repeats twice identically.
6. SDK fixture and consumer guide give exact build, launch, region-read and replay steps for prospective orchestrator/history/LLM users.

[04](04-acceptance-and-gates.md) maps these to exact named tests/commands and locations. Proposed gates are not test passes.

## Scope and non-goals

C/D/W implement only finite upfront scripts, typed failure, existing logging/replay routing and lifecycle. G/T provide the tiny reusable fixture and acceptance. No runtime model sampling, script service, live answer RPC, pending-answer snapshot/fork workflow, generic manifests, or non-x86 execution.

Reference existing follow-ups only: lggp interactive pause/fork/answer-later; jg6a categorical input synthesis; h4ti orchestrator scheduling; o7fg DeviceEvent payload application; 2gna response-tape ingestion; orzy/6e40/ydep generic launch; qw6s reference LLM. Current canonical ordered answer records provide 2gna's platform boundary without adding that ingester.

## Blockers and dependency ownership

**B1 — required SDK deliverable has no usable pin.** Proposed cross-repo request SD-SDK-01 is specified canonically for this planning session in [03](03-guest-fixture-and-cross-repo.md); future canonical tracker is guest-sdk's Beans requests, to be filed only by an authorized later operator. Guest-sdk maintainer must accept the fixture contract and deliver a clean immutable commit containing the bin, builder, test and reuse doc, with successful source-build/artifact-digest evidence. Hypervisor maintainer then records that actual commit in the proposed revision pin. The supplied SDK baseline does not satisfy this. This required dependency blocks Ready/T; local C/D/W can be implemented independently. It is not a question for Matt to re-decide product behavior.

No control-plane/determinism-proto change or new repository is requested. Required planned consumer: this repo's forthcoming T tests; existing SDK workloads demonstrate ownership precedent, not completed reuse; operator-named orchestrator/history/LLM uses remain prospective. See 03 for owner, order, acceptance, canonical-location policy and unblock evidence. Creating a request is not owner acceptance or delivery.

Risk gates: preserve log-only replay/device hashes; reject failures before reentry; always clear script state; use a real fixture pin; execute explicit live gates on x86 KVM and fail rather than skip. KVM is unavailable on the aarch64 planning host. Those implementation verification gates are future work, not claims of a planning experiment. New source/test symbols are labeled proposed in their work files.

Open questions needing Matt: none. Blocked status reflects missing external delivery evidence, not missing application-context answers.

## Panel and snapshot provenance

Proposals: Opus/Claude complete, Sol/Codex complete, native Grok complete; same packet hash recorded in research/decision.md. Three distinct failure-boundary architectures, with convergence on ordered choices. No generation retries, splits or native-agent substitutions in proposal phase. Historical Cursor preflight needed the native Grok adapter requested by the operator; see [routing](research/panel-routing.md).

Initial constructive refinement: all three fresh CLI seats completed the same packet, SHA-256 c3eb0869bdee67047d451ad890dadfe7499de89392b43b4a390739921255c2ed. Corrections preserve architecture and tighten error mapping/encoding, ARM dependency placement, failure-test observability, lifecycle, digest goldens and fixture/test bootstrap. The complete disposition ledger is [research/refinement/dispositions.md](research/refinement/dispositions.md). A focused follow-up on the revised boundary/test contract is pending; its exact packet and hash are in research/refinement/focused-packet.md and focused-packet.sha256. Final delivery replaces only this provenance metadata after that pass. B1 remains the sole intentional external blocker.


## Reading order

- [01](01-script-contract.md): proto, validation, sequence matching, script/error/usage ownership.
- [02](02-recording-worker-and-replay.md): checked device answer, actor lifecycle, typed stop and unchanged replay.
- [03](03-guest-fixture-and-cross-repo.md): SDK deliverable/request, fixture contract/build/pin/reuse docs.
- [04](04-acceptance-and-gates.md): exact tests and anywhere/CI/x86 KVM gates.
- [05](05-execution-handoff.md): dependency order, stop/go and completion handoff.
- [Research brief](research/brief.md), [source supplement](research/source-supplement.md), and [decision record](research/decision.md): source excerpts, assumptions and rationale.


# Revised plan file: 01-script-contract.md
# 01 — Request contract and script state

Work package C. Prerequisites: the source revisions in research/brief.md remain the execution baseline, or the implementer has inspected and reconciled drift. This is a proposed contract, not implemented API.

## API ownership and shape

Change the canonical `proto/hypervisor.proto`; `dh-proto/build.rs` generates Rust into OUT_DIR. Do not edit generated files or the control-plane placeholder. Existing RunRequest fields 1–8 and RunResponse fields 1–9 remain unchanged. Proposed new fields/messages:

| New symbol | Fields and meaning |
| --- | --- |
| `DecisionScriptEntry` | `uint32 kind=1`, `uint32 arg=2` |
| `RunRequest.decision_script=9` | repeated DecisionScriptEntry; list applies to this Run invocation only |
| `RunWithFrameCaptureRequest.decision_script=5` | same list, because both RPCs use the same recording core |
| `DecisionScriptUsage` | `uint32 total=1`, `uint32 consumed=2`, `uint32 unused=3` |
| `RunResponse.decision_script_usage=10` | Usage for every successful Run, including zero/zero/zero; terminal streaming done uses the same response (FrameCaptureEvent.msg::Done(RunResponse), proto field 2) |
| `DecisionScriptFailure` | `Reason reason=1`, `uint32 entry_index=2`, `uint32 total=3`, `uint32 consumed=4`, optional uint32 iseq=5, optional uint32 name_id=6, string point_name=7, uint64 segment_icount=8 |
| `DecisionScriptFailure.Reason` | `DECISION_SCRIPT_FAILURE_REASON_UNSPECIFIED=0`, `_EXHAUSTED=1`, `_QUERY_INVALID=2`, `_INVALID=3` (each suffix uses the full DECISION_SCRIPT_FAILURE_REASON prefix) |
| `ErrorDetail.decision_script_failure=4` | structured runtime failure; retain existing slot_id/icount/code fields |

No script field in MachineConfig, CreateVm, RestoreSnapshot, DHSNAP or DHILOG. No script files, mutable service-global queue, hash-derived choice, name map or workload-kind scheduler.

Validate all entries before actor checkout/state mutation. Maximum 65,536 entries per request. Valid values are explicit Proceed `(kind=0,arg=0)`, or Workload `(64<=kind<=255, 0<=arg<=FAULT_ARG_MAX)`. Reject platform kinds 1–63, kinds above 255, arg above the SDK's 24-bit maximum, nonzero arg with kind 0 and an oversized list with INVALID_ARGUMENT and stable `ErrorDetail.code=DECISION_SCRIPT_INVALID`; the diagnostic identifies entry index/reason. Do not call `FaultDecision::pack` until validation succeeds; it masks oversized args and debug assertions are insufficient. Kind 0 is useful as an explicit normal branch and still consumes one entry.

Use `detguest_wire::FaultDecision` and `ports::FAULT_ARG_MAX`; the SDK owns the layout. Packed answers have kind in the low eight bits and arg in the high 24 bits. No duplicate encoding enum in DHILOG and no strings/base64/prepacked words in the request.

## Matching and lifecycle

Pick **strict occurrence sequence without keyed matching**. Each valid InjectQuery answered by IN consumes the next entry, regardless of name_id, resolved name or boot-local iseq. The query contains iseq/name_id, not a decision-kind key. Names and iseq are diagnostic context, never cursor indices. Nonzero guest iseq after a restore is valid. This is the smallest deterministic rule, preserves a clear decision-k boundary and allows repeated point names without per-name counters. Wrong scripts fail on exhaustion; detecting a reordered but same-length sequence by name is deliberately not part of this contract. Future name guards can extend entry metadata without changing canonical answer recording.

An absent or empty list is a zero-entry script. A run with no queries succeeds. Its first valid query fails exhausted. There is no legacy/default mode and no feature flag. This intentionally breaks the old silent-Proceed behavior for callers omitting choices.

First move detguest-host and detguest-wire from the existing x86-only dependencies to normal dependencies in `crates/dh-worker/Cargo.toml`; remove their redundant target-specific dev-dependency entries. Both SDK crates are host-pure. Then add NEW ungated module `crates/dh-worker/src/scripted_decisions.rs`, declared in existing lib.rs, owns:

- `ValidatedDecisionScript`, constructed only by a total validation function; immutable validated entries.
- `ScriptedFaultPlan: detguest_host::FaultPlan`, owning optional active entries, cursor, a per-IN decide marker and the first sticky `DecisionScriptError`.
- `DecisionScriptError` with exhausted/query-invalid variants and context; API conversion belongs to worker, not dh-devices or guest-sdk.
- `begin_run`, `begin_inject_in`, `finish_inject_in`, `finish_run` and `abort_run` (all proposed interfaces). Default/restore construction is inactive with no retained entries or error.

The worker actor is the only owner/mutator. No Arc/Mutex shared cursor is needed: the runtime regains the bus before final error mapping, and `with_inject_plan_mut` already exposes the plan. `decide` is necessarily infallible; a rejected attempt latches an error and returns an internal placeholder. Package D prevents that placeholder being committed or returned to the guest. An active plan consumes exactly one entry per validated IN. begin_inject_in resets only the per-IN marker, never a sticky failure. decide sets its marker before checking exhaustion; on exhaustion it does not advance and latches Exhausted. finish_inject_in returns the first sticky failure BEFORE testing the marker/value. Only when no prior failure exists do missing/duplicate decide calls or value mismatch become QueryInvalid. A resolved name is not required for successful strict-sequence matching.

Unused entries are **reported, not errors**: successful stop boundaries (budget, matching event, external pause, hard cap, guest halt or capture cancellation) are legitimate before the last choice. `unused=total-consumed`; discard unused entries and all cursor/error state on every Run exit. A continuing caller sends the unused suffix explicitly in the next Run. Nothing is implicitly requeued or inherited by fork/restore. Decision exhaustion/query failure returns typed status and usage context in the failure detail, not a successful response. Unrelated errors keep their existing details; usage on those errors is not guaranteed, but cleanup is. An inactive plan encountered during execution fails closed as QueryInvalid.

## Compatibility and telemetry

Application context permits breaks: no active users, no compatibility requirement, no rollout flag. Additive proto tags still break Rust struct literals; fix every in-repo construction of RunRequest, RunResponse, RunWithFrameCaptureRequest and ErrorDetail. Search with `rg -n 'RunRequest \{|RunResponse \{|RunWithFrameCaptureRequest \{|ErrorDetail \{' crates tests tools`. Ordinary non-inject fixtures use an empty list. Inject-bearing fixtures must supply explicit entries, including the existing `crates/dh-worker/tests/gs7_inject_replay.rs::linux_gs7_inject_points_verify_replay_from_dhilog`. Its one-frame / 50,000,000-instruction bound currently requires at least two distinct non-Proceed observed answers, with no fixed kind values. Supply a 65,536-entry alternating kind-64 script (args 0/1), then assert consumed equals observed queries, consumed < total, and unused=total-consumed. The staged fixture is an existing optional external dependency; do not claim its ignored live gate passed without its actual artifacts. If that one-frame fixture unexpectedly consumes the entire bounded script, fail the gate rather than add an unbounded stream. Do not preserve silent defaults just to keep old callers green.

Update the existing normative API sections in `.agents/docs/determinism-hypervisor/API.md` together with `proto/hypervisor.proto`. Also add the reuse guide in G. No data migration is required: DHILOG, EVTC and snapshot encodings remain unchanged by the selected design. Rebuild clients against the schema; older inject callers now receive FAILED_PRECONDITION instead of defaults. Rollback is a coordinated API/code revert; successful logs remain replayable through the unchanged log format. Destroy any faulted live slots before rerunning an older worker.

Expose usage through response fields and stable failure codes. Reuse existing worker fault/slot reporting; do not add dynamic labels containing point names or decision values, or a new metrics service. Diagnostic errors may include point name, query identity and both icount axes. Never use wall time to choose an answer or canonical stamp.

## Package C tests

NEW `scripted_decisions::tests::validates_workload_bounds_and_explicit_proceed`: accept kinds 64/255, arg 0/max, and Proceed; exact pack/unpack round trips.

NEW `rejects_lossy_encoding_and_oversized_script`: reject each prohibited kind/arg combination and 65,537 entries without panics or truncation.

NEW `consumes_occurrences_not_names_or_iseq`: repeated names, unresolved diagnostic names and nonzero iseq still consume the exact next entry.

NEW `exhaustion_and_missing_decide_latch_first_error`: exhaustion does not advance; error remains sticky; missing/duplicate decide calls reject the attempt.

NEW `reports_unused_and_resets_between_runs`: early finish reports unused entries, the next empty Run cannot consume the old suffix, and abort/default construction resets all state.

NEW dh-proto `decision_script_message_roundtrip`: all new request/response/error fields survive prost roundtrip including optional query identity; preserve existing `full_surface_message_shapes` coverage. Run `cargo test -p dh-proto` and `cargo test -p dh-worker --lib scripted_decisions` on either host architecture. These tests are pure and must not disappear behind x86 cfg.


# Revised plan file: 02-recording-worker-and-replay.md
# 02 — Checked answers, worker lifecycle and replay

Packages D then W. Prerequisite C defines validated script/error types and proto. Package D remains independent of worker-specific error types. Package W uses the finished D seam. Existing source evidence and line references are in research/brief.md and source-supplement.md; all interfaces below are proposed except named existing symbols.

## D: Check the answer before logging it

In existing `crates/dh-devices/src/detchannel.rs`, add a checked IN method (proposed `pio_in_checked<E>`) accepting a validator over `&mut P` and the candidate answer. Preserve current `pio_in` for replay/device callers using its current direct CtxSink behavior and u32 return. Factor only candidate/query dispatch into a shared internal helper; only the new checked method stages operations and returns Result. This avoids a new fallible-trace branch, panic or default in old callers. No guest-sdk trait change.

Refactor current `inject_answer` candidate calculation to take a sink rather than directly committing via CtxSink. Keep the existing InjectResponder as the sole normal query/name lookup and FaultPlan dispatch. Route all four paths through this implementation: normal pending query, EVTC-restored pending query, no OUT/no attached channel, and unmatched query. Checked recording stages answer sink operations using SDK `RecordingSink`/`SinkOp`, then calls the validator; only on success does it commit one PIO_ANSWER through `DevCtx::log_pio_answer` and return the value. Current responder.answer emits only one pio_answer; it does not push rings or bump consumers. Reject unexpected/multiple sink operations as a typed checked-answer protocol error rather than dropping them. Keep non-inject reads' existing logging behavior.

Use a small new `CheckedPioError<E>` (Plan(E) / InvalidAnswerTrace) if needed to represent both validator rejection and invalid sink trace. Its purpose is local typed propagation, not an alternative FaultPlan. Never buffer unrelated ring drains or duplicate the query cache. The pending query may be consumed on failure because the worker faults the slot; no retry-in-place is promised. The OUT path still drains rings and logs those real mutations as today.

Log-write failure is still `ctx.log_fault()`/DATA_LOSS and must be checked before returning a successful IN. Package W fills the KVM IO result only after both plan validation and log-fault check pass. Thus a plan/trace rejection cannot receive the SDK's internal placeholder or create a canonical answer record. A failed log append is not assumed transactional: retain DATA_LOSS, no IO completion/reentry and no successful seal/publication; do not add log rollback. A diagnostic valid log prefix may remain in the faulted runtime; never seal/advertise it as a successful recording.

NEW dh-devices tests in existing detchannel test module:

- `checked_inject_commits_one_answer`: nonzero Workload answer produces exactly one canonical PORT_INJECT PIO_ANSWER.
- `checked_inject_rejection_commits_no_answer`: rejection returns error, does not emit PIO_ANSWER, and leaves no reusable accepted value.
- `checked_inject_fallback_is_rejected`: no OUT, no attached channel and unmatched query reach the validator and fail when no decide occurred.
- `checked_restored_pending_inject_uses_current_plan`: EVTC OUT/restore/IN consumes a freshly installed post-restore Run script entry once; no active script/cursor is expected to survive a device restore; preserve existing pending query/name restoration behavior.
- Preserve `inject_flow_answers_via_plan_and_logs_once`, `evtc_restore_between_inject_out_and_in_preserves_pending_query`, and `inject_latch_survives_across_exits`.

Run `cargo test -p dh-devices detchannel` anywhere with the sibling dependencies. D must not change EVTC versions, serialization, metrics semantics for existing pio_in callers, or replay log bytes.

## W: Wire the per-Run plan into production

Existing service.rs RuntimeDetChannel is `DetChannelDevice<RuntimeVmMem, LogFaultPlan, fn()->LogFaultPlan>`. Replace its recording plan parameter/factory with the new `ScriptedFaultPlan` and inactive/default constructor. Update the recording arm of `build_bus_with_replay_inject_source` and all construction/downcast test sites. Keep the Some(replay_source) arm calling existing `replay_detchannel_device`; it has a separate concrete ReplayDetChannel type. Do not unify recording and replay into a mode enum.

Run and RunWithFrameCapture validate scripts before starting blocking lifecycle work or spawning a stream thread. Pass an owned validated script to `drive_recorded_run`. Before `mark_running`/first KVM_RUN, reject a nonempty script when the configured detchannel device is absent with FAILED_PRECONDITION and code `DECISION_SCRIPT_NO_DETCHANNEL`; leave slot Paused. An empty list is valid for a machine without detchannel. Install a fresh active script in the recording device only while its actor owns the runtime.

Make `drive_recorded_run` an outer script-lifecycle wrapper around its existing body (extract proposed `drive_recorded_run_inner` if necessary). The wrapper installs the script, invokes the body, then captures its typed failure/usage, finalizes/aborts and clears the plan before returning the result. Keep the captured error in a local value for status mapping after cleanup. The body already moves runtime.bus into DeviceRail and restores it before matching run_result; preserve that unwind path. Ensure setup errors, capture errors after a successful boundary, hard cap, external pause, stream cancellation, ordinary completion and runtime failure all reach wrapper cleanup. No RAII borrow of the bus may prevent moving it into the rail; an enclosing result-producing scope or small inner function is sufficient. Do not create another shared cursor or lifecycle service.

The existing IoIn branch covers the whole detcall window. Use `if port == PORT_INJECT` for the following checked sequence; IDENT/INIT/other ports retain existing pio_in. Never reset/validate an inject attempt on those other ports. Add `empty_script_boots_through_channel_init` to protect this dispatch rule.

At service_exit_with_detchannel's PORT_INJECT IoIn branch:

1. Call `begin_inject_in` on the active plan.
2. Call the checked device method, validating with the plan's `finish_inject_in`.
3. On plan/protocol failure (including CheckedPioError::InvalidAnswerTrace), promote it into the plan's sticky QueryInvalid/Exhausted error and return BoundaryError to stop the run **before writing data or another KVM_RUN**.
4. On log failure, stop through the existing determinism-error path before writing data/reentry.
5. Otherwise data.fill(0), then copy min(4,data.len()) little-endian bytes of the validated value once; failure leaves all data bytes untouched.

The plan's sticky failure remains reachable through `with_inject_plan_mut` after the rail restores the bus. In the existing inner body's Err(run_result) arm, immediately after restoring bus/log ownership, inspect/copy the sticky decision failure BEFORE calling run_error_to_status. If present, build its typed FAILED_PRECONDITION status; otherwise call the existing mapper. This is a specific change to that Err arm, not a wrapper around an already-mapped DATA_LOSS status. The outer wrapper receives the final Status, extracts any usage needed before cleanup, clears the plan and returns that Status unchanged. Setup/capture errors already expressed as Status remain their existing type; do not invent a broad RunError conversion. Set RuntimeThreadState::Faulted and mark the manager slot Faulted; do not return a successful RunResponse or make snapshots available from it. Exhaustion -> FAILED_PRECONDITION / `DECISION_SCRIPT_EXHAUSTED`; bypassed/invalid query -> FAILED_PRECONDITION / `DECISION_QUERY_INVALID`. Encode the structured DecisionScriptFailure via existing tonic Status details/ErrorDetail convention, not by parsing exception strings. ErrorDetail.icount uses cumulative API icount, while its nested segment_icount uses the segment counter; obtain both from the same IN exit using the existing conversion. Invalid request encoding is INVALID_ARGUMENT, not a slot fault. Existing determinism faults retain DATA_LOSS.

Success sets decision_script_usage after all entries actually consumed are counted, including normal early stop. Clear it from runtime state after constructing the report. On a late capture error after the VM is already Paused, keep the existing capture error/lifecycle behavior and still clear the script; report consumption in structured diagnostics if available, without resuming or replaying the Run. Restore factories always create inactive fresh plans. The device regression snapshots a pending OUT, restores into an inactive device, explicitly begins a NEW script and only then answers the pending IN. Production drive_recorded_run performs no restore/re-execution of its live bus; epoch bisection code captures checkpoints only. Replay owns separate fresh restore buses. No shared active cursor or capturing recording factory is required. A future active-run import would need a separately defined contract and is not introduced here. Fork and checkpoints serialize only existing guest/device state, so the caller must supply a fresh script to each future Run. No interactive pending-answer operation is added.

Update `.agents/docs/determinism-hypervisor/API.md` and the new guide for typed failure, recovery by Destroy/Restore, per-call lifetime, streaming terminal errors and discarded leftovers. RunWithFrameCapture must stream the typed terminal error on script failure without a done success event. No new counters/labels are required beyond usage/error details and current slot-fault reporting.

## Replay stays log-owned

Existing replay_engine.rs `ReplayInjectPlanSource::from_reader` reads canonical detchannel PIO_ANSWER records, preserving occurrence/seq/icount/boundary_rip/value. `ReplayInjectFaultPlan` serves them and existing replay exit checks classify missing/mismatched answers. Keep this ownership and the separate restore factory. Replay and VerifyReplay receive no request script, names map or fixture-derived decisions. Scripts and usage counters are excluded from device snapshot/hash preimages; otherwise different unused suffixes would perturb state and break the shared-prefix property.

Do not add a DHILOG record kind or schema version. A successful script choice is already a logged input at the IN's deterministic segment icount with the normal context boundary metadata. Preserve the existing recording context's RIP policy rather than inventing a new one. Virtual time is a function of icount; script parsing/lookups cannot advance it. No runtime network/model calls or waits.

Future 2gna can translate a response tape into this upfront occurrence list and use the same canonical answer records. For future lggp, only the accepted-answer logging boundary is reusable: current failure consumes the latch/pending query and faults the slot. Interactive work must separately define consume-on-accept (possibly an SDK peek seam) and a resumable unanswered-IN snapshot/pause policy. This package implements neither feature and must not rely on either bean.

## Worker and replay tests

NEW host-pure script tests are in C. NEW x86 service tests (in existing service tests) are `run_script_invalid_preserves_paused_slot`, `run_script_failure_has_typed_details_and_faults`, `run_script_lifetime_covers_early_returns`, `run_script_no_detchannel_rejected_before_running`, and `frame_capture_script_error_is_terminal`. Typed status details must use the existing raw-prost convention: `service::slot_error_to_status` at service.rs:1122 constructs ErrorDetail, calls prost::Message::encode_to_vec, and passes those bytes to Status::with_details. Existing service::tests::runtime_status_detail decodes Status::details directly as ErrorDetail. Use that same encoding for all new statuses, not google.rpc.Status/Any. INVALID_ARGUMENT details use Reason::Invalid and entry_index (zero for a list-level limit); exhaustion/query errors carry their actual context. No new public decoder is needed. Assert script errors never become DATA_LOSS.

NEW x86 lib test `checked_inject_exhaustion_leaves_io_buffer_untouched` builds a synthetic IoIn with sentinel bytes, exercises service_exit_with_detchannel after three accepted queries, and checks Err, unchanged IO bytes and sticky typed exhaustion. This rail uses shared mock memory/counter-free exit dispatch, so it runs on hosted x86 without KVM; do not expose runtime internals publicly. NEW `checked_inject_log_failure_never_completes_io` injects LogWriter failure and proves DATA_LOSS/log_fault, untouched IO and no success publication, without asserting rollback of partial bytes. Inject log failure can be tested without production hooks using the existing ctx.rs::log_failures_stick_in_log_fault pattern: pre-log a later icount, then dispatch the accepted answer at a lower icount to trigger IcountRegressed. Existing boundary.rs uses on_exit(exit)?/break Err on handler failure, statically proving no following KVM_RUN on that path.

The first lifecycle test should inject failures at setup/capture/end paths through existing test seams, not build a second runtime. Keep the architecture rule in tests/arch_dependency_rule.rs.

On x86, extend existing replay_engine tests with NEW `scripted_recording_replays_without_script` and `unused_script_suffix_does_not_change_log_or_hash_input`: record via the checked plan; decode canonical answers into the current replay source; replay with no live plan; compare exact packed values and generated canonical record bytes. Include nonzero kind/arg, arg max and explicit Proceed. Preserve existing tests `log_backed_replay_detchannel_answers_nonzero_inject`, `replay_detchannel_reports_missing_inject_answer_as_divergence`, `replay_detchannel_consumes_unmatched_zero_before_nonzero_inject`, and `reseal_classifier_labels_pio_answer_mismatch`. Existing replay tests are x86-gated; do not claim ARM exercises them.

Commands and KVM behavioral acceptance are centralized in [04-acceptance-and-gates.md](04-acceptance-and-gates.md). No live tests were run in this planning session.

## Lifecycle matrix (applies to both Run entry points)

| Condition | Status/result | Slot state and script cleanup |
| --- | --- | --- |
| Invalid encoding/list | INVALID_ARGUMENT, DECISION_SCRIPT_INVALID, raw-prost ErrorDetail | No actor mutation, remains Paused; no installed script |
| Nonempty script without detchannel | FAILED_PRECONDITION, DECISION_SCRIPT_NO_DETCHANNEL | Remains Paused; no execution; clear any installation |
| Exhausted/query-invalid | FAILED_PRECONDITION, typed DecisionScriptFailure | Faulted, no IO completion/reentry; clear script |
| Log/determinism failure | Existing DATA_LOSS | Existing Faulted behavior; clear script; no successful recording |
| Successful normal/early stop | RunResponse plus exact usage | Existing Paused behavior; discard unused suffix |
| Capture error after a successful held boundary | Existing capture Status, no guaranteed usage detail | Preserve existing Paused behavior; clear script |
| Stream receiver cancel/watchdog stop | Existing frame-boundary cancellation behavior | Preserve existing flow/status; clear script; do not guarantee delivery to a disconnected receiver |

Streaming terminal ownership is already service.rs:5589–5599: only the result returned by drive_recorded_run becomes a Done or Err terminal item. Build usage/typed status before returning to that emitter. A decision failure produces Err and no Done. Preserve unrelated setup errors and cancellation behavior rather than reclassifying them as decision failures.


# Revised plan file: 03-guest-fixture-and-cross-repo.md
# 03 — Reusable guest and cross-repository handoff

Work package G. Owner: guest-sdk maintainer (the organization lead). Prerequisite: agree the narrow fixture contract below. This file is a proposed local cross-repo request, not a claim that a Beans request exists or has been accepted. Do not edit the read-only sibling during this planning session.

## Dependency and request status

| Piece | Owner / canonical location | Consumer and evidence | Blocking status / unblock evidence |
| --- | --- | --- | --- |
| Proposed request SD-SDK-01 | guest-sdk; future canonical `bn request` in that repository. Until filing is authorized, this document is the local proposed request. | Hypervisor package T is a required planned consumer of the new guest. Existing SDK workloads, musl CI and image builder establish ownership precedent. | Blocks complete-plan Ready and package T: owner acceptance plus immutable clean commit containing fixture/builder/docs, executable builder result and source/artifact checksums. Current evidence revision does not contain the fixture. |
| Fixture source pin | Hypervisor, NEW `ci/scripted-decisions-guest-sdk.rev` | New KVM acceptance must consume exactly the SDK deliverable. | Cannot populate with the current baseline revision. Put the real delivered commit here after SD-SDK-01 completes; never a placeholder SHA. |
| Public API schema | Hypervisor `proto/hypervisor.proto`, generated by `dh-proto` | Worker is the demonstrated consumer. | Local work; no control-plane/determinism-proto schema change. `docs/decisions/proto-seam.md` forbids extending its placeholder. |
| Future consumers | Orchestrator, mergeable-histories and deterministic-LLM experiments | Operator-named prospective consumers; no claim that they already consume this fixture. | Non-blocking adoption; no new repository or deployment. |

Requested by: determinism-hypervisor scripted-decisions plan, 2026-12-12. Priority: the parent bean's routing acceptance. Decision owner: guest-sdk maintainer for delivery, hypervisor maintainer for consumer pin. Response should be recorded against the future canonical Beans request, with commit, accepted contract and gate evidence, then linked here by the authorized implementation operator. Creating or linking that request is deferred; this planning session performs no tracker writes.

Order: SDK owner accepts the contract; SDK sibling plan/PR implements G; SDK returns a usable commit and build evidence; hypervisor pins that commit and implements T. Local C/D/W work can proceed against this contract without waiting, but full acceptance cannot. The SDK may build the fixture in its own CI; this plan requests no registry, binary hosting or release infrastructure.

## SDK change surface (all new unless marked existing)

- Add `decision-tree` bin in existing `tests/vm/workloads/Cargo.toml`, source `tests/vm/workloads/src/bin/decision_tree.rs`.
- Add `tests/vm/fixtures/decision-tree/boot.toml` under existing `tests/vm/`; create the `fixtures/decision-tree` directories.
- Add `image/build-decision-tree-fixture.sh <outdir>` under existing `image/`.
- Add `tests/vm/tests/decision_tree_roundtrip.rs` beside existing `m5_inject_roundtrip.rs`.
- Add `docs/workloads/decision-tree.md` under existing `docs/` (new `workloads` directory).
- Extend existing `.github/workflows/ci.yaml` musl/KVM lanes to cover the fixture where appropriate.

No FaultPlan trait, SDK inject API, wire packing, agent protocol or generic workload launcher change. The guest uses current SDK region registration, plain autostart, `poll_input` and `frame_mark`.

## Guest contract

Use N=8 fixed points `decision-tree.step.0` through `decision-tree.step.7`, in that order regardless of the chosen branches. No dynamic strings, randomness, filesystem input, timers or host-derived values influence its path. Build a static x86_64 musl executable. It must reject SDK initialization and publication errors rather than quietly running in standalone mode.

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

Hypervisor T creates NEW `ci/prepare-scripted-decisions.sh`, reads the SDK revision pin, requires the sibling checkout to equal it, invokes the SDK builder and verifies fixture.json/artifact digests. Default output is `target/scripted-decisions-fixture`. The KVM CI checkout must use the delivered SDK commit, then run the preparation script; do not float the fixture source at sibling HEAD. Update the SDK checkout ref in the affected workflow using the pin read from the already-checked-out hypervisor. All hypervisor CI lanes must use the same SDK pin, including hosted dependency builds. Require the commit to be available/reachable from the owner-approved default branch or an immutable owner tag; owner response includes the exact ref and successful SDK CI/builder evidence. Local consumer preparation checks a clean checkout and compares fixture.json against the artifacts it built itself; artifact digests are provenance, not a substitute for verifying its own build.

Use existing WorkerService BzImage CreateVm/Run/TakeSnapshot/RestoreSnapshot/ReadGuestMemory and real in-process snapshot-store test plumbing. A test-local MachineConfig uses 128 MiB RAM, one vCPU, clock 1/1, EPOCHS_ON and the current default epoch length; it enables detchannel, pv-clock, pv-pad, entropy, debug serial and a generated deterministic 4-KiB all-zero base block image. MachineConfig always has base_image_hash and build_bus can resolve pv-blk; provide the real harmless image rather than a conditional branch in the test setup. Cache kernel/initramfs/base bytes under their content keys using the current resolver. Do not call the game-specific M9 artifact/config helpers or require private payloads. Copy the generic real-store setup from `common::spawn_store_blocking` at tests/common/mod.rs:1042 and the content-cache/WorkerConfig patterns in tests/linux_worker_api.rs and common/mod.rs; do not call m9_linux_ready_snapshot or m9_linux_machine_config. Existing `common::input_log_payload` and `common::verify_replay_done` are reusable generic helpers, not application launch dependencies. A NEW `scripted_linux_ready_snapshot` helper in common/mod.rs factors only this plain boot/store setup. No public launch endpoint, worker manifest loader or DeviceEvent application is added.

## SDK acceptance and reuse documentation

NEW pure test `decision_tree_model_matches_published_state` recomputes known A/B paths and digest vectors. NEW ignored VM test `decision_tree_region_and_branches_roundtrip` uses the existing detguest-vmtest harness with a test-local scripted FaultPlan to prove eight real queries, eight frame markers, readable retained region and model-correct paths. No new production test harness in the hypervisor.

The SDK reuse doc must include build prerequisites/commands, minimal plain boot manifest, startup gate, point names, answer schema, 132-byte field sequence and version, digest algorithm, lifetime, and an independent example decoder. Explain how to read via region name/layout, never physical addresses. The hypervisor adds NEW `docs/guides/scripted-decisions.md` under existing `docs/` with the request shapes, two sample scripts, typed errors, unused-entry resubmission, restore/run/log/replay commands or executable test walkthrough, fixture pin and gate commands. Link SDK doc by repository-relative identifier plus pinned revision. Describe prospective orchestrator, histories and LLM reuse without implementing their projects.

Golden vectors (actual planning-time pure arithmetic probe, not a guest/KVM test): script A's final node is 255 and final digest is 0x5b448a795c2972af; B differing only at zero-based k=4 has node 263 and digest 0xede6d494287538d6. The first four completed-step digests match. All intermediate vectors are in research/digest-probe.json. Both SDK and hypervisor pure models must assert these literal vectors independently; no private RAM offsets are needed to specify the field sequence. The SDK VM test releases the startup gate with existing VmHarness::set_pad(0,1) at a held boundary.


# Revised plan file: 04-acceptance-and-gates.md
# 04 — Integration acceptance and quality gates

Package T. Prerequisites C/D/W, accepted SDK package G, a delivered clean SDK commit in the revision pin, and the builder's verified fixture output. All test/script names below marked NEW are proposed implementation deliverables, not commands already run or existing capabilities. No KVM-backed test can execute on this aarch64 planning host.

## Test target and setup

NEW `crates/dh-worker/tests/scripted_decisions.rs`, x86_64 gated, contains ignored live tests using WorkerService over the existing test API/store plumbing. Require `DH_SCRIPTED_FIXTURE_DIR`, default skip policy fail-closed (`DH_SCRIPTED_ALLOW_SKIP=0`); only an explicit developer value 1 permits a printed skip. CI always uses 0. Fail on missing/rw-inaccessible KVM, dirty-ring/counter capability, reserved slot core, fixture files, revision match or checksum mismatch. An ARM invocation must be rejected by the gate command before cargo can pass an empty cfg-gated target. Use file-level #![cfg(target_arch="x86_64")] and top-level test functions with the exact seven names below; no enclosing test module changes the focused name. Resolve a relative DH_SCRIPTED_FIXTURE_DIR against the workspace root derived from CARGO_MANIFEST_DIR/../.., never the cargo test process cwd (which is the package directory). For reserved cores reuse DH_M7_ACCEPT_SLOT_CORES and public slot_manager::parse_core_list plus the online/allowed-intersection check pattern in tests/m7_fork_verify.rs::acceptance_slot_cores. Require at least two permitted reserved cores and use two for this test worker; factor only the generic validation into common if useful. No new core environment or runner provisioning policy.

The NEW scripted_linux_ready_snapshot helper uses common::spawn_store_blocking for the real store and existing common::ensure_cache_entry for kernel/initramfs plus a generated deterministic 4-KiB zero base image. Construct plain BzImage MachineConfig locally, with SDK detchannel/pad/clock/entropy/serial/pv-blk devices; no application-specific M9 launch helper. Use the existing WorkerService/CreateVm patterns from linux_worker_api.rs, masked CPUID from KvmSystem, and two allowed reserved slot cores (one execution slot and capacity for replay). Keep an empty root script. Run(next_sdk_event stream=EventKind::Ready, hard_icount_cap=10_000_000_000), decode the actual returned Ready payload and require unit 0 plus the expected named region. If an earlier/nonmatching Ready is observed, continue deterministically with the same empty script; do not snapshot on an arbitrary SDK event. Read region layout 1, completed=0/status=0 and verify no InjectQuery in root backlog. Take and seal root S; destroy its live lease.

Restore S afresh for each branch with omitted entropy_seed to continue its PRNG. service.rs:4639 initializes restored segment_icount=0 even though public cumulative icount continues from S. Release the startup gate by InjectInputsRequest with one ScheduledEvent: at=AtIcount(1), event=PadSet{port:0,buttons:1}. The existing queued_input_from_proto requires at_icount strictly greater than current SEGMENT icount; do not schedule at S's cumulative icount+1. Both branches use segment icount 1. This is the existing InjectInputs RPC, not a new guest event application path. All later decisions come from the script, not the pad start signal.

For each recording inject that same PAD_SET start signal, then Run(frame_budget=8, hard_icount_cap=2_000_000_000, script, CaptureSpec for the 132-byte path region). Require BUDGET_REACHED, exactly eight frames, status=1, completed=8, and usage total=8/consumed=8/unused=0. ReadGuestMemory of that named region must equal capture.feature_bytes. Seal via TakeSnapshot and extract that segment's actual DHILOG from the real snapshot-store. Check Run.state_hash.hash equals TakeSnapshotResponse.state_hash.hash; do not substitute snapshot identity or a toy digest. Reuse common::input_log_payload(store, response.input_log_id) to fetch/decode the store container into canonical DHILOG. Reuse common::verify_replay_done(svc, S, response.input_log_id), whose request is VerifyReplayRequest{base:Some(S), log:InputLogId(...), bisect_on_divergence:Some(false)}; require terminal VerifyDone.end_state_hash.hash equal the recorded hash, with no Divergence or missing Done. Its total_icount is the segment log axis, so compare it to recorded segment length (Run.icount minus S cumulative icount), not the cumulative Run.icount. Release recording leases before repeated replay or provision the second slot; every VerifyReplay invocation creates/releases its own replay runtime.

Scripts: A is eight kind-64/arg-0 entries. B equals A except decision k=4 (zero-based) has arg=1. Independently compute expected node/branch/digest vectors from the documented guest model. The guest must actually observe each packed answer; inspecting the supplied script alone proves nothing.

## Exact acceptance tests (NEW)

| Test | Required observable result |
| --- | --- |
| `linux_scripted_decisions_two_scripts_diverge` | A/B from identical S produce different final state_hash and different region branches/node/final digest; each region matches the pure model and canonical PORT_INJECT answers. |
| `linux_scripted_decisions_dhilog_replays_20x` | Record A and B once; call VerifyReplay on each log/root pair 20 separate times, with a fresh replay runtime each time and no script input. All 40 completion hashes equal their own recorded Run hash. No divergence/skips; count and print all 40 successful checks. Repeating the same two recording commands 20 times does not satisfy this test. |
| `linux_scripted_decisions_exhausted_fails_typed` | Three entries cause the fourth query to return FAILED_PRECONDITION, ErrorDetail.code DECISION_SCRIPT_EXHAUSTED, typed reason/index=3/consumed=3/total=3 and query/icount context. Slot Faulted; no successful RunResponse, and further Run/TakeSnapshot/introspection requests are rejected until Destroy/Restore. The public integration target asserts only those API-visible properties, including a zero-entry script. D proves zero rejected PIO_ANSWER records; the x86 service lib sentinel test in 02 proves untouched IO on the fourth request; boundary.rs error propagation proves no following KVM_RUN. Do not add public runtime/log access or read a faulted slot to assert internals here. |
| `linux_scripted_decisions_unused_and_reset` | On one restored runtime run frame_budget=3 with eight entries: consumed=3/unused=5. On THAT same paused runtime an empty next script fails at its first subsequent query, index=0/consumed=0; this detects retention that a completed/spinning guest cannot expose. On a fresh execution, resubmit the five-entry suffix after the same three-frame stop and complete correctly. Also keep nine-entry/eight-frame usage, restore-with-empty, a no-query short budget, and a fork at the three-frame non-pending boundary whose empty child script exhausts; no suffix inheritance. |
| `linux_scripted_decisions_shared_prefix_before_k` | Canonical records strictly before the differing k-th answer (exclude enclosing header/trailer/AUX bookkeeping) are byte-identical, including icount stamps and any epoch links. Prefix path/digests through k-1 match. For a direct public state_hash assertion, record both branches with identical two-Run segmentation: first frame_budget=k while supplying the full A/B scripts (which differ only in their UNUSED suffix), compare state_hash and region and unused=8-k, then explicitly resubmit the remaining suffix; their post-k paths/hashes diverge. Do not compare hashes across different Run boundaries, which add final links. |
| `linux_scripted_decisions_same_branch_repeats` | Two fresh restores and the same A script produce identical final hashes, canonical inputs and region bytes; also repeat the changed B branch twice, as the fork-at-k research boundary requires. |
| `linux_scripted_decisions_frame_capture_error_before_first_frame` | The toy has no framebuffer: RunWithFrameCapture would fail on its first frame capture. Use an EMPTY script after startup release, so the first IN fails before any frame marker; require a typed terminal error and no Done. Successful capture neutrality/usage is covered by existing framebuffer service/stream fixtures, extended with new proto fields and empty-script usage. Do not add a framebuffer to the tiny guest or waive the renderer's current contract. |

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

**x86_64 KVM host and self-hosted kvm-intel CI.** Add a named step to existing `.github/workflows/ci.yaml` after pinned sibling checkout/toolchain provisioning. Install the existing SDK musl/kernel build prerequisites using its established CI conventions; cache image/build but validate fixture metadata each time. New CI script/variables must be documented in the guide. Use the same DH_M7_ACCEPT_SLOT_CORES list already used by this lane and export it before this command block. Before running either command, the NEW ci/check-scripted-decisions-tests.py must list the target tests, require the seven exact top-level acceptance names for the full target and the one exact focused replay name, and fail on zero tests or a changed name; it also rejects non-x86 execution. This small test-presence check invokes cargo test --release -- --ignored --list, not KVM or the acceptance body. Then:

```sh
test "$(uname -m)" = x86_64
test -c /dev/kvm && test -r /dev/kvm && test -w /dev/kvm
command -v nasm
python3 ci/check-scripted-decisions-tests.py
./ci/prepare-scripted-decisions.sh
cargo build --workspace
cargo test --workspace
DH_SCRIPTED_ALLOW_SKIP=0 DH_SCRIPTED_FIXTURE_DIR=target/scripted-decisions-fixture cargo test -p dh-worker --test scripted_decisions --release -- --ignored --nocapture --test-threads=1
DH_SCRIPTED_ALLOW_SKIP=0 DH_SCRIPTED_FIXTURE_DIR=target/scripted-decisions-fixture cargo test -p dh-worker --test scripted_decisions --release linux_scripted_decisions_dhilog_replays_20x -- --ignored --exact --nocapture --test-threads=1
```

The focused 20x command is independently reproducible and its body fixes the repeat count at 20 per log; do not expose a lower-count acceptance override. The implementation session must archive the focused replay invocation once. It may run the other six live tests with --skip linux_scripted_decisions_dhilog_replays_20x to avoid duplicating 40 replays in that session; the unfiltered CI target always includes it. The presence checker guarantees both forms select real tests.

**guest-sdk hosted x86 / its musl lane**, run from the accepted guest-sdk checkout:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
cargo test -p detguest-workloads --bin decision-tree
cargo build --release --target x86_64-unknown-linux-musl -p detguest-agent
cargo build --release --target x86_64-unknown-linux-musl -p detguest-workloads --bin decision-tree
./image/build-decision-tree-fixture.sh "$DECISION_FIXTURE_OUT"
```

SDK's own workflow currently uses fmt --all; do not copy that flag to the hypervisor. On SDK's ARM lane preserve its existing subset of wire/host/SDK pure tests, not an invented whole-workspace KVM build.

**guest-sdk x86 KVM CI/host:**

```sh
DETGUEST_VM_TESTS=1 cargo test -p detguest-vmtest --test decision_tree_roundtrip --release -- --ignored --nocapture --test-threads=1
```

The new VM test must fail when DETGUEST_VM_TESTS=1 and KVM/artifacts/build prerequisites are missing, following existing m5_inject_roundtrip behavior.

## Evidence and stop/go conditions

Archive test names/counts, fixture source revision/artifact digests, selected core and capability checks, root snapshot identity, script lists, both recorded hashes and 40 replay comparisons as clean test evidence. Hashes may appear; private payloads, physical RAM addresses and host-local paths may not. Missing artifact/SDK pin, skipped live tests, failed required gate or untyped fallback is not acceptance. Proposed gates above have not been executed during planning. Static source inspection and source-tree integrity are the actual planning checks.

## Start-signal and segmentation rules

Inject the single PAD_SET start signal once after a fresh restore of S for full A/B, empty/three-entry exhaustion, the mid-path cleanup scenario and the frame-capture first-query error. Do not inject it on the second Run of a segmented execution: pad state is already nonzero. For the zero-query unused test, restore S and deliberately send NO pad, then use a short fixed icount budget; the guest stays in its wait loop. VerifyReplay receives only S plus the SEALED log, which must already contain exactly one canonical start PAD_SET and the accepted PIO answers. Never reinject pad or pass a script on replay.

For k=4, the common prefix is completed occurrences 0–3 and the first stop is frame_budget=4. Supplying the full A/B scripts to that stop proves unused suffixes do not influence the hash; both report unused=4. The second Run supplies only the remaining four entries and no additional pad. Mid-path cleanup uses a separate three-frame stop so an immediately following empty Run definitely encounters a fourth query. These are new test scenarios over existing Run boundaries, not pending-question pause operations.


# Revised plan file: 05-execution-handoff.md
# 05 — Execution handoff

Current status is Blocked by B1 in [00](00-overview.md). This is a planning deliverable, not implementation or approval to publish. The current operator will manage plan commits. Do not infer authorization to mutate the read-only sibling, file requests, push or open a PR from this document alone.

## Dependency-ordered work

| Package | Change surface | Prerequisite / gate |
| --- | --- | --- |
| C | proto/hypervisor.proto, dh-proto tests, dh-worker Cargo dependency gating, NEW worker scripted_decisions module/lib declaration, normative API docs, affected struct literals | 01; proto roundtrip + pure script tests on either architecture; check x86 literals compile |
| D | dh-devices detchannel checked answer path and normal/restored/fallback/log-once tests | C contract; device tests anywhere; SDK FaultPlan unchanged |
| W | service RuntimeDetChannel alias/build/downcasts, both Run RPCs, drive_recorded_run wrapper/exit handling/typed errors/cleanup | C and D; x86 service/replay tests, no script in snapshot/hash state |
| G | guest-sdk bin/boot fixture/builder/VM test/reuse doc and owner response | May run alongside C/D/W in an independently authorized SDK sibling session. Must deliver real pin/evidence to clear B1 |
| T | NEW hypervisor scripted_decisions test target, CI fixture prep/revision pin/test-presence check/workflow step, docs guide | W + usable G pin; all acceptance including 40 replay checks on x86 KVM |

Do not serialize G behind local routing unnecessarily, and do not start T's acceptance against an assumed artifact. One lead integrates shared proto/service files; no parallel edits to the same file. No subagent requirement is imposed on the implementation session by this plan.

First local implementation action: package C in [01](01-script-contract.md). First full-plan unblock action: guest-sdk maintainer accepts/delivers SD-SDK-01 as specified in [03](03-guest-fixture-and-cross-repo.md), and hypervisor maintainer records the actual source pin. No new product questions are required.

## Before coding

Read AGENTS/CLAUDE and run bn prime; use Beans for task tracking under that session's authorization. Recheck branch feat/scripted-decisions and recorded baseline/source inventory; preserve unrelated changes. Read independent Fable/Astra review artifacts when added and disposition them in the separate authorized session before implementing. Current planning panel does not substitute for those reviews. If code has changed since this evidence snapshot, inspect the changed call paths rather than blindly applying line numbers.

Use [04](04-acceptance-and-gates.md) for the exact commands. Local ARM can run pure contract/device gates and host workspace checks; it cannot prove cfg-gated worker runtime or KVM behavior. The existing hosted x86/ARM CI gates and self-hosted KVM lane remain required. Do not spend long trying to emulate x86 KVM on the planning machine.

## Integration stop/go

Stop on a new required SDK API change: the selected design needs only a fixture addition, not a FaultPlan trait fork. Stop if script/cursor leaks into serialized/hash state, if any IO buffer/reentry accepts an error placeholder, if a script failure becomes DATA_LOSS, if the fixture needs generic launch beans, or if a mandatory live test skips. Record the concrete blocker and owner; do not add hidden defaults or expand excluded projects to make a gate pass.

A successful recording must have exactly one canonical INJECT answer per consumed entry and no script dependency on replay. The inner Err arm must map sticky decision failures before the generic mapper; the wrapper must extract report/context before clearing the plan on every exit, including a late capture error. Preserve unrelated error/cancellation lifecycle from the matrix in 02. Preserve existing log/replay failures as determinism errors. The normal runtime fault path requires Destroy/Restore for recovery; no answer-later retry is implemented.

Complete C/D/W host gates before wider KVM acceptance. After G/T integration, run all fmt, clippy -D warnings, build and workspace tests in 04 and explicit x86 KVM acceptance once. Run the focused 20x replay command once for its mandatory acceptance artifact; do not repeat already-passing broad gates without a changed implementation or new concern.

## Definition of done for the future implementation

All requested outcomes map to the C/D/W/G/T tests in 04 and pass at their stated locations. SDK owner response, immutable source pin and generated artifact digests are recorded. Both A/B paths and all 40 replay hashes are verified; changed B repeats twice; shared prefix passes under equal boundaries; exhausted/empty scripts produce typed faults with no fallback answer; unused entries and stream/restore/capture cleanup pass. Guest and consumer docs reproduce the workflow without private data or physical addresses.

The later implementation session then runs the requested review-gauntlet, with its two verified commit/push checkpoints and normal repository session close rules as authorized there. This planning session performs none of those actions. Do not close qai9 based on a plan or on ARM-only tests. Hand off actual commands, outcomes, pins and any unrun gate honestly.

Deferred beans remain lggp, jg6a, h4ti, o7fg, 2gna, orzy, 6e40, ydep and qw6s; do not create duplicates in this planning session. No unrelated follow-up work has been discovered beyond the explicit SDK dependency and listed non-goals.

Final planning delivery checklist: print Ready/Blocked, plan path, plain chosen design/reason, every proposal/refinement seat status including retries/splits/fallbacks, cross-repo pieces/B1 recovery, actual checks versus proposed gates, and any genuine open question for Matt. Verify --timeout 1800 manifests, independent same-packet seats and final reviewed snapshot hash before changing provenance from pending. No commit/push is authorized in this planning session.
