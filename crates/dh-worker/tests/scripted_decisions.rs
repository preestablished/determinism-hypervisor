#![cfg(target_arch = "x86_64")]
//! Plain Linux acceptance for finite decisions. Every live prerequisite fails closed.
mod common;
use common::ScriptedLinuxReady as Rig;
use dh_inputlog::reader::{LogReader, RecordBody};
use dh_proto::v1 as proto;
use dh_proto::v1::hypervisor_worker_server::HypervisorWorker;
use prost::Message;
use serde_json::{json, Value};
use tokio_stream::StreamExt;
use tonic::Request;

fn script(b: bool) -> Vec<proto::DecisionScriptEntry> {
    (0..8)
        .map(|i| proto::DecisionScriptEntry {
            kind: 64,
            arg: u32::from(b && i == 4),
        })
        .collect()
}
fn model(entries: &[proto::DecisionScriptEntry]) -> Vec<u8> {
    let mut bytes = vec![0; 132];
    bytes[..8].copy_from_slice(&[1, 0, 0, 0, 8, 0, 0, 0]);
    let mut digest = 0xcbf29ce484222325u64;
    bytes[60..68].copy_from_slice(&digest.to_le_bytes());
    let mut node = 0u32;
    for (i, e) in entries.iter().enumerate() {
        let packed = e.kind | (e.arg << 8);
        let branch = e.arg;
        assert!(branch <= 1);
        node = node * 2 + 1 + branch;
        for v in [i as u32, packed, node] {
            for b in v.to_le_bytes() {
                digest = (digest ^ u64::from(b)).wrapping_mul(1099511628211);
            }
        }
        bytes[16 + i * 4..20 + i * 4].copy_from_slice(&packed.to_le_bytes());
        bytes[48 + i] = branch as u8;
        bytes[56..60].copy_from_slice(&node.to_le_bytes());
        bytes[68 + i * 8..76 + i * 8].copy_from_slice(&digest.to_le_bytes());
        bytes[8..12].copy_from_slice(&((i + 1) as u32).to_le_bytes());
    }
    if entries.len() == 8 {
        bytes[12] = 1;
    }
    bytes
}
async fn restore(r: &Rig, snapshot: proto::SnapshotRef) -> proto::Lease {
    r.svc
        .restore_snapshot(Request::new(proto::RestoreSnapshotRequest {
            snapshot: Some(snapshot),
            entropy_seed: vec![],
            baseline: None,
        }))
        .await
        .unwrap()
        .into_inner()
        .lease
        .unwrap()
}
async fn destroy(r: &Rig, lease: proto::Lease) {
    r.svc
        .destroy_vm(Request::new(proto::DestroyVmRequest { lease: Some(lease) }))
        .await
        .unwrap();
}
async fn start(r: &Rig, lease: &proto::Lease) {
    r.svc
        .inject_inputs(Request::new(proto::InjectInputsRequest {
            lease: Some(lease.clone()),
            events: vec![proto::ScheduledEvent {
                at: Some(proto::scheduled_event::At::AtIcount(1)),
                event: Some(proto::scheduled_event::Event::PadSet(proto::PadSet {
                    port: 0,
                    buttons: 1,
                })),
            }],
        }))
        .await
        .unwrap();
}
fn request(
    lease: &proto::Lease,
    entries: Vec<proto::DecisionScriptEntry>,
    frames: u32,
) -> proto::RunRequest {
    proto::RunRequest {
        lease: Some(lease.clone()),
        until: Some(proto::run_request::Until::FrameBudget(frames)),
        hard_icount_cap: 2_000_000_000,
        decision_script: entries,
        capture: Some(proto::CaptureSpec {
            ranges: vec![proto::ExtractRange {
                region: "decision-tree.path".into(),
                layout_version: 1,
                offset: 0,
                len: 132,
            }],
            framebuffer: false,
        }),
    }
}
async fn region(r: &Rig, lease: &proto::Lease) -> Vec<u8> {
    let result = r
        .svc
        .read_guest_memory(Request::new(proto::ReadGuestMemoryRequest {
            lease: Some(lease.clone()),
            ranges: vec![],
            region_ranges: vec![proto::RegionRange {
                region: "decision-tree.path".into(),
                layout_version: 1,
                offset: 0,
                len: 132,
            }],
        }))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(result.chunks.len(), 1);
    result.chunks[0].clone()
}
async fn run(
    r: &Rig,
    lease: &proto::Lease,
    entries: Vec<proto::DecisionScriptEntry>,
    frames: u32,
) -> proto::RunResponse {
    let total = entries.len() as u32;
    let run = r
        .svc
        .run(Request::new(request(lease, entries, frames)))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(run.reason, i32::from(proto::StopReason::BudgetReached));
    assert_eq!(run.frames_elapsed, u64::from(frames));
    assert_eq!(
        run.decision_script_usage,
        Some(proto::DecisionScriptUsage {
            total,
            consumed: frames,
            unused: total - frames
        })
    );
    assert_eq!(region(r, lease).await, run.feature_bytes);
    run
}
async fn seal(
    r: &Rig,
    lease: &proto::Lease,
    run: &proto::RunResponse,
) -> proto::TakeSnapshotResponse {
    let snapshot = r
        .svc
        .take_snapshot(Request::new(proto::TakeSnapshotRequest {
            lease: Some(lease.clone()),
            seal_input_log: Some(true),
            capture: None,
        }))
        .await
        .unwrap()
        .into_inner();
    assert_eq!(run.state_hash, snapshot.state_hash);
    snapshot
}
async fn events(r: &Rig, lease: &proto::Lease) -> Vec<proto::GuestEvent> {
    let mut stream = r
        .svc
        .stream_guest_events(Request::new(proto::StreamGuestEventsRequest {
            lease: Some(lease.clone()),
            ..Default::default()
        }))
        .await
        .unwrap()
        .into_inner();
    let mut result = Vec::new();
    while let Some(event) = stream.next().await {
        result.push(event.unwrap());
    }
    result
}
fn query_names(events: &[proto::GuestEvent]) -> Vec<String> {
    let mut names = std::collections::BTreeMap::new();
    let mut queries = Vec::new();
    for e in events {
        if e.stream == detguest_wire::record::EventKind::NameIntern as u32 {
            assert!(e.payload.len() >= 8);
            let id = u32::from_le_bytes(e.payload[..4].try_into().unwrap());
            let len = u16::from_le_bytes(e.payload[4..6].try_into().unwrap()) as usize;
            names.insert(
                id,
                String::from_utf8(e.payload[8..8 + len].to_vec()).unwrap(),
            );
        }
        if e.stream == detguest_wire::record::EventKind::InjectQuery as u32 {
            assert!(e.payload.len() >= 8);
            let id = u32::from_le_bytes(e.payload[4..8].try_into().unwrap());
            queries.push(names.get(&id).expect("resolved query name").clone());
        }
    }
    queries
}
fn answers(bytes: &[u8]) -> Vec<(u32, u64, u64, u32)> {
    LogReader::parse(bytes)
        .unwrap()
        .canonical()
        .filter_map(|rec| match rec.body() {
            RecordBody::DevEvent {
                device_id,
                event_type,
                data,
            } if device_id == dh_devices::detchannel::DEVICE_ID_DETCHANNEL
                && event_type == dh_inputlog::dhilog::EVENT_PIO_ANSWER
                && data[..2] == detguest_wire::ports::PORT_INJECT.to_le_bytes() =>
            {
                Some((
                    rec.seq(),
                    rec.icount(),
                    rec.boundary_rip(),
                    u32::from_le_bytes(data[4..8].try_into().unwrap()),
                ))
            }
            _ => None,
        })
        .collect()
}
fn pad_count(bytes: &[u8]) -> usize {
    LogReader::parse(bytes)
        .unwrap()
        .canonical()
        .filter(|r| matches!(r.body(), RecordBody::PadSet { .. }))
        .count()
}
struct Recording {
    run: proto::RunResponse,
    snapshot: proto::TakeSnapshotResponse,
    log: Vec<u8>,
    names: Vec<String>,
}
async fn record(r: &Rig, entries: Vec<proto::DecisionScriptEntry>) -> Recording {
    let lease = restore(r, r.root.snapshot.clone().unwrap()).await;
    start(r, &lease).await;
    let run = run(r, &lease, entries.clone(), 8).await;
    assert_eq!(run.feature_bytes, model(&entries));
    let names = query_names(&events(r, &lease).await);
    assert_eq!(
        names,
        (0..8)
            .map(|i| format!("decision-tree.step.{i}"))
            .collect::<Vec<_>>()
    );
    let snapshot = seal(r, &lease, &run).await;
    let log =
        tokio::task::block_in_place(|| common::input_log_payload(&r.store, &snapshot.input_log_id))
            .unwrap();
    let reader = LogReader::parse(&log).unwrap();
    assert_eq!(run.icount - r.root.icount, reader.header().end_icount);
    assert_eq!(pad_count(&log), 1);
    let pad = reader
        .canonical()
        .find(|r| matches!(r.body(), RecordBody::PadSet { .. }))
        .unwrap();
    assert_eq!(pad.icount(), 1);
    assert!(
        answers(&log).iter().all(|answer| answer.2 == 0),
        "canonical INJECT RIP policy"
    );
    assert_eq!(
        answers(&log).iter().map(|r| r.3).collect::<Vec<_>>(),
        entries
            .iter()
            .map(|e| e.kind | (e.arg << 8))
            .collect::<Vec<_>>()
    );
    destroy(r, lease).await;
    Recording {
        run,
        snapshot,
        log,
        names,
    }
}
async fn verify_segment(
    r: &Rig,
    base: proto::SnapshotRef,
    log_id: Vec<u8>,
    expected_hash: &Option<proto::StateHash>,
) -> proto::VerifyDone {
    let log = tokio::task::block_in_place(|| common::input_log_payload(&r.store, &log_id)).unwrap();
    let done = common::verify_replay_done(&r.svc, base, log_id)
        .await
        .unwrap();
    assert_eq!(&done.end_state_hash, expected_hash);
    assert_eq!(
        done.total_icount,
        LogReader::parse(&log).unwrap().header().end_icount
    );
    done
}
async fn verify(r: &Rig, base: proto::SnapshotRef, recording: &Recording) -> proto::VerifyDone {
    verify_segment(
        r,
        base,
        recording.snapshot.input_log_id.clone(),
        &recording.run.state_hash,
    )
    .await
}
fn setup() -> Option<(Rig, tokio::runtime::Runtime)> {
    common::scripted_linux_ready_snapshot()
        .unwrap()
        .map(|r| (r, tokio::runtime::Runtime::new().unwrap()))
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_two_scripts_diverge() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        let a = record(&r, script(false)).await;
        let b = record(&r, script(true)).await;
        assert_ne!(a.run.state_hash, b.run.state_hash);
        assert_ne!(a.run.feature_bytes, b.run.feature_bytes);
    });
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_same_branch_repeats() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        for b in [false, true] {
            let first = record(&r, script(b)).await;
            let second = record(&r, script(b)).await;
            assert_eq!(first.run.state_hash, second.run.state_hash);
            assert_eq!(first.run.feature_bytes, second.run.feature_bytes);
            assert_eq!(canonical(&first.log, None), canonical(&second.log, None));
        }
    });
}
fn canonical(bytes: &[u8], cutoff: Option<u32>) -> Vec<(u8, u8, u32, u64, u64, Vec<u8>)> {
    LogReader::parse(bytes)
        .unwrap()
        .canonical()
        .filter(|r| cutoff.is_none_or(|seq| r.seq() < seq))
        .map(|r| {
            (
                r.kind(),
                r.rflags(),
                r.seq(),
                r.icount(),
                r.boundary_rip(),
                r.payload().to_vec(),
            )
        })
        .collect()
}
fn exhausted(status: tonic::Status, index: u32, total: u32) {
    assert_eq!(status.code(), tonic::Code::FailedPrecondition);
    let d = proto::ErrorDetail::decode(status.details()).unwrap();
    assert_eq!(d.code, "DECISION_SCRIPT_EXHAUSTED");
    let f = d.decision_script_failure.unwrap();
    assert_eq!(
        (f.reason, f.entry_index, f.total, f.consumed),
        (1, Some(index), total, index)
    );
    assert!(f.iseq.is_some());
    assert!(d.icount > 0 && f.segment_icount > 0);
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_exhausted_fails_typed() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        for n in [3, 0] {
            let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
            start(&r, &lease).await;
            exhausted(
                r.svc
                    .run(Request::new(request(
                        &lease,
                        script(false)[..n].to_vec(),
                        8,
                    )))
                    .await
                    .unwrap_err(),
                n as u32,
                n as u32,
            );
            let before_retry = r.svc.slot_manager().slot_info(lease.slot_id).unwrap();
            assert_eq!(before_retry.state, dh_vmm::SlotState::Faulted);
            let retry = r
                .svc
                .run(Request::new(request(&lease, script(false), 1)))
                .await
                .unwrap_err();
            assert_eq!(retry.code(), tonic::Code::FailedPrecondition);
            let detail = proto::ErrorDetail::decode(retry.details()).unwrap();
            assert_eq!(detail.code, "slot_state");
            assert!(detail.decision_script_failure.is_none());
            let after_retry = r.svc.slot_manager().slot_info(lease.slot_id).unwrap();
            assert_eq!(after_retry.state, dh_vmm::SlotState::Faulted);
            assert_eq!(
                after_retry.icount, before_retry.icount,
                "faulted lifecycle rejection must precede another script query"
            );
            assert_eq!(
                r.svc
                    .take_snapshot(Request::new(proto::TakeSnapshotRequest {
                        lease: Some(lease.clone()),
                        ..Default::default()
                    }))
                    .await
                    .unwrap_err()
                    .code(),
                tonic::Code::FailedPrecondition
            );
            assert_eq!(
                r.svc
                    .read_guest_memory(Request::new(proto::ReadGuestMemoryRequest {
                        lease: Some(lease.clone()),
                        ..Default::default()
                    }))
                    .await
                    .unwrap_err()
                    .code(),
                tonic::Code::FailedPrecondition
            );
            destroy(&r, lease).await;
            let _ = record(&r, script(false)).await;
        }
    });
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_unused_and_reset() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        start(&r, &lease).await;
        let _ = run(&r, &lease, script(false), 3).await;
        exhausted(
            r.svc
                .run(Request::new(request(&lease, vec![], 1)))
                .await
                .unwrap_err(),
            0,
            0,
        );
        destroy(&r, lease).await;
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        start(&r, &lease).await;
        let first = run(&r, &lease, script(false), 3).await;
        let split = seal(&r, &lease, &first).await;
        let firstlog = tokio::task::block_in_place(|| {
            common::input_log_payload(&r.store, &split.input_log_id)
        })
        .unwrap();
        assert_eq!(pad_count(&firstlog), 1);
        let done = verify_segment(
            &r,
            r.root.snapshot.clone().unwrap(),
            split.input_log_id.clone(),
            &first.state_hash,
        )
        .await;
        assert_eq!(done.end_state_hash, first.state_hash);
        let second = run(&r, &lease, script(true)[3..].to_vec(), 5).await;
        assert_eq!(second.feature_bytes, model(&script(true)));
        let final_snapshot = seal(&r, &lease, &second).await;
        let secondlog = tokio::task::block_in_place(|| {
            common::input_log_payload(&r.store, &final_snapshot.input_log_id)
        })
        .unwrap();
        assert_eq!(pad_count(&secondlog), 0);
        let done = verify_segment(
            &r,
            split.snapshot.unwrap(),
            final_snapshot.input_log_id,
            &second.state_hash,
        )
        .await;
        assert_eq!(done.end_state_hash, second.state_hash);
        assert_eq!(
            done.total_icount,
            LogReader::parse(&secondlog).unwrap().header().end_icount
        );
        destroy(&r, lease).await;
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        start(&r, &lease).await;
        let mut nine = script(false);
        nine.push(proto::DecisionScriptEntry { kind: 64, arg: 1 });
        let response = run(&r, &lease, nine, 8).await;
        assert_eq!(response.feature_bytes, model(&script(false)));
        assert_eq!(response.decision_script_usage.unwrap().unused, 1);
        destroy(&r, lease).await;
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        // A short post-Ready landing can fall inside a guest debug-trap
        // suppression window. Use the established Linux post-Ready budget
        // to reach the quiet pad-poll loop before the exact landing.
        const QUIET_BUDGET: u64 = 1_000_000;
        let response = r
            .svc
            .run(Request::new(proto::RunRequest {
                lease: Some(lease.clone()),
                until: Some(proto::run_request::Until::IcountBudget(QUIET_BUDGET)),
                hard_icount_cap: 2_000_000_000,
                decision_script: script(false),
                ..Default::default()
            }))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(response.reason, i32::from(proto::StopReason::BudgetReached));
        assert_eq!(response.icount - r.root.icount, QUIET_BUDGET);
        assert_eq!(response.frames_elapsed, 0);
        assert_eq!(
            response.decision_script_usage,
            Some(proto::DecisionScriptUsage {
                total: 8,
                consumed: 0,
                unused: 8,
            })
        );
        assert_eq!(region(&r, &lease).await, model(&[]));
        assert!(query_names(&events(&r, &lease).await).is_empty());
        // A fresh restore starts empty; the preceding Run proves zero-query usage.
        destroy(&r, lease).await;
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        start(&r, &lease).await;
        exhausted(
            r.svc
                .run(Request::new(request(&lease, vec![], 8)))
                .await
                .unwrap_err(),
            0,
            0,
        );
        destroy(&r, lease).await;
    });
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_shared_prefix_before_k() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        let a = record(&r, script(false)).await;
        let b = record(&r, script(true)).await;
        let ca = answers(&a.log)[4].0;
        let cb = answers(&b.log)[4].0;
        assert_eq!(ca, cb);
        assert_eq!(canonical(&a.log, Some(ca)), canonical(&b.log, Some(cb)));
        let epochs = |bytes: &[u8], cut| {
            LogReader::parse(bytes)
                .unwrap()
                .aux()
                .filter(|r| r.seq() < cut && matches!(r.body(), RecordBody::EpochHash { .. }))
                .map(|r| (r.seq(), r.icount(), r.boundary_rip(), r.payload().to_vec()))
                .collect::<Vec<_>>()
        };
        assert_eq!(epochs(&a.log, ca), epochs(&b.log, cb));
        let mut prefixes = Vec::new();
        let mut finals = Vec::new();
        for changed in [false, true] {
            let entries = script(changed);
            let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
            start(&r, &lease).await;
            let first = run(&r, &lease, entries.clone(), 4).await;
            assert_eq!(first.feature_bytes, model(&entries[..4]));
            let split = seal(&r, &lease, &first).await;
            let done = verify_segment(
                &r,
                r.root.snapshot.clone().unwrap(),
                split.input_log_id,
                &first.state_hash,
            )
            .await;
            assert_eq!(done.end_state_hash, first.state_hash);
            prefixes.push((first.state_hash, first.feature_bytes));
            let second = run(&r, &lease, entries[4..].to_vec(), 4).await;
            assert_eq!(second.feature_bytes, model(&entries));
            let sealed = seal(&r, &lease, &second).await;
            let log = tokio::task::block_in_place(|| {
                common::input_log_payload(&r.store, &sealed.input_log_id)
            })
            .unwrap();
            assert_eq!(pad_count(&log), 0);
            let done = verify_segment(
                &r,
                split.snapshot.unwrap(),
                sealed.input_log_id,
                &second.state_hash,
            )
            .await;
            assert_eq!(done.end_state_hash, second.state_hash);
            finals.push((second.state_hash, second.feature_bytes));
            destroy(&r, lease).await;
        }
        assert_eq!(prefixes[0], prefixes[1]);
        assert_ne!(finals[0].0, finals[1].0);
        assert_ne!(finals[0].1, finals[1].1);
    });
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_fork_starts_empty() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        start(&r, &lease).await;
        let response = run(&r, &lease, script(false), 3).await;
        let split = seal(&r, &lease, &response).await;
        let done = verify_segment(
            &r,
            r.root.snapshot.clone().unwrap(),
            split.input_log_id,
            &response.state_hash,
        )
        .await;
        assert_eq!(done.end_state_hash, response.state_hash);
        destroy(&r, lease).await;
        let parent = restore(&r, split.snapshot.unwrap()).await;
        let mut children = r
            .svc
            .fork(Request::new(proto::ForkRequest {
                parent: Some(parent.clone()),
                count: 1,
                entropy_seeds: vec![],
            }))
            .await
            .unwrap()
            .into_inner()
            .children;
        let child = children.remove(0);
        let result = r.svc.run(Request::new(request(&child, vec![], 1))).await;
        let child_state = r.svc.slot_manager().slot_info(child.slot_id).unwrap().state;
        let parent_state = r
            .svc
            .slot_manager()
            .slot_info(parent.slot_id)
            .unwrap()
            .state;
        // Destroy the child before the frozen parent even if the expected fault is absent.
        destroy(&r, child).await;
        destroy(&r, parent).await;
        assert_eq!(child_state, dh_vmm::SlotState::Faulted);
        assert_eq!(parent_state, dh_vmm::SlotState::Frozen);
        exhausted(result.unwrap_err(), 0, 0);
    });
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_frame_capture_error_before_first_frame() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        let lease = restore(&r, r.root.snapshot.clone().unwrap()).await;
        start(&r, &lease).await;
        let mut stream = r
            .svc
            .run_with_frame_capture(Request::new(proto::RunWithFrameCaptureRequest {
                lease: Some(lease.clone()),
                until: Some(proto::run_with_frame_capture_request::Until::IcountBudget(
                    2_000_000_000,
                )),
                ..Default::default()
            }))
            .await
            .unwrap()
            .into_inner();
        let mut errors = 0;
        while let Some(event) = stream.next().await {
            match event {
                Err(status) => {
                    exhausted(status, 0, 0);
                    errors += 1;
                }
                Ok(_) => panic!("frame or Done before first rejected answer"),
            }
        }
        assert_eq!(errors, 1);
        assert_eq!(
            r.svc.slot_manager().slot_info(lease.slot_id).unwrap().state,
            dh_vmm::SlotState::Faulted
        );
        let retry = r
            .svc
            .run(Request::new(request(&lease, script(false), 1)))
            .await
            .unwrap_err();
        assert_eq!(retry.code(), tonic::Code::FailedPrecondition);
        destroy(&r, lease).await;
    });
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn atomic_json(name: &str, value: &Value) -> std::io::Result<()> {
    let dir = common::scripted_workspace_path("target/scripted-decisions-evidence");
    std::fs::create_dir_all(&dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(&dir)?;
    serde_json::to_writer_pretty(temp.as_file_mut(), value)?;
    temp.persist(dir.join(name)).map_err(|error| error.error)?;
    Ok(())
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_dhilog_replays_20x() {
    // Preserve sanitized failure evidence even when setup or an assertion panics.
    let result =
        std::panic::catch_unwind(|| {
            let dir = common::scripted_workspace_path("target/scripted-decisions-evidence");
            for name in ["evidence.json", "failure.json", "fixture.json"] {
                match std::fs::remove_file(dir.join(name)) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(_) => panic!("could not reset scripted replay evidence"),
                }
            }
            let Some((r, rt)) = setup() else {
                return;
            };
            atomic_json("fixture.json", &r.metadata).unwrap();
            rt.block_on(async {
                let mut recordings = Vec::new();
                let mut scripts = serde_json::Map::new();
                for (id, entries) in [("A", script(false)), ("B", script(true))] {
                    scripts.insert(
                        id.into(),
                        json!(entries
                            .iter()
                            .map(|e| json!({"kind": e.kind, "arg": e.arg}))
                            .collect::<Vec<_>>()),
                    );
                    let recording = record(&r, entries).await;
                    let mut replays = Vec::new();
                    for ordinal in 1..=20 {
                        eprintln!("scripted replay {id} {ordinal}/20");
                        let done = verify(&r, r.root.snapshot.clone().unwrap(), &recording).await;
                        replays.push(json!({
                            "ordinal": ordinal,
                            "observed_hash": hex(&done.end_state_hash.unwrap().hash),
                            "verify_done_end_icount": done.total_icount,
                            "divergence": null
                        }));
                    }
                    recordings.push(json!({
                        "script_id": id,
                        "log_id": hex(&recording.snapshot.input_log_id),
                        "recording_hash": hex(&recording.run.state_hash.unwrap().hash),
                        "end_icount": LogReader::parse(&recording.log).unwrap().header().end_icount,
                        "query_names": recording.names,
                        "inject_tuple_equality": "engine_enforced",
                        "replays": replays
                    }));
                }
                atomic_json("evidence.json", &json!({
                "schema_version": 1,
                "sdk_revision": r.metadata["sdk_revision"],
                "artifacts": r.metadata["artifacts"],
                "root_snapshot_id": hex(&r.root.snapshot.as_ref().unwrap().hash),
                "scripts": scripts,
                "reserved_cores": r.cores,
                "capabilities": {"kvm_rw": true, "dirty_ring": true, "retired_counter": true},
                "recordings": recordings
            })).unwrap();
            });
            // Keep the runtime-owning fixture outside the async capture and teardown.
            drop(r);
        });
    if let Err(error) = result {
        if atomic_json(
            "failure.json",
            &json!({"schema_version":1,"gate":"linux_scripted_decisions_dhilog_replays_20x","result":"failed"}),
        ).is_err() {
            eprintln!("could not write sanitized scripted replay failure evidence");
        }
        std::panic::resume_unwind(error);
    }
}
fn wrong_end(bytes: &[u8]) -> Vec<u8> {
    use dh_inputlog::dhilog::{LogWriter, SealParams, SegmentHeader};
    let log = LogReader::parse(bytes).unwrap();
    let h = log.header();
    let mut writer = LogWriter::new(SegmentHeader {
        base_snapshot_id: h.base_snapshot_id,
        entropy_seed: h.entropy_seed,
        machine_config_hash: h.machine_config_hash,
        clock_num: h.clock_num,
        clock_den: h.clock_den,
        encoder_fingerprint: h.encoder_fingerprint,
    });
    for rec in log.records() {
        let (i, r) = (rec.icount(), rec.boundary_rip());
        match rec.body() {
            RecordBody::PadSet {
                port,
                buttons,
                frame_hint,
            } => writer.pad_set(i, r, port, buttons, frame_hint),
            RecordBody::DevEvent {
                device_id,
                event_type,
                data,
            } => writer.dev_event(i, r, device_id, event_type, data),
            RecordBody::NetRx { frame } => writer.net_rx(i, r, frame),
            RecordBody::Entropy { len, digest8 } => writer.entropy(i, r, len, digest8),
            RecordBody::TimerFire {
                vector,
                armed_deadline_vns,
                delivered_icount,
            } => writer.timer_fire(i, r, vector, armed_deadline_vns, delivered_icount),
            RecordBody::EpochHash {
                epoch_index,
                chain_value,
            } => writer.epoch_hash(i, r, epoch_index, chain_value),
            RecordBody::SdkEvent {
                stream,
                len,
                digest8,
            } => writer.sdk_event(i, r, stream, len, digest8),
            RecordBody::NetTx { len, digest8 } => writer.net_tx(i, r, len, digest8),
            RecordBody::FrameMark { frame_index } => writer.frame_mark(i, r, frame_index),
            RecordBody::BisectionCheckpoint {
                max_covered_gap,
                checkpoint_snapshot_ref,
                checkpoint_vns,
                ..
            } => writer.bisection_checkpoint(
                i,
                r,
                max_covered_gap,
                checkpoint_snapshot_ref,
                checkpoint_vns,
            ),
            RecordBody::End { .. } => continue,
            RecordBody::Unknown { .. } => panic!("unexpected unknown fixture record"),
        }
        .unwrap();
    }
    let mut hash = h.end_state_hash;
    hash[0] ^= 1;
    let altered = writer
        .seal(SealParams {
            end_snapshot_id: h.end_snapshot_id,
            end_icount: h.end_icount,
            end_vns: h.end_vns,
            end_state_hash: hash,
            stop_reason: log.end().0,
        })
        .unwrap();
    let changed = LogReader::parse(&altered).unwrap();
    let original = log
        .records()
        .filter(|r| !matches!(r.body(), RecordBody::End { .. }))
        .collect::<Vec<_>>();
    let reencoded = changed
        .records()
        .filter(|r| !matches!(r.body(), RecordBody::End { .. }))
        .collect::<Vec<_>>();
    assert_eq!(original, reencoded);
    altered
}
#[test]
#[ignore = "requires pinned plain Linux fixture and Intel KVM"]
fn linux_scripted_decisions_resealed_wrong_end_diverges() {
    let Some((r, rt)) = setup() else {
        return;
    };
    rt.block_on(async {
        let recording = record(&r, script(false)).await;
        let altered = wrong_end(&recording.log);
        let container = snapstore_manifest::input_log::InputLogContainer::encode(1, &altered);
        let (id, _) =
            tokio::task::block_in_place(|| r.store.put_input_log(container).map_err(Box::new))
                .unwrap();
        let mut stream = r
            .svc
            .verify_replay(Request::new(proto::VerifyReplayRequest {
                base: r.root.snapshot.clone(),
                log: Some(proto::verify_replay_request::Log::InputLogId(
                    id.as_bytes().to_vec(),
                )),
                bisect_on_divergence: Some(false),
            }))
            .await
            .unwrap()
            .into_inner();
        let mut diverged = false;
        while let Some(progress) = stream.next().await {
            match progress.unwrap().msg {
                Some(proto::verify_replay_progress::Msg::Divergence(d)) => {
                    assert!(
                        d.suspected_cause.contains("end_state_hash"),
                        "wrong-END must fail the live end hash check"
                    );
                    diverged = true;
                }
                Some(proto::verify_replay_progress::Msg::Done(_)) => {
                    panic!("wrong END produced Done")
                }
                _ => {}
            }
        }
        assert!(diverged);
    });
}
