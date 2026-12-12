# Scripted decisions plan and implementation provenance

The numbered documents are the execution plan. The `research/` directory is a
historical record of planning inputs, alternatives, reviews and their dispositions
from the planning commit. Its quoted source, revision inventory, readiness status
and rejected proposals describe that point in time; they are not current runtime
contracts or implementation test results. Preserve those reviewed bytes and use
`research/plan-reviews/dispositions.md` to interpret the final planning decisions.

The delivered API contract is in
[API.md](../../docs/determinism-hypervisor/API.md), and the reproducible consumer
workflow is in [the guide](../../../docs/guides/scripted-decisions.md). The fixture
revision is `ci/scripted-decisions-guest-sdk.rev`; it pins only the separate fixture
checkout. Workspace sibling dependencies float. The implementation adds strict
log-owned INJECT replay and the explicit unary/streaming capture lifecycle rules
in those current documents. Historical proposals for silent defaults, advancing
before commit, pending-question snapshots or shared dependency pins were not
implemented.

Planning checks and proposed commands are not live acceptance evidence. The
required implementation evidence is the validated `scripted-decisions-evidence`
artifact produced by `ci / kvm-intel`, including all forty replay completions.
Local compilation on another architecture does not establish those live results.
Provider model names are requested identities unless the corresponding metadata
also records a reported serving model.
