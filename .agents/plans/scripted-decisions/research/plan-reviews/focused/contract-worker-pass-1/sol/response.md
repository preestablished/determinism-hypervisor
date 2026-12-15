| Requirement | Coverage |
|---|---|
| Finite per-Run scripts through existing `FaultPlan` | 01 defines validated occurrence-ordered entries, explicit encoding, per-call ownership and unused-entry reporting. |
| Strict fail-closed behavior | 01–02 stage decisions, validate trace and width, append canonically, check log failure, then commit consumption and complete IO. Typed failures preserve accepted counts. |
| Canonical DHILOG and log-only replay | 02 retains existing PIO_ANSWER records and separate replay plans. No script or format extension enters replay. |
| Hash and timing proof | 02 requires exact INJECT positions, physical end counter, live virtual time and live chain hash; disables recorded-hash substitution for decision logs. Negative tests target both position normalization and END substitution. |
| Shared tiny SDK guest | Companion contract specifies SDK ownership, eight named choices, retained region, reference outputs and explicit publication/answer-count checks. |
| Cross-repository delivery | G is authorized future work in a writable SDK worktree. SDK merges before the immutable consumer pin and T. No fabricated usable revision is claimed. |
| Lifecycle, streaming and continuation | 01–02 cover cleanup, terminal streaming errors, untouched failed IO and fresh scripts after restore/fork. Companion contract separates replayable sealed segments from the same-runtime cleanup test. |
| Tests and execution locations | 01–02 distinguish ARM/x86 pure tests, hosted-x86 synthetic tests and KVM service tests. Companion contract assigns exact commands, discovery checks, fail-on-missing-KVM guards and evidence validation to 04. |
| Scope and compatibility | Direct behavior change, affected proto literals and API documentation are explicit. No production feature flag, compatibility mode, generic launch expansion or interactive continuation is introduced. |
| Planning-only status | Overview expressly distinguishes a complete executable plan from delivered code, SDK publication and successful gates. |

No material findings.

The supplied signatures and test constructions are consistent with the selected design. In particular, cursor advancement follows successful canonical logging, typed status construction precedes cleanup, and streaming has one terminal-result owner. The split-continuation contract accounts for final hash links at each successful Run boundary.

No unresolved external design dependency is exposed by this split. SDK implementation, its eventual merged revision and successful acceptance gates remain future execution obligations. Exact command text in companion files was not independently inspected here; the supplied companion contracts address those requirements.
