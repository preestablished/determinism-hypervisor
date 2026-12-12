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
