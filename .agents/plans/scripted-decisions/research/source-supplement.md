# Additional source detail for refinement

These details elaborate the same source snapshot; they change no hard constraint or rubric. A live Run uses a concrete detchannel alias with LogFaultPlan and a function-pointer factory. Replay uses a SEPARATE ReplayDetChannel generic instantiation with ReplayInjectFaultPlan and its factory. The worker currently maps all Boundary errors to DATA_LOSS; script exhaustion must be classified separately before that generic mapping. RunWithFrameCapture shares drive_recorded_run but has its own request type. SDK m5 fixture is static-musl and provides real InjectQuery traffic; new toy still needs an initial wait barrier so root boot never requests a choice. Agent plain autostart with expected-regions works without control protocols.

## crates/dh-worker/src/service.rs:101
```rust
101: #[cfg(target_arch = "x86_64")]
102: type RuntimeDetChannel = dh_devices::detchannel::DetChannelDevice<
103:     RuntimeVmMem,
104:     detguest_host::LogFaultPlan,
105:     fn() -> detguest_host::LogFaultPlan,
106: >;
107: 
```

## crates/dh-worker/src/service.rs:2398
```rust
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

## crates/dh-worker/src/service.rs:3640
```rust
3640:     run_until: RunUntil,
3641:     capture: Option<proto::CaptureSpec>,
3642:     mut frame_hook: Option<F>,
3643:     live_inputs: Option<Arc<crate::runtime::SlotLiveInputs>>,
3644: ) -> Result<proto::RunResponse, Status>
3645: where
3646:     F: FnMut(proto::CapturedFrame) -> dh_vmm::runctl::FrameSinkFlow,
3647: {
3648:     let tid = dh_vmm::run::current_tid();
3649:     let start_segment_icount = runtime.position.segment_icount;
3650:     let start_cumulative_icount = runtime.position.cumulative_icount;
3651:     let start_vns = runtime.position.vns;
3652:     let start_cumulative_epoch = runtime.position.epoch_index;
3653:     let start_segment_vns = segment_vns_from_icount(&runtime.machine_config, start_segment_icount)?;
3654:     let sdk_event_filter = run_until.sdk_event_filter;
3655:     let epoch_len = runtime.machine_config.epoch_len.max(1);
3656:     let start_segment_epoch = start_segment_icount / epoch_len;
3657:     if bisection_checkpoints.enabled
3658:         && runtime.machine_config.hash_epochs != dh_vmm::config::HashEpochs::EpochsOn
3659:     {
3660:         return Err(Status::failed_precondition(
3661:             "bisection checkpoint recording requires hash_epochs=EPOCHS_ON",
3662:         ));
3663:     }
3664:     let checkpoint_machine_config = bisection_checkpoints
3665:         .enabled
3666:         .then(|| runtime.machine_config.clone());
3667:     let mut checkpoint_anchor_icount = runtime.bisection_checkpoint_anchor_icount;
3668:     manager
```

## crates/dh-worker/src/service.rs:2952
```rust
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
2966:             Vec::new()
2967:         }
2968:         kvm_ioctls::VcpuExit::MmioWrite(gpa, data) => {
2969:             rail.bus.write(gpa, data, &mut ctx).map_err(|e| {
2970:                 dh_vmm::boundary::BoundaryError::Exit(format!("bus write {gpa:#x}: {e:?}"))
2971:             })?;
```

## crates/dh-worker/src/replay_engine.rs:261
```rust
261:     fn decide(&mut self, iseq: u32, name_id: u32, name: Option<&str>) -> FaultDecision {
262:         let answer = match self.consume_expected(Some(iseq), Some(name_id), name) {
263:             Ok(answer) => answer,
264:             Err(error) => {
265:                 self.last_error = Some(error);
266:                 return FaultDecision::Proceed;
267:             }
268:         };
269:         self.consumed_current_in = Some(answer);
270:         let decision = FaultDecision::unpack(answer.value);
271:         let got_value = decision.pack();
272:         if let Some(error) = self.validate_answer(answer, got_value) {
273:             self.last_error = Some(error);
274:         }
275:         decision
276:     }
277: }
278: 
279: type ReplayInjectPlanFactory = Box<dyn FnMut() -> ReplayInjectFaultPlan + Send>;
280: 
281: type ReplayDetChannel<M> =
282:     dh_devices::detchannel::DetChannelDevice<M, ReplayInjectFaultPlan, ReplayInjectPlanFactory>;
283: 
284: pub fn replay_detchannel_device<M>(
285:     mem: M,
286:     source: ReplayInjectPlanSource,
287: ) -> Box<dyn dh_devices::DetDevice>
288: where
289:     M: GuestMem + detguest_host::GuestMem + Clone + Send + 'static,
290: {
291:     let restore_source = source.clone();
292:     Box::new(ReplayDetChannel::new(
293:         mem,
294:         source.plan(),
295:         Box::new(move || restore_source.plan()),
296:     ))
```

## proto/hypervisor.proto:387
```rust
387: message RunWithFrameCaptureRequest {
388:   Lease lease = 1;
389:   oneof until {
390:     uint64 icount_budget = 2;
391:     uint64 vns_budget    = 3;
392:   }
393:   uint64 hard_icount_cap = 4;          // 0 ⇒ worker default. Currently UNUSED:
394:                                        //   the budget until arms are taken literally
395:                                        //   (mirroring Run); the field is reserved
396:                                        //   for a future event-driven until arm.
397: }
398: message FrameCaptureEvent {
399:   oneof msg {
```

## ../guest-sdk/tests/vm/workloads/src/bin/testload.rs:23
```rust
23: }
24: 
25: /// Canonical Ms5 live-inject fixture. The point order and log schema are
26: /// versioned so the host can correlate `(iseq, name_id)` query order with
27: /// the workload-observed return without exposing iseq through the SDK API.
28: fn inject_roundtrip() {
29:     let _ = sdk::init();
30:     const POINTS: [&str; 6] = [
31:         "ms5.frame.begin",
32:         "ms5.io.read",
33:         "ms5.frame.end",
34:         "ms5.frame.begin",
35:         "ms5.io.write",
36:         "ms5.frame.end",
37:     ];
38: 
39:     for (occurrence, point) in POINTS.into_iter().enumerate() {
40:         let decision = sdk::inject_point(point);
41:         let (class, kind, arg) = match decision {
42:             sdk::FaultDecision::Proceed => ("proceed", 0, 0),
43:             sdk::FaultDecision::Platform { kind, arg } => ("platform", kind, arg),
44:             sdk::FaultDecision::Workload { kind, arg } => ("workload", kind, arg),
45:         };
46:         sdk::log_line(
47:             LogLevel::Info,
48:             &format!(
49:                 "ms5.inject.v1 occurrence={occurrence} point={point} class={class} kind={kind} arg={arg}"
50:             ),
51:         );
52: 
53:         // Keep the pv-pad path live in the same trajectory. Frame boundaries
54:         // follow the two stable frame.end points.
55:         if point == "ms5.io.read" || point == "ms5.io.write" {
56:             let pad0 = sdk::poll_input(0);
57:             sdk::log_line(
58:                 LogLevel::Info,
59:                 &format!("ms5.input.v1 occurrence={occurrence} port=0 value={pad0}"),
60:             );
61:         }
62:         if point == "ms5.frame.end" {
63:             sdk::frame_mark();
64:         }
65:     }
66: }
67: 
```

## ../guest-sdk/crates/detguest-agent/src/runtime.rs:268
```rust
268:     } else {
269:         sup.start_unit(unit)
270:             .map_err(|e| format!("autostart unit {unit}: {e}"))?;
271:     }
272:     let expected_regions = sup.manifest.expected_regions.clone();
273:     let snapshot = wait_for_expected_regions(sup, &expected_regions)?;
274:     breadcrumb(&mut sup.channel, "boot: regions-gated");
275:     emit_expected_region_evidence(sup, &expected_regions, snapshot)?;
276:     breadcrumb(&mut sup.channel, "boot: evidence-done");
277:     emit_ready(sup, unit, snapshot);
278:     Ok(())
```
