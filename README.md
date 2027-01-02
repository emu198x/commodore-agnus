# commodore-agnus

Commodore's Agnus: the Amiga's DMA controller, beam generator, Copper and
Blitter, as Rust crates you can use on their own. There is one crate for each
generation, and each builds on the one before.

| Crate | Chip | Registry |
|---|---|---|
| [`emu198x-commodore-agnus-ocs`](https://github.com/emu198x/commodore-agnus/tree/main/crates/emu198x-commodore-agnus-ocs) | OCS Agnus | [crates.io](https://crates.io/crates/emu198x-commodore-agnus-ocs) |
| [`emu198x-commodore-agnus-ecs`](https://github.com/emu198x/commodore-agnus/tree/main/crates/emu198x-commodore-agnus-ecs) | ECS Super Agnus | [crates.io](https://crates.io/crates/emu198x-commodore-agnus-ecs) |
| [`emu198x-commodore-agnus-aga`](https://github.com/emu198x/commodore-agnus/tree/main/crates/emu198x-commodore-agnus-aga) | AGA Alice | [crates.io](https://crates.io/crates/emu198x-commodore-agnus-aga) |

Part of [Emu198x](https://emu198x.github.io/), a family of cycle-accurate
retro-computing emulators. The Amiga machines use these crates.

## What it models

The chip exposes its state as public fields and is stepped by the machine on
the master clock. It owns no bus and makes no callbacks: the machine reads and
drives its pins between ticks, the same as every Emu198x chip.

**`emu198x-commodore-agnus-ocs`** is the base chip.

- **Beam:** the beam counters and frame timing for PAL and NTSC.
- **DMA slots:** the owner of every colour clock. Disk, refresh, audio,
  bitplane, sprite, Copper and CPU slots are allocated per colour clock.
- **Copper:** the coprocessor.
- **Blitter:** area, fill and line modes, with their DMA schedules.
- **Display fetch:** the DDF and display-window logic that starts and stops
  bitplane fetches.

**`emu198x-commodore-agnus-ecs`** wraps the OCS crate. It adds BEAMCON0, the
programmable beam limits and sync windows, and the other ECS timing
extensions.

**`emu198x-commodore-agnus-aga`** wraps the ECS crate. It adds FMODE, which
selects 16, 32 or 64-bit bitplane and sprite fetches, the eighth bitplane in
low resolution, and Alice's bus arbitration.

The crates know nothing about the rest of the machine. The caller supplies
the clock and the memory behind the Blitter's bus.

The OCS crate distinguishes two original-chip groups: the 8361/8367 installed
in the A1000, and the 8370/8371 in later original-chipset machines. They
differ in blitter busy timing and in where the vertical hard close falls. The
ECS crate's code names its chip as the 8375, while the issues I cite below
call the Enhanced Agnus an 8372A. I have not reconciled the two, and I have
not checked whether other revisions behave differently.

## Using it

```rust
use emu198x_commodore_agnus_ocs::Agnus;

let mut agnus = Agnus::new();
agnus.tick_cck();
```

The [API documentation](https://docs.rs/emu198x-commodore-agnus-ocs) is on
docs.rs. The ECS and AGA types are `AgnusEcs` and `AgnusAga`, documented at
[`emu198x-commodore-agnus-ecs`](https://docs.rs/emu198x-commodore-agnus-ecs)
and [`emu198x-commodore-agnus-aga`](https://docs.rs/emu198x-commodore-agnus-aga).

## How it is checked

Each row is a group of tests, or of test data, in the repository. "Reference
emulators" means behaviour compared with vAmiga or FS-UAE, which are
implementations, not measurements of hardware. Where a test file names no
source, the row says so.

| Area | Checked against |
|---|---|
| Beam counters and frame timing (OCS) | *Amiga Hardware Reference Manual*, chapter 6 and the beam counter appendix |
| DMA slot positions (OCS) | vAmiga's `SequencerDas.cpp` slot table |
| Blitter registers, minterms and fill (OCS) | *Amiga Hardware Reference Manual*, chapter 7 |
| Area blitter DMA schedules (OCS) | vAmiga's compiled schedule table, 32 channel and fill programs |
| DDF register writes (OCS) | FS-UAE reference output; 1,128 cases, which the corpus describes as software-reference evidence, not silicon traces |
| When a bitplane run starts and stops (ECS and AGA) | The gates on Commodore's "Alice Logic, copper/bitplane logic" sheet (8374 R1, 1991). The clocks the sheet leaves open come from A500 photographs of vAmigaTS |
| Blitter lines with a width other than two words | The word sequencer on Commodore's "Alice Logic" blitter sheet (8374 R1, 1991), and A500 photographs of vAmigaTS `line12` and `line13` |
| Kickstart 1.3 trackdisk blit (OCS) | A byte-for-byte copy of the source; no hardware source named |
| Blitter start-up, line-mode bus, diagnostics, Alice's BPLCON0 stage | No source is named in the test files |
| ECS BEAMCON0 bit layout | The *Hardware Reference Manual* and WinUAE, as the source comment states |
| AGA FMODE fetch widths | A live Workbench 3.1 modulo oracle, as the source comment states |

No test here compares a crate with a recording from a real Amiga.

## Known accuracy bugs

Every Emu198x chip shares one issue tracker, in the
[emulator's repository](https://github.com/emu198x/emu198x/issues?q=is%3Aissue%20is%3Aopen%20label%3Achip%3Acommodore-agnus),
where Agnus's issues carry the `chip:commodore-agnus` label. This list was
last checked against it on 16 December 2026. The photographs mentioned are
Dirk Hoffmann's, of real hardware running the vAmigaTS programs.

- **Display fetch after DDFSTRT = DDFSTOP = $00 or $D8 (OCS).** Hardware shows
  full-width bitplane rows on the following lines; this crate fetches nothing.
  ([emu198x#2491](https://github.com/emu198x/emu198x/issues/2491))
- **A DIWSTRT write close to DDFSTRT (OCS).** The write is accepted one Copper
  step (2 colour clocks) later than on hardware, and the picture starts a line
  early.
  ([emu198x#2493](https://github.com/emu198x/emu198x/issues/2493))
- **Blitter line mode.** The crate never reads SIGN, ignores BLTADAT and the
  A masks, and does not write ASH back to BLTCON0.
  ([emu198x#2483](https://github.com/emu198x/emu198x/issues/2483))

## Uncertainties

These are places where I don't know that the crates are right.

- **The timing of DDF register writes.** The tests compare the crate with
  FS-UAE's output. The corpus does not establish that two such writes can
  arrive within one colour clock on every CPU model.
  ([corpus README](https://github.com/emu198x/commodore-agnus/blob/main/test-data/commodore/amiga/ddf-register-writes/README.md))
- **Area-blitter schedules.** They come from vAmiga's table, not from silicon.
  Exact propagation of mid-blit register writes is bounded by an existing
  decision.
  ([corpus README](https://github.com/emu198x/commodore-agnus/blob/main/test-data/commodore/amiga/area-dma/README.md))
- **Lines with an unusual width.** Alice's schematic gives the rules, and
  photos of an A500 with an ECS Agnus agree on the length, the pixels and the
  path. Three details rest on the schematic alone: which texture bit a
  one-word line uses, the mask on the A data in the middle words of a wide
  line, and a one-word line that starts with SIGN set. I have no photo of an
  original Agnus or an A1200 drawing these lines.
- **The CIA time-of-day tick positions.** The crate folds a measured delay
  into one visible event, at horizontal position 84 for CIA-A and `$66` for
  CIA-B. The source calls both approximations until the sync waveform and the
  CIA's input delay are modelled separately.
- **The last D write of a BLTPRI blit on Alice.** It keeps its priority over
  the CPU, as photos of an ECS A500 show. I have no A1200 photo to check it
  against.
- **Sprite DMA switched on or off mid-line on Alice.** The timing comes from
  photos of OCS and ECS A500s. I have no A1200 photo to check it against.
  ([emu198x#2786](https://github.com/emu198x/emu198x/issues/2786))
- **Bitplane DMA switched on or off mid-line on Alice.** The gates are from
  Alice's own schematic, but the delay after a DMACON write comes from photos
  of an A500 with an 8372A. I have no A1200 photo of those programs.
- **A sprite fetch that shares a refresh slot on Alice.** A bitplane there
  combines its pointer with refresh's and does not step, as A1200 photos of
  `diwv12` to `diwv14` and `doublematch1` show. A sprite combines the same way
  but still steps when its data is lost. I have no A1200 photo of that case.
- **ECS programmable sync.** The ECS beam and sync windows are a coarse model
  in the emulator's own units, not a full sync and blank generator.

## Not modelled

- **Dual-playfield genlock mode (BEAMCON0 DUAL).** The source marks it not
  emulated.
- **The light-pen latch disable (BEAMCON0 LPENDIS).** The source marks it not
  emulated.
- **A real ECS programmable sync generator.** The source calls the current
  sync-pin helpers coarse or provisional, and
  [emu198x#35](https://github.com/emu198x/emu198x/issues/35) asks for a real
  one.
- **Horizontal display-window fetch trimming.** Issue #35 records that only
  DDF stops a fetch. I have not rechecked that since it was filed.
- **Field-dependent sync phase for the CIA time-of-day events.** The source
  lists it, with ECS and AGA programmable sync, as separate future work.

## Reporting a difference from real hardware

Open an issue on
[emu198x/emu198x](https://github.com/emu198x/emu198x/issues/new/choose),
whether you use these crates on their own or inside the emulator. This
repository takes pull requests but not issues, so that every report is in
one place and nobody has to know which chip is at fault before filing.

The most useful reports name the Amiga model and revision, include the
program or register sequence, and say what real hardware does and how you
know: a manual page, a recording, or a test from a suite such as vAmigaTS.

## Contributing

See the [contributing guide](https://github.com/emu198x/.github/blob/main/CONTRIBUTING.md).
A fix should cite the hardware source it follows and come with a test that
fails without it.

## Releases and licence

Each crate is versioned on its own and bumps only when it changes; see the
changelog in each crate's directory. Releases go through release-plz: merging
its release pull request tags the changed crates and publishes them.

Licensed GPL-2.0-or-later.
