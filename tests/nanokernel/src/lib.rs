//! Nanokernel test guests (ARCH §1): the built ELF images plus the BootInfo
//! ABI shared between dh-vmm's loader and the guests' crt0.
//!
//! THIS MODULE IS THE CANONICAL BootInfo BINARY LAYOUT. ARCH §2.3 names
//! the struct ("versioned, carrying mem_size, MMIO base, cmdline bytes")
//! but defines no offsets — the loader (bead s0p: PT_LOAD loader, identity
//! page tables, direct 64-bit entry) must consume these constants, not
//! restate them. The asm side lives in include/bootinfo.inc; an
//! integration test parses that file and fails on any drift.
//!
//! LOADER CONTRACT (bead s0p): nanokernel ELFs carry PT_LOAD segments with
//! p_memsz > p_filesz (.bss holds BOOT_INFO_PTR and the 16 KiB stack) —
//! the loader MUST zero-fill [filesz, memsz), or crt0's stack and the
//! guests' zeroed-.bss assumption are garbage.

/// BootInfo magic: "DHBI" as little-endian bytes.
pub mod image;

pub const BOOTINFO_MAGIC: u32 = u32::from_le_bytes(*b"DHBI");
pub const BOOTINFO_VERSION: u32 = 1;

/// Field offsets within the BootInfo page (see include/bootinfo.inc).
pub const BOOTINFO_OFF_MAGIC: usize = 0x00;
pub const BOOTINFO_OFF_VERSION: usize = 0x04;
pub const BOOTINFO_OFF_MEM_SIZE: usize = 0x08;
pub const BOOTINFO_OFF_MMIO_BASE: usize = 0x10;
pub const BOOTINFO_OFF_CMDLINE_LEN: usize = 0x18;
pub const BOOTINFO_OFF_CMDLINE: usize = 0x20;

/// Guest load address (link.ld); e_entry of every nanokernel ELF.
pub const NANOKERNEL_LOAD_ADDR: u64 = 0x10_0000;

/// The pipeline-proof guest: checks BootInfo, reports 'K'/'B' on the debug
/// serial port, parks in HLT (see asm/pipeline_smoke.asm).
pub fn pipeline_smoke_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/pipeline_smoke.elf"))
}

/// The M2/M3 long-runner (see asm/landing_loop.asm): an LCG loop touching
/// a 64 KiB ring buffer, 'L' on serial when done. Iteration count comes
/// from the BootInfo cmdline's leading ASCII decimal digits (no digits or
/// "0" → [`LANDING_LOOP_DEFAULT_ITERS`]).
pub fn landing_loop_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/landing_loop.elf"))
}

/// Loop-body instructions per iteration — the harness computes expected
/// icounts as `8 * iters + offset`. The offset (crt0 + prologue + parse +
/// `align 16` pad NOPs + epilogue) is deterministic but VARIES WITH THE
/// CMDLINE: the parse loop retires per digit, so calibrate per cmdline
/// string, not once globally.
pub const LANDING_LOOP_INSTRS_PER_ITER: u64 = 8;

/// Iterations when the cmdline carries none: 12.5M × 8 = 100M loop
/// instructions (the M2 landing test budget).
pub const LANDING_LOOP_DEFAULT_ITERS: u64 = 12_500_000;

/// The M0 boot-path stub (see asm/hello.asm): "HELLO\n" on debug serial,
/// then the HLT park. dh-cli's boot subcommand (bead 1mz) accepts M0 with
/// this guest.
pub fn hello_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/hello.elf"))
}

/// Interrupt-window test guest: five NOPs with IF=0, STI, spin (see
/// asm/sti_window.asm) — inject.rs's live deferral coverage.
pub fn sti_window_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/sti_window.elf"))
}

/// Wall-clock backstop probe A guest (see asm/idle_hlt.asm): STI then an
/// idle HLT park — the epoll-parked-agent shape. Must exit to userspace
/// (GuestHalted), never wedge inside KVM_RUN.
pub fn idle_hlt_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/idle_hlt.elf"))
}

/// Wall-clock backstop probe B guest (see asm/mwait_park.asm):
/// MONITOR/MWAIT then a PAUSE spin — the best known attempt at a non-HLT
/// zero-retirement block. Every branch returns from KVM_RUN.
pub fn mwait_park_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/mwait_park.elf"))
}

/// The M3 interrupt guest (see asm/timer_guest.asm): IDT with recording
/// ISRs for vectors 0x40/0x41, STI by default ("mask" keeps IF=0; "arm"
/// is the full MMIO arming loop awaiting the device-bus run loop).
pub fn timer_guest_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/timer_guest.elf"))
}

/// timer_guest's delivery table GPA: u64 count, then one vector byte per
/// delivery in order. Mirrors the asm %define (drift-tested).
pub const TIMER_GUEST_TABLE_GPA: u64 = 0x20_0000;

/// pad_echo (bead 29a): the M5 record/replay guest — bumps FRAME_COUNTER
/// each fake frame, polls PAD0, records (frame, pad0) to the RAM table,
/// echoes pad0's low byte to serial. Polling only (no IDT/STI).
pub fn pad_echo_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/pad_echo.elf"))
}

/// pad_echo's observation table GPA: u64 count, then 8 bytes per frame =
/// frame u32 LE | pad0 u32 LE. Mirrors the asm %define (drift-tested).
pub const PAD_ECHO_TABLE_GPA: u64 = 0x30_0000;
/// Bytes per table entry (frame u32 + pad0 u32).
pub const PAD_ECHO_ENTRY_BYTES: u64 = 8;
/// Ring capacity in entries (2^16): the count at offset 0 is MONOTONE
/// and never wraps; entry i lives at slot (i & (CAPACITY-1)), so the
/// header + ring end at 0x38_0008 regardless of frame pacing — the
/// table can never collide with the device_exercise channel at
/// 0x40_0000 (2^17 would have overlapped it by the header's 8 bytes).
pub const PAD_ECHO_TABLE_CAPACITY: u64 = 1 << 16;
/// Busy iterations between frames (7 instructions each) — the fixed
/// pacing that makes frame boundaries icount-deterministic. Mirrors the
/// asm %define (drift-tested).
pub const PAD_ECHO_PACE_ITERS: u64 = 64;

/// entropy_draw (bead dy8): the M4 ENTR-golden guest — an infinite loop
/// of 16-byte draws through the real pv-entropy MMIO doorbell path,
/// raw output ringed at the table below. STATUS!=OK halts loudly.
pub fn entropy_draw_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/entropy_draw.elf"))
}

/// entropy_draw's ring GPA: u64 MONOTONE count, then CAPACITY slots of
/// DRAW_BYTES raw draw output; draw i at slot (i & (CAPACITY-1)).
/// Mirrors the asm %defines (drift-tested).
pub const ENTROPY_DRAW_TABLE_GPA: u64 = 0x50_0000;
pub const ENTROPY_DRAW_BYTES: u64 = 16;
pub const ENTROPY_DRAW_RING_CAPACITY: u64 = 1 << 15;
/// Draws per batch: the guest HLTs after each batch (an exact, zero-skid
/// exit), so the harness never needs a PMI landing inside MMIO-dense
/// code. Mirrors the asm %define (drift-tested).
pub const ENTROPY_DRAW_BATCH: u64 = 256;

/// mmio_stepper (bead 4a3): the landing-vs-MMIO probe guest — 400
/// iterations of {imm dword MMIO write, 8-byte reg MMIO write, MMIO
/// read, 16 nops} then a hlt park. 18 retirements per iteration — the
/// 16 nops plus sub+jnz; the three MMIO instructions are emulated and
/// never retire.
pub fn mmio_stepper_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/mmio_stepper.elf"))
}

/// mmio_irq_stepper (bead ife): mmio_stepper's emulated-MMIO cluster
/// plus an IDT/STI and recording ISRs for vectors 0x40/0x41.
pub fn mmio_irq_stepper_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/mmio_irq_stepper.elf"))
}

/// mmio_irq_stepper's delivery table GPA: u64 count, then one vector byte
/// per delivery in order. Mirrors the asm %define (drift-tested).
pub const MMIO_IRQ_STEPPER_TABLE_GPA: u64 = 0x21_0000;

/// page_dirtier (bead 28i): writes one byte to each of 3072 consecutive
/// pages starting at the GPA below, then parks in HLT — the dirty-ring
/// chaos load (3x a 1024-entry ring).
pub fn page_dirtier_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/page_dirtier.elf"))
}
pub const PAGE_DIRTIER_START_GPA: u64 = 0x20_0000;
pub const PAGE_DIRTIER_PAGES: u64 = 3072;

/// The serial bytes hello emits before parking.
pub const HELLO_SERIAL_OUTPUT: &[u8] = b"HELLO\n";

/// The M1 acceptance guest (see asm/device_exercise.asm): exercises
/// pv-clock, pv-entropy, pv-pad, pv-blk, and the detchannel (CHANNEL_INIT
/// + one ring-W Beacon + doorbell), one serial progress byte per stage.
pub fn device_exercise_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/device_exercise.elf"))
}

/// Full-success serial output of the device-exercise guest; a lowercase
/// stage letter anywhere means that stage failed and the guest parked.
pub const DEVICE_EXERCISE_OK_SEQUENCE: &[u8] = b"CEPBDX";

/// Channel page GPA the device-exercise guest donates (2 MiB-aligned;
/// requires mem_size >= this + 2 MiB) and the Beacon id it emits.
pub const DEVICE_EXERCISE_CHANNEL_GPA: u64 = 0x40_0000;
pub const DEVICE_EXERCISE_BEACON_ID: u32 = 0xB33F;

/// The M6 capture-engine fixture guest (bead 4ws; see
/// asm/capture_fixture.asm): the only region-manifest producer until
/// guest-sdk lands in Phase 3. Fills a D7-sized framebuffer (229,376 B =
/// stride 1024 × height 224) with a known pattern, publishes a manifest
/// with that single FRAMEBUFFER-flagged region, then CHANNEL_INITs so
/// the host snapshots the manifest at attach. layout_version comes from
/// the cmdline's leading ASCII decimal digits (no digits, empty, or "0"
/// → the default) — the bumpable knob the C2 FAILED_PRECONDITION test
/// turns. The region is raw pattern bytes with no in-region header,
/// matching the D7 layout_version-1 contract the worker keys geometry
/// on; it serves C2/C5 and the GetFramebuffer/CaptureSpec layout paths.
pub fn capture_fixture_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/capture_fixture.elf"))
}

/// Full-success serial output of the capture fixture ('F' manifest
/// published, 'D' CHANNEL_INIT ok, 'X' done); a lowercase letter means
/// that stage failed and the guest parked.
pub const CAPTURE_FIXTURE_OK_SEQUENCE: &[u8] = b"FDX";

/// Channel page GPA the capture fixture donates (2 MiB-aligned, same
/// canonical header/ring layout as device_exercise — see
/// [`DEVICE_EXERCISE_RING_DESCS`]).
pub const CAPTURE_FIXTURE_CHANNEL_GPA: u64 = 0x40_0000;

/// The published FRAMEBUFFER region: one contiguous extent right after
/// the channel page, sized to the D7 layout_version-1 contract
/// (stride 1024 × height 224 = 229,376 B). Requires mem_size >= GPA + BYTES.
pub const CAPTURE_FIXTURE_FB_GPA: u64 = 0x60_0000;
pub const CAPTURE_FIXTURE_FB_BYTES: u64 = 0x3_8000;

/// Known framebuffer content: qword j (little-endian, j in
/// 0..BYTES/8) holds `FB_QWORD_BASE + j` — capture tests recompute the
/// expected bytes from this. Mirrors the asm %define (drift-tested).
pub const CAPTURE_FIXTURE_FB_QWORD_BASE: u64 = 0xFB00_0000_0000_0000;

/// The manifest entry the fixture publishes (slot 0): name, flags, and
/// the layout_version used when the cmdline carries no digits.
pub const CAPTURE_FIXTURE_REGION_NAME: &[u8] = b"framebuffer";
pub const CAPTURE_FIXTURE_DEFAULT_LAYOUT_VERSION: u32 = 1;

/// The M5 NET_RX landing guest (bead fbr; see asm/net_loopback.asm):
/// publishes an RX buffer, TXes one known frame through the pv-net
/// loopback doorbell, spins polling RX_LEN (bounded — 'r' on a harness
/// that never delivers), verifies the delivered payload byte-identical,
/// clears RX_LEN. Polling only (RX_VECTOR 0): the M5 demo path.
pub fn net_loopback_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/net_loopback.elf"))
}

/// Full-success serial output ('T' TX ok, 'R' delivered, 'X' payload
/// verified); a lowercase letter means that stage failed and parked.
pub const NET_LOOPBACK_OK_SEQUENCE: &[u8] = b"TRX";

/// Fixed buffer GPAs and the known-frame parameters (the czq harness
/// recomputes the frame: byte i = (BYTE_BASE + i) & 0xFF). Mirror the
/// asm %defines (drift-tested).
pub const NET_LOOPBACK_TX_GPA: u64 = 0x20_0000;
pub const NET_LOOPBACK_RX_GPA: u64 = 0x21_0000;
pub const NET_LOOPBACK_RX_CAP: u32 = 2048;
pub const NET_LOOPBACK_FRAME_LEN: u32 = 64;
pub const NET_LOOPBACK_FRAME_BYTE_BASE: u8 = 0x5A;

/// The frame exactly as the guest builds it.
pub fn net_loopback_frame() -> Vec<u8> {
    (0..NET_LOOPBACK_FRAME_LEN)
        .map(|i| (u32::from(NET_LOOPBACK_FRAME_BYTE_BASE) + i) as u8)
        .collect()
}

/// The M5 at_frame/frame_budget acceptance guest (bead r2y; see
/// asm/fake_frames.asm): a pure fake-frame emitter — reads the device's
/// ABSOLUTE FRAME_COUNTER at entry (the normal restore path restores
/// registers + PADD together; the read adds defense-in-depth and lets a
/// harness pre-seed the counter before a fresh boot, §6.4), emits one
/// 'G' boot marker, then bumps FRAME_COUNTER forever on the fixed
/// pad_echo pace cadence. No pad polling, no RAM table: the FRAME_MARK
/// table is the observable.
pub fn fake_frames_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/fake_frames.elf"))
}

/// The single serial byte fake_frames emits after its initial
/// FRAME_COUNTER read, before the first bump.
pub const FAKE_FRAMES_BOOT_MARKER: u8 = b'G';

/// Busy iterations between frames (7 instructions each) — the same
/// fixed cadence as [`PAD_ECHO_PACE_ITERS`]. Mirrors the asm %define
/// (drift-tested).
pub const FAKE_FRAMES_PACE_ITERS: u64 = 64;

/// detchannel_frames: emits a ring-W FrameMark, rings the W doorbell, then
/// writes pv-pad FRAME_COUNTER for every frame. This is the public regression
/// fixture for worker-side frame-budget progress through detchannel drain.
pub fn detchannel_frames_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/detchannel_frames.elf"))
}

/// The fixture emits this serial byte after CHANNEL_INIT succeeds; lowercase
/// `d` means detchannel setup failed and the guest parked.
pub const DETCHANNEL_FRAMES_READY_MARKER: u8 = b'D';
pub const DETCHANNEL_FRAMES_CHANNEL_GPA: u64 = 0x40_0000;
pub const DETCHANNEL_FRAMES_RING_DESCS: [(u32, u32); 4] = DEVICE_EXERCISE_RING_DESCS;
pub const DETCHANNEL_FRAMES_RECORD_LEN: u16 = 24;
pub const DETCHANNEL_FRAMES_EVENT_KIND: u8 = 13;
pub const DETCHANNEL_FRAMES_DOORBELL_MASK: u32 = 2;
pub const DETCHANNEL_FRAMES_PACE_ITERS: u64 = 64;

/// The counting-semantics guest (bead d34; ARCH §3.1 empirics, M2):
/// emits an 'S' marker OUT, executes EXACTLY 1,000 instructions (by
/// construction — assembly fails otherwise), then an 'E' marker OUT.
/// The region includes the §3.1 cases: REP MOVSB (retires as one),
/// CPUID, an MMIO-exiting read (pv-clock VNS) and write (debug-serial
/// THR mirror, byte 'M'), taken/not-taken branches, a runtime loop.
pub fn counting_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/counting.elf"))
}

/// Instructions strictly between the marker OUTs.
pub const COUNTING_REGION_INSTRS: u64 = 1000;
/// VM-exiting instructions inside the region: CPUID, the pv-clock MMIO
/// read, the serial-THR-mirror MMIO write.
pub const COUNTING_EXIT_INSTRS_IN_REGION: u64 = 3;
/// Counter delta between the S-OUT exit moment and the E-OUT exit
/// moment. PER-DETERMINISM-CLASS CONSTANT — measured on the lab box's
/// kvm-intel class ONLY (15+ cold boots bit-identical, stable across
/// cores/processes/load); other vendors/microcode may differ and MUST
/// re-measure, never trust 997 cross-class (§3.1 empirics rule):
///
/// A VM-exiting instruction (PIO OUT, CPUID, MMIO access) exits BEFORE
/// it retires, and KVM completes it host-side by skipping RIP — with
/// exclude_host=1 the guest counter therefore retires it ZERO times,
/// not once. (ARCH §3.1 originally claimed "retire exactly once, on
/// the resume that completes them"; the vendored doc now records the
/// measured rule.) Determinism is unaffected
/// (the semantics are bit-stable and replay identically); only the
/// attribution arithmetic changes:
///
///   window = region (1,000) − its exiting instructions (3) = 997
///   (the S OUT contributes 0 for the same reason; the E OUT has not
///   exited-and-completed inside the window either way).
pub const COUNTING_DELTA_AT_OUT_EXITS: u64 =
    COUNTING_REGION_INSTRS - COUNTING_EXIT_INSTRS_IN_REGION;
pub const COUNTING_MARK_START: u8 = b'S';
pub const COUNTING_MARK_END: u8 = b'E';
/// Byte the region's MMIO write stores to the debug-serial THR mirror.
pub const COUNTING_MMIO_THR_BYTE: u8 = b'M';
/// GPA of that THR-mirror store (MMIO base + serial window + THR slot).
pub const COUNTING_MMIO_THR_GPA: u64 = 0xD000_6008;
/// RCX for the region's REP MOVSB (bytes copied; retires as ONE).
pub const COUNTING_REP_BYTES: u64 = 256;

/// The REP-string landing torture guest (bead 8g1): endless 6-instruction
/// loop around a 64-byte REP MOVSB, with RCX as a built-in mid-REP
/// detector — RCX is 64 exactly at the REP start, 0 everywhere else, and
/// any other value at a landed boundary is a §3.2 violation.
pub fn rep_loop_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/rep_loop.elf"))
}

/// Retired instructions per rep_loop iteration (REP MOVSB counts 1).
pub const REP_LOOP_INSTRS_PER_ITER: u64 = 6;
/// The REP's byte count: RCX at a REP-start boundary; 0 anywhere else.
pub const REP_LOOP_RCX_AT_REP_START: u64 = 64;

/// The SSE probe (bead ttk): SSE2 integer ops under the loader's
/// CR4.OSFXSR; prints 'V' on the expected vector result ('v' on a
/// wrong value; a #UD triple-faults loudly instead).
pub fn sse_probe_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/sse_probe.elf"))
}

/// The ring descriptors the guest writes at header offset 0x10, in C, I,
/// A, W order as (offset, size). Mirrors the asm dword stores — the
/// channel_interop test attaches a page built from THESE values through
/// the real detguest-host code, so a drift here or in the asm fails CI.
/// (W size is 0x100000: ring sizes are normatively powers of two; the
/// guest-sdk layout table once printed 0x1E0000 — fixed in the vendored
/// copy, upstream tracked.)
pub const DEVICE_EXERCISE_RING_DESCS: [(u32, u32); 4] = [
    (0x8000, 0x4000),
    (0xC000, 0x4000),
    (0x1_0000, 0x1_0000),
    (0x2_0000, 0x10_0000),
];

/// Focused scripted query / frame / pad-gate fixture for worker service tests.
pub fn scripted_capture_fixture_elf() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/scripted_capture_fixture.elf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_spells_dhbi() {
        assert_eq!(BOOTINFO_MAGIC, 0x4942_4844);
        assert_eq!(&BOOTINFO_MAGIC.to_le_bytes(), b"DHBI");
    }

    #[test]
    fn elves_are_embedded_and_nonempty() {
        assert!(!pipeline_smoke_elf().is_empty());
        assert!(!landing_loop_elf().is_empty());
        assert!(!device_exercise_elf().is_empty());
        assert!(!capture_fixture_elf().is_empty());
        assert!(!net_loopback_elf().is_empty());
        assert!(!fake_frames_elf().is_empty());
        assert!(!hello_elf().is_empty());
        assert!(!sti_window_elf().is_empty());
        assert!(!timer_guest_elf().is_empty());
        assert!(!counting_elf().is_empty());
    }

    #[test]
    fn default_iters_hit_the_100m_budget() {
        assert_eq!(
            LANDING_LOOP_INSTRS_PER_ITER * LANDING_LOOP_DEFAULT_ITERS,
            100_000_000
        );
    }
}
