# Selection criteria (declared before proposals)

Hard constraints: planning-only; existing FaultPlan and canonical replay ownership; deterministic decision boundary; strict typed failure before guest continuation; no source edits or tracker writes; no flags/compatibility shim; no generic launch or excluded beans; three usable independent seats for proposals and refinement; future G delivery is required before consumer T; the current revision makes G part of executable cross-repo scope. Historical selection treated missing delivery as a planning blocker.

Score each criterion 0–4 (equal weight):
1. Small coherent change: clear data ownership, few layers and special cases.
2. Determinism: log-only replay, shared-prefix property, failure ordering.
3. API correctness: validated encoding, request-scoped lifetime, typed error, leftover policy.
4. Executability: exact package sequence, call sites, host/KVM gates and measurable tests.
5. Reuse/dependencies: tiny SDK fixture, no game launch coupling, honest cross-repo handoff and pins.

No preferred design chosen before proposals. Selection and dispositions will be appended after all usable responses are read.

## Selection after complete independent proposals

All three proposal responses were read end to end. Identical proposal packet SHA-256: 7fe960549d6ab373b9a13c72d186b78dd2fabd99c4e45f574061292e39625185. Source inventory rechecked unchanged before scoring; confirmed application context unchanged. No usage-limit replacements. Opus requested opus/reported claude-opus-5-5; Sol requested gpt-6.1-sol, returned identity unavailable; native Grok requested catalog grok-4.7 with high effort, returned identity unavailable. Requested identifiers are not independent serving-model verification.

Approaches are materially different despite convergence on occurrence ordering: Opus uses worker-owned post-log failure checks and a shared cursor handle; Sol uses a worker-owned script with a checked device commit boundary; Grok adds a fallible SDK method plus SDK-owned generic scripts. Therefore no divergence pass was needed; these are three designs of the failure boundary, not three names for the same design.

| Criterion (0–4) | Opus | Sol | Grok |
| --- | ---: | ---: | ---: |
| Small coherent change | 3 (few device edits, but legacy mode/Arc state) | 4 (local owned cursor and checked adapter) | 1 (SDK trait/method plus enum/factory/error layers) |
| Determinism/failure ordering | 2 (failed placeholder already logged) | 4 (validate before canonical answer/reentry) | 3 (no log on commit error, bypass caveat) |
| API/lifecycle | 2 (optional legacy semantics conflict) | 4 (strict absence, usage and typed details) | 1 (legacy absence and poison kind path) |
| Executability | 3 (some unsupported pending-query/fixture assumptions) | 3 (capture/initial snapshot needs concrete fix) | 2 (more unverified interfaces/capture expansion) |
| Reuse/dependencies | 3 (SDK fixture; no usable pin) | 3 (SDK fixture; unnecessary publication machinery) | 2 (new SDK trait dependency and fixture) |
| Total | 13 | 18 | 9 |

Hard-constraint check: Sol is viable as proposed. Opus/Grok's default-on-absent behavior is rejected, because the operator explicitly requires exhaustion to fail closed and no compatibility requirement warrants a legacy mode. Their complete proposals remain useful comparison evidence, not selected implementations. Grok's kind-255 poison would be a valid workload answer if accidentally exposed; reject it. All designs honestly lack a new fixture pin; the initial plan treated Ready as blocked by that dependency; the additional independent-review revision below supersedes that execution-scope assumption.

**Selected base: Sol's precommit checked device adapter, worker-owned per-Run script, unchanged SDK FaultPlan and log-only replay.** Adopt Opus's explicit Proceed encoding and SDK source-build fixture concept; adopt Grok's insistence on not inventing a DHILOG record/version. Simplify Sol's mandatory name guards to pure occurrence sequence: no point-name validation/maps, names diagnostic only, nonzero iseq after restore valid. Report counts only, rather than duplicate full answer/unused arrays in the response; caller already owns the script and canonical log records answers. No Arc/Mutex cursor; the actor regains the bus before mapping failures. No immutable archive service; build source at an actual delivered SDK pin with artifact checksums.

Add the same script field to RunWithFrameCapture because it shares the recording core. Absent and empty lists both mean zero entries. Retain full strict failure behavior; no legacy mode. Explicit Proceed and kinds 64–255 with 24-bit arg only. Unused entries are reported/discarded because early stop is a valid Run boundary; a continuing caller resubmits its suffix. Runtime failures fault the slot and use FAILED_PRECONDITION, while malformed requests use INVALID_ARGUMENT and genuine log/replay failures retain DATA_LOSS.

Resolve the unsupported first-query snapshot experiment through a deterministic guest startup pad gate before any inject, plus plain SDK autostart/Ready. The gate is a start signal, not a branch input. Fixed N=8 and one frame marker per completed choice give exact stop and prefix oracles. Keep the region alive in a deterministic parked process. This avoids a dependency on interactive pending-answer behavior and generic launch beans.

Canonical DHILOG/EVTC/snapshot encoding stays unchanged. Script metadata never enters hashed device state. Shared-prefix comparisons use identical Run segmentation, since final hash links depend on stop boundaries. Existing SDK fixture/source pins are research evidence only; the external request below must return a real clean deliverable pin before T acceptance.

No product tradeoff requires Matt. Remaining external delivery is owned by guest-sdk maintainer; KVM gates belong to the later x86 implementation session and have not run. See 03 and the refinement dispositions for precise unblock actions.

## Refinement outcome

All three seats completed initial refinement and a focused follow-up. Selected ownership, strict occurrence matching, checked precommit answer and log-only replay are unchanged. See refinement/dispositions.md for verified corrections and rejected claims; panel-completion.json contains route, model metadata and packet hashes. No provider retries/splits/substitutions. Initial status was Blocked by SDK delivery; see the superseding additional-review decision below.

## Additional-review design decisions (superseding historical delivery status)

Ready is the status of the complete executable plan. The operator's original request explicitly permits a future SDK sibling plan/PR, so G is assigned concrete future implementation scope on `feat/decision-tree-fixture`, rather than waiting for an unspecified independently authorized session. This chooses Fable's primary path without changing the read-only scope of the current session. The skill's external-deliverable blocker applied to the earlier owner-handoff design; this revision includes delivery as an ordered package. No request is filed and no authorization to publish is inferred now. SDK merges first, actual merged pin/build gates hypervisor T; failure blocks execution and leaves qai9 open.

Keep finite per-call scripts and unchanged FaultPlan/ABI/log formats. Add exact replay timing and live-end checks for all logs containing INJECT answers, because header substitution and normalized timing cannot prove the goal. Avoid a general replay rewrite for other logs. Seal/snapshot at each successful continuation boundary, because intermediate final hash links are not encoded by a later single seal. Count accepted entries only after staged trace validation plus successful append. Add one narrow nanokernel capture fixture for positive streaming and post-consumption errors; keep the shared SDK toy tiny and framebuffer-free. Pin only fixture source, preserving floating workspace siblings and nightly policies. Platform choice kinds and CLI sourcing remain deferred non-goals. These choices are the smallest mechanisms supporting the declared acceptance without new flags or compatibility layers.

See plan-reviews/dispositions.md for all Fable/Astra and focused-panel dispositions, and plan-reviews/focused/confirmation.json for the final three-seat pass. Earlier packets are immutable historical provenance, not current execution contracts.

All six additional focused CLI responses (three seats across two packet parts) completed successfully. Verified/disposed corrections include sticky finish errors, anomaly-before-IO, one wrapper finalizer, exact end clock/counter/hash policy, real streaming consumption, single pad-gated capture fixture, exact fixture schema and pure/live test discovery. The alleged absence of unary region capture was rejected using RunResponse.feature_bytes and capture_at_boundary; stronger replay proof stays inside the engine rather than adding a public runtime/tuple inspection interface. Ready has no unresolved material review blocker. See plan-reviews/counts.json and focused/confirmation.json for computed counts and exact reviewed snapshots; all source/live gates remain future implementation work.
