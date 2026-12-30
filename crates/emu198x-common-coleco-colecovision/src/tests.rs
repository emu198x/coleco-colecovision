struct TestNtsc;
struct TestPal;
impl Board for TestNtsc {
    const REGION: CvRegion = CvRegion::Ntsc;
    const VDP_REGION: VdpRegion = VdpRegion::Ntsc;
    const PSG_CLOCK_HZ: u32 = 3_579_545;
    const TSTATES_PER_FRAME: u64 = 228 * 262;
    const FRAMEBUFFER_HEIGHT: u32 = 240;
}
impl Board for TestPal {
    const REGION: CvRegion = CvRegion::Pal;
    const VDP_REGION: VdpRegion = VdpRegion::Pal;
    const PSG_CLOCK_HZ: u32 = 3_579_545;
    const TSTATES_PER_FRAME: u64 = 228 * 313;
    const FRAMEBUFFER_HEIGHT: u32 = 288;
}

use super::*;

#[test]
fn native_frame_stops_at_the_chip_wrap_after_partial_stepping() {
    fn check<B: Board>() {
        let mut machine = CvCore::<B>::new(empty_bios(), vec![]);
        let line = |m: &CvCore<B>| m.state.vdp.scanline();
        for _ in 0..37 {
            machine.tick_cpu_cycle();
        }
        for _ in 0..4 {
            let bytes = postcard::to_allocvec(&machine).expect("encode partial state");
            let mut direct: CvCore<B> = postcard::from_bytes(&bytes).expect("restore control");
            let start = direct.state.cpu_cycles;
            loop {
                let before = line(&direct);
                direct.tick_cpu_cycle();
                assert!(
                    direct.state.cpu_cycles - start < 200_000,
                    "control must wrap"
                );
                if line(&direct) < before {
                    break;
                }
            }
            let (ticks, completed) = machine.run_native_frame();
            assert!(completed);
            assert_eq!(
                ticks,
                direct.state.cpu_cycles - start,
                "elapsed time must match the chip event"
            );
            assert_eq!(
                line(&machine),
                0,
                "raster must wrap, not merely consume a nominal budget"
            );
            assert_eq!(machine.state.cpu_cycles, direct.state.cpu_cycles);
            // A debugger can leave us partway through the next field.
            for _ in 0..53 {
                machine.tick_cpu_cycle();
            }
        }
    }
    check::<TestNtsc>();
    check::<TestPal>();
}

fn empty_bios() -> Vec<u8> {
    // 8 KB of NOPs followed by a JR to itself at $0008 — gives the
    // CPU something legal to execute so the smoke tests don't crash
    // on stray opcodes even though we don't have a real BIOS.
    let mut bios = vec![0u8; 8192];
    // JR -2 at $0008 ($18 $FE) — infinite tight loop.
    bios[0x0008] = 0x18;
    bios[0x0009] = 0xFE;
    bios
}

/// Save-state must capture LIVE machine state (Z80 + TMS9918 VDP + SN76489
/// PSG + RAM), not cold-boot from the BIOS/cart. Serialise, advance (so the
/// state differs), then deserialise the first snapshot and confirm
/// re-serialising it is byte-identical — every stateful field across all
/// three chips round-trips, including the VDP's 16 KB VRAM.
#[test]
fn snapshot_round_trips_live_state() {
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    cv.run_frame();
    cv.poke(0x6100, 0xA5); // a work-RAM byte to carry across the snapshot
    cv.run_frame();
    let s1 = postcard::to_allocvec(&cv).expect("encode snapshot");

    cv.run_frame(); // advance past the snapshot point
    let s2 = postcard::to_allocvec(&cv).expect("encode again");
    assert_ne!(s1, s2, "running a frame should change the serialised state");

    let restored: CvCore<TestNtsc> = postcard::from_bytes(&s1).expect("decode snapshot");
    let s3 = postcard::to_allocvec(&restored).expect("re-encode restored");
    assert_eq!(
        s1, s3,
        "restore should reproduce the snapshot state exactly"
    );
}

#[test]
fn ntsc_frame_returns_expected_cpu_cycles() {
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    let cycles = cv.run_frame();
    assert_eq!(cycles, NTSC_CPU_CYCLES_PER_FRAME);
    assert_eq!(cv.frame_count(), 1);
}

#[test]
fn pal_frame_returns_expected_cpu_cycles() {
    let mut cv = CvCore::<TestPal>::new(empty_bios(), vec![]);
    let cycles = cv.run_frame();
    assert_eq!(cycles, PAL_CPU_CYCLES_PER_FRAME);
}

#[test]
fn vdp_runs_at_three_dots_per_two_tstates() {
    // 3:2 phase, not 3:1: 4 T-states are 8 half-cycles, which add 24 phase
    // units (3 per half-cycle); each dot consumes 4 → 6 dots, 0 remainder
    // (well within one 342-dot line, so the scanline shouldn't advance yet).
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    let start = cv.state.vdp.scanline();
    for _ in 0..4 {
        cv.tick_cpu_cycle();
    }
    assert_eq!(cv.state.vdp_phase, 0);
    assert_eq!(cv.state.vdp.scanline(), start);
}

#[test]
fn one_frame_of_tstates_is_exactly_one_vdp_frame() {
    // 228×262 T-states × 3/2 = 342×262 dots = one full NTSC frame,
    // so the VDP scanline returns to where it started. A 3:1 ratio would
    // run the VDP ~1.5 frames in this budget.
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    let start = cv.state.vdp.scanline();
    for _ in 0..NTSC_CPU_CYCLES_PER_FRAME {
        cv.tick_cpu_cycle();
    }
    assert_eq!(cv.state.vdp.scanline(), start);
    assert_eq!(cv.state.vdp_phase, 0);
}

#[test]
fn many_frames_complete_without_panic() {
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    for _ in 0..60 {
        cv.run_frame();
    }
    assert_eq!(cv.frame_count(), 60);
}

/// A BIOS that turns the VDP's frame interrupt on or off, then loops with the
/// CPU's interrupts disabled. Its NMI handler counts frames at $6000.
fn frame_counting_bios(vdp_register_1: u8) -> Vec<u8> {
    let mut bios = empty_bios();
    let start = [
        0xF3, // DI
        0x31,
        0x00,
        0x64, // LD SP,$6400
        0x3E,
        vdp_register_1,
        0xD3,
        0xBF, // register 1 ...
        0x3E,
        0x81,
        0xD3,
        0xBF, // ... is set
        0x18,
        0xFE, // JR $
    ];
    bios[..start.len()].copy_from_slice(&start);
    let handler = [
        0xF5, // PUSH AF
        0xDB, 0xBF, // IN A,($BF): acknowledge
        0x3A, 0x00, 0x60, // LD A,($6000)
        0x3C, // INC A
        0x32, 0x00, 0x60, // LD ($6000),A
        0xF1, // POP AF
        0xED, 0x45, // RETN
    ];
    bios[0x66..0x66 + handler.len()].copy_from_slice(&handler);
    bios
}

#[test]
fn frame_interrupt_is_not_maskable_by_the_cpu() {
    let mut cv = CvCore::<TestNtsc>::new(frame_counting_bios(0xE0), vec![]);
    for _ in 0..10 {
        cv.run_frame();
    }
    assert_eq!(cv.peek(0x6000), 10);
}

#[test]
fn the_vdp_can_turn_the_frame_interrupt_off() {
    let mut cv = CvCore::<TestNtsc>::new(frame_counting_bios(0xC0), vec![]);
    for _ in 0..10 {
        cv.run_frame();
    }
    assert_eq!(cv.peek(0x6000), 0);
}

#[test]
fn each_joystick_control_has_its_own_line() {
    type Press = fn(&mut CvController);
    let press: [(Press, u8); 5] = [
        (|c| c.up = true, 0x01),
        (|c| c.right = true, 0x02),
        (|c| c.down = true, 0x04),
        (|c| c.left = true, 0x08),
        (|c| c.left_button = true, 0x40),
    ];
    for (set, line) in press {
        let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
        cv.io_write(0xC0, 0);
        set(cv.controller1_mut());
        assert_eq!((cv.io_read(0xFC), cv.io_read(0xFF)), (!line, 0xFF));
        let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
        cv.io_write(0xC0, 0);
        set(cv.controller2_mut());
        assert_eq!((cv.io_read(0xFC), cv.io_read(0xFF)), (0xFF, !line));
    }
}

#[test]
fn joystick_mode_toggle_via_io() {
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    assert!(!cv.state.joystick_mode);
    cv.io_write(0xC0, 0xFF);
    assert!(cv.state.joystick_mode);
    cv.io_write(0x80, 0xFF);
    assert!(!cv.state.joystick_mode);
}

#[test]
fn keypad_read_routes_to_correct_controller() {
    let mut cv = CvCore::<TestNtsc>::new(empty_bios(), vec![]);
    cv.state.controller1.keypad = Some(KeypadKey::K5);
    cv.state.controller2.keypad = Some(KeypadKey::K7);
    // bit 1 = 0 → controller 1.
    let c1 = cv.io_read(0xE0);
    // bit 1 = 1 → controller 2.
    let c2 = cv.io_read(0xE2);
    assert_eq!(c1 & 0x0F, KeypadKey::K5.encode());
    assert_eq!(c2 & 0x0F, KeypadKey::K7.encode());
}

/// Run two machines through the same random program: one with
/// [`CvCore::run_ahead`], one stepping every chip.
#[test]
fn running_ahead_matches_stepping_every_chip() {
    let (mut frames, mut interrupts, mut heard) = (0, 0, 0);
    for seed in 1..=12_u64 {
        let mut state = 0x5EED_3713 * seed;
        let mut rng = move |n: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 20) % n
        };
        let (f, i, h) = if seed % 2 == 0 {
            race::<TestNtsc>(seed, &mut rng)
        } else {
            race::<TestPal>(seed, &mut rng)
        };
        frames += f;
        interrupts += i;
        heard += h;
    }
    assert!(
        frames > 60 && interrupts > 120 && heard > 10_000,
        "too little: {frames} frames, {interrupts} interrupts, {heard} samples"
    );
}

/// How much happened: frames, interrupts and samples that were not silent.
fn race<B: Board>(seed: u64, rng: &mut impl FnMut(u64) -> u64) -> (u32, u32, usize) {
    let (mut frames, mut heard) = (0, 0);
    let rom = random_rom(rng);
    let make = || CvCore::<B>::new(rom.clone(), vec![]);
    let (mut ahead, mut stepped) = (make(), make());
    for turn in 0..900 {
        let limit = [1 + rng(8), 1 + rng(300), 1 + rng(9_000)][rng(3) as usize];
        let target = ahead.state.cpu_cycles + limit;
        ahead.state.native_frame_ready = false;
        stepped.state.native_frame_ready = false;
        while ahead.state.cpu_cycles < target && !ahead.state.native_frame_ready {
            ahead.run_ahead(target - ahead.state.cpu_cycles);
        }
        while stepped.state.cpu_cycles < target && !stepped.state.native_frame_ready {
            stepped.tick_cpu_cycle();
        }
        let place = |m: &CvCore<B>| {
            (
                m.state.cpu_cycles,
                m.state.native_frame_ready,
                m.state.cadence_hc,
            )
        };
        assert_eq!(
            place(&ahead),
            place(&stepped),
            "seed {seed}, turn {turn}: where it stopped"
        );
        assert!(
            postcard::to_allocvec(&ahead).expect("saves")
                == postcard::to_allocvec(&stepped).expect("saves"),
            "seed {seed}, turn {turn}: saved state"
        );
        assert!(
            ahead.framebuffer() == stepped.framebuffer(),
            "seed {seed}, turn {turn}: picture"
        );
        if stepped.state.native_frame_ready || rng(20) == 0 {
            frames += u32::from(stepped.state.native_frame_ready);
            let sound = stepped.take_audio_buffer();
            assert_eq!(ahead.take_audio_buffer(), sound);
            heard += sound.iter().filter(|&&sample| sample != 0.0).count();
        }
    }
    let pc = stepped.state.cpu.regs.pc;
    assert!(pc < 0x2000, "seed {seed} left its program: {pc:04X}");
    let interrupts = u32::from(u16::from_le_bytes([
        stepped.mem_read(0x7200),
        stepped.mem_read(0x7201),
    ]));
    (frames, interrupts, heard)
}

/// Random use of the VDP, PSG and controllers, with delays and HALTs, under the
/// VDP's interrupt.
fn random_rom(rng: &mut impl FnMut(u64) -> u64) -> Vec<u8> {
    fn out(code: &mut Vec<u8>, port: u8, value: u8) {
        code.extend([0x3E, value, 0xD3, port]); // LD A,value : OUT (port),A
    }
    let mut rom = vec![0; 0x2000];
    rom[..3].copy_from_slice(&[0xC3, 0x00, 0x01]); // JP $0100
    let mut code = vec![0x31, 0xF0, 0x73]; // LD SP,$73F0
    for value in [0xE0, 0x81] {
        out(&mut code, 0xBF, value); // Display and VDP interrupt on
    }
    code.push(0xFB); // EI
    let start = 0x100 + code.len() as u16;
    while code.len() < 0x1A00 {
        match rng(16) {
            0 | 1 => out(&mut code, 0xBE, rng(256) as u8), // VRAM
            2 | 3 => {
                // A VDP register, with its interrupt mostly on, or an address
                let register = rng(8) as u8;
                let value = match register {
                    1 => [0x60, 0x60, 0x60, 0x40][rng(4) as usize] | rng(4) as u8,
                    _ => rng(256) as u8,
                };
                let command = [0x80 | register, rng(0x80) as u8][rng(2) as usize];
                out(&mut code, 0xBF, value);
                out(&mut code, 0xBF, command);
            }
            4 | 5 => out(&mut code, 0xFF, rng(256) as u8), // PSG
            6 | 7 => {
                let ports = [0xBE, 0xBF, 0xFC, 0xFF];
                let port = ports[rng(ports.len() as u64) as usize];
                code.extend([0xDB, port, 0x32, rng(256) as u8, 0x70]);
            }
            8 => {
                // Make sure of an interrupt, then HALT: DI : IN A,(status)
                code.extend([0xF3, 0xDB, 0xBF]);
                for value in [0xE0, 0x81] {
                    out(&mut code, 0xBF, value);
                }
                code.extend([0xFB, 0x76]); // EI : HALT
            }
            9 => code.push([0xF3, 0xFB, 0xFB][rng(3) as usize]), // DI or EI
            10 => out(&mut code, [0x80, 0xC0][rng(2) as usize], 0), // Keypad or stick
            // LD B,n : DJNZ
            _ => code.extend([0x06, 1 + rng(255) as u8, 0x10, 0xFE]),
        }
    }
    let [lo, hi] = start.to_le_bytes();
    code.extend([0xC3, lo, hi]);
    rom[0x100..0x100 + code.len()].copy_from_slice(&code);
    rom[0x66..0x69].copy_from_slice(&[0xC3, 0x00, 0x1D]); // JP $1D00
    // Count the interrupt, read the VDP's status and return.
    // PUSH AF : PUSH HL : LD HL,(n) : INC HL : LD (n),HL : IN A,(status)
    let mut handler = vec![
        0xF5, 0xE5, 0x2A, 0x00, 0x72, 0x23, 0x22, 0x00, 0x72, 0xDB, 0xBF,
    ];
    handler.extend([0xE1, 0xF1, 0xED, 0x45]); // POP HL : POP AF : return
    rom[0x1D00..0x1D00 + handler.len()].copy_from_slice(&handler);
    rom
}
