//! Lines drawn with a `BLTSIZE` width other than the two words Commodore asks
//! for.
//!
//! The order of events comes from the blitter sheet of Commodore's "Alice
//! Logic" schematics (8374 R1, about 1991). One sequencer steps through the
//! words and rows of copies and lines alike. In a line, the first word of a
//! row makes the move along the major axis and the last makes the other one.
//! Every word but the last reads C. The last writes the result of the word
//! before it.
//!
//! Dirk Hoffmann's photographs of an A500 with an ECS Agnus running vAmigaTS
//! show the same: `line12` (widths 1 to 8) and `line13` (width 1) for the
//! pixels, and the `irqtim` and `timing` groups for the length. They do not
//! show which texture bit a one-word line uses, as those lines are solid.
use emu198x_commodore_agnus_ocs::{Agnus, BlitterBus, bits};

const SIGN: u16 = 0x40;
/// SUD: the line is wider than it is tall, so the major axis is X.
const X_MAJOR: u16 = 0x10;
/// SUL with SUD set: the minor moves go up.
const MINOR_UP: u16 = 0x08;
/// AUL with SUD set: the major moves go left.
const MAJOR_LEFT: u16 = 0x04;

const START: u32 = 0x2000;
const ROW: u32 = 40;

#[derive(Default)]
struct Bus {
    cck: u32,
    /// Colour clock, read or write, address and word.
    events: Vec<(u32, char, u32, u16)>,
}

impl BlitterBus for Bus {
    /// Every address holds its own low bits, so a word shows where it is from.
    fn read_word(&mut self, addr: u32) -> u16 {
        let word = addr as u16;
        self.events.push((self.cck, 'R', addr, word));
        word
    }
    fn write_word(&mut self, addr: u32, word: u16) {
        self.events.push((self.cck, 'W', addr, word));
    }
}

/// A solid line from the left edge of the word at `START`, drawn by OR.
fn line(con1: u16, width: u16, steps: u16) -> Agnus {
    let mut chip = Agnus::new();
    chip.bltcon0 = 0x0BFA;
    chip.bltcon1 = con1 | 1;
    chip.blt_adat = 0x8000;
    chip.blt_bdat = 0xFFFF;
    chip.blt_afwm = 0xFFFF;
    chip.blt_alwm = 0xFFFF;
    chip.blt_cpt = START;
    chip.blt_dpt = START;
    chip.blt_cmod = ROW as i16;
    chip.bltsize = (steps << 6) | width;
    chip.dmacon = bits::DMACON_DMAEN | bits::DMACON_BLTEN | bits::DMACON_BLTPRI;
    chip.hpos = 0x35;
    chip
}

/// Draw it, with the first colour clock after the two of start-up as 1.
/// Returns the clock of the interrupt.
fn draw(chip: &mut Agnus, bus: &mut Bus) -> u32 {
    chip.start_blit();
    for _ in 0..2 {
        let _ = chip.tick_blitter_cck(true, bus);
    }
    for cck in 1..100_000 {
        bus.cck = cck;
        let plan = chip.cck_bus_plan();
        let outcome = chip.tick_blitter_cck(plan.blitter_dma_progress_granted, bus);
        assert_eq!(outcome.bus_used, plan.blitter_chip_bus_granted);
        if outcome.interrupt {
            assert!(!chip.blitter_busy);
            return cck;
        }
    }
    panic!("the line never finished");
}

fn addresses(bus: &Bus, kind: char) -> Vec<u32> {
    let of_kind = bus.events.iter().filter(|event| event.1 == kind);
    of_kind.map(|event| event.2).collect()
}

#[test]
fn every_word_of_the_width_takes_its_own_cycles() {
    // BLTSIZE holds a width of 64 as 0.
    for (width, words) in [(1, 1), (2, 2), (3, 3), (4, 4), (8, 8), (0, 64)] {
        for (channel_b, ccks_per_word) in [(0, 2), (0x0400, 3)] {
            let mut chip = line(X_MAJOR, width, 5);
            chip.bltcon0 |= channel_b;
            assert_eq!(
                draw(&mut chip, &mut Bus::default()),
                5 * words * ccks_per_word,
                "width {words}, channel B {channel_b:#x}"
            );
        }
    }
}

#[test]
fn each_word_leaves_the_bus_free_for_its_a_cycle() {
    for (width, channel_b) in [(1, false), (3, false), (1, true), (3, true)] {
        let mut chip = line(X_MAJOR, width, 2);
        if channel_b {
            chip.bltcon0 |= 0x0400;
        }
        let ccks_per_word = if channel_b { 3 } else { 2 };
        chip.start_blit();
        let mut bus = Bus::default();
        for _ in 0..2 {
            let _ = chip.tick_blitter_cck(true, &mut bus);
        }
        for cck in 0..2 * u32::from(width) * ccks_per_word {
            let uses_bus = cck % ccks_per_word != 0;
            let plan = chip.cck_bus_plan();
            assert_eq!(
                plan.blitter_chip_bus_granted, uses_bus,
                "width {width}, channel B {channel_b}, colour clock {cck}"
            );
            let _ = chip.tick_blitter_cck(true, &mut bus);
        }
        assert!(!chip.blitter_busy);
    }
}

#[test]
fn a_wide_line_writes_what_its_middle_words_read_after_the_major_move() {
    // Y-major, downwards, SIGN set: only the major move, one row a step.
    let mut chip = line(SIGN, 4, 2);
    chip.blt_apt = 0xFFF0; // stays negative
    let mut bus = Bus::default();
    draw(&mut chip, &mut bus);
    assert_eq!(
        bus.events,
        [
            (2, 'R', START, 0x2000),
            (4, 'R', START + ROW, 0x2028),
            (6, 'R', START + ROW, 0x2028),
            // The row's own pixel, over the background of the row below.
            (8, 'W', START, 0xA028),
            (10, 'R', START + ROW, 0x2028),
            (12, 'R', START + 2 * ROW, 0x2050),
            (14, 'R', START + 2 * ROW, 0x2050),
            (16, 'W', START + ROW, 0xA050),
        ]
    );
    assert_eq!((chip.blt_cpt, chip.blt_dpt), (START + 80, START + 80));
}

#[test]
fn a_wide_line_moves_as_far_as_a_normal_one() {
    for con1 in (0..8).map(|octant| octant << 2) {
        for sign in [0, SIGN] {
            let mut ends = [2, 3, 4, 7].map(|width| {
                let mut chip = line(con1 | sign, width, 40);
                chip.blt_apt = 0xFFFA;
                chip.blt_bmod = 6;
                chip.blt_amod = -10;
                let mut bus = Bus::default();
                draw(&mut chip, &mut bus);
                let con1 = chip.bltcon1;
                let end = (chip.blt_apt, chip.blt_cpt, chip.blt_dpt, chip.bltcon0, con1);
                (addresses(&bus, 'W'), end)
            });
            let normal = ends[0].clone();
            ends.iter_mut()
                .for_each(|wide| assert_eq!(*wide, normal, "BLTCON1 {con1:#x}"));
        }
    }
}

#[test]
fn a_one_word_line_writes_the_result_held_from_the_step_before() {
    // Leave $1234 as the last result of an ordinary copy.
    let mut chip = line(X_MAJOR, 1, 3);
    let (con0, con1, size) = (chip.bltcon0, chip.bltcon1, chip.bltsize);
    (chip.bltcon0, chip.bltcon1, chip.bltsize) = (0x01AA, 0, (1 << 6) | 1);
    (chip.blt_cdat, chip.blt_dpt) = (0x1234, 0x4000);
    let mut bus = Bus::default();
    chip.start_blit();
    let _ = chip.run_blit_to_completion(&mut bus);
    assert_eq!(bus.events, [(0, 'W', 0x4000, 0x1234)]);
    (chip.bltcon0, chip.bltcon1, chip.bltsize) = (con0, con1, size);
    chip.blt_dpt = START;
    chip.blt_cdat = 0x0055;
    bus.events.clear();
    draw(&mut chip, &mut bus);
    // C is never read, so its register fills the rest of each word.
    assert_eq!(
        bus.events,
        [
            (2, 'W', START, 0x1234),
            (4, 'W', START + ROW, 0x8055),
            (6, 'W', START + 2 * ROW, 0x4055),
        ]
    );
    assert_eq!(chip.blitter_d_hold(), 0x2055);
}

#[test]
fn a_one_word_line_moves_only_up_or_down() {
    // Both direction bits are live in a word that is first and last, and
    // either one means up. The shift follows the X direction alone.
    for (con1, row, shift) in [
        (X_MAJOR, 40, 4),
        (X_MAJOR | MINOR_UP, -40, 4),
        (X_MAJOR | MAJOR_LEFT, -40, 12),
        (X_MAJOR | MAJOR_LEFT | MINOR_UP, -40, 12),
        // Y-major, where the same two bits swap their axes.
        (0, 40, 4),
        (MINOR_UP, -40, 12),
        (MAJOR_LEFT, -40, 4),
    ] {
        let mut chip = line(con1, 1, 20);
        chip.blt_amod = -100; // would set SIGN after the first step
        let mut bus = Bus::default();
        draw(&mut chip, &mut bus);
        let expected: Vec<u32> = (0..20)
            .map(|step| START.wrapping_add_signed(step * row))
            .collect();
        assert_eq!(addresses(&bus, 'W'), expected, "BLTCON1 {con1:#x}");
        assert_eq!(addresses(&bus, 'R'), []);
        assert_eq!(chip.blt_apt, 0, "the error term stays still");
        assert_eq!(chip.bltcon1 & SIGN, 0, "so SIGN does too");
        // Twenty steps carry the shift past the word, which the pointer ignores.
        assert_eq!(chip.bltcon0 >> 12, shift, "BLTCON1 {con1:#x}");
    }
}

#[test]
fn a_one_word_line_with_sign_set_stays_on_its_row() {
    let mut chip = line(X_MAJOR | SIGN, 1, 3);
    chip.blt_bmod = 100; // would clear SIGN after the first step
    let mut bus = Bus::default();
    draw(&mut chip, &mut bus);
    assert_eq!(addresses(&bus, 'W'), [START; 3]);
    assert_eq!(chip.bltcon1 & SIGN, SIGN);
}

#[test]
fn a_one_word_line_is_masked_as_both_first_and_last() {
    let mut chip = line(X_MAJOR, 1, 2);
    chip.blt_adat = 0xFFFF;
    chip.blt_afwm = 0xFF00;
    chip.blt_alwm = 0x0FF0;
    chip.blt_cdat = 0;
    let mut bus = Bus::default();
    draw(&mut chip, &mut bus);
    assert_eq!(bus.events[1].3, 0x0F00);
}

#[test]
fn a_restored_result_is_the_first_word_written() {
    let mut chip = line(X_MAJOR, 1, 2);
    chip.restore_blitter_d_hold(0x1234);
    assert_eq!(chip.blitter_d_hold(), 0x1234);
    let mut bus = Bus::default();
    draw(&mut chip, &mut bus);
    assert_eq!(bus.events[0], (2, 'W', START, 0x1234));
}
