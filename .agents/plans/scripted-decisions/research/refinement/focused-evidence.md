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
