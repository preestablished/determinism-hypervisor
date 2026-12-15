//! Shared rig for dh-worker's live joint tests (snapshot_engine,
//! restore_engine, m4_transparency): the KVM probe, the REAL in-process
//! snapshot-store (R12; docs/decisions/snapstore-server-for-tests.md),
//! and the canonical 4-device test bus. Every test target is x86_64-gated
//! at its crate root, so this module never compiles elsewhere.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use dh_devices::clock::PvClock;
use dh_devices::entropy::PvEntropy;
use dh_devices::pad::PvPad;
use dh_devices::serial::DebugSerial;
use dh_devices::MmioBus;
use snapstore_client::blocking::SnapstoreClient as BlockingClient;
use snapstore_client::Transport;
use snapstore_manifest::input_log::InputLogContainer;
use snapstore_server::build_server::{serve_for_tests, ServerHandle};
use snapstore_server::config::{PageChannelConfig, ServerConfig};
use tempfile::TempDir;

// Not every test target uses every helper (replay_engine builds its own
// pad+entropy bus).
#[allow(dead_code)]
pub const CLOCK_BASE: u64 = 0xD000_2000;

#[allow(dead_code)]
pub const DH_M9_BZIMAGE: &str = "DH_M9_BZIMAGE";
#[allow(dead_code)]
pub const DH_M9_INITRAMFS: &str = "DH_M9_INITRAMFS";
#[allow(dead_code)]
pub const DH_M9_BASE_IMAGE: &str = "DH_M9_BASE_IMAGE";
#[allow(dead_code)]
pub const DH_M9_GAME_IMAGE: &str = "DH_M9_GAME_IMAGE";
#[allow(dead_code)]
pub const DH_M9_IMAGE_CACHE: &str = "DH_M9_IMAGE_CACHE";
#[allow(dead_code)]
pub const DH_M9_GUEST: &str = "DH_M9_GUEST";

/// Measured instructions-per-frame of the M9 reference workload, rounded
/// up to the next million. Re-measured 2026-09-16 (plan epoch-023 WP3)
/// against reference-workload dist `workload-image-0.2.0` (emulator epoch
/// `refwork-emu 0.2.3`, initramfs blake3 `941fff70…`): steady-state
/// 32,087,477–32,088,347 instr/frame (`m5_frame_scheduling` frames 2–5),
/// `play_perf_smoke` 240-frame mean 31,953,178, identical across two
/// consecutive runs. History: 2026-07-07 on 0.1.0 ≈ 27.8M (APU clock fix
/// at 0.2.3 raised the per-frame cost ~15%). Measurement commands:
///   DH_M9_ALLOW_SKIP=0 cargo test -p dh-worker --test play_perf_smoke --release -- --ignored --nocapture
///   DH_M9_ALLOW_SKIP=0 DH_M9_GUEST=linux cargo test -p dh-worker --test m5_frame_scheduling --release linux -- --ignored --nocapture
/// M9 frame/budget constants derive from this ONE number so workload
/// drift is adjusted in one place; tests that consume it must fail
/// loudly (assert BUDGET_REACHED / frames observed), never skew
/// silently, when the estimate goes stale.
#[allow(dead_code)]
pub const M9_INSTR_PER_FRAME_ESTIMATE: u64 = 33_000_000;

/// Real reference-workload meta page contract (`refwork-harness/src/meta.rs`):
/// `version: u32 @0x00`, `status: u32 @0x04` (0 Init, 1 Ready, 2 Running,
/// 3 Faulted), `frame: u64 @0x08`, `last_pad: u16 @0x10`, `reserved: u16
/// @0x12`, `fault_code: u32 @0x14`; the private cart hash follows at 0x18
/// and must never be pinned in public files. The fixture-era `PVBLKIO1`
/// pv-blk proof (offset 32) was written only by the retired M9 contract
/// initramfs; the real harness does no post-READY guest-driven pv-blk IO,
/// so M9 Linux gates read this header as their meta proof instead
/// (plan epoch-023 WP3; cross-repo residue tracked as `jyo7`).
#[allow(dead_code)]
pub const M9_LINUX_META_PROOF_OFF: u64 = 0;
#[allow(dead_code)]
pub const M9_LINUX_META_PROOF_LEN: u64 = 24;
#[allow(dead_code)]
pub const M9_LINUX_META_VERSION: u32 = 1;
#[allow(dead_code)]
pub const M9_LINUX_META_STATUS_READY: u32 = 1;
#[allow(dead_code)]
pub const M9_LINUX_META_STATUS_RUNNING: u32 = 2;

/// Validates the real meta header and returns the guest-published frame
/// counter (`frame: u64 @0x08`), the value M9 Linux corpora pin as
/// `meta_frame`.
#[allow(dead_code)]
pub fn assert_m9_linux_meta_proof(bytes: &[u8]) -> TestResult<u64> {
    if bytes.len() != M9_LINUX_META_PROOF_LEN as usize {
        return Err(format!(
            "M9 Linux meta proof length {}, expected {M9_LINUX_META_PROOF_LEN}",
            bytes.len()
        ));
    }
    let version = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    if version != M9_LINUX_META_VERSION {
        return Err(format!(
            "M9 Linux meta version {version}, expected {M9_LINUX_META_VERSION}"
        ));
    }
    let status = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if status != M9_LINUX_META_STATUS_READY && status != M9_LINUX_META_STATUS_RUNNING {
        return Err(format!(
            "M9 Linux meta status {status}, expected Ready(1) or Running(2)"
        ));
    }
    let frame = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    let fault_code = u32::from_le_bytes(bytes[20..24].try_into().unwrap());
    if fault_code != 0 {
        return Err(format!("M9 Linux meta fault_code {fault_code}, expected 0"));
    }
    Ok(frame)
}

#[allow(dead_code)]
pub const M9_LINUX_ARTIFACT_ENV_VARS: [&str; 5] = [
    DH_M9_BZIMAGE,
    DH_M9_INITRAMFS,
    DH_M9_BASE_IMAGE,
    DH_M9_GAME_IMAGE,
    DH_M9_IMAGE_CACHE,
];

#[allow(dead_code)]
pub const DH_M9_ALLOW_SKIP: &str = "DH_M9_ALLOW_SKIP";
#[allow(dead_code)]
pub const M8_STORE_ROOT: &str = "M8_STORE_ROOT";
#[allow(dead_code)]
pub const M9_LINUX_MEM_BYTES: u64 = 128 * 1024 * 1024;
#[allow(dead_code)]
pub const M9_READY_HARD_CAP: u64 = 10_000_000_000;

#[allow(dead_code)]
pub type TestResult<T> = Result<T, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct M9LinuxArtifacts {
    pub bzimage: PathBuf,
    pub initramfs: PathBuf,
    pub base_image: PathBuf,
    pub game_image: PathBuf,
    pub image_cache: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct M9RealEmulatorContract {
    pub autostart_unit: i64,
    pub exec_path: String,
    pub expected_regions: BTreeMap<String, i64>,
}

#[allow(dead_code)]
impl M9LinuxArtifacts {
    pub fn from_env_required(test_name: &str) -> Result<Self, String> {
        let artifacts = Self::from_lookup(test_name, |name| std::env::var_os(name))?;
        artifacts.validate_paths()?;
        Ok(artifacts)
    }

    pub fn from_lookup<F>(test_name: &str, mut lookup: F) -> Result<Self, String>
    where
        F: FnMut(&str) -> Option<OsString>,
    {
        let mut missing = Vec::new();
        let mut required = |name: &'static str| -> Option<PathBuf> {
            match lookup(name) {
                Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
                _ => {
                    missing.push(name);
                    None
                }
            }
        };

        let bzimage = required(DH_M9_BZIMAGE);
        let initramfs = required(DH_M9_INITRAMFS);
        let base_image = required(DH_M9_BASE_IMAGE);
        let game_image = required(DH_M9_GAME_IMAGE);
        let image_cache = required(DH_M9_IMAGE_CACHE);

        if !missing.is_empty() {
            return Err(format!(
                "M9 Linux acceptance test {test_name:?} requested, but missing required artifact env vars: {}. Set all of {}. *_ALLOW_SKIP=1 is not accepted for final M9 gates.",
                missing.join(", "),
                M9_LINUX_ARTIFACT_ENV_VARS.join(", ")
            ));
        }

        Ok(Self {
            bzimage: bzimage.expect("missing handled above"),
            initramfs: initramfs.expect("missing handled above"),
            base_image: base_image.expect("missing handled above"),
            game_image: game_image.expect("missing handled above"),
            image_cache: image_cache.expect("missing handled above"),
        })
    }

    fn validate_paths(&self) -> Result<(), String> {
        require_regular_file(DH_M9_BZIMAGE, &self.bzimage)?;
        require_regular_file(DH_M9_INITRAMFS, &self.initramfs)?;
        require_regular_file(DH_M9_BASE_IMAGE, &self.base_image)?;
        require_regular_file(DH_M9_GAME_IMAGE, &self.game_image)?;
        require_directory(DH_M9_IMAGE_CACHE, &self.image_cache)?;
        Ok(())
    }
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct M9CachedHashes {
    pub bzimage: [u8; 32],
    pub initramfs: [u8; 32],
    pub base_image: [u8; 32],
    pub game_image: [u8; 32],
}

#[allow(dead_code)]
pub struct M9LinuxReady {
    pub _store_rt: tokio::runtime::Runtime,
    pub _store_handle: ServerHandle,
    pub _store_dir: Option<TempDir>,
    pub store_root: PathBuf,
    pub store: BlockingClient,
    pub svc: dh_worker::service::WorkerService,
    pub config_hash: [u8; 32],
    pub initial_snapshot: dh_proto::v1::SnapshotRef,
    pub ready_snapshot: dh_proto::v1::TakeSnapshotResponse,
    pub ready_snapshot_ref: dh_proto::v1::SnapshotRef,
    pub ready_state_hash: Vec<u8>,
    pub lease: dh_proto::v1::Lease,
}

#[allow(dead_code)]
pub fn m9_allow_skip() -> bool {
    std::env::var(DH_M9_ALLOW_SKIP).as_deref() == Ok("1")
}

#[allow(dead_code)]
pub fn m9_artifacts(test_name: &str) -> TestResult<Option<M9LinuxArtifacts>> {
    match M9LinuxArtifacts::from_env_required(test_name) {
        Ok(artifacts) => Ok(Some(artifacts)),
        Err(e) if m9_allow_skip() => {
            eprintln!("skipping M9 Linux acceptance {test_name}: {e}");
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

#[allow(dead_code)]
pub fn reject_unimplemented_m9_linux_gate(test_name: &str, required_evidence: &str) {
    let guest = std::env::var(DH_M9_GUEST);
    let linux_env = guest.as_deref() == Ok("linux");
    let linux_filter = std::env::args().any(|arg| arg == "linux");
    if linux_env || linux_filter {
        panic!(
            "{test_name} selected Linux evidence, but no real Linux implementation exists yet. Required evidence: {required_evidence}. Do not count a zero-test or guard-only run as M9 Linux acceptance."
        );
    }
    match guest {
        Ok(value) => {
            eprintln!(
                "skipping {test_name} Linux guard because {DH_M9_GUEST}={value:?}, not \"linux\""
            );
        }
        Err(_) => {
            eprintln!("skipping {test_name} Linux guard because {DH_M9_GUEST} is not set");
        }
    }
}

#[allow(dead_code)]
pub fn m9_masked_cpuid_table(
    test_name: &str,
) -> TestResult<Option<Vec<dh_vmm::config::CpuidLeaf>>> {
    match dh_vmm::kvm::KvmSystem::open() {
        Ok(sys) if sys.dirty_ring => sys
            .masked_cpuid_table()
            .map(Some)
            .map_err(|e| format!("{test_name}: masked CPUID table: {e:?}")),
        Ok(_) if m9_allow_skip() => {
            eprintln!("skipping M9 Linux acceptance {test_name}: KVM dirty ring unavailable");
            Ok(None)
        }
        Ok(_) => Err(format!("{test_name}: KVM dirty ring unavailable")),
        Err(e) if m9_allow_skip() => {
            eprintln!("skipping M9 Linux acceptance {test_name}: KVM unavailable: {e:?}");
            Ok(None)
        }
        Err(e) => Err(format!("{test_name}: KVM unavailable: {e:?}")),
    }
}

#[allow(dead_code)]
pub fn hash_file(path: &Path) -> TestResult<[u8; 32]> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(*hasher.finalize().as_bytes())
}

#[allow(dead_code)]
pub fn assert_m9_real_emulator_initramfs(initramfs: &Path) -> TestResult<M9RealEmulatorContract> {
    let archive = std::fs::read(initramfs)
        .map_err(|e| format!("read initramfs {}: {e}", initramfs.display()))?;
    let boot_toml = initramfs_entry(&archive, "etc/detguest/boot.toml")?;
    let boot_toml = std::str::from_utf8(boot_toml.data)
        .map_err(|e| format!("boot.toml in {} is not UTF-8: {e}", initramfs.display()))?;
    let contract = parse_m9_real_emulator_boot_toml(boot_toml)?;

    initramfs_entry(&archive, "init")?;
    let agent = initramfs_entry(&archive, "sbin/detguest-agent")?;
    if !agent.is_executable() {
        return Err("initramfs sbin/detguest-agent must be executable".into());
    }
    let harness = initramfs_entry(&archive, "usr/bin/refwork-harness")?;
    if !harness.is_executable() {
        return Err("initramfs usr/bin/refwork-harness must be executable".into());
    }
    if initramfs_entry(&archive, "opt/m9-refwork-contract").is_ok() {
        return Err("initramfs contains stale synthetic /opt/m9-refwork-contract".into());
    }
    Ok(contract)
}

fn parse_m9_real_emulator_boot_toml(boot_toml: &str) -> TestResult<M9RealEmulatorContract> {
    let manifest: toml::Value = boot_toml
        .parse()
        .map_err(|e| format!("parse initramfs boot.toml: {e}"))?;
    let root = toml_table(&manifest, "boot.toml root")?;
    if root
        .get("boot_toml_version")
        .and_then(toml::Value::as_integer)
        != Some(1)
    {
        return Err("boot.toml must set boot_toml_version = 1".into());
    }
    let autostart_unit = root
        .get("autostart")
        .and_then(toml::Value::as_table)
        .and_then(|table| table.get("unit"))
        .and_then(toml::Value::as_integer)
        .ok_or_else(|| "boot.toml must autostart the reference workload unit".to_string())?;
    let units = toml_array(root, "unit")?;
    let unit = units
        .iter()
        .filter_map(toml::Value::as_table)
        .find(|table| table.get("id").and_then(toml::Value::as_integer) == Some(autostart_unit))
        .ok_or_else(|| format!("boot.toml autostart unit {autostart_unit} has no [[unit]]"))?;
    let exec_path = unit
        .get("exec")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| format!("boot.toml autostart unit {autostart_unit} must set exec"))?;
    if exec_path != "/usr/bin/refwork-harness" {
        return Err(format!(
            "boot.toml autostart exec must be /usr/bin/refwork-harness, got {exec_path:?}"
        ));
    }
    let control = unit
        .get("control")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| "autostart unit must declare [unit.control]".to_string())?;
    if control.get("protocol").and_then(toml::Value::as_str) != Some("refwork-ctl") {
        return Err("autostart unit.control must use protocol = \"refwork-ctl\"".into());
    }
    if control
        .get("proto_version")
        .and_then(toml::Value::as_integer)
        != Some(1)
    {
        return Err("autostart unit.control must use proto_version = 1".into());
    }
    if control.get("game_dev").and_then(toml::Value::as_str) != Some("/dev/vdb") {
        return Err("autostart unit.control must set game_dev = \"/dev/vdb\"".into());
    }
    if control.get("game_source").and_then(toml::Value::as_str) != Some("pv-blk") {
        return Err("autostart unit.control must set game_source = \"pv-blk\"".into());
    }

    let expected_region_tables = toml_array(root, "expected_region")?;
    let mut expected_regions = BTreeMap::new();
    for (idx, region) in expected_region_tables.iter().enumerate() {
        let region = region
            .as_table()
            .ok_or_else(|| format!("expected_region[{idx}] must be a table"))?;
        let name = region
            .get("name")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("expected_region[{idx}] must name a region"))?;
        let layout_version = region
            .get("layout_version")
            .and_then(toml::Value::as_integer)
            .ok_or_else(|| format!("expected_region[{idx}] must set layout_version"))?;
        expected_regions.insert(name.to_string(), layout_version);
    }
    for (name, version) in [("wram", 1), ("framebuffer", 1), ("meta", 1)] {
        if expected_regions.get(name) != Some(&version) {
            return Err(format!(
                "boot.toml must list expected_region {name:?} with layout_version {version}"
            ));
        }
    }

    Ok(M9RealEmulatorContract {
        autostart_unit,
        exec_path: exec_path.to_string(),
        expected_regions,
    })
}

fn toml_table<'a>(
    value: &'a toml::Value,
    name: &str,
) -> TestResult<&'a toml::map::Map<String, toml::Value>> {
    value
        .as_table()
        .ok_or_else(|| format!("{name} must be a TOML table"))
}

fn toml_array<'a>(table: &'a toml::Table, key: &str) -> TestResult<&'a Vec<toml::Value>> {
    table
        .get(key)
        .and_then(toml::Value::as_array)
        .ok_or_else(|| format!("boot.toml missing array [[{key}]]"))
}

struct InitramfsEntry<'a> {
    mode: u32,
    data: &'a [u8],
}

impl InitramfsEntry<'_> {
    fn is_executable(&self) -> bool {
        let kind = self.mode & 0o170000;
        matches!(kind, 0o100000 | 0o120000) && self.mode & 0o111 != 0
    }
}

fn initramfs_entry<'a>(archive: &'a [u8], needle: &str) -> TestResult<InitramfsEntry<'a>> {
    const HEADER_LEN: usize = 110;
    let needle = normalize_cpio_path(needle);
    let mut offset = 0usize;
    while offset
        .checked_add(HEADER_LEN)
        .is_some_and(|end| end <= archive.len())
    {
        let header = &archive[offset..offset + HEADER_LEN];
        if &header[..6] != b"070701" {
            return Err(format!(
                "unsupported initramfs cpio magic at offset {offset}"
            ));
        }
        let mode = parse_newc_hex(&header[14..22])? as u32;
        let file_size = parse_newc_hex(&header[54..62])?;
        let name_size = parse_newc_hex(&header[94..102])?;
        offset += HEADER_LEN;

        let name_end = offset
            .checked_add(name_size)
            .ok_or_else(|| "newc filename offset overflow".to_string())?;
        if name_size == 0 || name_end > archive.len() {
            return Err("truncated initramfs cpio filename".into());
        }
        let raw_name = &archive[offset..name_end - 1];
        let name = std::str::from_utf8(raw_name).map_err(|e| format!("newc filename utf8: {e}"))?;
        let data_start = align4(name_end).ok_or_else(|| "newc data offset overflow".to_string())?;
        let data_end = data_start
            .checked_add(file_size)
            .ok_or_else(|| "newc file size overflow".to_string())?;
        if data_end > archive.len() {
            return Err(format!("truncated initramfs cpio entry {name:?}"));
        }
        if name == "TRAILER!!!" {
            break;
        }
        if normalize_cpio_path(name) == needle {
            return Ok(InitramfsEntry {
                mode,
                data: &archive[data_start..data_end],
            });
        }
        offset = align4(data_end).ok_or_else(|| "newc next offset overflow".to_string())?;
    }
    Err(format!("initramfs missing {needle}"))
}

fn normalize_cpio_path(path: &str) -> &str {
    path.trim_start_matches("./").trim_start_matches('/')
}

fn align4(n: usize) -> Option<usize> {
    n.checked_add(3).map(|value| value & !3)
}

fn parse_newc_hex(raw: &[u8]) -> TestResult<usize> {
    let s = std::str::from_utf8(raw).map_err(|e| format!("newc hex utf8: {e}"))?;
    usize::from_str_radix(s, 16).map_err(|e| format!("newc hex {s:?}: {e}"))
}

fn hex32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        write!(&mut out, "{b:02x}").expect("writing to String cannot fail");
    }
    out
}

#[allow(dead_code)]
pub fn ensure_cache_entry(source: &Path, cache_root: &Path) -> TestResult<[u8; 32]> {
    let hash = hash_file(source)?;
    let key = dh_worker::image_resolver::cache_key(&hash);
    let dest = cache_root.join(&key);
    if dest.exists() {
        if hash_file(&dest)? == hash {
            return Ok(hash);
        }
        return Err(format!(
            "existing image cache entry {} does not match key {}",
            dest.display(),
            key
        ));
    }

    match std::fs::hard_link(source, &dest) {
        Ok(()) => Ok(hash),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {
            if hash_file(&dest)? == hash {
                Ok(hash)
            } else {
                Err(format!(
                    "concurrent image cache entry {} does not match key {}",
                    dest.display(),
                    key
                ))
            }
        }
        Err(_) => {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default();
            let tmp = cache_root.join(format!("{}.{}.{}.tmp", key, std::process::id(), nonce));
            let _ = std::fs::remove_file(&tmp);
            std::fs::copy(source, &tmp).map_err(|e| {
                format!(
                    "copy {} to temporary image cache entry {}: {e}",
                    source.display(),
                    tmp.display()
                )
            })?;
            if hash_file(&tmp)? != hash {
                let _ = std::fs::remove_file(&tmp);
                return Err(format!(
                    "temporary image cache entry {} hash mismatch",
                    tmp.display()
                ));
            }
            let publish = match std::fs::hard_link(&tmp, &dest) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    if hash_file(&dest)? == hash {
                        Ok(())
                    } else {
                        Err(format!(
                            "concurrent image cache entry {} does not match key {}",
                            dest.display(),
                            key
                        ))
                    }
                }
                Err(e) => Err(format!(
                    "publish temporary image cache entry {} to {}: {e}",
                    tmp.display(),
                    dest.display()
                )),
            };
            let cleanup = std::fs::remove_file(&tmp)
                .map_err(|e| format!("remove temporary image cache entry {}: {e}", tmp.display()));
            publish?;
            cleanup?;
            Ok(hash)
        }
    }
}

#[allow(dead_code)]
pub fn populate_m9_image_cache(artifacts: &M9LinuxArtifacts) -> TestResult<M9CachedHashes> {
    Ok(M9CachedHashes {
        bzimage: ensure_cache_entry(&artifacts.bzimage, &artifacts.image_cache)?,
        initramfs: ensure_cache_entry(&artifacts.initramfs, &artifacts.image_cache)?,
        base_image: ensure_cache_entry(&artifacts.base_image, &artifacts.image_cache)?,
        game_image: ensure_cache_entry(&artifacts.game_image, &artifacts.image_cache)?,
    })
}

#[allow(dead_code)]
pub fn m9_linux_machine_config(
    hashes: &M9CachedHashes,
    cpuid_table: Vec<dh_vmm::config::CpuidLeaf>,
) -> dh_vmm::config::MachineConfig {
    let mut config = dh_vmm::config::MachineConfig::new(
        M9_LINUX_MEM_BYTES,
        hashes.game_image,
        dh_vmm::config::BootSpec::BzImage {
            kernel_hash: hashes.bzimage,
            initramfs_hash: hashes.initramfs,
            cmdline: dh_vmm::config::canonicalize_bzimage_cmdline_extras(b"quiet")
                .expect("M9 allows quiet as an append-only cmdline extra"),
        },
    );
    config.cpuid_table = cpuid_table;
    config.device_set = vec![
        dh_devices::detchannel::DEVICE_ID_DETCHANNEL,
        dh_devices::clock::DEVICE_ID_PV_CLOCK,
        dh_devices::pad::DEVICE_ID_PV_PAD,
        dh_devices::entropy::DEVICE_ID_PV_ENTROPY,
        dh_devices::blk::DEVICE_ID_PV_BLK,
        dh_devices::serial::DEVICE_ID_DEBUG_SERIAL,
    ];
    config
}

#[allow(dead_code)]
pub fn m9_worker_config(
    test_name: &str,
    slots: usize,
    image_cache_dir: PathBuf,
    snapstore: snapstore_client::Transport,
) -> dh_worker::service::WorkerConfig {
    let slot_cores = (0..slots)
        .map(|slot| u32::try_from(slot).expect("slot core id fits u32"))
        .collect();
    m9_worker_config_with_slot_cores(test_name, slot_cores, image_cache_dir, snapstore)
}

#[allow(dead_code)]
pub fn m9_worker_config_with_slot_cores(
    test_name: &str,
    slot_cores: Vec<u32>,
    image_cache_dir: PathBuf,
    snapstore: snapstore_client::Transport,
) -> dh_worker::service::WorkerConfig {
    dh_worker::service::WorkerConfig {
        worker_id: test_name.into(),
        slot_cores,
        lease_policy: dh_worker::slot_manager::LeasePolicy::default(),
        class: dh_proto::v1::DeterminismClass {
            cpu_model: "m9-test-cpu".into(),
            microcode: "m9-test-ucode".into(),
            host_kernel: "m9-test-kernel".into(),
            vmm_version: "m9-test-vmm".into(),
        },
        preflight: dh_worker::service::PreflightHealth::skipped(format!(
            "{test_name} acceptance harness"
        )),
        image_identity: String::new(),
        image_cache_dir,
        snapstore: Some(snapstore),
        bisection_checkpoints: dh_worker::service::BisectionCheckpointConfig::default(),
        max_delta_chain: dh_worker::service::DEFAULT_MAX_DELTA_CHAIN,
    }
}

#[allow(dead_code)]
pub fn m9_linux_ready_snapshot(test_name: &str, slots: usize) -> TestResult<Option<M9LinuxReady>> {
    m9_linux_ready_snapshot_with_config(test_name, slots, |_| {})
}

#[allow(dead_code)]
pub fn m9_linux_ready_snapshot_with_config<F>(
    test_name: &str,
    slots: usize,
    configure: F,
) -> TestResult<Option<M9LinuxReady>>
where
    F: FnOnce(&mut dh_vmm::config::MachineConfig),
{
    let slot_cores = (0..slots)
        .map(|slot| u32::try_from(slot).expect("slot core id fits u32"))
        .collect();
    m9_linux_ready_snapshot_with_slot_cores_and_config(test_name, slot_cores, configure)
}

#[allow(dead_code)]
pub fn m9_linux_ready_snapshot_with_slot_cores_and_config<F>(
    test_name: &str,
    slot_cores: Vec<u32>,
    configure: F,
) -> TestResult<Option<M9LinuxReady>>
where
    F: FnOnce(&mut dh_vmm::config::MachineConfig),
{
    use dh_proto::v1 as proto;
    use dh_proto::v1::hypervisor_worker_server::HypervisorWorker;
    use tonic::Request;

    if slot_cores.is_empty() {
        return Err(format!(
            "{test_name}: m9 Linux READY setup requires at least one slot core"
        ));
    }
    let Some(artifacts) = m9_artifacts(test_name)? else {
        return Ok(None);
    };
    let contract = assert_m9_real_emulator_initramfs(&artifacts.initramfs)?;
    let initramfs_hash = hash_file(&artifacts.initramfs)?;
    let game_hash = hash_file(&artifacts.game_image)?;
    let initramfs_size = std::fs::metadata(&artifacts.initramfs)
        .map_err(|e| format!("{test_name}: stat DH_M9_INITRAMFS: {e}"))?
        .len();
    let game_size = std::fs::metadata(&artifacts.game_image)
        .map_err(|e| format!("{test_name}: stat DH_M9_GAME_IMAGE: {e}"))?
        .len();
    eprintln!(
        "{test_name}: real-emulator initramfs exec={} initramfs_blake3={} initramfs_size={} game_blake3={} game_size={}",
        contract.exec_path,
        hex32(&initramfs_hash),
        initramfs_size,
        hex32(&game_hash),
        game_size
    );
    let Some(cpuid_table) = m9_masked_cpuid_table(test_name)? else {
        return Ok(None);
    };
    let hashes = populate_m9_image_cache(&artifacts)?;
    let mut config = m9_linux_machine_config(&hashes, cpuid_table);
    configure(&mut config);
    let config_hash = config
        .config_hash()
        .map_err(|e| format!("MachineConfig hash: {e:?}"))?;

    let (store_root, store_dir) = if test_name.contains("m8_accept") {
        match std::env::var(M8_STORE_ROOT) {
            Ok(path) if !path.is_empty() => {
                let root = PathBuf::from(path);
                std::fs::create_dir_all(&root)
                    .map_err(|e| format!("{test_name}: create M8_STORE_ROOT: {e}"))?;
                (root, None)
            }
            _ => {
                let dir = TempDir::new().map_err(|e| format!("snapstore tempdir: {e}"))?;
                (dir.path().to_path_buf(), Some(dir))
            }
        }
    } else {
        let dir = TempDir::new().map_err(|e| format!("snapstore tempdir: {e}"))?;
        (dir.path().to_path_buf(), Some(dir))
    };
    let store_sock = "snapstore.sock";
    let (_store_rt, _store_handle, store) = spawn_store_at(store_root.clone(), store_sock);
    let snapstore = snapstore_client::Transport::Uds(store_root.join(store_sock));
    let svc = dh_worker::service::WorkerService::new(m9_worker_config_with_slot_cores(
        test_name,
        slot_cores,
        artifacts.image_cache,
        snapstore,
    ))
    .map_err(|e| format!("WorkerService::new: {e:?}"))?;
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|e| format!("test runtime: {e}"))?;

    let (lease, initial_snapshot, ready_snapshot) = rt.block_on(async {
        let created = svc
            .create_vm(Request::new(proto::CreateVmRequest {
                config: Some(dh_worker::proto_map::machine_config_to_proto(&config)),
                entropy_seed: vec![0x9A; 32],
            }))
            .await
            .map_err(|e| format!("CreateVm BzImage: {e}"))?
            .into_inner();
        let lease = created
            .lease
            .ok_or_else(|| "CreateVm returned no lease".to_string())?;
        if created.icount != 0 {
            return Err(format!("CreateVm icount {}, expected 0", created.icount));
        }

        let initial = svc
            .take_snapshot(Request::new(proto::TakeSnapshotRequest {
                lease: Some(lease.clone()),
                seal_input_log: Some(true),
                capture: None,
            }))
            .await
            .map_err(|e| format!("initial TakeSnapshot: {e}"))?
            .into_inner();
        let initial_snapshot = initial
            .snapshot
            .ok_or_else(|| "initial TakeSnapshot returned no snapshot".to_string())?;

        let run = svc
            .run(Request::new(proto::RunRequest {
                decision_script: vec![],
                lease: Some(lease.clone()),
                until: Some(proto::run_request::Until::NextSdkEvent(
                    proto::NextSdkEvent {
                        stream: Some(detguest_wire::record::EventKind::Ready as u32),
                    },
                )),
                hard_icount_cap: M9_READY_HARD_CAP,
                capture: None,
            }))
            .await
            .map_err(|e| format!("Run until Ready: {e}"))?
            .into_inner();
        if run.reason != i32::from(proto::StopReason::NextSdkEvent) {
            return Err(format!(
                "Run stopped with reason {}, expected NextSdkEvent",
                run.reason
            ));
        }
        if run.sdk_event.as_ref().map(|event| event.stream)
            != Some(detguest_wire::record::EventKind::Ready as u32)
        {
            return Err("RunResponse.sdk_event was not Ready".into());
        }

        let ready_snapshot = svc
            .take_snapshot(Request::new(proto::TakeSnapshotRequest {
                lease: Some(lease.clone()),
                seal_input_log: Some(true),
                capture: None,
            }))
            .await
            .map_err(|e| format!("Ready TakeSnapshot: {e}"))?
            .into_inner();
        Ok::<_, String>((lease, initial_snapshot, ready_snapshot))
    })?;

    let ready_snapshot_ref = ready_snapshot
        .snapshot
        .clone()
        .ok_or_else(|| "Ready TakeSnapshot returned no snapshot".to_string())?;
    let ready_state_hash = ready_snapshot
        .state_hash
        .as_ref()
        .ok_or_else(|| "Ready TakeSnapshot returned no state_hash".to_string())?
        .hash
        .clone();
    if ready_snapshot.machine_config_hash != config_hash.to_vec() {
        return Err("Ready TakeSnapshot machine_config_hash mismatch".into());
    }

    Ok(Some(M9LinuxReady {
        _store_rt,
        _store_handle,
        _store_dir: store_dir,
        store_root,
        store,
        svc,
        config_hash,
        initial_snapshot,
        ready_snapshot,
        ready_snapshot_ref,
        ready_state_hash,
        lease,
    }))
}

#[allow(dead_code)]
pub fn snapshot_section(
    store: &BlockingClient,
    snapshot: &dh_proto::v1::SnapshotRef,
    tag: [u8; 4],
) -> TestResult<Vec<u8>> {
    let hash: [u8; 32] = snapshot
        .hash
        .as_slice()
        .try_into()
        .map_err(|_| "snapshot ref must be 32 bytes".to_string())?;
    let container = store
        .get_snapshot(snapstore_types::SnapshotRef::from_bytes(hash))
        .map_err(|e| format!("get_snapshot: {e}"))?;
    let manifest =
        snapstore_manifest::Manifest::decode(&container).map_err(|e| format!("manifest: {e}"))?;
    let dhsnap = dh_snapshot::dhsnap::Container::parse(&manifest.device_blob.bytes)
        .map_err(|e| format!("DHSNAP parse: {e:?}"))?;
    dhsnap
        .get(tag)
        .map(|section| section.contents.to_vec())
        .ok_or_else(|| {
            format!(
                "snapshot missing DHSNAP section {}",
                std::str::from_utf8(&tag).unwrap_or("????")
            )
        })
}

#[allow(dead_code)]
pub fn input_log_payload(store: &BlockingClient, input_log_id: &[u8]) -> TestResult<Vec<u8>> {
    let id: [u8; 32] = input_log_id
        .try_into()
        .map_err(|_| format!("input log id must be 32 bytes, got {}", input_log_id.len()))?;
    let container = store
        .get_input_log(snapstore_types::LogId::from_bytes(id))
        .map_err(|e| format!("get_input_log: {e}"))?;
    let decoded = InputLogContainer::decode(&container)
        .map_err(|e| format!("input log container decode: {e}"))?;
    Ok(decoded.payload().to_vec())
}

#[allow(dead_code)]
pub async fn verify_replay_done(
    svc: &dh_worker::service::WorkerService,
    base: dh_proto::v1::SnapshotRef,
    input_log_id: Vec<u8>,
) -> TestResult<dh_proto::v1::VerifyDone> {
    use dh_proto::v1 as proto;
    use dh_proto::v1::hypervisor_worker_server::HypervisorWorker;
    use tokio_stream::StreamExt;
    use tonic::Request;

    let mut stream = svc
        .verify_replay(Request::new(proto::VerifyReplayRequest {
            base: Some(base),
            log: Some(proto::verify_replay_request::Log::InputLogId(input_log_id)),
            bisect_on_divergence: Some(false),
        }))
        .await
        .map_err(|e| format!("VerifyReplay: {e}"))?
        .into_inner();
    while let Some(progress) = stream.as_mut().next().await {
        let progress = progress.map_err(|e| format!("VerifyReplay progress: {e}"))?;
        match progress.msg {
            Some(proto::verify_replay_progress::Msg::Done(done)) => return Ok(done),
            Some(proto::verify_replay_progress::Msg::Divergence(divergence)) => {
                return Err(format!("VerifyReplay divergence: {divergence:?}"));
            }
            Some(proto::verify_replay_progress::Msg::EpochOk(_)) => {}
            None => return Err("VerifyReplay emitted empty progress message".into()),
        }
    }
    Err("VerifyReplay ended without Done".into())
}

#[allow(dead_code)]
fn require_regular_file(env_name: &str, path: &Path) -> Result<(), String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("{env_name}={} is not readable: {e}", path.display()))?;
    if !meta.is_file() {
        return Err(format!(
            "{env_name}={} must name a regular file",
            path.display()
        ));
    }
    Ok(())
}

#[allow(dead_code)]
fn require_directory(env_name: &str, path: &Path) -> Result<(), String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("{env_name}={} is not readable: {e}", path.display()))?;
    if !meta.is_dir() {
        return Err(format!(
            "{env_name}={} must name an existing directory",
            path.display()
        ));
    }
    Ok(())
}

#[allow(dead_code)]
pub fn kvm_available() -> bool {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/kvm")
        .is_ok()
}

/// The current thread id — counter overflow routing needs the real tid.
/// (Hoisted from four per-target copies, iteration-101 review.)
#[allow(dead_code)]
pub fn gettid() -> i32 {
    // SAFETY: argless syscall.
    #[allow(unsafe_code)]
    unsafe {
        libc::syscall(libc::SYS_gettid) as i32
    }
}

/// GuestMem adapter over a slot's memory map — the DeviceRail seam the
/// live joint tests share. (Hoisted from three per-target copies,
/// iteration-101 review.)
#[derive(Clone)]
#[allow(dead_code)]
pub struct VmMem(pub vm_memory::GuestMemoryMmap<()>);

impl dh_devices::ctx::GuestMem for VmMem {
    fn read(&self, gpa: u64, out: &mut [u8]) -> Result<(), dh_devices::ctx::MemError> {
        use vm_memory::Bytes;
        self.0
            .read_slice(out, vm_memory::GuestAddress(gpa))
            .map_err(|_| dh_devices::ctx::MemError)
    }
    fn write(&mut self, gpa: u64, data: &[u8]) -> Result<(), dh_devices::ctx::MemError> {
        use vm_memory::Bytes;
        self.0
            .write_slice(data, vm_memory::GuestAddress(gpa))
            .map_err(|_| dh_devices::ctx::MemError)
    }
}

impl detguest_host::GuestMem for VmMem {
    fn read(&self, gpa: u64, out: &mut [u8]) -> Result<(), detguest_host::MemError> {
        use vm_memory::Bytes;
        self.0
            .read_slice(out, vm_memory::GuestAddress(gpa))
            .map_err(|_| detguest_host::MemError::Unmapped {
                gpa,
                len: out.len(),
            })
    }

    fn write(&mut self, gpa: u64, data: &[u8]) -> Result<(), detguest_host::MemError> {
        use vm_memory::Bytes;
        self.0
            .write_slice(data, vm_memory::GuestAddress(gpa))
            .map_err(|_| detguest_host::MemError::Unmapped {
                gpa,
                len: data.len(),
            })
    }
}

/// Real store on a side runtime; the engines stay synchronous and reach
/// it via the blocking facade (the production shape).
// Each test target compiles this module independently; not every target
// uses every helper (store_durability owns its data root via
// `spawn_store_at` directly).
#[allow(dead_code)]
pub fn spawn_store_blocking() -> (
    tokio::runtime::Runtime,
    ServerHandle,
    BlockingClient,
    TempDir,
) {
    let dir = TempDir::new().expect("tempdir");
    let (rt, handle, client) = spawn_store_at(dir.path().to_path_buf(), "snapstore.sock");
    (rt, handle, client, dir)
}

/// Spawn a server instance over a CALLER-OWNED data root — the seam the
/// durability acceptance uses to restart the store over the same bytes.
/// `sock_name` keeps each instance's UDS distinct (no reliance on the
/// previous instance's socket file being unlinked).
pub fn spawn_store_at(
    data_root: std::path::PathBuf,
    sock_name: &str,
) -> (tokio::runtime::Runtime, ServerHandle, BlockingClient) {
    let socket_root = data_root.clone();
    spawn_store_at_inner(data_root, socket_root, sock_name, false)
}

/// Spawn a server with its persistent data under `data_root` while keeping
/// Unix-domain sockets under a separately owned, short-lived directory.
///
/// CI workspaces can be deep enough that placing sockets beside the store data
/// exceeds Unix `SUN_LEN` before the test reaches guest execution.
#[allow(dead_code)]
pub fn spawn_store_at_with_socket_root(
    data_root: std::path::PathBuf,
    socket_root: std::path::PathBuf,
    sock_name: &str,
) -> (tokio::runtime::Runtime, ServerHandle, BlockingClient) {
    spawn_store_at_inner(data_root, socket_root, sock_name, false)
}

#[allow(dead_code)]
pub fn spawn_store_at_with_corrupt_page_channel(
    data_root: std::path::PathBuf,
    sock_name: &str,
) -> (tokio::runtime::Runtime, ServerHandle, BlockingClient) {
    let socket_root = data_root.clone();
    spawn_store_at_inner(data_root, socket_root, sock_name, true)
}

fn spawn_store_at_inner(
    data_root: std::path::PathBuf,
    socket_root: std::path::PathBuf,
    sock_name: &str,
    corrupt_page_channel: bool,
) -> (tokio::runtime::Runtime, ServerHandle, BlockingClient) {
    let rt = tokio::runtime::Runtime::new().expect("rt");
    let uds_path = socket_root.join(sock_name);
    let page_channel_path = socket_root.join(format!("{sock_name}.pages"));
    let config = ServerConfig {
        data_root: data_root.clone(),
        grpc_tcp_addr: "127.0.0.1:0".parse().expect("addr"),
        grpc_uds_path: Some(uds_path.clone()),
        page_channel_path: Some(page_channel_path.clone()),
        http_addr: "127.0.0.1:0".parse().expect("addr"),
        pagestore: Default::default(),
        meta: Default::default(),
        page_channel: PageChannelConfig {
            ingest_queue_pages: None,
            corrupt_cross_check_for_test: corrupt_page_channel.then_some(true),
        },
        gc: Default::default(),
    };
    let (handle, uds) = rt
        .block_on(serve_for_tests(config))
        .expect("serve_for_tests");
    // Readiness probe (same shape as tests/determinism/store_joint.rs).
    let mut client = None;
    for _ in 0..50 {
        #[cfg(target_os = "linux")]
        if !page_channel_path.exists() {
            std::thread::sleep(std::time::Duration::from_millis(10));
            continue;
        }
        match BlockingClient::connect(Transport::Auto {
            uds_path: uds.clone(),
            tcp_addr: "http://127.0.0.1:1".into(),
            page_channel_path: Some(page_channel_path.clone()),
        }) {
            Ok(c) => {
                client = Some(c);
                break;
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
    (rt, handle, client.expect("store ready"))
}

/// The canonical joint-test bus: pad, clock, entropy, serial — one device
/// per DHSNAP tag the engines exercise, deterministic base order.
#[allow(dead_code)]
pub fn test_bus() -> MmioBus {
    let mut bus = MmioBus::new();
    bus.register(0xD000_1000, Box::new(PvPad::new())).unwrap();
    bus.register(CLOCK_BASE, Box::new(PvClock::new(1, 1)))
        .unwrap();
    bus.register(0xD000_3000, Box::new(PvEntropy::new()))
        .unwrap();
    bus.register(0xD000_6000, Box::new(DebugSerial::new()))
        .unwrap();
    bus
}

#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
pub fn acceptance_slot_cores(cores: Vec<u32>, minimum: usize) -> TestResult<Vec<u32>> {
    use dh_worker::slot_manager::parse_core_list;
    use std::collections::BTreeSet;
    if !kvm_available() {
        return Err("KVM must be readable and writable".into());
    }
    if cores.len() < minimum {
        return Err(format!(
            "reserved slot cores: need at least {minimum}, got {}",
            cores.len()
        ));
    }
    let online = std::fs::read_to_string("/sys/devices/system/cpu/online")
        .map_err(|_| "online core list unavailable")?;
    let online = parse_core_list(online.trim())
        .ok_or("invalid online core list")?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let status =
        std::fs::read_to_string("/proc/self/status").map_err(|_| "process affinity unavailable")?;
    let allowed = status
        .lines()
        .find_map(|l| l.strip_prefix("Cpus_allowed_list:"))
        .and_then(|s| parse_core_list(s.trim()))
        .ok_or("invalid process affinity")?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let missing: Vec<_> = cores
        .iter()
        .copied()
        .filter(|c| !online.contains(c) || !allowed.contains(c))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "reserved cores outside online/allowed intersection: {missing:?}"
        ));
    }
    Ok(cores)
}
#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
pub fn scripted_workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}
#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
pub fn scripted_workspace_path(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if path.is_absolute() {
        path.into()
    } else {
        scripted_workspace_root().join(path)
    }
}
#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
pub struct ScriptedLinuxReady {
    pub svc: dh_worker::service::WorkerService,
    pub store: BlockingClient,
    pub root: dh_proto::v1::TakeSnapshotResponse,
    pub metadata: serde_json::Value,
    pub cores: Vec<u32>,
    _store_rt: tokio::runtime::Runtime,
    _store_handle: ServerHandle,
    _store_dir: TempDir,
    _cache: TempDir,
}
#[cfg(target_arch = "x86_64")]
#[allow(dead_code)]
pub fn scripted_linux_ready_snapshot() -> TestResult<Option<ScriptedLinuxReady>> {
    use dh_proto::v1 as proto;
    use dh_proto::v1::hypervisor_worker_server::HypervisorWorker;
    use tonic::Request;
    let preflight = (|| {
        let spec = std::env::var("DH_M7_ACCEPT_SLOT_CORES").unwrap_or_else(|_| "2-5".into());
        let cores = dh_worker::slot_manager::parse_core_list(&spec)
            .ok_or("invalid reserved slot core list")?;
        const SLOT_COUNT: usize = 2;
        let selected = cores.into_iter().take(SLOT_COUNT).collect();
        let cores = acceptance_slot_cores(selected, SLOT_COUNT)?;
        let sys = dh_vmm::kvm::KvmSystem::open().map_err(|_| "KVM unavailable")?;
        if !sys.dirty_ring {
            return Err("KVM dirty rings required".into());
        }
        let cpuid = sys
            .masked_cpuid_table()
            .map_err(|_| "masked CPUID unavailable")?;
        let _counter = dh_detclock::counter::InstRetired::open_for_current_thread()
            .map_err(|_| "retired instruction counter unavailable")?;
        let fixture = scripted_workspace_path(
            std::env::var("DH_SCRIPTED_FIXTURE_DIR")
                .map_err(|_| "DH_SCRIPTED_FIXTURE_DIR required")?,
        );
        // Own immutable copies before validating provenance. A concurrent
        // fixture builder may replace its published files after this point.
        let cache = TempDir::new().map_err(|_| "private fixture cache")?;
        let staged = cache.path().join("fixture-inputs");
        std::fs::create_dir(&staged).map_err(|_| "private fixture staging directory")?;
        for name in ["bzImage", "initramfs.cpio", "fixture.json"] {
            std::fs::copy(fixture.join(name), staged.join(name))
                .map_err(|_| "copy fixture into private staging directory")?;
        }
        let output = std::process::Command::new("python3")
            .arg(scripted_workspace_root().join("ci/check-scripted-decisions-fixture.py"))
            .arg(&staged)
            .output()
            .map_err(|_| "fixture validator unavailable")?;
        if !output.status.success() {
            return Err("fixture manifest, revision or checksum validation failed".into());
        }
        let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)
            .map_err(|_| "invalid fixture validator output")?;
        Ok::<_, String>((cores, cpuid, cache, staged, metadata))
    })();
    let (cores, cpuid, cache, fixture, metadata) = match preflight {
        Ok(p) => p,
        Err(e) if std::env::var("DH_SCRIPTED_ALLOW_SKIP").as_deref() == Ok("1") => {
            eprintln!("explicit developer skip: {e}");
            return Ok(None);
        }
        Err(e) => return Err(e),
    };
    let kernel = ensure_cache_entry(&fixture.join("bzImage"), cache.path())?;
    let initramfs = ensure_cache_entry(&fixture.join("initramfs.cpio"), cache.path())?;
    let basefile = cache.path().join("base-image");
    std::fs::write(&basefile, [0; 4096]).map_err(|_| "write zero base image")?;
    let base = ensure_cache_entry(&basefile, cache.path())?;
    let mut config = dh_vmm::config::MachineConfig::new(
        128 * 1024 * 1024,
        base,
        dh_vmm::config::BootSpec::BzImage {
            kernel_hash: kernel,
            initramfs_hash: initramfs,
            cmdline: dh_vmm::config::canonicalize_bzimage_cmdline_extras(b"quiet").unwrap(),
        },
    );
    config.cpuid_table = cpuid;
    config.device_set = vec![
        dh_devices::detchannel::DEVICE_ID_DETCHANNEL,
        dh_devices::clock::DEVICE_ID_PV_CLOCK,
        dh_devices::pad::DEVICE_ID_PV_PAD,
        dh_devices::entropy::DEVICE_ID_PV_ENTROPY,
        dh_devices::blk::DEVICE_ID_PV_BLK,
        dh_devices::serial::DEVICE_ID_DEBUG_SERIAL,
    ];
    let (store_rt, store_handle, store, store_dir) = spawn_store_blocking();
    let svc = dh_worker::service::WorkerService::new(dh_worker::service::WorkerConfig {
        worker_id: "scripted-decisions-test".into(),
        slot_cores: cores.clone(),
        lease_policy: dh_worker::slot_manager::LeasePolicy::default(),
        class: proto::DeterminismClass {
            cpu_model: "fixture-test".into(),
            ..Default::default()
        },
        preflight: dh_worker::service::PreflightHealth::skipped(
            "explicit fixture prerequisites verified",
        ),
        image_identity: String::new(),
        image_cache_dir: cache.path().into(),
        snapstore: Some(Transport::Uds(store_dir.path().join("snapstore.sock"))),
        bisection_checkpoints: Default::default(),
        max_delta_chain: dh_worker::service::DEFAULT_MAX_DELTA_CHAIN,
    })
    .map_err(|_| "create scripted worker")?;
    let rt = tokio::runtime::Runtime::new().map_err(|_| "test runtime")?;
    let root = rt.block_on(async {
        let lease = svc
            .create_vm(Request::new(proto::CreateVmRequest {
                config: Some(dh_worker::proto_map::machine_config_to_proto(&config)),
                entropy_seed: vec![0x31; 32],
            }))
            .await
            .map_err(|e| format!("create fixture: {e}"))?
            .into_inner()
            .lease
            .ok_or("missing lease")?;
        let mut retired = 0;
        loop {
            let remaining = 10_000_000_000u64
                .checked_sub(retired)
                .filter(|r| *r > 0)
                .ok_or("Ready instruction budget exhausted")?;
            let run = svc
                .run(Request::new(proto::RunRequest {
                    lease: Some(lease.clone()),
                    until: Some(proto::run_request::Until::NextSdkEvent(
                        proto::NextSdkEvent {
                            stream: Some(detguest_wire::record::EventKind::Ready as u32),
                        },
                    )),
                    hard_icount_cap: remaining,
                    ..Default::default()
                }))
                .await
                .map_err(|e| format!("Ready wait: {e}"))?
                .into_inner();
            if run.icount <= retired || run.icount > 10_000_000_000 {
                return Err("Ready wait made no progress within its instruction budget".into());
            }
            retired = run.icount;
            if run.reason != i32::from(proto::StopReason::NextSdkEvent) {
                return Err("Ready wait stopped before Ready".into());
            }
            let event = run.sdk_event.ok_or("missing Ready payload")?;
            if event.stream != detguest_wire::record::EventKind::Ready as u32 {
                return Err("Ready wait returned a different event kind".into());
            }
            if event.payload.len() < 16 {
                return Err("short Ready payload".into());
            }
            let unit = u32::from_le_bytes(event.payload[..4].try_into().unwrap());
            let count = u32::from_le_bytes(event.payload[4..8].try_into().unwrap());
            if unit != 0 {
                continue;
            }
            if count < 2 {
                return Err("Ready did not publish required regions".into());
            }
            break;
        }
        let memory = svc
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
            .map_err(|e| format!("initial named region: {e}"))?
            .into_inner();
        let mut initial = vec![0; 132];
        initial[..8].copy_from_slice(&[1, 0, 0, 0, 8, 0, 0, 0]);
        initial[60..68].copy_from_slice(&0xcbf29ce484222325u64.to_le_bytes());
        if memory.chunks != vec![initial] {
            return Err("initial path model mismatch".into());
        }
        use tokio_stream::StreamExt;
        let mut backlog = svc
            .stream_guest_events(Request::new(proto::StreamGuestEventsRequest {
                lease: Some(lease.clone()),
                ..Default::default()
            }))
            .await
            .map_err(|e| format!("root backlog: {e}"))?
            .into_inner();
        while let Some(event) = backlog.next().await {
            if event.map_err(|e| format!("root event: {e}"))?.stream
                == detguest_wire::record::EventKind::InjectQuery as u32
            {
                return Err("root already queried a choice".into());
            }
        }
        let root = svc
            .take_snapshot(Request::new(proto::TakeSnapshotRequest {
                lease: Some(lease.clone()),
                seal_input_log: Some(true),
                capture: None,
            }))
            .await
            .map_err(|e| format!("seal root: {e}"))?
            .into_inner();
        svc.destroy_vm(Request::new(proto::DestroyVmRequest { lease: Some(lease) }))
            .await
            .map_err(|e| format!("destroy root: {e}"))?;
        if root
            .snapshot
            .as_ref()
            .is_none_or(|snapshot| snapshot.hash.len() != 32)
            || root
                .state_hash
                .as_ref()
                .is_none_or(|state| state.hash.len() != 32)
            || root.machine_config_hash
                != config
                    .config_hash()
                    .map_err(|_| "fixture config hash")?
                    .to_vec()
        {
            return Err("sealed root metadata missing or mismatched".into());
        }
        Ok::<_, String>(root)
    })?;
    Ok(Some(ScriptedLinuxReady {
        svc,
        store,
        root,
        metadata,
        cores,
        _store_rt: store_rt,
        _store_handle: store_handle,
        _store_dir: store_dir,
        _cache: cache,
    }))
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::{M9LinuxArtifacts, M9_LINUX_ARTIFACT_ENV_VARS};
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn m9_artifact_lookup_reports_all_missing_vars() {
        let err = M9LinuxArtifacts::from_lookup("linux-ready", |_| None).unwrap_err();
        for name in M9_LINUX_ARTIFACT_ENV_VARS {
            assert!(err.contains(name), "error did not mention {name}: {err}");
        }
        assert!(err.contains("*_ALLOW_SKIP=1"));
    }

    #[test]
    fn m9_artifact_lookup_accepts_all_required_vars() {
        let artifacts = M9LinuxArtifacts::from_lookup("linux-ready", |name| {
            Some(OsString::from(format!("/tmp/{name}")))
        })
        .unwrap();
        assert_eq!(artifacts.bzimage, PathBuf::from("/tmp/DH_M9_BZIMAGE"));
        assert_eq!(
            artifacts.image_cache,
            PathBuf::from("/tmp/DH_M9_IMAGE_CACHE")
        );
    }
}
