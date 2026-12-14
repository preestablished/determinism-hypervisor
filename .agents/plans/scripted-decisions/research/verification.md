# Actual planning verification

Current numbered plan status: Ready. All required focused seats completed; no unresolved material finding remains. No Rust/proto/CI source was changed. No Cargo build/test/clippy, guest execution, KVM acceptance or live 20x replay was run here. All implementation commands in 04 are future gates, not passes. The read-only SDK remains clean.

Actual checks completed during this revision:

- Source inspection of both repositories; every Fable F1–F17 and Astra F1–F15 has a decision, verification evidence and changed plan location in [dispositions](plan-reviews/dispositions.md).
- Original 18-file source inventory unchanged; additional 45-file source inventory recorded in plan-reviews/verified-source-inventory.json.
- All 347 quoted source lines in the focused supplement match their actual cited file and line.
- Six numbered files, active plan/document links, containment, whitespace, application-context structure and NUL-separated digest pass.
- Golden A/B nodes and all intermediate FNV digests independently recomputed and match digest-probe.json.
- Acceptance-name consistency covers all nine required ignored live tests; pure and x86 service gates are explicitly separated.
- Hypervisor tracked source unchanged; only this plan is untracked/dirty; SDK worktree clean; git diff --check passes.
- Original fable.md, astra.md and snapshot.sha remain byte-identical. Before revision, all six numbered digests matched the prior final-plan-inventory.json; original contents preserved in plan-reviews/reviewed-snapshot.json. snapshot.sha is retained verbatim; no undocumented hashing recipe is invented.

Reproduce the focused static checks with `python3 .agents/plans/scripted-decisions/research/plan-reviews/check-plan.py` from the hypervisor root. Links inside immutable prompt snapshots are quoted original-document links, not active navigation rooted at the research output directory; active links are checked at their actual document base.

Additional focused confirmation completed in the background via the skill panel.py and native Grok adapter, with --timeout 1800 on both packet parts. One size-driven split produced 74,352-byte and 81,388-byte packets, each below 96 KiB; every seat received identical bytes within each part. Opus/Claude, Sol/Codex and Grok each completed both parts; no retries, timeouts/internal errors, usage replacements or subagents. Opus reported claude-opus-5-5; serving model identities for requested Sol/Grok models were not independently returned. All 66 findings are verified/disposed (52 accepted, 13 partially accepted, 1 rejected, 0 deferred). Accepted corrections are in the numbered files; the false missing-region-capture blocker was rejected from actual code. No Rust or live test was run.

Historical packet SHA files describe the original review inputs. Published packets remain byte-identical to their paired prompt.md copies; publication digests and the original-to-publication hash chain are recorded in research/prompt-redactions.json. The before_sha256 fields retain the immediate pre-redaction hashes, including already-redacted refinement inputs, while original_sha256 fields match the historical seat manifests. The final numbered files additionally contain source-verified fixes responding to focused findings and final provenance; final-plan-inventory.json records those final bytes. No second confirmation of those edits is claimed. Incidental CLI host/workspace paths and serialized-position labels were redacted/normalized in eight artifacts with a ledger in focused/artifact-redactions.json; earlier redactions whose original hash was not persisted have null pre-redaction hashes, rather than fabricated provenance. Responses and model/transport evidence remain usable.

Historical proposal/refinement CLI provenance remains in panel-completion.json and panel-routing.md. Those nine earlier generations are distinct from this revision's focused confirmation. Final current provenance is in plan-reviews/focused/confirmation.json with exact packet hashes, statuses, retries, splits and post-review deltas. A failed non-usage-exhaustion seat that cannot recover blocks readiness.

No source edits, tracker mutations, commits, pushes, PRs or SDK writes occurred. No open product question requires Matt; SDK fixture implementation and its merged pin are ordered future G→T work.

Publication audit: run `python3 .agents/plans/scripted-decisions/research/plan-reviews/check-plan.py --publication` from the repository root. This verifies published file digests, their original seat-manifest digests and focused confirmation independently of the historical source snapshots. The default invocation retains the original planning checks and rejects source drift after implementation; a publication audit does not assert unchanged production source.
