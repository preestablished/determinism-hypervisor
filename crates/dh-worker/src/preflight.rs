//! `dh-workerd --preflight` (IMPLEMENTATION-PLAN M0): assert the ARCH §7.4
//! host configuration AND the §2.1 KVM capability table before the service
//! takes slots. Fails loudly on a stock kernel config or any missing
//! capability — a worker on a drifted host records unreplayable logs.
//!
//! The §7.4 checks mirror `docs/ops/apply-host-config.sh --verify`
//! (shell, ops-facing); this is the in-process, service-facing authority.
//! Check logic is unit-testable host-side: every check parses an input
//! string and is exercised against good/bad fixtures; only the collectors
//! touch /sys //proc, and the full run is hardware-gated.

use std::fmt;
use std::fs;
use std::path::Path;

use crate::m9_epoch;

/// The slot cores the §7.4 config pins (single source for the service; the
/// ops script's SLOT_CORES is the shell-side mirror of the same decision).
pub const SLOT_CORES: &str = "2-5";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    pub name: &'static str,
    pub ok: bool,
    pub got: String,
    pub want: String,
}

impl fmt::Display for CheckResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {:<28} got [{}] want [{}]",
            if self.ok { "ok  " } else { "FAIL" },
            self.name,
            self.got,
            self.want
        )
    }
}

fn check(name: &'static str, got: impl Into<String>, want: impl Into<String>) -> CheckResult {
    let got = got.into();
    let want = want.into();
    CheckResult {
        name,
        ok: got == want,
        got,
        want,
    }
}

fn read_trim(path: &str) -> String {
    fs::read_to_string(path)
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|e| format!("<unreadable: {e}>"))
}

/// THP mode must be madvise or never (§7.4 item 5).
pub fn check_thp(enabled_line: &str) -> CheckResult {
    let mode = enabled_line
        .split_whitespace()
        .find(|t| t.starts_with('['))
        .unwrap_or("<none>");
    CheckResult {
        name: "thp.mode",
        ok: mode == "[madvise]" || mode == "[never]",
        got: mode.to_string(),
        want: "[madvise] or [never]".to_string(),
    }
}

/// No IRQ's effective affinity may include a slot core (§7.4 item 1b;
/// single-digit CPU ids guaranteed by the 6-CPU host class).
pub fn check_irq_affinity(lists: &[(String, String)]) -> CheckResult {
    let bad: Vec<String> = lists
        .iter()
        .filter(|(_, v)| v.chars().any(|c| ('2'..='5').contains(&c)))
        .map(|(irq, v)| format!("{irq}={v}"))
        .collect();
    CheckResult {
        name: "irq.effective_affinity",
        ok: bad.is_empty(),
        got: if bad.is_empty() {
            "none on slot cores".into()
        } else {
            bad.join(" ")
        },
        want: "none on slot cores".into(),
    }
}

/// rcu_nocbs has no /sys mirror; /proc/cmdline is authoritative (§7.4).
pub fn check_rcu_nocbs(cmdline: &str) -> CheckResult {
    let want = format!("rcu_nocbs={SLOT_CORES}");
    CheckResult {
        name: "cmdline.rcu_nocbs",
        ok: cmdline.split_whitespace().any(|t| t == want),
        got: cmdline
            .split_whitespace()
            .find(|t| t.starts_with("rcu_nocbs="))
            .unwrap_or("<absent>")
            .to_string(),
        want,
    }
}

/// Determinism-class identity guard: the §7.4 numbers above only mean
/// anything on the host class they were decided for (and the IRQ
/// char-scan's single-digit assumption depends on the 6-CPU count). The
/// kernel/microcode *lock comparison* is the nightly's job (bead q10).
pub fn check_host_identity(family: &str, model: &str, present: &str) -> Vec<CheckResult> {
    vec![
        check("cpu.family", family, "6"),
        check("cpu.model", model, "158"),
        // /sys/devices/system/cpu/present — NOT available_parallelism():
        // this process runs affinity-masked to the housekeeping cores
        // (which is the isolation working), so it would see 2, not 6.
        check("cpu.present", present, "0-5"),
    ]
}

fn cpuinfo_field(cpuinfo: &str, key: &str) -> String {
    cpuinfo
        .lines()
        .find(|l| l.starts_with(key))
        .and_then(|l| l.split(':').nth(1))
        .map(|v| v.trim().to_string())
        .unwrap_or_else(|| "<absent>".into())
}

/// All §7.4 host checks against live /sys //proc state.
pub fn host_checks() -> Vec<CheckResult> {
    let cpuinfo = read_trim("/proc/cpuinfo");
    let mut out = check_host_identity(
        &cpuinfo_field(&cpuinfo, "cpu family"),
        &cpuinfo_field(&cpuinfo, "model	"),
        &read_trim("/sys/devices/system/cpu/present"),
    );
    out.extend(vec![
        check(
            "cpu.isolated",
            read_trim("/sys/devices/system/cpu/isolated"),
            SLOT_CORES,
        ),
        check(
            "cpu.nohz_full",
            read_trim("/sys/devices/system/cpu/nohz_full"),
            SLOT_CORES,
        ),
        check(
            "kvm_intel.ple_gap",
            read_trim("/sys/module/kvm_intel/parameters/ple_gap"),
            "0",
        ),
        check(
            "kvm_intel.pml",
            read_trim("/sys/module/kvm_intel/parameters/pml"),
            "Y",
        ),
        check(
            "nmi_watchdog",
            read_trim("/proc/sys/kernel/nmi_watchdog"),
            "0",
        ),
        check(
            "perf_event_paranoid",
            read_trim("/proc/sys/kernel/perf_event_paranoid"),
            "1",
        ),
        // Mirror parity with apply-host-config.sh --verify: governor
        // (frequency drift = perf-gate nondeterminism, runbook decision)
        // and direct /dev/kvm access for the service user.
        check(
            "cpufreq.governor(cpu0)",
            read_trim("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
            "performance",
        ),
    ]);
    out.push(check_rcu_nocbs(&read_trim("/proc/cmdline")));
    out.push({
        let p = std::path::Path::new("/dev/kvm");
        let rw = p.exists()
            && fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(p)
                .is_ok();
        CheckResult {
            name: "dev.kvm",
            ok: rw,
            got: if rw { "rw".into() } else { "not rw".into() },
            want: "rw".into(),
        }
    });
    out.push(check_thp(&read_trim(
        "/sys/kernel/mm/transparent_hugepage/enabled",
    )));

    let mut lists = Vec::new();
    if let Ok(dir) = fs::read_dir("/proc/irq") {
        for entry in dir.flatten() {
            let p = entry.path().join("effective_affinity_list");
            if let Ok(v) = fs::read_to_string(&p) {
                lists.push((
                    entry.file_name().to_string_lossy().into_owned(),
                    v.trim().to_string(),
                ));
            }
        }
    }
    out.push(check_irq_affinity(&lists));
    out
}

/// Convert a live x86 kernel probe into the same printable preflight row as
/// parser-backed host checks.
#[cfg(target_arch = "x86_64")]
fn probe_check<E: fmt::Debug>(
    name: &'static str,
    want: &'static str,
    got: Result<String, E>,
) -> CheckResult {
    match got {
        Ok(got) => CheckResult {
            name,
            ok: true,
            got,
            want: want.into(),
        },
        Err(e) => CheckResult {
            name,
            ok: false,
            got: format!("{e:?}"),
            want: want.into(),
        },
    }
}

#[cfg(target_arch = "x86_64")]
fn dirty_ring_check(got: Result<bool, impl fmt::Debug>) -> CheckResult {
    match got {
        Ok(present) => CheckResult {
            name: "kvm.cap.dirty_ring",
            ok: present,
            got: if present {
                "present".into()
            } else {
                "absent".into()
            },
            want: "KVM_CAP_DIRTY_LOG_RING_ACQ_REL present".into(),
        },
        Err(e) => CheckResult {
            name: "kvm.cap.dirty_ring",
            ok: false,
            got: format!("{e:?}"),
            want: "KVM_CAP_DIRTY_LOG_RING_ACQ_REL present".into(),
        },
    }
}

/// §2.1 capability gate via dh-vmm (named-missing-caps on failure), plus the
/// M4/M6 kernel requirements that make dirty-ring, sealed-fork, and
/// 4 KiB-granularity snapshot behavior load-bearing.
#[cfg(target_arch = "x86_64")]
pub fn kvm_checks() -> Vec<CheckResult> {
    let mut out = match dh_vmm::kvm::KvmSystem::open() {
        Ok(sys) => {
            let mut out = vec![CheckResult {
                name: "kvm.caps(§2.1)",
                ok: true,
                got: "all present".into(),
                want: "all present".into(),
            }];
            out.push(dirty_ring_check(Ok::<bool, dh_vmm::kvm::KvmError>(
                sys.dirty_ring,
            )));
            out.push(match sys.create_slot_vm(2 * 1024 * 1024) {
                Ok(_) => CheckResult {
                    name: "kvm.slot_vm_smoke",
                    ok: true,
                    got: "constructed".into(),
                    want: "constructed".into(),
                },
                Err(e) => CheckResult {
                    name: "kvm.slot_vm_smoke",
                    ok: false,
                    got: format!("{e:?}"),
                    want: "constructed".into(),
                },
            });
            out
        }
        Err(e) => vec![
            CheckResult {
                name: "kvm.caps(§2.1)",
                ok: false,
                got: format!("{e:?}"),
                want: "all present".into(),
            },
            dirty_ring_check(dh_vmm::kvm::probe_dirty_ring_cap()),
        ],
    };
    out.push(probe_check(
        "memfd.F_SEAL_FUTURE_WRITE",
        "seal set; write denied; CoW mmap ok; shared writable mmap denied",
        dh_vmm::kvm::probe_memfd_future_write_seal(),
    ));
    out.push(probe_check(
        "vm.MADV_NOHUGEPAGE",
        "accepted on memfd-backed slot mapping",
        dh_vmm::kvm::probe_madv_nohugepage(),
    ));
    out
}

/// Non-x86_64 hosts can never satisfy §2.1 (VMX-shaped KVM): the check
/// fails honestly instead of not compiling (bead v5w — the host-side
/// parsers above still build and test on every arch).
#[cfg(not(target_arch = "x86_64"))]
pub fn kvm_checks() -> Vec<CheckResult> {
    vec![CheckResult {
        name: "kvm.caps(§2.1)",
        ok: false,
        got: format!("target_arch={}", std::env::consts::ARCH),
        want: "x86_64 (VMX)".into(),
    }]
}

/// Re-checks a `--staging-stamp` at worker start: loads the stamp beside the
/// given path and re-hashes the staged artifacts against it (plan epoch-023).
/// A load failure (missing/unreadable/malformed stamp) is reported as a
/// single failing `image.staging_stamp` row; otherwise the leading row is a
/// passing `image.staging_stamp` row carrying the identity string, followed
/// by one row per `m9_epoch::verify_staged_files` check.
pub fn image_identity_check(stamp_path: &Path) -> Vec<CheckResult> {
    let loaded = match m9_epoch::load_staging_stamp(stamp_path) {
        Ok(loaded) => loaded,
        Err(e) => {
            return vec![CheckResult {
                name: "image.staging_stamp",
                ok: false,
                got: e,
                want: "readable staging-stamp.txt".to_string(),
            }]
        }
    };
    let mut out = vec![CheckResult {
        name: "image.staging_stamp",
        ok: true,
        got: loaded.identity(),
        want: "readable staging-stamp.txt".to_string(),
    }];
    out.extend(
        m9_epoch::verify_staged_files(&loaded)
            .into_iter()
            .map(|(name, ok, detail)| CheckResult {
                name,
                ok,
                got: detail,
                want: "matches staging-stamp.txt".to_string(),
            }),
    );
    out
}

/// The full preflight: §7.4 host + §2.1 KVM. Returns all results; the
/// binary prints them and exits nonzero if any failed.
pub fn run_preflight() -> (Vec<CheckResult>, bool) {
    let mut results = host_checks();
    results.extend(kvm_checks());
    let ok = results.iter().all(|r| r.ok);
    (results, ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thp_parser_good_and_bad() {
        assert!(check_thp("always [madvise] never").ok);
        assert!(check_thp("always madvise [never]").ok);
        assert!(!check_thp("[always] madvise never").ok);
        assert!(!check_thp("").ok);
    }

    #[test]
    fn irq_affinity_parser() {
        let good = vec![
            ("9".to_string(), "0-1".to_string()),
            ("14".to_string(), "0".to_string()),
        ];
        assert!(check_irq_affinity(&good).ok);
        let bad = vec![("123".to_string(), "5".to_string())];
        let r = check_irq_affinity(&bad);
        assert!(!r.ok);
        assert!(r.got.contains("123=5"));
    }

    #[test]
    fn check_compares_exactly() {
        assert!(check("x", "0", "0").ok);
        assert!(!check("x", "1", "0").ok);
        assert!(!check("x", "<unreadable: nope>", "0").ok);
    }

    #[test]
    fn rcu_nocbs_parser() {
        assert!(check_rcu_nocbs("ro isolcpus=managed_irq,domain,2-5 rcu_nocbs=2-5 quiet").ok);
        assert!(!check_rcu_nocbs("ro isolcpus=managed_irq,domain,2-5").ok);
        assert!(!check_rcu_nocbs("rcu_nocbs=1-3").ok);
    }

    #[test]
    fn host_identity_guard() {
        assert!(check_host_identity("6", "158", "0-5").iter().all(|r| r.ok));
        assert!(check_host_identity("6", "85", "0-5").iter().any(|r| !r.ok));
        assert!(check_host_identity("6", "158", "0-31")
            .iter()
            .any(|r| !r.ok));
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn dirty_ring_check_reports_every_probe_result() {
        assert!(dirty_ring_check(Ok::<bool, &str>(true)).ok);

        let absent = dirty_ring_check(Ok::<bool, &str>(false));
        assert!(!absent.ok);
        assert_eq!(absent.got, "absent");

        let err = dirty_ring_check(Err::<bool, &str>("open failed"));
        assert!(!err.ok);
        assert_eq!(err.got, "\"open failed\"");
    }

    #[test]
    fn image_identity_check_detects_tampering_and_missing_stamp() {
        let dir = tempfile::TempDir::new().unwrap();
        let bz = b"kernel bytes";
        let ir = b"initramfs bytes";
        fs::write(dir.path().join("bzImage"), bz).unwrap();
        fs::write(dir.path().join("initramfs.cpio"), ir).unwrap();
        let bz_hex = blake3::hash(bz).to_hex().to_string();
        let ir_hex = blake3::hash(ir).to_hex().to_string();
        let text = format!(
            "bundle_version=0.2.0\nmanifest_git_rev=x\nmanifest_emu_version=refwork-emu 0.2.3\nmanifest_kernel_blake3={bz_hex}\nstaged_bzimage_blake3={bz_hex}\nstaged_initramfs_cpio_blake3={ir_hex}\n"
        );
        let stamp_path = dir.path().join("staging-stamp.txt");
        fs::write(&stamp_path, &text).unwrap();

        let rows = image_identity_check(&stamp_path);
        assert!(rows.iter().all(|r| r.ok));
        assert!(rows
            .iter()
            .any(|r| r.name == "image.staging_stamp" && r.got.starts_with("0.2.0@")));

        fs::write(dir.path().join("initramfs.cpio"), b"tampered").unwrap();
        let rows = image_identity_check(&stamp_path);
        let bad: Vec<_> = rows.iter().filter(|r| !r.ok).map(|r| r.name).collect();
        assert_eq!(bad, ["image.initramfs.cpio"]);

        let missing = image_identity_check(&dir.path().join("nope.txt"));
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].name, "image.staging_stamp");
        assert!(!missing[0].ok);
    }

    /// HARDWARE-GATED acceptance: the full preflight passes on the §7.4
    /// box (and would fail loudly on a stock config — the parsers above
    /// prove the failure paths).
    #[test]
    #[cfg(target_arch = "x86_64")]
    fn full_preflight_passes_on_configured_host() {
        // rw-open, not existence: hosted CI runners expose /dev/kvm but deny
        // access, and this test must only run where the box is §7.4-usable.
        // Same skip-vs-fail split as dh-vmm's kvm_usable(): only absence or
        // permission denial skips; unexpected errnos fail loudly.
        use std::io::ErrorKind;
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/kvm")
        {
            Ok(_) => {}
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::PermissionDenied) => {
                eprintln!("skipping: /dev/kvm not usable");
                return;
            }
            Err(e) => panic!("unexpected /dev/kvm probe failure: {e}"),
        }
        let (results, ok) = run_preflight();
        for r in &results {
            eprintln!("{r}");
        }
        assert!(ok, "preflight must pass on the configured lab box");
        assert!(results.len() >= 17);
        assert!(results
            .iter()
            .any(|r| r.name == "kvm.cap.dirty_ring" && r.ok));
        assert!(results
            .iter()
            .any(|r| r.name == "memfd.F_SEAL_FUTURE_WRITE" && r.ok));
        assert!(results
            .iter()
            .any(|r| r.name == "vm.MADV_NOHUGEPAGE" && r.ok));
    }
}
