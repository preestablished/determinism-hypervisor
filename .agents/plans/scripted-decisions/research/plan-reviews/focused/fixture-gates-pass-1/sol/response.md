| Requirement | Coverage |
|---|---|
| Finite per-Run scripts through existing FaultPlan | Covered by the companion contract; SDK trait remains unchanged. |
| Strict exhaustion and typed errors | Covered, including empty scripts, untouched rejected IO and faulted-slot recovery. |
| Canonical DHILOG and log-only replay | Covered; exact live END, regenerated INJECT tuples and no hash substitution are explicit requirements. |
| Deterministic timing and hash proof | Covered by instruction-count comparisons, public hashes, equal-boundary prefix checks and 40 independent replays. |
| Unused entries and lifecycle cleanup | Covered across consecutive Runs, restore, fork and capture errors. |
| Shared tiny SDK guest | Covered by G, with region layout, independent model, startup gate, builder and reuse documentation. |
| Cross-repository delivery | Consistent with the original request: implement and merge SDK G first, then pin its actual merged revision for T. Future implementation is not a missing design contract. |
| Split continuation | Covered: seal each successful segment, replay against its corresponding base, and resubmit only the remaining suffix. |
| Gates and execution locations | Substantially covered; two small execution clarifications follow. |
| Planning versus delivery | Correctly distinguished. Ready describes the plan; implementation, SDK delivery and successful gates remain future work. Panel provenance is excluded from this packet and cannot be independently confirmed here. |

1. **F1 — Improvement: resolve evidence paths from the workspace root.**  
   **Location:** 04, “Gate identity, evidence and prerequisites.”  
   **Exact gap:** The packet explicitly identifies Cargo’s package-directory working directory and resolves fixture paths accordingly, but does not apply that rule to `target/scripted-decisions-evidence/`.  
   **Failure mode:** A literal relative write from the integration test lands under `crates/dh-worker/target/`; the root-level validator and CI upload then miss the evidence.  
   **Smallest correction:** Require every success, failure and suite evidence path to resolve from `CARGO_MANIFEST_DIR/../..`, using the same workspace-root helper as fixture resolution.

2. **F2 — Improvement: make builder isolation verification executable.**  
   **Location:** 03, “Fixture production and consumption”; 04, SDK gates.  
   **Exact gap:** G requires testing two concurrent builder calls and baseline-image output isolation, but the gate commands invoke the builder only once and name no isolation test.  
   **Failure mode:** An implementer completes the listed gates without exercising the concurrency requirement.  
   **Smallest correction:** Add one named SDK builder regression script and its exact x86 execution command. Require both concurrent invocations to succeed with valid metadata/digests and verify that existing baseline image outputs remain unchanged.

No blocking design findings in this split.
