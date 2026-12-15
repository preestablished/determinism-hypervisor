# Scripted decisions

Status: Ready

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

Before: Run has no caller decision source -> production empty LogFaultPlan -> query silently receives Proceed. After: validated per-Run script -> actor-owned ScriptedFaultPlan -> existing InjectResponder -> checked commit -> canonical PIO_ANSWER -> guest branch. Replay remains DHILOG -> ReplayInjectPlanSource -> existing replay plan -> the same IN answer, with no script dependency. Instruction count determines canonical timing; host wall time never chooses answers. The fail-closed guarantee begins at a serviced IN; SDK publication can fail before any IN, so the fixture independently requires eight query/answer pairs.

The toy is a static SDK program with eight fixed points, a named published path/digest region, a deterministic pre-decision start gate and one frame marker per completed choice. Tests boot through the existing plain Linux path and restore the same root for all branches. SDK source and builder live in guest-sdk; this repo owns request routing, pinning and consumer tests. No generic launch surface is needed.

## Why this design

[Selection record](research/decision.md) compares three complete independent designs against predeclared criteria. The checked device commit boundary won because it preserves the SDK FaultPlan contract and replay source, keeps state owned by the existing actor/device, and prevents rejected placeholder decisions becoming logged answers. Pure occurrence order is simpler than optional/mandatory name maps; query identity stays diagnostic. See the decision record for rejected legacy mode, SDK trait expansion and binary publication alternatives.

## Measurable acceptance

1. Same root snapshot + scripts A/B differing only at decision 4 produce different public final state hashes and different SDK region paths/digests, each matching the reference model.
2. Each sealed A/B log replays from that root 20 times with no script; all 40 independently computed live hashes and physical end counters match their recording, with exact INJECT timing.
3. Exhaustion, including an empty script, stops before the unanswered IN is committed or the guest resumes; API returns FAILED_PRECONDITION with structured exhausted detail; slot becomes Faulted.
4. Unused entries are reported and never leak into another Run, restore or fork. Invalid encodings fail before slot mutation.
5. Shared prefix inputs, region digests and identically segmented state hashes match before the differing choice. Changed branch repeats twice identically.
6. SDK fixture and consumer guide give exact build, launch, region-read and replay steps for prospective orchestrator/history/LLM users.

[04](04-acceptance-and-gates.md) maps these to exact named tests/commands and locations. Proposed gates are not test passes.

## Scope and non-goals

C/D/W implement only finite upfront scripts, typed failure, existing logging/replay routing and lifecycle. G/T provide the tiny reusable fixture and acceptance. No runtime model sampling, script service, live answer RPC, pending-answer snapshot/fork workflow, generic manifests, or non-x86 execution.

Reference existing follow-ups only: lggp interactive pause/fork/answer-later; jg6a categorical input synthesis; h4ti orchestrator scheduling; o7fg DeviceEvent payload application; 2gna response-tape ingestion; orzy/6e40/ydep generic launch; qw6s reference LLM. Current canonical ordered answer records provide 2gna's platform boundary without adding that ingester.

## Dependency ownership and execution gates

No unresolved design or product blocker remains. G is explicit future implementation work in guest-sdk, followed by its immutable fixture pin and consumer T. The original operator request permits a future SDK sibling plan/PR; the current sibling stays read-only. This Ready status describes a complete executable plan, not a delivered SDK fixture, a successful KVM gate, or permission to implement in this planning session. Treat the earlier B1 delivery blocker as replaced by ordered package G, not satisfied by an invented commit.

The future implementer creates a writable SDK worktree on `feat/decision-tree-fixture`, implements and verifies G, and submits the SDK PR first; record its actual reviewed commit and build evidence. Merge SDK first, then pin the resulting merged commit in hypervisor T and run acceptance before the hypervisor PR can merge. A changed merge commit requires a rebuild/re-pin, not an assumed equivalent artifact. If SDK delivery or a required gate fails, stop T, leave qai9 open, record the owner/action, and mark execution Blocked. C/D/W are independently finishable local packages.

No control-plane schema change, SDK API change, registry or new repository is needed. [03](03-guest-fixture-and-cross-repo.md) is the concrete local proposed request; only a separately authorized implementation session may file its canonical Beans request. No tracker write, source edit, commit, push or PR is authorized now.

Risk gates: exact log-owned replay for INJECT logs, no rejected IO completion, fresh script cleanup on every exit, isolated SDK fixture pin and explicit fail-on-skip x86 KVM acceptance. The aarch64 planning host cannot execute those live gates. Open questions needing Matt: none.

## Earlier panel and snapshot provenance

Proposals: Opus/Claude complete, Sol/Codex complete, native Grok complete; same packet hash recorded in research/decision.md. Three distinct failure-boundary architectures, with convergence on ordered choices. No generation retries, splits or native-agent substitutions in proposal phase. Historical Cursor preflight needed the native Grok adapter requested by the operator; see [routing](research/panel-routing.md).

Constructive refinement: Opus/Claude, Sol/Codex and native Grok each completed both the initial pass and one focused follow-up in fresh CLI sessions. Initial packet SHA-256: c3eb0869bdee67047d451ad890dadfe7499de89392b43b4a390739921255c2ed. **Earlier reviewed packet SHA-256: 58b0049b846cb7c78d06340f9fc9d400100050cc06f2778c7b2202a1f917afde** ([snapshot](research/refinement/focused-packet.md)). All seats received identical bytes within each phase. No provider retries, packet splits, usage-limit replacements or native subagents. [Completion ledger](research/panel-completion.json) and [finding dispositions](research/refinement/dispositions.md) record every seat and correction.

That earlier pass corrected error mapping/encoding, ARM dependency placement, failure-test observability, lifecycle, digest goldens and fixture bootstrap. Its dispositions describe only that historical pass. The additional independent reviews and current focused confirmation below supersede its external-delivery status and materially strengthen replay, IO acceptance, streaming tests and CI mechanics; they are not claimed to be covered by the earlier packet hash.


## Reading order

- [01](01-script-contract.md): proto, validation, sequence matching, script/error/usage ownership.
- [02](02-recording-worker-and-replay.md): checked device answer, actor lifecycle, typed stop and exact replay of recorded answers.
- [03](03-guest-fixture-and-cross-repo.md): SDK deliverable/request, fixture contract/build/pin/reuse docs.
- [04](04-acceptance-and-gates.md): exact tests and anywhere/CI/x86 KVM gates.
- [05](05-execution-handoff.md): dependency order, stop/go and completion handoff.
- [Research brief](research/brief.md), [source supplement](research/source-supplement.md), and [decision record](research/decision.md): source excerpts, assumptions and rationale.

## Additional independent reviews and focused confirmation

Claude Fable and ChatGPT Astra independently reviewed the snapshot identified by [snapshot.sha](research/plan-reviews/snapshot.sha). Their immutable outputs are [Fable](research/plan-reviews/fable.md) and [Astra](research/plan-reviews/astra.md). Every finding is checked against both source trees in [dispositions](research/plan-reviews/dispositions.md). The revised three-seat confirmation packet/results live under [focused](research/plan-reviews/focused/packet.md); final seat status and packet hashes are recorded there in `confirmation.json`. These reviews supersede earlier readiness statements and replay/continuation assumptions where the revised numbered contract differs. Historical packets remain provenance, not current instructions.

Focused confirmation completed: Opus via claude, Sol via codex and Grok via grok each returned usable reviews for BOTH packet parts, all with --timeout 1800 and background polling. One size-driven split (two packets), zero retries/timeouts/internal errors, zero usage replacements/subagents. Opus reported claude-opus-5-5; Sol/Grok returned no independent serving-model identity, so only requested identifiers are recorded. All 66 independent/focused findings have dispositions; accepted/partial findings are folded into the final files and the false region-capture blocker is rejected from direct source evidence. No unresolved material blocker remains. Current exact packet hashes, seat results and post-review edits are in [confirmation](research/plan-reviews/focused/confirmation.json); [verification](research/verification.md) distinguishes actual planning checks from future implementation gates. The final numbered-file inventory includes verified corrections applied after that review snapshot; it is not claimed to be another panel-reviewed packet.
