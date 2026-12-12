# 05 — Execution handoff

Current status is Ready as an execution plan; package G delivery gates T in [00](00-overview.md). This is a planning deliverable, not implementation or approval to publish. The current operator will manage plan commits. Do not infer authorization to mutate the read-only sibling, file requests, push or open a PR from this document alone.

## Dependency-ordered work

| Package | Change surface | Prerequisite / gate |
| --- | --- | --- |
| C | proto/hypervisor.proto, dh-proto tests, dh-worker Cargo dependency gating, NEW worker scripted_decisions module/lib declaration, host-only mode of test-presence checker, normative API docs, affected struct literals | 01; proto roundtrip + pure script tests on either architecture; check x86 literals compile |
| D | dh-devices detchannel checked answer path and normal/restored/fallback/log-once tests | C contract; device tests anywhere; SDK FaultPlan unchanged |
| W | service RuntimeDetChannel alias/build/downcasts, both Run RPCs, drive_recorded_run wrapper/exit handling/typed errors/cleanup, exact INJECT replay and narrow nanokernel capture fixture | C and D; x86 service/replay tests, no script in snapshot/hash state |
| G | guest-sdk bin/boot fixture/builder/VM test/reuse doc and owner response | Future implementation scope on writable SDK worktree `feat/decision-tree-fixture`; SDK PR merges first; actual merged revision/build evidence gates T |
| T | NEW hypervisor scripted_decisions test target, CI fixture prep/revision pin/test-presence check/workflow step, docs guide | W + usable G pin; all acceptance including 40 replay checks on x86 KVM |

Do not serialize G behind local routing unnecessarily, and do not start T's acceptance against an assumed artifact. One lead integrates shared proto/service files; no parallel edits to the same file. No subagent requirement is imposed on the implementation session by this plan.

First local implementation action: package C in [01](01-script-contract.md). First cross-repo action in future authorized execution: create a writable SDK worktree on the named branch, file local request SD-SDK-01 canonically and implement G per [03](03-guest-fixture-and-cross-repo.md). Merge SDK first, pin/rebuild its actual merged commit, then integrate T. This supersedes the earlier plan-only B1 owner wait; it does not claim a fixture already exists. No new product questions are required.

## Before coding

Read AGENTS/CLAUDE and run bn prime; use Beans for task tracking under that session's authorization. Recheck branch feat/scripted-decisions and recorded baseline/source inventory; preserve unrelated changes. Read the completed independent Fable/Astra reviews and every finding in research/plan-reviews/dispositions.md, including focused three-seat confirmation findings. If code has changed since this evidence snapshot, inspect the changed call paths rather than blindly applying line numbers.

Use [04](04-acceptance-and-gates.md) for the exact commands. Primary implementation host is x86_64 Linux with KVM. Local ARM can run pure contract/device gates and host workspace checks; it must additionally cross-clippy the x86 target or obtain hosted x86 CI compilation, and cannot prove KVM behavior. Provision all sibling dependencies before Cargo metadata (control-plane is absent here). The existing hosted x86/ARM CI gates and self-hosted KVM lane remain required. Do not spend long trying to emulate x86 KVM on the planning machine.

## Integration stop/go

Stop on a new required SDK API change: the selected design needs only a fixture addition, not a FaultPlan trait fork. Stop if script/cursor leaks into serialized/hash state, if any IO buffer/reentry accepts an error placeholder, if a script failure becomes DATA_LOSS, if the fixture needs generic launch beans, or if a mandatory live test skips. Record the concrete blocker and owner; do not add hidden defaults or expand excluded projects to make a gate pass.

A successful recording must have exactly one canonical INJECT answer per consumed entry and no script dependency on replay. The inner Err arm must map sticky decision failures before the generic mapper; the wrapper must extract report/context before clearing the plan on every exit, including a late capture error. Preserve unrelated error/cancellation lifecycle from the matrix in 02. Preserve existing log/replay failures as determinism errors. The normal runtime fault path requires Destroy/Restore for recovery; no answer-later retry is implemented.

Complete C/D/W host gates before wider KVM acceptance. After G/T integration, run all fmt, clippy -D warnings, build and workspace tests in 04 and explicit x86 KVM acceptance once. Run the focused 20x replay command once for its mandatory acceptance artifact; do not repeat already-passing broad gates without a changed implementation or new concern.

## Definition of done for the future implementation

All requested outcomes map to the C/D/W/G/T tests in 04 and pass at their stated locations. SDK owner response, immutable source pin and generated artifact digests are recorded. Both A/B paths and all 40 replay hashes and physical END counters are verified without substitution, with exact regenerated INJECT tuples; changed B repeats twice; shared prefix passes under equal boundaries; exhausted/empty scripts produce typed faults with no fallback answer; unused entries and stream/restore/capture cleanup pass. Guest and consumer docs reproduce the workflow without private data or physical addresses.

The later implementation session then runs the requested review-gauntlet, with its two verified commit/push checkpoints and normal repository session close rules as authorized there. This planning session performs none of those actions. Do not close qai9 based on a plan or on ARM-only tests. Hand off actual commands, outcomes, pins and any unrun gate honestly.

Deferred beans remain lggp, jg6a, h4ti, o7fg, 2gna, orzy, 6e40, ydep and qw6s; do not create duplicates in this planning session. No unrelated follow-up work has been discovered beyond the explicit SDK dependency and listed non-goals.

Final planning delivery checklist: print Ready/Blocked, plan path, plain chosen design/reason, every proposal/refinement seat status including retries/splits/fallbacks, cross-repo pieces/delivery order, actual checks versus proposed gates, and any genuine open question for Matt. Verify --timeout 1800 manifests, independent same-packet seats and final reviewed snapshot hash before changing provenance from pending. No commit/push is authorized in this planning session.

## Required execution report

For every gate in 04, list `run locally`, `CI-run` with job/step/artifact, or `not run` with reason. Never present an artifact-dependent GS-7 or old framebuffer suite as passed merely because compilation passed. New acceptance/service tests require fail-on-missing prerequisites, test-presence checks and evidence validation. Archive `scripted-decisions-evidence` from `ci / kvm-intel`, including 40 per-replay rows, pin and artifact digests. Do not close qai9 until required new gates pass. The implementation PR (under later authorization) is how pull_request-only CI runs; no PR is opened during planning.

Continuation examples must snapshot/seal after each successful stop. Keep same-runtime no-snapshot 3+empty as the cleanup regression. A serviced IN accepts one entry only after exact trace validation and successful append, then copies exactly four IO bytes. Decisions not reaching an IN due to SDK failure are caught by toy query/answer/model counts, not by a worker guarantee. CLI source selection, platform kinds 1–63 and general multi-Run/one-seal replay remain outside scope.
