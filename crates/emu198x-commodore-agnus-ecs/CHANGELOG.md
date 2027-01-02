# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.7](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.2.6...emu198x-commodore-agnus-ecs-v0.2.7) - 2027-01-02

### Fixed

- give every word of a blitter line's width its time and its effect

## [0.2.4](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.2.3...emu198x-commodore-agnus-ecs-v0.2.4) - 2026-12-26

### Performance

- skip display and sprite work that no colour clock uses

## [0.2.3](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.2.2...emu198x-commodore-agnus-ecs-v0.2.3) - 2026-12-16

### Fixed

- keep an Alice bitplane's address when it shares a refresh slot

## [0.2.2](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.2.1...emu198x-commodore-agnus-ecs-v0.2.2) - 2026-12-16

### Fixed

- shorten the next bitplane run after one is cut mid-line

## [0.2.1](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.2.0...emu198x-commodore-agnus-ecs-v0.2.1) - 2026-12-16

### Fixed

- keep a BLTPRI blit ahead of the CPU through its last D write

## [0.2.0](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.11...emu198x-commodore-agnus-ecs-v0.2.0) - 2026-12-16

### Fixed

- [**breaking**] split a sprite fetch when SPREN changes one colour clock before it

## [0.1.11](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.10...emu198x-commodore-agnus-ecs-v0.1.11) - 2026-12-16

### Fixed

- step the line number two colour clocks after the horizontal wrap

## [0.1.10](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.9...emu198x-commodore-agnus-ecs-v0.1.10) - 2026-12-15

### Changed

- Use Agnus OCS 0.1.12, which completes the pending Alice fetch at a low-resolution vertical stop.

## [0.1.9](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.8...emu198x-commodore-agnus-ecs-v0.1.9) - 2026-12-14

### Fixed

- retire mid-line lores vertical stops on the sequencer boundary

## [0.1.8](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.7...emu198x-commodore-agnus-ecs-v0.1.8) - 2026-12-14

### Changed

- Use Agnus OCS 0.1.10, which captures the shifted BLTBDAT value when the register is written.

## [0.1.7](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.6...emu198x-commodore-agnus-ecs-v0.1.7) - 2026-12-11

### Fixed

- switch the fetch pattern after BPLCON0's register stage, not at the write

## [0.1.6](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.5...emu198x-commodore-agnus-ecs-v0.1.6) - 2026-12-08

### Fixed

- Super Agnus holds the beam registers while ERSY selects an absent external sync signal, through the shared Agnus OCS 0.1.8 core.

## [0.1.5](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.4...emu198x-commodore-agnus-ecs-v0.1.5) - 2026-12-06

### Changed

- Update the shared Agnus OCS crate to 0.1.7. Super Agnus retains the super-hires fetch cadence.

## [0.1.4](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.3...emu198x-commodore-agnus-ecs-v0.1.4) - 2026-12-04

### Fixed

- fetch the bitplanes Agnus's decoder requests for BPU 5 to 7, through emu198x-commodore-agnus-ocs 0.1.6, whose fetch logic this crate uses


## [0.1.3](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.2...emu198x-commodore-agnus-ecs-v0.1.3) - 2026-12-04

### Fixed

- area fill now matches the Hardware Reference Manual, through emu198x-commodore-agnus-ocs 0.1.5, whose blitter this crate uses


## [0.1.2](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-ecs-v0.1.1...emu198x-commodore-agnus-ecs-v0.1.2) - 2026-12-02

### Fixed

- Non-interlaced fields follow the held LOF bit, so they are long fields: 313 lines on PAL
  (49.92 Hz) and 263 on NTSC (59.83 Hz), not 312 and 262. LACE only toggles LOF; with it
  clear, LOF holds its reset value. See emu198x/emu198x#2440.

## [0.1.1] - 2026-12-01

### Changed

- Released from its own repository, [emu198x/commodore-agnus](https://github.com/emu198x/commodore-agnus), with its history. No change to the code.

## 0.1.0

### Added

- First release under the `emu198x-commodore-agnus-ecs` name. Until now the crate was
  `commodore-agnus-ecs`, versioned with the Emu198x suite and unpublished; the entries below are from that name.

### Added

- Feed programmed blank events and equalisation selectors into shared timing-strobe admission

- Expose the complete decoded `BEAMCON0` selector set and hidden
  programmable-vertical event history through read-only accessors
- Add regression coverage for the non-empty idle register-equal
  DDFSTRT/DDFSTOP transition
- Forward Paula's per-cell D0/D1/D2 request mask through the ECS-aware bus plan

### Fixed

- Drive programmable horizontal blanking from serialized HBSTRT/HBSTOP edge
  latches and sample BLANKEN at HBSTRT, so mid-line register writes cannot
  reconstruct an interval behind the beam
- Derive the Copper comparator's horizontal wrap from programmed `HTOTAL`,
  current LOL state and the resulting line-length parity
- Inherit the serialized pre-AGA blitter completion pipeline, including
  early main finish, trailing BZERO/final D and separate busy observers
- Apply the enhanced-chipset `$D8` bitplane-DMA stop by default, while
  `HARDDIS`, `VARBEAMEN`, `SHRES` and `UHRES` disable the horizontal
  hard limit and `VARVBEN` remains vertical-only
- Preserve an observed ordinary DDFSTOP and its pending final fetch unit
  across later register writes and snapshots
- Retain a DDFSTRT comparator match independently of the DMA and
  vertical-window gates, and use its frozen phase for the current line
- Drive ECS bitplane vertical eligibility from a serialized
  VSTART/VSTOP display-window latch, so unreachable `DIWHIGH` starts
  cannot open DMA and comparator writes cannot reconstruct live state
- Treat an explicit `DIWHIGH=$0000` as direct high-bit decoding rather
  than falling back to the legacy implicit VSTOP bit
- Drive sprite blanking and control refetch from the edge-driven
  `VBSTRT`/`VBSTOP` state selected by `BEAMCON0.VARVBEN`
- Keep untouched programmable blank comparators unarmed when other
  vertical-timing registers are written
- Decode the undocumented `SPRxCTL` bit-6/bit-5 VSTART[9]/VSTOP[9]
  extensions for direct and DMA-fetched control words

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/commodore-agnus-ecs-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- cargo fmt + clippy clean across the workspace
- A1200 Stage AE-k: ECS blitter extension registers — WB content draws on ECS
- A1200 Stage AE-j: correct chipset identification across OCS / ECS / AGA
- Open Emu198x for public release
- Wire AmigaEcs machine + AmigaEcsRuntime; reclassify A500+ as ECS
- Lift commodore-agnus-ecs and commodore-denise-ecs from archive
