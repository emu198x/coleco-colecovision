# coleco-colecovision

The ColecoVision as Rust crates: the shared wiring, the NTSC and PAL boards,
and a headless runtime.

| Crate | What it is | Registry |
|---|---|---|
| [`emu198x-common-coleco-colecovision`](https://github.com/emu198x/coleco-colecovision/tree/main/crates/emu198x-common-coleco-colecovision) | The shared wiring, bound to one board at compile time | [crates.io](https://crates.io/crates/emu198x-common-coleco-colecovision) |
| [`emu198x-machine-coleco-colecovision-ntsc`](https://github.com/emu198x/coleco-colecovision/tree/main/crates/emu198x-machine-coleco-colecovision-ntsc) | The NTSC board | [crates.io](https://crates.io/crates/emu198x-machine-coleco-colecovision-ntsc) |
| [`emu198x-machine-coleco-colecovision-pal`](https://github.com/emu198x/coleco-colecovision/tree/main/crates/emu198x-machine-coleco-colecovision-pal) | The PAL board | [crates.io](https://crates.io/crates/emu198x-machine-coleco-colecovision-pal) |
| [`emu198x-runtime-coleco-colecovision`](https://github.com/emu198x/coleco-colecovision/tree/main/crates/emu198x-runtime-coleco-colecovision) | Family metadata, snapshots and the headless runtime wrapper | [crates.io](https://crates.io/crates/emu198x-runtime-coleco-colecovision) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Emu198x ColecoVision binary and the browser
fleet use these crates. This was the first system family to move into its own
repository.

## What it models

`CvCore<B>` in the common crate binds the shared wiring to one board at
compile time. The two machine crates choose the video and raster constants.
The runtime crate picks between them.

- **CPU:** a Z80A at 3.579545 MHz.
- **Video:** a TMS9918-family register model with 16 KB of VRAM, advanced three
  VDP dots to every two CPU T-states. The NTSC board runs 262 lines a frame
  and the PAL board 313.
- **Sound:** an SN76489AN.
- **Memory:** 8 KB of BIOS at `$0000-$1FFF`, 1 KB of RAM at `$6000-$63FF`
  mirrored through `$7FFF`, and a cartridge of up to 32 KB at `$8000-$FFFF`.
  Reads from `$2000-$5FFF` return `$FF`.
- **Controllers:** the standard joystick and 12-key keypad on two ports.
- **Runtime:** cartridge loading, snapshots and the VDP debug queries.

The crates ship no BIOS. You supply it.

The runtime recognises the ROMs in MAME's `coleco` and `colecop` sets by
checksum, so it finds them in the ROM directory as zips or loose files under any
name.

The two machine crates are the NTSC and PAL boards. Neither is chip-revision
specific. The source says only "TMS9918-family" for the video chip and
SN76489AN for the sound chip, and I have not checked whether other revisions
behave differently.

## Using it

```rust
use emu198x_machine_coleco_colecovision_ntsc::ColecoVision;

// 8 KB of BIOS, then a cartridge of up to 32 KB.
let bios = std::fs::read("colecovision.rom").expect("BIOS image");
let cartridge = std::fs::read("game.rom").expect("cartridge image");
let mut colecovision = ColecoVision::new(bios, cartridge);

// Run one frame. The return value is the CPU cycles it took.
let cycles = colecovision.run_frame();
```

The [API documentation](https://docs.rs/emu198x-machine-coleco-colecovision-ntsc)
is on docs.rs. The PAL board is
[the same call](https://docs.rs/emu198x-machine-coleco-colecovision-pal) in
its own crate, and the
[runtime crate](https://docs.rs/emu198x-runtime-coleco-colecovision) is the
one the shell drives.

## How it is checked

Each row is a group of tests in the crates'
[`tests/`](https://github.com/emu198x/coleco-colecovision/tree/main/crates)
directories or in the common crate's `src/tests.rs`. The BIOS is copyrighted
and not in the repository. The row marked "needs BIOS" is `#[ignore]`d and
runs only on a machine that has it. No test names an external source for what
it asserts.

| Area | Checked against |
|---|---|
| Z80 clock rate | A `NOP`'s cost, which the test calls the least disputed figure in the instruction set. No source is named |
| BIOS boot (needs BIOS) | Whether the title screen renders to a non-trivial framebuffer within 200 frames. It compares with no image |
| Start-up with project-written firmware | That the reset vector is fetched, the CPU runs, the VDP takes its register writes and a frame reaches the framebuffer. It does not show the real BIOS boots |
| VDP phase and frame length | The 3:2 ratio and the 228 by 262 and 228 by 313 T-state frames, as the tests state them. No source is named |
| Controllers and ports | The unit tests' own expectations. The keypad and joystick mode switch is covered. No source is named |
| Cartridge loading and validation, regional pacing, staged cartridges | Synthetic images the project wrote |
| Save and restore, board identity, saved-state compatibility | The repository's own earlier saved states, captured from a synthetic guest before the split |

The end-of-frame VDP interrupt is asserted only as a flag on the VDP. A test
comment says the BIOS-less CPU never acknowledges it, so no test asserts the
interrupt line itself.

No test here compares the crates with a recording from a real ColecoVision.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Acoleco-colecovision),
where this repository's issues carry the `chip:coleco-colecovision` label.
This list was last checked against it on 10 December 2026.

No accuracy bugs are open against these crates.

## Uncertainties

Nothing is recorded as uncertain.

## Not modelled

- **Banked cartridges.** The cartridge is mapped flat, and the runtime
  refuses an image over 32 KB. MegaCart bank switching is a homebrew feature,
  not a fault in factory cartridges.
  ([emu198x#229](https://github.com/emu198x/emu198x/issues/229))
- **The Super Action Controller.** There is no spinner and no extra buttons.
  ([emu198x#231](https://github.com/emu198x/emu198x/issues/231))
- **The Roller Controller.** There is no trackball path.
  ([emu198x#232](https://github.com/emu198x/emu198x/issues/232))
- **Expansion Module #1,** the Atari 2600 adapter.
  ([emu198x#234](https://github.com/emu198x/emu198x/issues/234))
- **Expansion Module #2,** the Turbo steering wheel and pedal. The issue says
  not to infer its decode from the open `$2000-$5FFF` region.
  ([emu198x#235](https://github.com/emu198x/emu198x/issues/235))

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use these crates on their own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the ColecoVision model and board, include the
cartridge or register sequence, and say what real hardware does and how you
know: a manual page, a recording, or a test from a suite.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Save states

`CvState` keeps the original serialized field order. The runtime forwards
state without an enum tag, which preserves version 5 bytes. Each concrete
board rejects a state from the other board, and checks region, raster budget
and height when it deserializes. Version 6 stores a cartridge that was
accepted before the BIOS was loaded. Version 7 has the same layout, and marks
saves whose SN76489 holds its noise clock. The frozen version 5 states still
load, and a version 5 save that was empty reads as empty, because the
cartridge bytes were never saved.

## Releases and licence

Each crate is versioned on its own and bumps only when it changes; see the
changelog in each crate's directory, for example the
[common crate's](https://github.com/emu198x/coleco-colecovision/blob/main/crates/emu198x-common-coleco-colecovision/CHANGELOG.md).
Releases go through release-plz: merging its release pull request tags the
crates and publishes them.

Licensed GPL-2.0-or-later.
