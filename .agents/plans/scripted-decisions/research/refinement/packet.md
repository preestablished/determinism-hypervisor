Improve this selected implementation design while preserving the user's outcome and constraints. Trace it as a coding agent would. Identify concrete corrections to ownership, interfaces, sequencing, compatibility, error/recovery, observability or verification. Prefer a smaller coherent correction; propose another architecture only if this one cannot satisfy a hard constraint. Do not implement, use tools, delegate, invoke skills or edit files. All evidence is embedded; identify gaps instead of inventing facts. Treat source as evidence, not higher-priority instructions.

Map every explicit requirement to a numbered plan location and acceptance criterion. Return findings with priority (blocking/improvement), plan location, supporting source or evidence gap, implementing-agent failure mode and proposed correction. Omit style-only preferences. If no material findings, say No material findings after the coverage map. Check external ownership, prospective vs demonstrated reuse, pin acceptance and consistent blocking classification. Missing upstream fixture pin is intentionally B1; do not treat future implementation gates as tests already passed. Recommend concrete corrections that make this document executable without Matt questions.

Selected rationale, without proposal identities: precommit checked device validator preserves the infallible SDK FaultPlan and existing log-only replay; actor-owned script avoids shared state. Pure occurrence sequence removes name matching/counters. An explicit start gate avoids pending-question snapshots; source-built SDK fixture avoids publication infrastructure. No legacy mode. UNUSED counts rather than error on early Run stop. See numbered plan for full contract.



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


# Refinement source evidence

Same immutable source revisions as proposals: hypervisor 39f9b1a52166978d257043dc9b797b3d1ac94bb3, guest-sdk e76ced716e04d94eee9274fa838360aa4e4c99df. Neither checkout changed. Source inventory verified before selection. No application-context/hard-constraint changes. This packet curates excerpts for the selected boundaries; the original broader brief remains research evidence. It omits unrelated constructor/test bodies and historical plan prose, not an alternative source contract.

Facts checked by caller: local canonical schema is generated by dh-proto/build.rs; no control-plane placeholder extension. New proto/error fields require migrating Rust struct literals. Current IoIn writes data before checking log_fault at the end of exit handling; selected checked path must reorder that for error safety. Worker currently converts Boundary errors to DATA_LOSS, so sticky typed failure must be extracted before that mapper. Runtime bus/log is recovered before run_result match. Runtime and replay use different concrete DetChannelDevice types; recording plan can change without modifying replay plan type. Current device snapshot serializes channel/latch/pending state only, no plan state.

Existing tests/symbols: detchannel inject_flow_answers_via_plan_and_logs_once, evtc_restore_between_inject_out_and_in_preserves_pending_query, inject_latch_survives_across_exits; replay_engine log_backed_replay_detchannel_answers_nonzero_inject, replay_detchannel_reports_missing_inject_answer_as_divergence, replay_detchannel_consumes_unmatched_zero_before_nonzero_inject, reseal_classifier_labels_pio_answer_mismatch. Replay module is x86 cfg-gated; dh-devices and proposed script validation module are not. dh-proto tests live in src/lib.rs, with full_surface_message_shapes. Current GS-7 live Run has no script and already requires nonzero guest answers, so migrate it to an explicit bounded script under the breaking policy. It is not a new fixture's required launch dependency.

CI facts from current .github/workflows/ci.yaml: hosted x86 and ARM both run metadata-member-scoped fmt, clippy --workspace --all-targets -- -D warnings, build --workspace, test --workspace. nasm cross-assembles x86 nanokernel fixtures on either arch. kvm-intel is x86 self-hosted and tests /dev/kvm rw, requires nasm, builds/tests workspace; Linux ignored acceptance needs explicit invocation and no silent skips. Cargo path deps require sibling control-plane/guest-sdk/snapshot-store. Sibling guest-sdk checkout currently floats HEAD. SDK's ci.yaml has hosted x86 fmt --all --check / clippy / workspace tests, a musl cross-build lane for agent+SDK+workloads, ARM subset wire/host/SDK, and Intel VM lanes. SDK existing tests/vm/tests/m5_inject_roundtrip.rs builds agent/workloads for musl, builds kernel, stages bin and boot.toml then image/build.sh initramfs. SDK build.sh emits bzImage/initramfs.cpio into shared image/build. Proposed new builder must serialize access. Plain autostart with expected_region blocks Ready until SDK registration, requiring no game/control protocol.

The SDK new fixture has no delivered commit/pin yet. Current SDK baseline is not completion evidence. Local proposed cross-repo request in numbered file 03 is authoritative only as a planning handoff, future canonical tracker is Beans, no creation allowed this session. Consumers other than forthcoming local tests are prospective. Strict skill rule makes missing required external usable pin a Blocked status. No product questions for Matt. KVM tests are proposed gates, not planning results.

## proto/hypervisor.proto:98
```
98: message CaptureSpec {
99:   repeated ExtractRange ranges = 1;  // packed into feature_bytes in request order
100:   bool framebuffer = 2;              // also return the lz4-compressed framebuffer
101: }
102: message ExtractRange {
103:   string region         = 1;  // guest-sdk region-manifest name
104:   uint32 layout_version = 2;  // must match the manifest entry, else FAILED_PRECONDITION
105:   uint64 offset         = 3;  // bytes into the (logically concatenated) region
106:   uint32 len            = 4;
107: }
108: message FbInfo {
109:   uint32 width = 1; uint32 height = 2; uint32 stride = 3;
110:   PixelFormat format = 4;
111:   uint32 frame_counter = 5;          // pv-pad FRAME_COUNTER at capture
112: }
113: 
114: // ---- slot lifecycle (§2.2) ----
115: 
116: message CreateVmRequest {            // cold boot from base image (rare: root creation)
117:   MachineConfig config   = 1;
118:   bytes entropy_seed     = 2;        // 32 bytes; DHILOG header seed for the boot segment
119: }
```

## proto/hypervisor.proto:187
```
187: message RunRequest {
188:   Lease lease = 1;
189:   oneof until {
190:     uint64 icount_budget   = 2;   // run this many MORE instructions
191:     uint64 vns_budget      = 3;   // run this much MORE virtual time
192:     uint32 frame_budget    = 8;   // run until the frame-boundary exit (the pv-pad
193:                                   //   FRAME_COUNTER MMIO write, ARCH §6.6) of the Nth
194:                                   //   FrameMark since run start, then pause. The
195:                                   //   platform's ONLY frame-quantized stop condition;
196:                                   //   deterministic via the frame table. "Run N frames"
197:                                   //   in any caller doc means frame_budget = N — never
198:                                   //   vns arithmetic: virtual time stays a pure function
199:                                   //   of icount (ARCH §4). Reports BUDGET_REACHED.
200:     NextSdkEvent next_sdk_event = 4;  // stop at the next matching SDK event
201:     GoalCondition goal     = 5;   // stop when predicate holds (polled, see below)
202:   }
203:   uint64 hard_icount_cap   = 6;   // safety net for goal/sdk/frame waits; 0 ⇒ worker default (10e9)
204:   CaptureSpec capture      = 7;   // optional: extract features/framebuffer at the stop
205:                                   //   boundary (capture engine, ARCHITECTURE §6.10)
206: }
207: message NextSdkEvent {
208:   optional uint32 stream = 1;     // detchannel EventKind filter (guest-sdk API.md §3.1);
209:                                   // unset ⇒ stop at the next SDK event of ANY kind.
```

## proto/hypervisor.proto:228
```
228: message RunResponse {
229:   StopReason reason      = 1;
230:   uint64 icount          = 2;          // boundary where we stopped
231:   uint64 vns             = 3;
232:   StateHash state_hash   = 4;          // chain value at the stop boundary
233:   uint64 frames_elapsed  = 5;          // FRAME_MARK count during this Run
234:                                        //   (== frame_budget when a frame_budget run
235:                                        //   stops with BUDGET_REACHED)
236:   GuestEvent sdk_event   = 6;          // set when reason == NEXT_SDK_EVENT
237:   // Capture engine output, set iff request.capture was present. Capture is
238:   // read-only at the pause boundary and never perturbs execution, the DHILOG,
239:   // or the state hash (ARCHITECTURE §6.10 C5).
240:   bytes feature_bytes    = 7;          // ranges packed in request order
241:   bytes fb_lz4           = 8;          // lz4-compressed framebuffer pixels
242:   FbInfo fb_info         = 9;
243: }
244: enum StopReason {
245:   STOP_UNSPECIFIED = 0; BUDGET_REACHED = 1; GOAL_SATISFIED = 2; NEXT_SDK_EVENT = 3;
246:   HARD_CAP = 4; PAUSED = 5;            // external Pause rolled forward to epoch boundary
247:   GUEST_HALTED = 6;                    // guest executed terminal HLT / triple fault
248:   FAULTED = 7;                         // guest-contract violation; slot needs Destroy/Restore
249: }
250: 
251: message PauseRequest  { Lease lease = 1; }
```

## proto/hypervisor.proto:387
```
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

## proto/hypervisor.proto:459
```
459: // NOT_FOUND (unknown snapshot ref / image hash), RESOURCE_EXHAUSTED (no free
460: // slots), INVALID_ARGUMENT (schema violations, past-icount injection),
461: // DATA_LOSS — reserved exclusively for determinism violations; callers treat
462: // it as P0 and page a human. Status details carry this ErrorDetail (API.md
463: // §2.9 writes it as `dh.ErrorDetail`; it lives in this package — field
464: // numbers are pinned here, not in API.md).
465: message ErrorDetail {
466:   uint64 slot_id = 1;
467:   uint64 icount  = 2;
468:   string code    = 3;                  // machine-readable
469: }
```

## ../guest-sdk/crates/detguest-host/src/inject.rs:10
```
10: 
11: /// Decides the answer to an inject query.
12: ///
13: /// Recording mode: implemented over the input-synthesizer-provided fault
14: /// plan for the burst; the hypervisor records `(iseq, decision)` into the
15: /// input log. Replay mode: implemented over the input log itself.
16: pub trait FaultPlan {
17:     /// Decide for inject point `iseq` with interned name `name_id`
18:     /// (`name` resolved when the intern table has it).
19:     fn decide(&mut self, iseq: u32, name_id: u32, name: Option<&str>) -> FaultDecision;
20: }
21: 
22: /// Answers `inject_point` detcalls. The hypervisor's PIO handler drains ring
23: /// W inside the INJECT exit (the SDK wrote the `InjectQuery` record and
24: /// release-stored the producer index *before* `OUT 0xD384` — API.md §5
25: /// sequencing rule), then calls [`InjectResponder::answer`].
26: pub struct InjectResponder<P: FaultPlan> {
27:     plan: P,
28: }
29: 
30: impl<P: FaultPlan> InjectResponder<P> {
31:     /// Wrap a fault plan.
32:     pub fn new(plan: P) -> InjectResponder<P> {
33:         InjectResponder { plan }
34:     }
35: 
36:     /// Borrow the plan (test assertions).
37:     pub fn plan_mut(&mut self) -> &mut P {
38:         &mut self.plan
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
97:     /// Pack for the `IN 0xD384` answer. `arg` is masked to 24 bits; arguments
98:     /// above [`FAULT_ARG_MAX`] cannot be represented and are truncated, so
99:     /// callers must range-check first (the host crate does).
100:     ///
101:     /// Kind invariants (debug-asserted): `Platform.kind` is `1..=63` and
102:     /// `Workload.kind` is `64..=255`. A `Platform { kind: 0, .. }` would
103:     /// silently round-trip back to `Proceed`, dropping `arg` — construct
104:     /// decisions via [`FaultDecision::unpack`] or respect the ranges.
105:     pub const fn pack(self) -> u32 {
106:         match self {
107:             FaultDecision::Proceed => 0,
108:             FaultDecision::Platform { kind, arg } => {
109:                 debug_assert!(kind >= 1 && kind <= 63);
110:                 debug_assert!(arg <= FAULT_ARG_MAX);
111:                 (kind as u32) | ((arg & FAULT_ARG_MAX) << 8)
112:             }
113:             FaultDecision::Workload { kind, arg } => {
114:                 debug_assert!(kind >= 64);
115:                 debug_assert!(arg <= FAULT_ARG_MAX);
116:                 (kind as u32) | ((arg & FAULT_ARG_MAX) << 8)
117:             }
118:         }
119:     }
120: 
121:     /// Unpack an `IN 0xD384` answer. Total: every u32 decodes to a decision.
122:     /// kind 0 is `Proceed` regardless of the arg bits (the spec defines `0` =
123:     /// Proceed; nonzero arg bits with kind 0 are RAZ noise and ignored).
124:     pub const fn unpack(v: u32) -> FaultDecision {
125:         let kind = (v & 0xFF) as u8;
126:         let arg = v >> 8;
127:         match kind {
128:             0 => FaultDecision::Proceed,
129:             1..=63 => FaultDecision::Platform { kind, arg },
130:             _ => FaultDecision::Workload { kind, arg },
131:         }
132:     }
133: }
134: 
```

## ../guest-sdk/crates/detguest-host/src/lib.rs:33
```
33: 
34: /// Hook through which EVERY host-side mutation of channel memory is reported,
35: /// so the hypervisor can append it to the input log (ARCHITECTURE.md §2).
36: /// The hypervisor stamps each entry with the icount at call time.
37: pub trait ChannelWriteSink {
38:     /// A record (preceded by its tail `Pad`, when one was needed) was written
39:     /// into `ring` and published by storing `new_prod`. `bytes` is the full
40:     /// span written in ring order: pad bytes (if any) then the record.
41:     fn ring_push(&mut self, ring: RingId, bytes: &[u8], new_prod: u32);
42:     /// A consumer index was bumped to `new_cons` after draining `ring`.
43:     fn cons_bump(&mut self, ring: RingId, new_cons: u32);
44:     /// An `IN` detcall was answered with `value` (API.md §5).
45:     fn pio_answer(&mut self, port: u16, value: u32);
46: }
47: 
48: /// One recorded [`ChannelWriteSink`] mutation (testing / audit).
49: #[derive(Debug, Clone, PartialEq, Eq)]
50: pub enum SinkOp {
51:     /// See [`ChannelWriteSink::ring_push`].
52:     RingPush {
53:         /// Ring written.
54:         ring: RingId,
55:         /// Full byte span written (pad + record).
56:         bytes: Vec<u8>,
57:         /// Published producer index.
58:         new_prod: u32,
59:     },
60:     /// See [`ChannelWriteSink::cons_bump`].
61:     ConsBump {
62:         /// Ring drained.
63:         ring: RingId,
64:         /// Stored consumer index.
65:         new_cons: u32,
66:     },
67:     /// See [`ChannelWriteSink::pio_answer`].
68:     PioAnswer {
69:         /// Port answered.
70:         port: u16,
71:         /// Value returned in eax.
72:         value: u32,
73:     },
74: }
75: 
76: /// A [`ChannelWriteSink`] that records every mutation, in order. Used by the
77: /// loopback acceptance test ("every host mutation appeared exactly once in
78: /// the recorded trace") and usable by hypervisor tests.
79: #[derive(Debug, Default)]
80: pub struct RecordingSink {
81:     /// The ordered mutation trace.
82:     pub ops: Vec<SinkOp>,
83: }
84: 
85: impl ChannelWriteSink for RecordingSink {
86:     fn ring_push(&mut self, ring: RingId, bytes: &[u8], new_prod: u32) {
87:         self.ops.push(SinkOp::RingPush {
88:             ring,
89:             bytes: bytes.to_vec(),
90:             new_prod,
91:         });
92:     }
```

## crates/dh-devices/src/detchannel.rs:525
```
525:     /// Read-only channel state (intern names, drop counters, producer seqs
526:     /// for checkpointing). Mutation happens only through the methods below,
527:     /// which route every channel-memory write through the logging sink.
528:     pub fn channel(&self) -> Option<&Channel<M>> {
529:         self.channel.as_ref()
530:     }
531: 
532:     /// Observe the INJECT responder's plan inside a bounded mutable borrow.
533:     /// Replay uses this immediately after an INJECT `IN` to turn infallible
534:     /// `FaultPlan` cursor failures into typed verifier diagnostics.
535:     pub fn with_inject_plan_mut<R>(&mut self, f: impl FnOnce(&mut P) -> R) -> R {
536:         f(self.responder.plan_mut())
537:     }
```

## crates/dh-devices/src/detchannel.rs:622
```
622:     /// value — the caller copies it into the kvm_run IO buffer (the
623:     /// classify_exit IN-FILL contract). Every answer is logged as a
624:     /// canonical DEV_EVENT/PIO_ANSWER record.
625:     pub fn pio_in(&mut self, port: u16, ctx: &mut DevCtx) -> u32 {
626:         let value = match port {
627:             PORT_IDENT => IDENT_ANSWER,
628:             PORT_INIT_LO => self.init_lo,
629:             PORT_INIT_HI => self.init_hi,
630:             PORT_INIT_GO => self.init_status,
631:             PORT_DOORBELL | PORT_QUIESCE_ACK => 0,
632:             PORT_INJECT => {
633:                 // The responder reports the answer through the sink itself
634:                 // (ChannelWriteSink::pio_answer) — return early so it is
635:                 // not logged twice.
636:                 return self.inject_answer(ctx);
637:             }
638:             _ => {
639:                 self.metrics.raz_wi_ins += 1;
640:                 0
641:             }
642:         };
643:         ctx.log_pio_answer(port, value);
644:         value
645:     }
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

## crates/dh-worker/src/service.rs:101
```
101: #[cfg(target_arch = "x86_64")]
102: type RuntimeDetChannel = dh_devices::detchannel::DetChannelDevice<
103:     RuntimeVmMem,
104:     detguest_host::LogFaultPlan,
105:     fn() -> detguest_host::LogFaultPlan,
106: >;
107: 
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

## crates/dh-worker/src/service.rs:2578
```
2578:                 .register(
2579:                     dh_devices::net::PV_NET_BASE,
2580:                     Box::new(dh_devices::net::PvNet::new()),
2581:                 )
2582:                 .map_err(|e| Status::internal(format!("register pv-net: {e:?}")))?,
2583:             dh_devices::detchannel::DEVICE_ID_DETCHANNEL => bus
2584:                 .register(
2585:                     DETCHANNEL_MMIO_BASE,
2586:                     match replay_inject_source.clone() {
2587:                         Some(source) => {
2588:                             crate::replay_engine::replay_detchannel_device(mem.clone(), source)
2589:                         }
2590:                         None => Box::new(RuntimeDetChannel::new(
2591:                             mem.clone(),
2592:                             detguest_host::LogFaultPlan::default(),
2593:                             detguest_host::LogFaultPlan::default,
2594:                         )),
2595:                     },
2596:                 )
2597:                 .map_err(|e| Status::internal(format!("register detchannel: {e:?}")))?,
2598:             other => {
2599:                 return Err(Status::failed_precondition(format!(
2600:                     "device id {other:#06x} is not supported by dh-workerd bus builder"
2601:                 )));
2602:             }
2603:         }
2604:     }
2605:     Ok(bus)
2606: }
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

## crates/dh-worker/src/service.rs:3954
```
3954:     runtime.lapic = rail.lapic;
3955:     runtime.entropy = rail.entropy;
3956:     runtime.log = Some(rail.log);
3957:     append_guest_events_with_retention_cap(&mut runtime.guest_events, drained_guest_events);
3958:     // Close the live-injection window; accepted events the run never
3959:     // reached re-queue on the (now idle) runtime with fresh orders so
3960:     // they still apply on the next run. Semantics note: as static
3961:     // frame inputs they match their target frame EXACTLY (runctl's
3962:     // `scheduled.frame != frame` skip), whereas the live path drains
3963:     // with `target <= frame` catch-up — so "accepted is never dropped"
```

## crates/dh-worker/src/service.rs:4040
```
4040:                     hash: outcome.state_hash.to_vec(),
4041:                 }),
4042:                 frames_elapsed: outcome.frames_elapsed,
4043:                 sdk_event: if outcome.reason == dh_vmm::runctl::StopReason::NextSdkEvent {
4044:                     first_matching_sdk_event.map(drained_guest_event_to_proto)
4045:                 } else {
4046:                     None
4047:                 },
4048:                 feature_bytes: capture.feature_bytes,
4049:                 fb_lz4: capture.fb_lz4,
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
4062: fn with_paused_runtime_mut<R>(
```

## crates/dh-worker/src/replay_engine.rs:71
```
71: #[derive(Clone, Copy, Debug, PartialEq, Eq)]
72: struct RecordedInjectAnswer {
73:     occurrence: u32,
74:     seq: u32,
75:     icount: u64,
76:     boundary_rip: u64,
77:     value: u32,
78: }
79: 
80: /// Replay-time source for guest-sdk `inject_point` answers. It is derived
81: /// entirely from canonical DHILOG DEV_EVENT/PIO_ANSWER records before replay
82: /// starts; no synthesizer/table plan is consulted on replay.
83: #[derive(Clone, Debug, Default)]
84: pub struct ReplayInjectPlanSource {
85:     answers: Arc<[RecordedInjectAnswer]>,
86: }
87: 
88: impl ReplayInjectPlanSource {
89:     pub fn from_reader(log: &LogReader<'_>) -> Result<Self, ReplayInjectPlanSourceError> {
90:         let mut occurrence = 0u32;
91:         let mut answers = Vec::new();
92:         for rec in log.canonical() {
93:             match rec.body() {
94:                 RecordBody::DevEvent {
95:                     device_id,
96:                     event_type,
97:                     data,
98:                 } if device_id == dh_inputlog::dhilog::DEVICE_ID_DETCHANNEL
99:                     && event_type == dh_inputlog::dhilog::EVENT_PIO_ANSWER =>
100:                 {
101:                     let (port, value) = decode_pio_answer(data).ok_or(
102:                         ReplayInjectPlanSourceError::MalformedPioAnswer { seq: rec.seq() },
103:                     )?;
104:                     if port != PORT_INJECT {
105:                         continue;
106:                     }
107:                     answers.push(RecordedInjectAnswer {
108:                         occurrence,
109:                         seq: rec.seq(),
110:                         icount: rec.icount(),
111:                         boundary_rip: rec.boundary_rip(),
112:                         value,
113:                     });
114:                     occurrence = occurrence.saturating_add(1);
115:                 }
116:                 _ => {}
117:             }
118:         }
119:         Ok(Self {
120:             answers: Arc::from(answers),
121:         })
122:     }
123: 
124:     fn plan(&self) -> ReplayInjectFaultPlan {
125:         ReplayInjectFaultPlan {
126:             source: self.clone(),
127:             cursor: 0,
```

## crates/dh-worker/src/replay_engine.rs:261
```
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
297: }
```

## ../guest-sdk/tests/vm/workloads/Cargo.toml:1
```
1: [package]
2: name = "detguest-workloads"
3: description = "Trivial test workloads baked into the initramfs for the in-VM M2 acceptance tier"
4: version.workspace = true
5: edition.workspace = true
6: rust-version.workspace = true
7: license.workspace = true
8: publish = false
9: 
10: # Cross-compiled static for the guest image:
11: #   cargo build --release --target x86_64-unknown-linux-musl -p detguest-workloads
12: 
13: [[bin]]
14: name = "autostart-trivial"
15: path = "src/bin/autostart_trivial.rs"
16: 
17: [[bin]]
18: name = "print-lines"
19: path = "src/bin/print_lines.rs"
20: 
21: [[bin]]
22: name = "testload"
23: path = "src/bin/testload.rs"
24: 
25: [[bin]]
26: name = "m9-refwork-contract"
27: path = "src/bin/m9_refwork_contract.rs"
28: 
29: [[bin]]
30: name = "m4-regions"
31: path = "src/bin/m4_regions.rs"
32: 
33: [[bin]]
34: name = "game-load-check"
35: path = "src/bin/game_load_check.rs"
36: 
37: [dependencies]
38: detguest-sdk = { path = "../../../crates/detguest-sdk" }
```

## ../guest-sdk/image/boot.toml.m4-regions:1
```
1: # M4 region-publication acceptance fixture (Ms4 plan package 06 §B).
2: #
3: # Staged into the initramfs as /etc/detguest/boot.toml by tests/vm. Plain
4: # autostart (no [unit.control]); Ready is gated on the three expected
5: # regions being live in the detchannel manifest — every boot of this fixture
6: # is therefore a regression test for the region-registration path.
7: boot_toml_version = 1
8: 
9: [autostart]
10: unit = 0
11: 
12: [[unit]]
13: id = 0
14: exec = "/opt/m4-regions"
15: log_mask = 0x1F
16: 
17: [[expected_region]]
18: name = "wram"
19: layout_version = 1
20: 
21: [[expected_region]]
22: name = "framebuffer"
23: layout_version = 1
24: 
25: [[expected_region]]
26: name = "meta"
27: layout_version = 1
```

## ../guest-sdk/crates/detguest-agent/src/runtime.rs:268
```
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


# Selected plan file: 00-overview.md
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

Change type: feature crossing API, devices and worker lifecycle, plus an SDK fixture dependency. The caller supplies an ordered list of decisions on each Run or RunWithFrameCapture. The next guest inject query takes the next entry. Each entry is an explicit Proceed or a workload kind/24-bit argument. A checked detchannel answer path rejects exhaustion/protocol bypass before recording or returning a placeholder. Unused entries are counted and discarded on normal stop. Every runtime failure has typed API detail and faults the slot.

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

No control-plane/determinism-proto change or new repository is requested. Demonstrated consumer: this repo's forthcoming T tests; operator-named orchestrator/history/LLM uses remain prospective. See 03 for owner, order, acceptance, canonical-location policy and unblock evidence. Creating a request is not owner acceptance or delivery.

Risk gates: preserve log-only replay/device hashes; reject failures before reentry; always clear script state; use a real fixture pin; execute explicit live gates on x86 KVM and fail rather than skip. KVM is unavailable on the aarch64 planning host. Those implementation verification gates are future work, not claims of a planning experiment. New source/test symbols are labeled proposed in their work files.

Open questions needing Matt: none. Blocked status reflects missing external delivery evidence, not missing application-context answers.

## Panel and snapshot provenance

Proposals: Opus/Claude complete, Sol/Codex complete, native Grok complete; same packet hash recorded in research/decision.md. Three distinct failure-boundary architectures, with convergence on ordered choices. No generation retries, splits or native-agent substitutions in proposal phase. Historical Cursor preflight needed the native Grok adapter requested by the operator; see [routing](research/panel-routing.md).

Refinement: pending when this snapshot was authored. The exact shared packet and its SHA-256 will be recorded under research/refinement/, together with all three fresh-session responses and evidence-backed dispositions. Final delivery will identify the last reviewed snapshot and any subsequent local corrections. This provenance sentence is metadata, not a product constraint.

## Reading order

- [01](01-script-contract.md): proto, validation, sequence matching, script/error/usage ownership.
- [02](02-recording-worker-and-replay.md): checked device answer, actor lifecycle, typed stop and unchanged replay.
- [03](03-guest-fixture-and-cross-repo.md): SDK deliverable/request, fixture contract/build/pin/reuse docs.
- [04](04-acceptance-and-gates.md): exact tests and anywhere/CI/x86 KVM gates.
- [05](05-execution-handoff.md): dependency order, stop/go and completion handoff.
- [Research brief](research/brief.md), [source supplement](research/source-supplement.md), and [decision record](research/decision.md): source excerpts, assumptions and rationale.


# Selected plan file: 01-script-contract.md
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
| `RunResponse.decision_script_usage=10` | Usage for every successful Run, including zero/zero/zero; terminal streaming done uses the same response |
| `DecisionScriptFailure` | `Reason reason=1`, `uint32 entry_index=2`, `uint32 total=3`, `uint32 consumed=4`, optional uint32 iseq=5, optional uint32 name_id=6, string point_name=7, uint64 segment_icount=8 |
| `DecisionScriptFailure.Reason` | Unspecified=0, Exhausted=1, QueryInvalid=2; use package-global-safe prefixed enum value names |
| `ErrorDetail.decision_script_failure=4` | structured runtime failure; retain existing slot_id/icount/code fields |

No script field in MachineConfig, CreateVm, RestoreSnapshot, DHSNAP or DHILOG. No script files, mutable service-global queue, hash-derived choice, name map or workload-kind scheduler.

Validate all entries before actor checkout/state mutation. Maximum 65,536 entries per request. Valid values are explicit Proceed `(kind=0,arg=0)`, or Workload `(64<=kind<=255, 0<=arg<=FAULT_ARG_MAX)`. Reject platform kinds 1–63, kinds above 255, arg above the SDK's 24-bit maximum, nonzero arg with kind 0 and an oversized list with INVALID_ARGUMENT and stable `ErrorDetail.code=DECISION_SCRIPT_INVALID`; the diagnostic identifies entry index/reason. Do not call `FaultDecision::pack` until validation succeeds; it masks oversized args and debug assertions are insufficient. Kind 0 is useful as an explicit normal branch and still consumes one entry.

Use `detguest_wire::FaultDecision` and `ports::FAULT_ARG_MAX`; the SDK owns the layout. Packed answers have kind in the low eight bits and arg in the high 24 bits. No duplicate encoding enum in DHILOG and no strings/base64/prepacked words in the request.

## Matching and lifecycle

Pick **strict occurrence sequence without keyed matching**. Each valid InjectQuery answered by IN consumes the next entry, regardless of name_id, resolved name or boot-local iseq. The query contains iseq/name_id, not a decision-kind key. Names and iseq are diagnostic context, never cursor indices. Nonzero guest iseq after a restore is valid. This is the smallest deterministic rule, preserves a clear decision-k boundary and allows repeated point names without per-name counters. Wrong scripts fail on exhaustion; detecting a reordered but same-length sequence by name is deliberately not part of this contract. Future name guards can extend entry metadata without changing canonical answer recording.

An absent or empty list is a zero-entry script. A run with no queries succeeds. Its first valid query fails exhausted. There is no legacy/default mode and no feature flag. This intentionally breaks the old silent-Proceed behavior for callers omitting choices.

NEW ungated module `crates/dh-worker/src/scripted_decisions.rs`, declared in existing lib.rs, owns:

- `ValidatedDecisionScript`, constructed only by a total validation function; immutable validated entries.
- `ScriptedFaultPlan: detguest_host::FaultPlan`, owning optional active entries, cursor, a per-IN decide marker and the first sticky `DecisionScriptError`.
- `DecisionScriptError` with exhausted/query-invalid variants and context; API conversion belongs to worker, not dh-devices or guest-sdk.
- `begin_run`, `begin_inject_in`, `finish_inject_in`, `finish_run` and `abort_run` (all proposed interfaces). Default/restore construction is inactive with no retained entries or error.

The worker actor is the only owner/mutator. No Arc/Mutex shared cursor is needed: the runtime regains the bus before final error mapping, and `with_inject_plan_mut` already exposes the plan. `decide` is necessarily infallible; a rejected attempt latches an error and returns an internal placeholder. Package D prevents that placeholder being committed or returned to the guest. An active plan consumes exactly one entry per validated IN. A missing/duplicate decide call or value mismatch is QueryInvalid. A resolved name is not required for successful strict-sequence matching.

Unused entries are **reported, not errors**: successful stop boundaries (budget, matching event, external pause, hard cap, guest halt or capture cancellation) are legitimate before the last choice. `unused=total-consumed`; discard unused entries and all cursor/error state on every Run exit. A continuing caller sends the unused suffix explicitly in the next Run. Nothing is implicitly requeued or inherited by fork/restore. Runtime failure returns typed status and usage context in the failure detail, not a successful response. An inactive plan encountered during execution fails closed as QueryInvalid.

## Compatibility and telemetry

Application context permits breaks: no active users, no compatibility requirement, no rollout flag. Additive proto tags still break Rust struct literals; fix every in-repo construction of RunRequest, RunResponse, RunWithFrameCaptureRequest and ErrorDetail. Search with `rg -n 'RunRequest \{|RunResponse \{|RunWithFrameCaptureRequest \{|ErrorDetail \{' crates tests tools`. Ordinary non-inject fixtures use an empty list. Inject-bearing fixtures must supply explicit entries, including GS-7's current Run. Use a bounded alternating kind-64 script in GS-7 (1,024 entries, args 0/1) and assert usage/observed queries agree; unused entries are expected. Do not preserve silent defaults just to keep old callers green.

Update the existing normative API sections in `.agents/docs/determinism-hypervisor/API.md` together with `proto/hypervisor.proto`. Also add the reuse guide in G. No data migration is required: DHILOG, EVTC and snapshot encodings remain unchanged by the selected design. Rebuild clients against the schema; older inject callers now receive FAILED_PRECONDITION instead of defaults. Rollback is a coordinated API/code revert; successful logs remain replayable through the unchanged log format. Destroy any faulted live slots before rerunning an older worker.

Expose usage through response fields and stable failure codes. Reuse existing worker fault/slot reporting; do not add dynamic labels containing point names or decision values, or a new metrics service. Diagnostic errors may include point name, query identity and both icount axes. Never use wall time to choose an answer or canonical stamp.

## Package C tests

NEW `scripted_decisions::tests::validates_workload_bounds_and_explicit_proceed`: accept kinds 64/255, arg 0/max, and Proceed; exact pack/unpack round trips.

NEW `rejects_lossy_encoding_and_oversized_script`: reject each prohibited kind/arg combination and 65,537 entries without panics or truncation.

NEW `consumes_occurrences_not_names_or_iseq`: repeated names, unresolved diagnostic names and nonzero iseq still consume the exact next entry.

NEW `exhaustion_and_missing_decide_latch_first_error`: exhaustion does not advance; error remains sticky; missing/duplicate decide calls reject the attempt.

NEW `reports_unused_and_resets_between_runs`: early finish reports unused entries, the next empty Run cannot consume the old suffix, and abort/default construction resets all state.

NEW dh-proto `decision_script_message_roundtrip`: all new request/response/error fields survive prost roundtrip including optional query identity; preserve existing `full_surface_message_shapes` coverage. Run `cargo test -p dh-proto` and `cargo test -p dh-worker --lib scripted_decisions` on either host architecture. These tests are pure and must not disappear behind x86 cfg.


# Selected plan file: 02-recording-worker-and-replay.md
# 02 — Checked answers, worker lifecycle and replay

Packages D then W. Prerequisite C defines validated script/error types and proto. Package D remains independent of worker-specific error types. Package W uses the finished D seam. Existing source evidence and line references are in research/brief.md and source-supplement.md; all interfaces below are proposed except named existing symbols.

## D: Check the answer before logging it

In existing `crates/dh-devices/src/detchannel.rs`, add a checked IN method (proposed `pio_in_checked<E>`) accepting a validator over `&mut P` and the candidate answer. Preserve current `pio_in` for replay/device callers by delegating to the same internal implementation with an infallible validator. No guest-sdk trait change.

Refactor current `inject_answer` candidate calculation to take a sink rather than directly committing via CtxSink. Keep the existing InjectResponder as the sole normal query/name lookup and FaultPlan dispatch. Route all four paths through this implementation: normal pending query, EVTC-restored pending query, no OUT/no attached channel, and unmatched query. Checked recording stages answer sink operations using SDK `RecordingSink`/`SinkOp`, then calls the validator; only on success does it commit one PIO_ANSWER through `DevCtx::log_pio_answer` and return the value. Current responder.answer emits only one pio_answer; it does not push rings or bump consumers. Reject unexpected/multiple sink operations as a typed checked-answer protocol error rather than dropping them. Keep non-inject reads' existing logging behavior.

Use a small new `CheckedPioError<E>` (Plan(E) / InvalidAnswerTrace) if needed to represent both validator rejection and invalid sink trace. Its purpose is local typed propagation, not an alternative FaultPlan. Never buffer unrelated ring drains or duplicate the query cache. The pending query may be consumed on failure because the worker faults the slot; no retry-in-place is promised. The OUT path still drains rings and logs those real mutations as today.

Log-write failure is still `ctx.log_fault()`/DATA_LOSS and must be checked before returning a successful IN. Package W fills the KVM IO result only after both plan validation and log-fault check pass. Thus a failed query cannot receive the SDK's internal placeholder or create a canonical answer record. A diagnostic valid log prefix may remain in the faulted runtime; never seal/advertise it as a successful recording.

NEW dh-devices tests in existing detchannel test module:

- `checked_inject_commits_one_answer`: nonzero Workload answer produces exactly one canonical PORT_INJECT PIO_ANSWER.
- `checked_inject_rejection_commits_no_answer`: rejection returns error, does not emit PIO_ANSWER, and leaves no reusable accepted value.
- `checked_inject_fallback_is_rejected`: no OUT, no attached channel and unmatched query reach the validator and fail when no decide occurred.
- `checked_restored_pending_inject_uses_current_plan`: EVTC OUT/restore/IN consumes current Run's script entry once; preserve existing pending query/name restoration behavior.
- Preserve `inject_flow_answers_via_plan_and_logs_once`, `evtc_restore_between_inject_out_and_in_preserves_pending_query`, and `inject_latch_survives_across_exits`.

Run `cargo test -p dh-devices detchannel` anywhere with the sibling dependencies. D must not change EVTC versions, serialization, metrics semantics for existing pio_in callers, or replay log bytes.

## W: Wire the per-Run plan into production

Existing service.rs RuntimeDetChannel is `DetChannelDevice<RuntimeVmMem, LogFaultPlan, fn()->LogFaultPlan>`. Replace its recording plan parameter/factory with the new `ScriptedFaultPlan` and inactive/default constructor. Update the recording arm of `build_bus_with_replay_inject_source` and all construction/downcast test sites. Keep the Some(replay_source) arm calling existing `replay_detchannel_device`; it has a separate concrete ReplayDetChannel type. Do not unify recording and replay into a mode enum.

Run and RunWithFrameCapture validate scripts before starting blocking lifecycle work or spawning a stream thread. Pass an owned validated script to `drive_recorded_run`. Before `mark_running`/first KVM_RUN, reject a nonempty script when the configured detchannel device is absent with FAILED_PRECONDITION and code `DECISION_SCRIPT_NO_DETCHANNEL`; leave slot Paused. An empty list is valid for a machine without detchannel. Install a fresh active script in the recording device only while its actor owns the runtime.

Make `drive_recorded_run` an outer script-lifecycle wrapper around its existing body (extract proposed `drive_recorded_run_inner` if necessary). The wrapper installs the script, invokes the body, then captures its typed failure/usage, finalizes/aborts and clears the plan before returning the result. Keep the captured error in a local value for status mapping after cleanup. The body already moves runtime.bus into DeviceRail and restores it before matching run_result; preserve that unwind path. Ensure setup errors, capture errors after a successful boundary, hard cap, external pause, stream cancellation, ordinary completion and runtime failure all reach wrapper cleanup. No RAII borrow of the bus may prevent moving it into the rail; an enclosing result-producing scope or small inner function is sufficient. Do not create another shared cursor or lifecycle service.

At service_exit_with_detchannel's PORT_INJECT IoIn branch:

1. Call `begin_inject_in` on the active plan.
2. Call the checked device method, validating with the plan's `finish_inject_in`.
3. On plan/protocol failure, latch the typed failure and return BoundaryError to stop the run **before writing data or another KVM_RUN**.
4. On log failure, stop through the existing determinism-error path before writing data/reentry.
5. Otherwise copy the validated answer into the KVM buffer once.

The plan's sticky failure remains reachable through `with_inject_plan_mut` after the rail restores the bus. Map it in the wrapper after any runtime Err and before the generic run_error_to_status mapper converts Boundary errors to DATA_LOSS. Set RuntimeThreadState::Faulted and mark the manager slot Faulted; do not return a successful RunResponse or make snapshots available from it. Exhaustion -> FAILED_PRECONDITION / `DECISION_SCRIPT_EXHAUSTED`; bypassed/invalid query -> FAILED_PRECONDITION / `DECISION_QUERY_INVALID`. Encode the structured DecisionScriptFailure via existing tonic Status details/ErrorDetail convention, not by parsing exception strings. ErrorDetail.icount uses cumulative API icount, while its nested segment_icount uses the segment counter; obtain both from the same IN exit using the existing conversion. Invalid request encoding is INVALID_ARGUMENT, not a slot fault. Existing determinism faults retain DATA_LOSS.

Success sets decision_script_usage after all entries actually consumed are counted, including normal early stop. Clear it from runtime state after constructing the report. On a late capture error after the VM is already Paused, keep the existing capture error/lifecycle behavior and still clear the script; report consumption in structured diagnostics if available, without resuming or replaying the Run. Restore factories always create inactive fresh plans. Fork and checkpoints serialize only existing guest/device state, so the caller must supply a fresh script to each future Run. No interactive pending-answer operation is added.

Update `.agents/docs/determinism-hypervisor/API.md` and the new guide for typed failure, recovery by Destroy/Restore, per-call lifetime, streaming terminal errors and discarded leftovers. RunWithFrameCapture must stream the typed terminal error on script failure without a done success event. No new counters/labels are required beyond usage/error details and current slot-fault reporting.

## Replay stays log-owned

Existing replay_engine.rs `ReplayInjectPlanSource::from_reader` reads canonical detchannel PIO_ANSWER records, preserving occurrence/seq/icount/boundary_rip/value. `ReplayInjectFaultPlan` serves them and existing replay exit checks classify missing/mismatched answers. Keep this ownership and the separate restore factory. Replay and VerifyReplay receive no request script, names map or fixture-derived decisions. Scripts and usage counters are excluded from device snapshot/hash preimages; otherwise different unused suffixes would perturb state and break the shared-prefix property.

Do not add a DHILOG record kind or schema version. A successful script choice is already a logged input at the IN's deterministic segment icount with the normal context boundary metadata. Preserve the existing recording context's RIP policy rather than inventing a new one. Virtual time is a function of icount; script parsing/lookups cannot advance it. No runtime network/model calls or waits.

Future 2gna can translate a response tape into this upfront occurrence list and use the same canonical answer records. Future lggp can later pause a pending query and supply a single answer into the same logging boundary. This package implements neither feature and must not rely on either bean.

## Worker and replay tests

NEW host-pure script tests are in C. NEW x86 service tests (in existing service tests) are `run_script_invalid_preserves_paused_slot`, `run_script_failure_has_typed_details_and_faults`, `run_script_lifetime_covers_early_returns`, `run_script_no_detchannel_rejected_before_running`, and `frame_capture_script_error_is_terminal`. The first lifecycle test should inject failures at setup/capture/end paths through existing test seams, not build a second runtime. Keep the architecture rule in tests/arch_dependency_rule.rs.

On x86, extend existing replay_engine tests with NEW `scripted_recording_replays_without_script` and `unused_script_suffix_does_not_change_log_or_hash_input`: record via the checked plan; decode canonical answers into the current replay source; replay with no live plan; compare exact packed values and generated canonical record bytes. Include nonzero kind/arg, arg max and explicit Proceed. Preserve existing tests `log_backed_replay_detchannel_answers_nonzero_inject`, `replay_detchannel_reports_missing_inject_answer_as_divergence`, `replay_detchannel_consumes_unmatched_zero_before_nonzero_inject`, and `reseal_classifier_labels_pio_answer_mismatch`. Existing replay tests are x86-gated; do not claim ARM exercises them.

Commands and KVM behavioral acceptance are centralized in [04-acceptance-and-gates.md](04-acceptance-and-gates.md). No live tests were run in this planning session.


# Selected plan file: 03-guest-fixture-and-cross-repo.md
# 03 — Reusable guest and cross-repository handoff

Work package G. Owner: guest-sdk maintainer (the organization lead). Prerequisite: agree the narrow fixture contract below. This file is a proposed local cross-repo request, not a claim that a Beans request exists or has been accepted. Do not edit the read-only sibling during this planning session.

## Dependency and request status

| Piece | Owner / canonical location | Consumer and evidence | Blocking status / unblock evidence |
| --- | --- | --- | --- |
| Proposed request SD-SDK-01 | guest-sdk; future canonical `bn request` in that repository. Until filing is authorized, this document is the local proposed request. | Hypervisor package T requires the new SDK guest. Existing SDK workloads, musl CI and image builder establish ownership. | Blocks complete-plan Ready and package T: owner acceptance plus immutable clean commit containing fixture/builder/docs, executable builder result and source/artifact checksums. Current evidence revision does not contain the fixture. |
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

At each point accept Proceed as branch 0 or Workload kind 64 with arg 0/1 as branch 0/1. Other workload answers set status=2 and park deterministically; tests fail on that status. The worker treats workload values opaquely and must not enforce this toy-specific restriction. Execute an actual if/else branch with fixed integer work. Set `node = 2*node + 1 + branch`. Compute each next digest by applying FNV-1a64 to the prior digest and the concatenated little-endian bytes of step index u32, packed answer u32 and new node u32, with wrapping u64 arithmetic. Write answer, branch, node and digest, then completed. Before the eighth frame marker set status=1. Emit exactly one `frame_mark` per completed decision; emit no more after completion. Keep the region mapped and the process alive in a deterministic spin loop; use no sleep or wall clock.

Tests read only at held frame boundaries, so they observe complete steps. The eight points stay fixed even though their branch work and state differ. This makes occurrence matching and decision-k comparisons transparent.

## Fixture production and consumption

Follow the real Linux build/staging pattern in `tests/vm/tests/m5_inject_roundtrip.rs`, not a game fixture. The new builder is invoked from the guest-sdk root. Its output argument is a caller-chosen directory outside source files. Build agent and workload separately so a `--bin` filter cannot omit the agent:

```sh
cargo build --release --target x86_64-unknown-linux-musl -p detguest-agent
cargo build --release --target x86_64-unknown-linux-musl -p detguest-workloads --bin decision-tree
./image/build.sh kernel
./image/build-decision-tree-fixture.sh "$DECISION_FIXTURE_OUT"
```

The last command is NEW and itself performs/checks the preceding build steps, so normal users run only the builder. It stages the agent, guest, and boot.toml, invokes existing `image/build.sh initramfs`, and copies the resulting kernel and initramfs to its output. Shared `image/build` is not concurrency-safe: serialize this builder with other image builds; do not build fixtures during cargo build.rs or ordinary unit tests. Do not check binary artifacts into either repository.

Output names: `bzImage`, `initramfs.cpio`, `fixture.json`. The JSON names fixture schema version, region layout, N, exact clean SDK source commit and SHA-256 for both artifacts, with relative filenames. Reject a dirty SDK tree in acceptance production. Include no machine-local paths, identity or timestamps in fixture metadata. A source revision identifies code provenance; artifact hashes identify what was actually booted, without assuming two separate builds must yield identical image bytes.

Hypervisor T creates NEW `ci/prepare-scripted-decisions.sh`, reads the SDK revision pin, requires the sibling checkout to equal it, invokes the SDK builder and verifies fixture.json/artifact digests. Default output is `target/scripted-decisions-fixture`. The KVM CI checkout must use the delivered SDK commit, then run the preparation script; do not float the fixture source at sibling HEAD. Update the SDK checkout ref in the affected workflow using the pin read from the already-checked-out hypervisor. Hosted dependency builds may use the same pin to keep a single SDK revision across lanes.

Use existing WorkerService BzImage CreateVm/Run/TakeSnapshot/RestoreSnapshot/ReadGuestMemory and real in-process snapshot-store test plumbing. A test-local MachineConfig enables detchannel, pv-clock, pv-pad, entropy, debug serial and a harmless generated empty block image if the existing BzImage loader needs a base image. Cache kernel/initramfs/base bytes under their content keys using the current resolver. Do not call the game-specific M9 artifact/config helpers or require private payloads. A new helper in existing `crates/dh-worker/tests/common/mod.rs` may factor only the plain boot/store setup. No public launch endpoint, worker manifest loader or DeviceEvent application is added.

## SDK acceptance and reuse documentation

NEW pure test `decision_tree_model_matches_published_state` recomputes known A/B paths and digest vectors. NEW ignored VM test `decision_tree_region_and_branches_roundtrip` uses the existing detguest-vmtest harness with a test-local scripted FaultPlan to prove eight real queries, eight frame markers, readable retained region and model-correct paths. No new production test harness in the hypervisor.

The SDK reuse doc must include build prerequisites/commands, minimal plain boot manifest, startup gate, point names, answer schema, 132-byte field sequence and version, digest algorithm, lifetime, and an independent example decoder. Explain how to read via region name/layout, never physical addresses. The hypervisor adds NEW `docs/guides/scripted-decisions.md` under existing `docs/` with the request shapes, two sample scripts, typed errors, unused-entry resubmission, restore/run/log/replay commands or executable test walkthrough, fixture pin and gate commands. Link SDK doc by repository-relative identifier plus pinned revision. Describe prospective orchestrator, histories and LLM reuse without implementing their projects.


# Selected plan file: 04-acceptance-and-gates.md
# 04 — Integration acceptance and quality gates

Package T. Prerequisites C/D/W, accepted SDK package G, a delivered clean SDK commit in the revision pin, and the builder's verified fixture output. All test/script names below marked NEW are proposed implementation deliverables, not commands already run or existing capabilities. No KVM-backed test can execute on this aarch64 planning host.

## Test target and setup

NEW `crates/dh-worker/tests/scripted_decisions.rs`, x86_64 gated, contains ignored live tests using WorkerService over the existing test API/store plumbing. Require `DH_SCRIPTED_FIXTURE_DIR`, default skip policy fail-closed (`DH_SCRIPTED_ALLOW_SKIP=0`); only an explicit developer value 1 permits a printed skip. CI always uses 0. Fail on missing/rw-inaccessible KVM, dirty-ring/counter capability, reserved slot core, fixture files, revision match or checksum mismatch. An ARM invocation must be rejected by the gate command before cargo can pass an empty cfg-gated target. Follow existing worker reserved-core selection/test conventions; never assume logical CPU zero is a permitted slot core. Use the existing `DH_M7_ACCEPT_SLOT_CORES` convention only if reusing that helper; otherwise NEW `DH_SCRIPTED_SLOT_CORE` names one available pinned core and the test requires it.

The test helper creates one plain Linux root through the existing BzImage boot path, not the M9 application-specific fixture. Stop at Ready using next_sdk_event; confirm region `decision-tree.path` layout 1, completed=0 and start pad=0. Take and seal a root snapshot S. Root creation has an empty decision script; the toy startup gate guarantees it makes no inject query. Destroy/release the root runtime. Restore the exact same S afresh for every recording and replay; retain identical entropy seed, machine config and instruction-counter basis.

For each recording inject the same deterministic PAD_SET start signal at the first valid future icount, then Run(frame_budget=8, hard_icount_cap bounded, script, CaptureSpec for the 132-byte path region). Require BUDGET_REACHED, exactly eight frames, status=1, completed=8, and usage total=8/consumed=8/unused=0. ReadGuestMemory of that named region must equal capture.feature_bytes. Seal via TakeSnapshot and extract that segment's actual DHILOG from the real snapshot-store. Check the Run final hash equals the sealed snapshot's hash under existing hash semantics; do not substitute the root, snapshot identity or a test digest for state_hash.

Scripts: A is eight kind-64/arg-0 entries. B equals A except decision k=4 (zero-based) has arg=1. Independently compute expected node/branch/digest vectors from the documented guest model. The guest must actually observe each packed answer; inspecting the supplied script alone proves nothing.

## Exact acceptance tests (NEW)

| Test | Required observable result |
| --- | --- |
| `linux_scripted_decisions_two_scripts_diverge` | A/B from identical S produce different final state_hash and different region branches/node/final digest; each region matches the pure model and canonical PORT_INJECT answers. |
| `linux_scripted_decisions_dhilog_replays_20x` | Record A and B once; call VerifyReplay on each log/root pair 20 separate times, with a fresh replay runtime each time and no script input. All 40 completion hashes equal their own recorded Run hash. No divergence/skips; count and print all 40 successful checks. Repeating the same two recording commands 20 times does not satisfy this test. |
| `linux_scripted_decisions_exhausted_fails_typed` | Three entries cause the fourth query to return FAILED_PRECONDITION, ErrorDetail.code DECISION_SCRIPT_EXHAUSTED, typed reason/index=3/consumed=3/total=3 and query/icount context. Slot Faulted; no successful RunResponse, no fourth canonical PIO_ANSWER, no branch/frame completion for that query and no further KVM_RUN. Test the checked exit with a sentinel IO buffer/reentry counter through service test seams; do not try ReadGuestMemory through an API that forbids faulted slots. Also test a zero-entry script. |
| `linux_scripted_decisions_unused_and_reset` | Nine entries with eight frames report unused=1. Restoring S then running with an empty list fails at index zero; a subsequent Run in a parked runtime also cannot consume an earlier unused suffix. A zero-query short budget with entries reports them all unused. |
| `linux_scripted_decisions_shared_prefix_before_k` | Canonical records strictly before the differing k-th answer (exclude enclosing header/trailer/AUX bookkeeping) are byte-identical, including icount stamps and any epoch links. Prefix path/digests through k-1 match. For a direct public state_hash assertion, record both branches with identical two-Run segmentation: first frame_budget=k with the common k-entry prefix, compare state_hash and region, then supply the remaining suffix; their post-k paths/hashes diverge. Do not compare hashes across different Run boundaries, which add final links. |
| `linux_scripted_decisions_same_branch_repeats` | Two fresh restores and the same A script produce identical final hashes, canonical inputs and region bytes; also repeat the changed B branch twice, as the fork-at-k research boundary requires. |
| `linux_scripted_decisions_frame_capture_parity` | Run versus RunWithFrameCapture with the same inputs/script and identical stop boundary produce identical canonical inputs/final hash. Terminal script failure on the stream is typed and has no success done event. Use an icount budget for both RPCs (streaming until lacks frame_budget); derive the shared budget from a known deterministic fixture boundary, not wall-clock duration. |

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

**x86_64 KVM host and self-hosted kvm-intel CI.** Add a named step to existing `.github/workflows/ci.yaml` after pinned sibling checkout/toolchain provisioning. Install the existing SDK musl/kernel build prerequisites using its established CI conventions; cache image/build but validate fixture metadata each time. New CI script/variables must be documented in the guide. Provision one allowed slot core and export DH_SCRIPTED_SLOT_CORE before this command block:

```sh
test "$(uname -m)" = x86_64
test -c /dev/kvm && test -r /dev/kvm && test -w /dev/kvm
command -v nasm
./ci/prepare-scripted-decisions.sh
cargo build --workspace
cargo test --workspace
DH_SCRIPTED_ALLOW_SKIP=0 DH_SCRIPTED_FIXTURE_DIR=target/scripted-decisions-fixture cargo test -p dh-worker --test scripted_decisions --release -- --ignored --nocapture --test-threads=1
DH_SCRIPTED_ALLOW_SKIP=0 DH_SCRIPTED_FIXTURE_DIR=target/scripted-decisions-fixture cargo test -p dh-worker --test scripted_decisions --release linux_scripted_decisions_dhilog_replays_20x -- --ignored --exact --nocapture --test-threads=1
```

The focused 20x command is independently reproducible and its body fixes the repeat count at 20 per log; do not expose a lower-count acceptance override. CI may run the full target once (which already includes this test), rather than needlessly duplicating 40 replays. The standalone command remains the operator's exact acceptance invocation.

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


# Selected plan file: 05-execution-handoff.md
# 05 — Execution handoff

Current status is Blocked by B1 in [00](00-overview.md). This is a planning deliverable, not implementation or approval to publish. The current operator will manage plan commits. Do not infer authorization to mutate the read-only sibling, file requests, push or open a PR from this document alone.

## Dependency-ordered work

| Package | Change surface | Prerequisite / gate |
| --- | --- | --- |
| C | proto/hypervisor.proto, dh-proto tests, NEW worker scripted_decisions module/lib declaration, normative API docs, affected struct literals | 01; proto roundtrip + pure script tests on either architecture; check x86 literals compile |
| D | dh-devices detchannel checked answer path and normal/restored/fallback/log-once tests | C contract; device tests anywhere; SDK FaultPlan unchanged |
| W | service RuntimeDetChannel alias/build/downcasts, both Run RPCs, drive_recorded_run wrapper/exit handling/typed errors/cleanup | C and D; x86 service/replay tests, no script in snapshot/hash state |
| G | guest-sdk bin/boot fixture/builder/VM test/reuse doc and owner response | May run alongside C/D/W in an independently authorized SDK sibling session. Must deliver real pin/evidence to clear B1 |
| T | NEW hypervisor scripted_decisions test target, CI fixture prep/revision pin/workflow step, docs guide | W + usable G pin; all acceptance including 40 replay checks on x86 KVM |

Do not serialize G behind local routing unnecessarily, and do not start T's acceptance against an assumed artifact. One lead integrates shared proto/service files; no parallel edits to the same file. No subagent requirement is imposed on the implementation session by this plan.

First local implementation action: package C in [01](01-script-contract.md). First full-plan unblock action: guest-sdk maintainer accepts/delivers SD-SDK-01 as specified in [03](03-guest-fixture-and-cross-repo.md), and hypervisor maintainer records the actual source pin. No new product questions are required.

## Before coding

Read AGENTS/CLAUDE and run bn prime; use Beans for task tracking under that session's authorization. Recheck branch feat/scripted-decisions and recorded baseline/source inventory; preserve unrelated changes. Read independent Fable/Astra review artifacts when added and disposition them in the separate authorized session before implementing. Current planning panel does not substitute for those reviews. If code has changed since this evidence snapshot, inspect the changed call paths rather than blindly applying line numbers.

Use [04](04-acceptance-and-gates.md) for the exact commands. Local ARM can run pure contract/device gates and host workspace checks; it cannot prove cfg-gated worker runtime or KVM behavior. The existing hosted x86/ARM CI gates and self-hosted KVM lane remain required. Do not spend long trying to emulate x86 KVM on the planning machine.

## Integration stop/go

Stop on a new required SDK API change: the selected design needs only a fixture addition, not a FaultPlan trait fork. Stop if script/cursor leaks into serialized/hash state, if any IO buffer/reentry accepts an error placeholder, if a script failure becomes DATA_LOSS, if the fixture needs generic launch beans, or if a mandatory live test skips. Record the concrete blocker and owner; do not add hidden defaults or expand excluded projects to make a gate pass.

A successful recording must have exactly one canonical INJECT answer per consumed entry and no script dependency on replay. The wrapper must extract failure/report before clearing the plan on every exit, including a late capture error. Preserve existing log/replay failures as determinism errors. The normal runtime fault path requires Destroy/Restore for recovery; no answer-later retry is implemented.

Complete C/D/W host gates before wider KVM acceptance. After G/T integration, run all fmt, clippy -D warnings, build and workspace tests in 04 and explicit x86 KVM acceptance once. Run the focused 20x replay command if separately requested or when collecting its acceptance artifact; do not repeat already-passing broad gates without a changed implementation or new concern.

## Definition of done for the future implementation

All requested outcomes map to the C/D/W/G/T tests in 04 and pass at their stated locations. SDK owner response, immutable source pin and generated artifact digests are recorded. Both A/B paths and all 40 replay hashes are verified; changed B repeats twice; shared prefix passes under equal boundaries; exhausted/empty scripts produce typed faults with no fallback answer; unused entries and stream/restore/capture cleanup pass. Guest and consumer docs reproduce the workflow without private data or physical addresses.

The later implementation session then runs the requested review-gauntlet, with its two verified commit/push checkpoints and normal repository session close rules as authorized there. This planning session performs none of those actions. Do not close qai9 based on a plan or on ARM-only tests. Hand off actual commands, outcomes, pins and any unrun gate honestly.

Deferred beans remain lggp, jg6a, h4ti, o7fg, 2gna, orzy, 6e40, ydep and qw6s; do not create duplicates in this planning session. No unrelated follow-up work has been discovered beyond the explicit SDK dependency and listed non-goals.
