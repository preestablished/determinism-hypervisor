# Scripted decisions plan and implementation provenance

The numbered documents and `research/` are frozen records from the planning
commit: the execution plan, inputs, alternatives, reviews and dispositions.
Their Ready status, future G work and Before coding instructions describe that
planning stage; current delivery status and instructions come from the API,
consumer guide and fixture revision file linked below. The quoted source,
revision inventory, readiness status and rejected proposals describe that point in time; they are not current runtime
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
