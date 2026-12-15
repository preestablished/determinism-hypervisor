Keep the selected architecture. The corrections concern lifecycle contracts, test observability and handoff precision; none requires another architecture.

**Status remains Blocked by the existing B1.** Owner acceptance alone does not clear it: the SDK fixture needs a usable immutable commit, build evidence, artifact digests and the actual consumer pin. The supplied SDK baseline is not completion evidence. All implementation tests below remain future gates.

Coverage map follows. Locations refer to the numbered plan files.

| Explicit requirement | Plan location | Acceptance criterion or remaining gap |
|---|---|---|
| Plan `scripted-decisions`, repository root, branch `feat/scripted-decisions` off main; planning only | 00 opening; 05 Before coding | Provenance records root/branch/revisions; planning changes confined to `.agents/plans/scripted-decisions/`; no source edits, commits, pushes or PRs. Base relationship is not independently demonstrated in this packet. |
| Follow repository instructions and `.agents/` conventions; Beans read-only during planning | 00 opening; 05 Before coding | Planning evidence shows no tracker mutations; later implementation follows its separately authorized tracking rules. Applicable instruction files are referenced, not supplied here. |
| Clean-room material; no private identities, paths, addresses or secrets | 03 metadata/docs; 04 Evidence | Plan, fixture metadata, documentation and archived results contain only permitted material and relative artifact names. |
| Full three-seat planning workflow, helper usage, independent proposals, selection, refinement and verification | 00 Why this design / Panel provenance; 05 Before coding | Three usable proposal and refinement reports, identical packet hashes, selection rationale and dispositions. Proposals are reported complete; refinement remains pending in this snapshot. |
| `--timeout 1800`, background/polling allowance beyond timeout plus auth check; Grok retry/new directory, splitting and failure rules | 00 Panel provenance; referenced research artifacts | Invocation manifests must demonstrate these requirements. They are not included here; the numbered handoff should require checking them before declaring planning complete. |
| Final delivery states status, path, design, proposal/refinement seat results including retries/splits, cross-repo work and genuine Matt questions | 00; 05 handoff | Add this explicit delivery checklist to 05. Current snapshot supplies much of the information but cannot report completed refinement. |
| Confirmed no active users, compatibility requirement or feature flag | 00 Application context; 01 Compatibility | Preserve supplied context/digest; no legacy mode or flag; document omitted-script behavior change and migrate Rust literals. |
| Worker/API accepts caller-controlled decisions and reuses existing FaultPlan routing | 01 API; 02 D/W | Both Run RPCs reach actor-owned `ScriptedFaultPlan`; real guest answers match supplied packed values. |
| Choose entry point, matching and encoding; honor SDK workload kinds and 24-bit argument | 01 API / Matching | Request-local occurrence list; validation tests cover Proceed, kinds 64–255, argument boundaries and rejected lossy encodings. |
| Validate before mutation; define bounded request size | 01 validation; 02 W | Invalid entries or 65,537 entries return INVALID_ARGUMENT without changing the paused slot. |
| Fail closed on exhaustion, including empty scripts; typed API error, no silent default | 01 lifecycle; 02 checked exit; 04 exhausted test | FAILED_PRECONDITION with structured exhausted detail; no rejected answer record, IO-buffer completion or further KVM_RUN; slot Faulted. |
| Decide unused-entry behavior and prevent inheritance | 01 lifecycle; 02 wrapper; 04 unused/reset | Report counts and discard suffixes across Run, abort, restore and fork. The current live test needs the correction below. |
| Existing DHILOG recording and log-only replay; fill only the routing gap | 02 D / Replay | Exactly one canonical answer per accepted query; replay uses `ReplayInjectPlanSource`, never a script; existing replay regressions remain green. |
| Preserve SDK FaultPlan, replay concrete type and existing serialized/hash formats | 01 state ownership; 02 D/W/Replay | No SDK trait change, mode enum, script serialization or new DHILOG record/version; unused suffixes cannot affect canonical inputs or hashes. |
| Deterministic input boundary independent of host wall time | 02 Replay; 04 shared-prefix/repeat tests | Canonical answer stamps use existing deterministic context; identical prefixes have identical inputs and equally segmented hashes. |
| Same snapshot, two scripts produce different hashes and published paths | 04 setup / two-scripts test | A/B restore identical S; model-correct region bytes and canonical answers differ at the selected branch; final public hashes differ. |
| Replay each recorded run 20 times | 04 replay test / focused command | Forty fresh, script-free replay executions; every final hash equals its corresponding recording. |
| Changed answer at k preserves the earlier prefix and repeats deterministically | 04 shared-prefix / same-branch tests | Compare records before answer k and equal-boundary prefix hashes; repeat both A and changed B identically. |
| Tiny static decision-tree guest with real branches and retained SDK-published state | 03 Guest contract; 04 integration | Eight ordered points, explicit 132-byte encoding, real branch work, reference-model answers/digests, retained region and eight frame markers. |
| Snapshot-safe start without pending-question functionality or generic launch expansion | 03 startup gate / consumption; 04 root setup | Reach actual Ready with region registered and completed=0; snapshot before any query; deterministic PAD_SET releases the gate. Bootstrap details need tightening below. |
| Fixture ownership, source build, immutable consumption and no publication infrastructure | 00 B1; 03 ownership/build/pin; 05 G→T order | SDK owner delivers bin, builder, tests and docs; hypervisor consumes the delivered commit and verifies metadata/checksums. **B1 remains blocking.** |
| Reusable documentation for orchestrator, histories and LLM experiments | 03 SDK/consumer docs; 04 evidence | Independent decoder plus exact build, boot, capture, script, recovery and replay walkthroughs. These consumers remain prospective. |
| Canonical local proto; migrate all affected callers, including GS-7 | 01 API / Compatibility; 02 W; 03 schema ownership | Generated Rust roundtrips, all literals compile, GS-7 supplies the bounded explicit script and asserts usage. No control-plane placeholder extension. |
| Error/recovery, streaming behavior, usage and observability | 01 telemetry; 02 W; 04 service/stream tests | Stable codes and structured details, correct icount axes, terminal stream error without done, cleanup on every exit, existing slot reporting. Failure policy needs reconciliation below. |
| No interactive lggp, synthesis jg6a, scheduling h4ti, payload o7fg, tape ingestion 2gna, generic launch orzy/6e40/ydep, reference LLM qw6s, or ARM backend | 00 non-goals; 02 future extensions; 05 deferred beans | Diff remains within finite upfront scripts, fixture and acceptance; follow-ups are referenced without implementation or duplicate beans. |
| Architecture-appropriate gates: fmt, clippy `-D warnings`, build, workspace tests, KVM integration and 20× replay | 04 Gate commands; 05 stop/go | Execute each at its stated hosted/ARM/x86 location; explicit live gate rejects missing capabilities and silent skips. ARM planning checks do not prove runtime acceptance. |
| Respect existing CI, sibling dependencies and SDK build conventions | 03 fixture consumption; 04 CI/SDK gates | Provision siblings and prerequisites; KVM lane uses delivered SDK pin; member-scoped hypervisor formatting; SDK image production is serialized. |
| Independent Fable/Astra reviews, later disposition, separate implementation and review-gauntlet | 05 Before coding / Definition of done | Review artifacts are dispositioned before implementation; gauntlet/checkpoints belong to the later authorized session, not planning. |
| No product questions for Matt | 00 Open questions; 05 ordering | Resolve implementation details from source and external delivery through the named maintainers; do not reopen settled product choices. |

The material findings are:

1. **Blocking — Failure and recovery promises conflict.**  
   **Location:** 00 Outcome; 01 Matching and lifecycle; 02 W; 05 stop/go.  
   **Evidence:** 00 says every runtime failure faults the slot. 01 promises usage context in runtime failure details. Conversely, 02 preserves the existing Paused lifecycle for a late capture error and supplies consumption diagnostics only “if available.” The proposed `DecisionScriptFailure` represents only Exhausted and QueryInvalid.  
   **Implementing-agent failure mode:** One agent faults a successfully paused VM after a capture error; another preserves Paused but violates the overview’s promised error contract. Cancellation also becomes ambiguously classified as successful completion.  
   **Correction:** Limit mandatory structured decision failure and Faulted recovery to exhaustion/query-protocol failures. Explicitly preserve existing behavior for unrelated setup, capture and cancellation errors, while requiring script cleanup. State whether usage on those errors is guaranteed or best effort; do not encode them as a decision failure. Add one lifecycle matrix covering validation, missing device, decision failure, log failure, successful stop, late capture error and cancellation.

2. **Blocking — The live reset test cannot observe the claimed same-runtime property.**  
   **Location:** 04 `linux_scripted_decisions_unused_and_reset`; 03 Guest contract.  
   **Evidence:** After eight decisions the guest parks permanently and emits no further queries. An empty Run on that runtime therefore cannot reveal whether an unused ninth entry leaked. Restoring S tests reconstruction, rather than cleanup between consecutive Runs.  
   **Implementing-agent failure mode:** A worker that retains the old active script passes the proposed live test.  
   **Correction:** Stop the first Run after three frames with eight supplied entries; assert consumed=3/unused=5. On that **same paused runtime**, issue an empty-script Run and require exhaustion at its first subsequent query with index=0/consumed=0. On a separate fresh execution, resubmit the five-entry suffix and complete correctly. Keep the restore case, and explicitly test a fork from a non-pending boundary with no inherited suffix.

3. **Improvement — Finish the checked/unchecked error interface before downstream wiring.**  
   **Location:** 02 D and W.  
   **Evidence:** Existing `pio_in` returns `u32`. Proposed checked execution can return `InvalidAnswerTrace` even with an infallible validator. Existing worker error handling immediately converts Boundary errors to DATA_LOSS; the plan also requires the outer wrapper to extract decision failures before that conversion.  
   **Implementing-agent failure mode:** An unchecked caller gains a panic/default on trace error, or an invalid-trace failure reaches the generic mapper without a sticky QueryInvalid detail. A literal wrapper around the existing function maps errors too early.  
   **Correction:** Specify:
   - The preserved `pio_in` uses the existing direct sink behavior.
   - Only `pio_in_checked` stages operations and returns `Result`.
   - Every checked trace error is promoted to sticky QueryInvalid before leaving the exit handler.
   - The inner run function returns an unmapped outcome after restoring bus/log ownership; the outer wrapper extracts failure/usage, clears the plan, then performs lifecycle/status mapping.

4. **Improvement — Narrow the no-answer-record guarantee to precommit rejection.**  
   **Location:** 02 D, paragraph following log-fault handling; 04 failure verification.  
   **Evidence:** `ctx.log_pio_answer` reports failure through `log_fault()`. The supplied evidence does not establish transactional append or rollback. Staging prevents a rejected plan answer from being appended, but does not establish what remains after an append failure.  
   **Implementing-agent failure mode:** The agent adds unnecessary log rollback, or assumes a failed append leaves no answer bytes and advertises an unsafe diagnostic prefix.  
   **Correction:** Promise zero answer records for plan/trace rejection. For log failure, promise DATA_LOSS, untouched IO completion, no reentry and no successful seal/publication; retain the failed recording only under existing diagnostic rules. Add a log-failure injection test proving that ordering.

5. **Improvement — Give shared SDK image production an enforceable serialization boundary.**  
   **Location:** 03 Fixture production; SDK change surface; 04 SDK gates.  
   **Evidence:** The packet explicitly identifies shared `image/build` as unsafe for concurrent producers. “Serialize this builder with other image builds” names no common mechanism or participating entrypoints.  
   **Implementing-agent failure mode:** The new builder locks itself while an existing VM test or direct `image/build.sh` invocation overwrites staged files, yielding checksummed artifacts from the wrong fixture.  
   **Correction:** Assign the SDK owner a common lock covering build, staging, initramfs production, copying and digest generation, honored by every producer sharing that checkout. Record the affected existing entrypoints in G. Validate with two concurrent producer invocations, or establish and enforce exclusive checkout ownership.

6. **Improvement — Remove the remaining conditional bootstrap decisions.**  
   **Location:** 03 Fixture consumption; 04 Test target and setup.  
   **Evidence:** The base image is conditional on what the loader “needs”; the exact store/bootstrap helper is unnamed. The supplied `NextSdkEvent` interface filters by stream, not by Ready identity. The PAD_SET scheduling operation is also described without its concrete API path.  
   **Implementing-agent failure mode:** The test copies application-specific setup, snapshots an earlier SDK event, or chooses start timing from host observation.  
   **Correction:** Before T implementation, name the existing plain BzImage/store setup to copy, settle whether a base image is required, and document the event-decoding loop that continues through earlier events until actual Ready. Name the existing PAD_SET injection operation and deterministic icount calculation. Resolve these through source inspection by the hypervisor maintainer; no Matt question or generic launcher is needed.

7. **Improvement — Correct the reuse evidence label.**  
   **Location:** 00 Blockers and dependency ownership; 03 ownership table.  
   **Evidence:** 00 calls forthcoming T tests a “demonstrated consumer,” while the packet states implementation has not occurred.  
   **Implementing-agent failure mode:** The handoff treats planned consumption as evidence that the fixture/build interface already works.  
   **Correction:** Call T the **required planned consumer**. Existing workloads and builder patterns demonstrate an ownership precedent. Claim demonstrated reuse only after T actually consumes the delivered pin; orchestrator/history/LLM adoption remains prospective.
