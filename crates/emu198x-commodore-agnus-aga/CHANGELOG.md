# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.7](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.2.6...emu198x-commodore-agnus-aga-v0.2.7) - 2027-01-02

### Fixed

- give every word of a blitter line's width its time and its effect

## [0.2.3](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.2.2...emu198x-commodore-agnus-aga-v0.2.3) - 2026-12-16

### Fixed

- keep an Alice bitplane's address when it shares a refresh slot

## [0.2.2](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.2.1...emu198x-commodore-agnus-aga-v0.2.2) - 2026-12-16

### Fixed

- shorten the next bitplane run after one is cut mid-line

## [0.2.1](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.2.0...emu198x-commodore-agnus-aga-v0.2.1) - 2026-12-16

### Fixed

- keep a BLTPRI blit ahead of the CPU through its last D write

## [0.2.0](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.11...emu198x-commodore-agnus-aga-v0.2.0) - 2026-12-16

### Fixed

- [**breaking**] split a sprite fetch when SPREN changes one colour clock before it

## [0.1.11](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.10...emu198x-commodore-agnus-aga-v0.1.11) - 2026-12-16

### Fixed

- step the line number two colour clocks after the horizontal wrap

## [0.1.10](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.9...emu198x-commodore-agnus-aga-v0.1.10) - 2026-12-15

### Changed

- Use Agnus OCS 0.1.12, which completes the pending Alice fetch at a low-resolution vertical stop.

## [0.1.9](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.8...emu198x-commodore-agnus-aga-v0.1.9) - 2026-12-14

### Fixed

- retire mid-line lores vertical stops on the sequencer boundary

## [0.1.8](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.7...emu198x-commodore-agnus-aga-v0.1.8) - 2026-12-14

### Changed

- Use Agnus OCS 0.1.10, which captures the shifted BLTBDAT value when the register is written.

## [0.1.7](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.6...emu198x-commodore-agnus-aga-v0.1.7) - 2026-12-11

### Fixed

- switch the fetch pattern after BPLCON0's register stage, not at the write

## [0.1.6](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.5...emu198x-commodore-agnus-aga-v0.1.6) - 2026-12-08

### Fixed

- Alice holds the beam registers while ERSY selects an absent external sync signal, through the shared Agnus OCS 0.1.8 core.

## [0.1.5](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.4...emu198x-commodore-agnus-aga-v0.1.5) - 2026-12-06

### Changed

- Update the shared Agnus OCS crate to 0.1.7. Alice retains the super-hires fetch cadence.

## [0.1.4](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.3...emu198x-commodore-agnus-aga-v0.1.4) - 2026-12-04

### Changed

- builds on emu198x-commodore-agnus-ocs 0.1.6; AGA decodes BPU through its own path, so its fetches do not change


## [0.1.3](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.2...emu198x-commodore-agnus-aga-v0.1.3) - 2026-12-04

### Fixed

- area fill now matches the Hardware Reference Manual, through emu198x-commodore-agnus-ocs 0.1.5, whose blitter this crate uses


## [0.1.2](https://github.com/emu198x/commodore-agnus/compare/emu198x-commodore-agnus-aga-v0.1.1...emu198x-commodore-agnus-aga-v0.1.2) - 2026-12-02

### Fixed

- Takes `emu198x-commodore-agnus-ocs` 0.1.4, whose non-interlaced fields are long fields
  (313 lines on PAL, 263 on NTSC) while LOF is set. See emu198x/emu198x#2440.

## [0.1.1] - 2026-12-01

### Changed

- Released from its own repository, [emu198x/commodore-agnus](https://github.com/emu198x/commodore-agnus), with its history. No change to the code.

## 0.1.0

### Added

- First release under the `emu198x-commodore-agnus-aga` name. Until now the crate was
  `commodore-agnus-aga`, versioned with the Emu198x suite and unpublished; the entries below are from that name.

### Added

- Add regression coverage showing that Alice inherits the clean-idle
  register-equal DDF transition and issues bitplane DMA

### Fixed

- Report PAL/NTSC Alice identity directly from AGA constructors and delay
  D-channel blitter finish until the serialized final-D stage
- Inherit the enhanced `$D8` bitplane-DMA stop and horizontal hard-limit
  bypass policy through Alice's ECS timing layer
- Preserve Alice's observed ordinary DDFSTOP and frozen current-line
  fetch endpoint across later register writes and snapshots
- Keep Alice wide-fetch arbitration aligned to the DDFSTRT comparator
  that started the current line, even after the register is rewritten
- Inherit ECS programmable vertical-blank timing for Alice sprite DMA
- Inherit the enhanced ten-bit sprite vertical comparators
- Limit Alice `DIWHIGH` vertical extensions to V10..V8 while retaining
  the ECS Agnus V11 extension on ECS machines

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/commodore-agnus-aga-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- Open Emu198x for public release
- A1200 Stage A: AGA chipset + Gayle + machine scaffold
