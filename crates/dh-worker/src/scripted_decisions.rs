//! Finite per-call decisions. Only a checked, logged IN commits a choice.
use detguest_host::FaultPlan;
use detguest_wire::{ports::FAULT_ARG_MAX, FaultDecision};
use dh_proto::v1 as proto;
use prost::Message;

pub const MAX_ENTRIES: usize = 65_536;

#[derive(Debug)]
pub struct ValidatedDecisionScript {
    entries: Vec<FaultDecision>,
}
impl ValidatedDecisionScript {
    pub fn total(&self) -> u32 {
        self.entries.len() as u32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InjectInContext {
    pub segment_icount: u64,
    pub cumulative_icount: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueryContext {
    pub position: InjectInContext,
    pub iseq: Option<u32>,
    pub name_id: Option<u32>,
    pub point_name: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionScriptError {
    Invalid {
        index: u32,
        total: u32,
    },
    TooLong {
        total: u32,
    },
    NoDetchannel {
        total: u32,
    },
    Exhausted {
        context: QueryContext,
        total: u32,
        consumed: u32,
    },
    QueryInvalid {
        context: QueryContext,
        total: u32,
        consumed: u32,
    },
}
impl DecisionScriptError {
    pub fn no_detchannel(total: u32) -> Self {
        Self::NoDetchannel { total }
    }
}

pub fn validate(
    entries: &[proto::DecisionScriptEntry],
) -> Result<ValidatedDecisionScript, DecisionScriptError> {
    let total = u32::try_from(entries.len()).unwrap_or(u32::MAX);
    if entries.len() > MAX_ENTRIES {
        return Err(DecisionScriptError::TooLong { total });
    }
    let entries = entries
        .iter()
        .enumerate()
        .map(|(i, e)| match (e.kind, e.arg) {
            (0, 0) => Ok(FaultDecision::Proceed),
            (64..=255, 0..=FAULT_ARG_MAX) => Ok(FaultDecision::Workload {
                kind: e.kind as u8,
                arg: e.arg,
            }),
            _ => Err(DecisionScriptError::Invalid {
                index: i as u32,
                total,
            }),
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ValidatedDecisionScript { entries })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecisionScriptUsage {
    pub total: u32,
    pub consumed: u32,
    pub unused: u32,
}
pub fn usage_to_proto(u: DecisionScriptUsage) -> proto::DecisionScriptUsage {
    proto::DecisionScriptUsage {
        total: u.total,
        consumed: u.consumed,
        unused: u.unused,
    }
}
#[derive(Debug)]
enum AttemptStage {
    Begun,
    Decided(u32),
    Validated,
}
#[derive(Debug)]
struct Attempt {
    context: QueryContext,
    stage: AttemptStage,
}
#[derive(Debug)]
struct Active {
    entries: Vec<FaultDecision>,
    consumed: u32,
    attempt: Option<Attempt>,
}
#[derive(Debug, Default)]
pub struct ScriptedFaultPlan {
    active: Option<Active>,
    failure: Option<DecisionScriptError>,
}
impl ScriptedFaultPlan {
    pub fn begin_run(&mut self, script: ValidatedDecisionScript) {
        self.abort_run();
        self.active = Some(Active {
            entries: script.entries,
            consumed: 0,
            attempt: None,
        });
    }
    pub fn begin_inject_in(&mut self, position: InjectInContext) {
        if self.active.as_ref().is_some_and(|a| a.attempt.is_some()) {
            self.latch_query_invalid(position);
            return;
        }
        if let Some(a) = &mut self.active {
            a.attempt = Some(Attempt {
                context: QueryContext {
                    position,
                    ..Default::default()
                },
                stage: AttemptStage::Begun,
            });
        } else {
            self.latch_query_invalid(position);
        }
    }
    pub fn finish_inject_in(&mut self, value: u32) -> Result<(), DecisionScriptError> {
        if let Some(e) = &self.failure {
            return Err(e.clone());
        }
        if let Some(attempt) = self.active.as_mut().and_then(|a| a.attempt.as_mut()) {
            if matches!(attempt.stage, AttemptStage::Decided(candidate) if candidate == value) {
                attempt.stage = AttemptStage::Validated;
                return Ok(());
            }
        }
        let position = self.context().position;
        self.latch_query_invalid(position);
        Err(self.failure.clone().expect("latched invalid attempt"))
    }
    /// Called only after validation, append and log/metric health checks.
    pub fn commit_inject_in(&mut self) -> Result<(), DecisionScriptError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if let Some(a) = &mut self.active {
            if a.attempt
                .as_ref()
                .is_some_and(|t| matches!(t.stage, AttemptStage::Validated))
            {
                a.consumed += 1;
                a.attempt = None;
                return Ok(());
            }
        }
        self.latch_query_invalid(self.context().position);
        Err(self.failure.clone().expect("latched invalid commit"))
    }
    fn context(&self) -> QueryContext {
        self.active
            .as_ref()
            .and_then(|a| a.attempt.as_ref())
            .map(|t| t.context.clone())
            .unwrap_or_default()
    }
    pub fn latch_query_invalid(&mut self, position: InjectInContext) {
        if self.failure.is_some() {
            return;
        }
        // An unfinished attempt owns both its identity and its position.
        // Without one, only the current IN position is known.
        let context = self
            .active
            .as_ref()
            .and_then(|a| a.attempt.as_ref())
            .map(|attempt| attempt.context.clone())
            .unwrap_or(QueryContext {
                position,
                ..Default::default()
            });
        let u = self.usage();
        self.failure = Some(DecisionScriptError::QueryInvalid {
            context,
            total: u.total,
            consumed: u.consumed,
        });
    }
    /// Return an owned status-mapping copy; keep the first failure latched
    /// until outer Run cleanup, so inspecting it cannot re-enable commit.
    pub fn latched_failure(&self) -> Option<DecisionScriptError> {
        self.failure.clone()
    }
    pub fn usage(&self) -> DecisionScriptUsage {
        self.active
            .as_ref()
            .map(|a| {
                let total = a.entries.len() as u32;
                DecisionScriptUsage {
                    total,
                    consumed: a.consumed,
                    unused: total - a.consumed,
                }
            })
            .unwrap_or_default()
    }
    pub fn finish_run(&mut self) -> DecisionScriptUsage {
        let u = self.usage();
        self.abort_run();
        u
    }
    pub fn abort_run(&mut self) {
        self.active = None;
        self.failure = None;
    }
}
impl FaultPlan for ScriptedFaultPlan {
    fn decide(&mut self, iseq: u32, name_id: u32, name: Option<&str>) -> FaultDecision {
        if self.failure.is_some() {
            return FaultDecision::Proceed;
        }
        let Some(a) = self.active.as_mut() else {
            self.latch_query_invalid(InjectInContext::default());
            return FaultDecision::Proceed;
        };
        let Some(t) = a.attempt.as_mut() else {
            self.latch_query_invalid(InjectInContext::default());
            return FaultDecision::Proceed;
        };
        if !matches!(t.stage, AttemptStage::Begun) {
            let pos = t.context.position;
            self.latch_query_invalid(pos);
            return FaultDecision::Proceed;
        }
        t.context.iseq = Some(iseq);
        t.context.name_id = Some(name_id);
        t.context.point_name = name.unwrap_or("").into();
        let Some(&choice) = a.entries.get(a.consumed as usize) else {
            self.failure = Some(DecisionScriptError::Exhausted {
                context: t.context.clone(),
                total: a.entries.len() as u32,
                consumed: a.consumed,
            });
            return FaultDecision::Proceed;
        };
        t.stage = AttemptStage::Decided(choice.pack());
        choice
    }
}

pub fn error_to_status(error: DecisionScriptError, slot_id: u64) -> tonic::Status {
    use proto::decision_script_failure::Reason;
    use DecisionScriptError::*;
    let (grpc, code, reason, index, total, consumed, context) = match error {
        Invalid { index, total } => (
            tonic::Code::InvalidArgument,
            "DECISION_SCRIPT_INVALID",
            Reason::DecisionScriptFailureReasonInvalid,
            Some(index),
            total,
            0,
            QueryContext::default(),
        ),
        TooLong { total } => (
            tonic::Code::InvalidArgument,
            "DECISION_SCRIPT_INVALID",
            Reason::DecisionScriptFailureReasonTooLong,
            None,
            total,
            0,
            QueryContext::default(),
        ),
        NoDetchannel { total } => (
            tonic::Code::FailedPrecondition,
            "DECISION_SCRIPT_NO_DETCHANNEL",
            Reason::DecisionScriptFailureReasonNoDetchannel,
            None,
            total,
            0,
            QueryContext::default(),
        ),
        Exhausted {
            context,
            total,
            consumed,
        } => (
            tonic::Code::FailedPrecondition,
            "DECISION_SCRIPT_EXHAUSTED",
            Reason::DecisionScriptFailureReasonExhausted,
            Some(consumed),
            total,
            consumed,
            context,
        ),
        QueryInvalid {
            context,
            total,
            consumed,
        } => (
            tonic::Code::FailedPrecondition,
            "DECISION_QUERY_INVALID",
            Reason::DecisionScriptFailureReasonQueryInvalid,
            Some(consumed),
            total,
            consumed,
            context,
        ),
    };
    let detail = proto::ErrorDetail {
        slot_id,
        icount: context.position.cumulative_icount,
        code: code.into(),
        decision_script_failure: Some(proto::DecisionScriptFailure {
            reason: i32::from(reason),
            entry_index: index,
            total,
            consumed,
            iseq: context.iseq,
            name_id: context.name_id,
            point_name: context.point_name,
            segment_icount: context.position.segment_icount,
        }),
    };
    tonic::Status::with_details(grpc, code, detail.encode_to_vec().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn script(values: &[(u32, u32)]) -> ValidatedDecisionScript {
        validate(
            &values
                .iter()
                .map(|&(kind, arg)| proto::DecisionScriptEntry { kind, arg })
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }
    fn attempt(p: &mut ScriptedFaultPlan, iseq: u32, name: Option<&str>) -> u32 {
        p.begin_inject_in(InjectInContext {
            segment_icount: 17,
            cumulative_icount: 117,
        });
        let v = p.decide(iseq, 1, name).pack();
        p.finish_inject_in(v).unwrap();
        v
    }
    #[test]
    fn validates_workload_bounds_and_explicit_proceed() {
        let s = script(&[(0, 0), (64, 0), (255, FAULT_ARG_MAX)]);
        for (d, v) in s.entries.into_iter().zip([0, 64, u32::MAX]) {
            assert_eq!(d.pack(), v);
            assert_eq!(FaultDecision::unpack(v), d);
        }
    }
    #[test]
    fn rejects_lossy_encoding_and_oversized_script() {
        for (kind, arg) in [(0, 1), (1, 0), (63, 0), (256, 0), (64, FAULT_ARG_MAX + 1)] {
            assert!(matches!(
                validate(&[proto::DecisionScriptEntry { kind, arg }]),
                Err(DecisionScriptError::Invalid { index: 0, .. })
            ));
        }
        assert!(matches!(
            validate(&vec![
                proto::DecisionScriptEntry::default();
                MAX_ENTRIES + 1
            ]),
            Err(DecisionScriptError::TooLong { .. })
        ));
    }
    #[test]
    fn consumes_occurrences_not_names_or_iseq() {
        let mut p = ScriptedFaultPlan::default();
        p.begin_run(script(&[(64, 0), (64, 1), (0, 0)]));
        for (seq, name, value) in [
            (90, Some("same"), 64),
            (3, Some("same"), 320),
            (500, None, 0),
        ] {
            assert_eq!(attempt(&mut p, seq, name), value);
            p.commit_inject_in().unwrap();
        }
        assert_eq!(
            p.finish_run(),
            DecisionScriptUsage {
                total: 3,
                consumed: 3,
                unused: 0
            }
        );
    }
    #[test]
    fn exhaustion_and_missing_decide_latch_first_error() {
        let mut p = ScriptedFaultPlan::default();
        p.begin_run(script(&[]));
        p.begin_inject_in(InjectInContext::default());
        p.decide(9, 2, None);
        assert!(matches!(
            p.finish_inject_in(0),
            Err(DecisionScriptError::Exhausted { .. })
        ));
        p.latch_query_invalid(InjectInContext::default());
        assert!(matches!(
            p.latched_failure(),
            Some(DecisionScriptError::Exhausted { .. })
        ));
        assert_eq!(p.usage().consumed, 0);
        p.begin_run(script(&[(64, 0)]));
        p.begin_inject_in(InjectInContext::default());
        assert!(p.finish_inject_in(0).is_err());
        assert!(p.latched_failure().is_some());
    }
    #[test]
    fn reports_unused_and_resets_between_runs() {
        let mut p = ScriptedFaultPlan::default();
        p.begin_run(script(&[(64, 0), (64, 1)]));
        attempt(&mut p, 1, None);
        p.commit_inject_in().unwrap();
        assert_eq!(
            p.finish_run(),
            DecisionScriptUsage {
                total: 2,
                consumed: 1,
                unused: 1
            }
        );
        p.begin_run(script(&[]));
        p.begin_inject_in(InjectInContext::default());
        p.decide(2, 1, None);
        assert!(p.finish_inject_in(0).is_err());
        p.abort_run();
        assert_eq!(p.usage(), DecisionScriptUsage::default());
        assert!(p.latched_failure().is_none());
    }
    #[test]
    fn staged_choice_advances_only_after_commit() {
        let mut p = ScriptedFaultPlan::default();
        p.begin_run(script(&[(64, 0)]));
        attempt(&mut p, 1, None);
        assert_eq!(p.usage().consumed, 0);
        // Trace/append failure: no commit and no accepted choice.
        p.latch_query_invalid(InjectInContext::default());
        let first = p.latched_failure().unwrap();
        assert_eq!(p.commit_inject_in(), Err(first.clone()));
        assert_eq!(p.latched_failure(), Some(first));
        assert_eq!(p.finish_run().consumed, 0);
        p.begin_run(script(&[(0, 0)]));
        attempt(&mut p, 1, None);
        assert_eq!(p.usage().consumed, 0);
        p.commit_inject_in().unwrap();
        assert_eq!(p.finish_run().consumed, 1);
        // Invalid commit order never reports success or advances the cursor.
        for stage in 0..3 {
            p.begin_run(script(&[(64, 0)]));
            if stage > 0 {
                p.begin_inject_in(InjectInContext::default());
            }
            if stage > 1 {
                p.decide(1, 1, None);
            }
            assert!(p.commit_inject_in().is_err());
            assert_eq!(p.usage().consumed, 0);
        }
        p.begin_run(script(&[(64, 0)]));
        attempt(&mut p, 1, None);
        p.commit_inject_in().unwrap();
        assert!(p.commit_inject_in().is_err());
        assert_eq!(p.usage().consumed, 1);
        p.begin_run(script(&[(64, 0)]));
        let position = InjectInContext {
            segment_icount: 7,
            cumulative_icount: 107,
        };
        p.begin_inject_in(position);
        p.decide(9, 2, Some("point"));
        p.begin_inject_in(InjectInContext {
            segment_icount: 8,
            cumulative_icount: 108,
        });
        let Some(DecisionScriptError::QueryInvalid { context, .. }) = p.latched_failure() else {
            panic!("duplicate begin must fault the unfinished attempt");
        };
        assert_eq!(context.position, position);
        assert_eq!(context.iseq, Some(9));
    }
    #[test]
    fn duplicate_decide_preserves_accepted_count() {
        let mut p = ScriptedFaultPlan::default();
        p.begin_run(script(&[(64, 0), (64, 1)]));
        attempt(&mut p, 1, None);
        p.commit_inject_in().unwrap();
        p.begin_inject_in(InjectInContext::default());
        p.decide(2, 1, None);
        for _ in 0..300 {
            p.decide(2, 1, None);
        }
        assert!(p.finish_inject_in(320).is_err());
        assert!(p.commit_inject_in().is_err());
        assert_eq!(p.usage().consumed, 1);
    }
    #[test]
    fn finish_errors_are_sticky_and_first_wins() {
        for variant in 0..3 {
            let mut p = ScriptedFaultPlan::default();
            p.begin_run(script(&[(64, 0)]));
            p.begin_inject_in(InjectInContext::default());
            if variant > 0 {
                p.decide(1, 2, None);
            }
            if variant == 2 {
                p.decide(1, 2, None);
            }
            let e = p.finish_inject_in(123).unwrap_err();
            assert_eq!(p.finish_inject_in(64), Err(e.clone()));
            p.latch_query_invalid(InjectInContext::default());
            assert_eq!(p.latched_failure(), Some(e.clone()));
            assert_eq!(p.commit_inject_in(), Err(e.clone()));
            assert_eq!(p.usage().consumed, 0);
            assert_eq!(p.latched_failure(), Some(e));
        }
    }
    #[test]
    fn decision_error_status_table_roundtrips() {
        let ctx = QueryContext {
            position: InjectInContext {
                segment_icount: 7,
                cumulative_icount: 107,
            },
            iseq: Some(9),
            name_id: Some(2),
            point_name: "choice".into(),
        };
        let rows = [
            (
                DecisionScriptError::Invalid { index: 0, total: 1 },
                tonic::Code::InvalidArgument,
                "DECISION_SCRIPT_INVALID",
                3,
                Some(0),
                1,
                0,
            ),
            (
                DecisionScriptError::TooLong { total: 65537 },
                tonic::Code::InvalidArgument,
                "DECISION_SCRIPT_INVALID",
                5,
                None,
                65537,
                0,
            ),
            (
                DecisionScriptError::no_detchannel(3),
                tonic::Code::FailedPrecondition,
                "DECISION_SCRIPT_NO_DETCHANNEL",
                4,
                None,
                3,
                0,
            ),
            (
                DecisionScriptError::Exhausted {
                    context: ctx.clone(),
                    total: 3,
                    consumed: 3,
                },
                tonic::Code::FailedPrecondition,
                "DECISION_SCRIPT_EXHAUSTED",
                1,
                Some(3),
                3,
                3,
            ),
            (
                DecisionScriptError::QueryInvalid {
                    context: ctx,
                    total: 3,
                    consumed: 0,
                },
                tonic::Code::FailedPrecondition,
                "DECISION_QUERY_INVALID",
                2,
                Some(0),
                3,
                0,
            ),
        ];
        for (e, grpc, code, reason, index, total, consumed) in rows {
            let s = error_to_status(e, 4);
            assert_eq!(s.code(), grpc);
            let d = proto::ErrorDetail::decode(s.details()).unwrap();
            assert_eq!(d.slot_id, 4);
            assert_eq!(d.code, code);
            let f = d.decision_script_failure.unwrap();
            assert_eq!(
                (f.reason, f.entry_index, f.total, f.consumed),
                (reason, index, total, consumed)
            );
            if reason <= 2 {
                assert_eq!(
                    (d.icount, f.segment_icount, f.iseq, f.name_id),
                    (107, 7, Some(9), Some(2))
                );
                assert_eq!(f.point_name, "choice");
            } else {
                assert_eq!(
                    (d.icount, f.segment_icount, f.iseq, f.name_id),
                    (0, 0, None, None)
                );
            }
        }
    }
    #[test]
    fn scripted_decision_tree_model_golden_vectors() {
        let goldens = [
            [
                0xcbf29ce484222325,
                0xf5bb428f0b081fc4,
                0xfb9523704c1f5406,
                0x9ef0763f6d39b1f3,
                0x9e7b26f504440b2f,
                0x70f228ed3c283994,
                0x4a672889a38f45ae,
                0xb1fcf357ff4dc787,
                0x5b448a795c2972af,
            ],
            [
                0xcbf29ce484222325,
                0xf5bb428f0b081fc4,
                0xfb9523704c1f5406,
                0x9ef0763f6d39b1f3,
                0x9e7b26f504440b2f,
                0x0c7a200d1bb93380,
                0x3e53440445e04de4,
                0xc6b279c301765d71,
                0xede6d494287538d6,
            ],
        ];
        for (b, golden) in goldens.iter().enumerate() {
            let (mut node, mut hash) = (0u32, golden[0]);
            for i in 0..8 {
                let branch = u32::from(b == 1 && i == 4);
                node = node * 2 + 1 + branch;
                for value in [i as u32, 64 | (branch << 8), node] {
                    for byte in value.to_le_bytes() {
                        hash = (hash ^ u64::from(byte)).wrapping_mul(1099511628211);
                    }
                }
                assert_eq!(hash, golden[i + 1]);
            }
            assert_eq!(node, [255, 263][b]);
        }
        assert_eq!(&goldens[0][..5], &goldens[1][..5]);
    }
}
