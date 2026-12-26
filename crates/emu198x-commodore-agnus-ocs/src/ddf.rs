//! Saved phases of Agnus's display request generator, clocked by its CCK edge.
//!
//! Request generation precedes comparators. These phases carry across horizontal
//! wrap; neither an endpoint calculation nor a delayed copy of a slot grid can
//! represent them. Source observations: display-dma-sequencer reference corpus.

use serde::{Deserialize, Serialize};

use crate::agnus::VERTICAL_COUNT_STEP_HPOS;
use crate::{DisplayDmaChannel, DisplayDmaReservation};

/// Inputs already decoded by the installed Agnus revision for this CCK.
#[derive(Clone, Copy, Debug)]
pub struct DisplayDmaInputs {
    pub hpos: u16,
    pub clock: bool,
    pub enhanced: bool,
    pub alice: bool,
    pub dma: bool,
    pub vertical: bool,
    pub hard_limit_disabled: bool,
    pub start: u16,
    pub stop: u16,
    pub fetch_unit: u8,
    pub fetch_start: u8,
    pub max_planes: u8,
    pub planes: u8,
    pub width_words: u8,
    pub fmode: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayDmaSequencer {
    // Same four physical states as registered BPRUN: idle, pending enable,
    // running, and pending disable. Positive states still generate requests.
    run: i8,
    cycle: u8,
    stopping: u8,
    soft_enable: i8,
    hard_closed: bool,
    previous_enable: bool,
    #[serde(with = "crate::snapshot_layout::display_gate_delay")]
    delay: GateDelay,
}

/// What the enhanced run logic remembers from earlier clocks: BPLEN and the
/// vertical window on their way to the gate, newest in bit 0, and whether the
/// run latch was set. Original Agnus leaves it clear.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GateDelay {
    dma: u8,
    vertical: u8,
    run: bool,
}

impl GateDelay {
    /// The saved form: BPLEN in bits 0-1, the window in 2-4, the run in 5.
    pub(crate) const fn to_bits(self) -> u8 {
        self.dma | self.vertical << DMA_GATE_DELAY | (self.run as u8) << RUN_BIT
    }

    pub(crate) const fn from_bits(bits: u8) -> Option<Self> {
        if bits >> (RUN_BIT + 1) != 0 {
            return None;
        }
        Some(Self {
            dma: bits & DMA_MASK,
            vertical: bits >> DMA_GATE_DELAY & VERTICAL_MASK,
            run: bits >> RUN_BIT != 0,
        })
    }
}

/// Clocks from a DMACON write to the enhanced window gate, from the vAmigaTS
/// bplon1h-bplon4h A500 ECS photos.
const DMA_GATE_DELAY: u32 = 2;

/// Clocks from a DIWSTRT or DIWSTOP write to the same gate, from the diwv9 and
/// diwv12-diwv15 A500 ECS photos, and the diwv9 and diwv15 A1200 ones. The Alice sheet accounts for the extra one:
/// the vertical window passes through a register that BMAPEN does not.
const VERTICAL_GATE_DELAY: u32 = DMA_GATE_DELAY + 1;

const DMA_MASK: u8 = (1 << DMA_GATE_DELAY) - 1;
const VERTICAL_MASK: u8 = (1 << VERTICAL_GATE_DELAY) - 1;
const RUN_BIT: u32 = DMA_GATE_DELAY + VERTICAL_GATE_DELAY;

impl DisplayDmaSequencer {
    /// Diagnostic phase values; the cycle is the five-bit fetch-unit phase.
    #[must_use]
    pub const fn phases(&self) -> (i8, u8, u8, i8, bool, bool) {
        (
            self.run,
            self.cycle,
            self.stopping,
            self.soft_enable,
            self.hard_closed,
            self.previous_enable,
        )
    }

    pub(crate) const fn delay(&self) -> GateDelay {
        self.delay
    }

    pub(crate) const fn restore_delay(&mut self, delay: GateDelay) {
        self.delay = delay;
    }

    /// Take over an enhanced save made before the delays were kept. Its gates
    /// acted at once, so the current settings have already arrived.
    pub(crate) fn settle_enhanced(&mut self, dma: bool, vertical: bool) {
        self.delay = GateDelay {
            dma: DMA_MASK * u8::from(dma),
            vertical: VERTICAL_MASK * u8::from(vertical),
            run: false,
        };
        // That model held a start and a stop pending for a clock. The gate
        // now opens or closes on the next clock, so leave that edge to come.
        match self.run {
            -1 => (self.run, self.previous_enable) = (0, false),
            2 => (self.run, self.previous_enable) = (1, true),
            _ => {}
        }
        self.soft_enable = self.soft_enable.max(0);
    }

    pub fn validate(&self) -> Result<(), String> {
        if !matches!(self.run, -1..=2)
            || self.cycle >= 32
            || self.stopping > 2
            || !matches!(self.soft_enable, -1..=1)
        {
            return Err("invalid saved display DMA sequencer phase".into());
        }
        Ok(())
    }

    /// Whether [`Self::tick`] would request nothing and change nothing here.
    ///
    /// With no fetch run going, the sequencer acts only at the few positions
    /// its comparators watch, or while a gate is still on its way through.
    /// The fetch cadence and plane count do not matter until a run starts.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub(crate) fn rests(
        &self,
        hpos: u16,
        start: u16,
        stop: u16,
        enhanced: bool,
        dma: bool,
        vertical: bool,
        hard_limit_disabled: bool,
    ) -> bool {
        if self.run != 0 || hpos == start || hpos == 0x18 {
            return false;
        }
        if !enhanced {
            return true;
        }
        let gates = GateDelay {
            dma: DMA_MASK * u8::from(dma),
            vertical: VERTICAL_MASK * u8::from(vertical),
            run: false,
        };
        let enable = self.soft_enable > 0 && !self.hard_closed && dma && vertical;
        hpos != stop
            && hpos != 0xd7
            && self.delay == gates
            && self.cycle == 0
            && self.soft_enable >= 0
            && self.previous_enable == enable
            && !(self.hard_closed && hard_limit_disabled)
    }

    /// Generate this CCK's reservation, then clock its comparator transitions.
    /// No RAM access, bus arbitration, additional clock or beam update occurs.
    pub fn tick(&mut self, input: DisplayDmaInputs) -> Option<DisplayDmaReservation> {
        assert!(matches!(input.fetch_unit, 8 | 16 | 32));
        assert!(matches!(input.fetch_start, 2 | 4 | 8 | 16 | 32));
        assert!(matches!(input.max_planes, 2 | 4 | 8));
        assert!(input.planes <= input.max_planes);
        if input.enhanced {
            self.tick_enhanced(input)
        } else {
            self.tick_original(input)
        }
    }

    fn request(&self, input: DisplayDmaInputs) -> Option<DisplayDmaReservation> {
        const EIGHT: [u8; 8] = [7, 3, 5, 1, 6, 2, 4, 0];
        const FOUR: [u8; 4] = [3, 1, 2, 0];
        const TWO: [u8; 2] = [1, 0];
        let sequence: &[u8] = match input.max_planes {
            2 => &TWO,
            4 => &FOUR,
            _ => &EIGHT,
        };
        let position = usize::from(self.cycle & (input.fetch_start - 1));
        let plane = *sequence.get(position)?;
        if plane >= input.planes {
            return None;
        }
        let cycle = self.cycle & 7;
        let add_modulo = self.stopping == 2
            && (input.max_planes == 8
                || input.max_planes == 4 && cycle >= 4
                || input.max_planes == 2 && cycle >= 6);
        Some(DisplayDmaReservation {
            channel: DisplayDmaChannel::Bitplane(plane),
            width_words: input.width_words,
            fmode: input.fmode,
            add_modulo,
        })
    }

    /// Clock the 8372A and Alice run logic.
    ///
    /// The gates follow Commodore, "Alice Logic, copper/bitplane logic",
    /// 8374 R1, 1991, sheet 9. `soft_enable` is the DDFSTRT/DDFSTOP latch,
    /// `previous_enable` the registered window gate, `run` is BPRUN, and
    /// `stopping` is 1 for BPSTOPREQ and 2 for BPSTOP.
    ///
    /// Closing the gate during a run requests a stop, and only the last cycle
    /// of a fetch unit advances one. A run cut by DMACON or the vertical
    /// window therefore leaves its stop behind for the next run.
    fn tick_enhanced(&mut self, input: DisplayDmaInputs) -> Option<DisplayDmaReservation> {
        let dma = self.delay.dma >> (DMA_GATE_DELAY - 1) != 0;
        let vertical = self.delay.vertical >> (VERTICAL_GATE_DELAY - 1) != 0;
        self.delay.dma = (self.delay.dma << 1 | u8::from(input.dma)) & DMA_MASK;
        self.delay.vertical = if input.hpos == VERTICAL_COUNT_STEP_HPOS {
            // The beam moved the comparators, so no write is in flight and
            // only the window's own register is left to cross.
            VERTICAL_MASK * u8::from(input.vertical)
        } else {
            (self.delay.vertical << 1 | u8::from(input.vertical)) & VERTICAL_MASK
        };

        let running = self.run > 0;
        let request = if running { self.request(input) } else { None };

        // The cycle counter clears one clock after the run latch. The sheet
        // names its reset but does not draw the cell; the clock is measured
        // from the bplen1, bplen2 and bplen5 A500 ECS photos, where a cut one
        // clock before the end of a unit still advances the stop.
        let last_mask = if input.alice && self.stopping == 2 {
            7
        } else {
            input.fetch_unit - 1
        };
        let last = (running || self.delay.run) && self.cycle & last_mask == last_mask;

        // A DDFSTRT match opens the window on the next clock and a DDFSTOP
        // match closes it on this one, so equal values leave it open.
        let soft = self.soft_enable > 0 && input.hpos != input.stop;
        let enable = soft && !self.hard_closed && dma && vertical;
        let opening = enable && !self.previous_enable;
        let closing = !enable && self.previous_enable;

        let run = (running || opening) && dma && vertical && !(self.stopping == 2 && last);
        self.stopping = match self.stopping {
            2 if last => 0,
            1 if last => 2,
            0 if closing && running => 1,
            phase => phase,
        };
        self.hard_closed = !input.hard_limit_disabled
            && (input.hpos == 0xd7 || self.hard_closed && input.hpos != 0x18);
        self.soft_enable = i8::from(soft || input.hpos == input.start);
        self.previous_enable = enable;

        // H1 is the counter's lowest bit, so a run starts on the parity of its
        // first clock. Nothing reads the counter between runs; it rests at 0.
        self.cycle = if running {
            (self.cycle + u8::from(input.clock)) & 31
        } else {
            u8::from(run && !input.hpos.is_multiple_of(2) != input.clock)
        };
        self.delay.run = running;
        self.run = i8::from(run);
        request
    }

    fn tick_original(&mut self, input: DisplayDmaInputs) -> Option<DisplayDmaReservation> {
        let mut request = None;
        if self.run > 0 {
            let last_mask = input.fetch_unit - 1;
            let last = self.cycle & last_mask == last_mask;
            if input.dma {
                request = self.request(input);
            }
            if input.clock {
                self.cycle = (self.cycle + 1) & 31;
            }
            if last {
                if self.stopping == 2 {
                    self.stopping = 0;
                    self.run = 0;
                    self.hard_closed = true;
                }
                if self.stopping == 1 {
                    self.stopping = 2;
                }
            }
        }
        self.original_comparators(input);
        request
    }

    fn latch_start(&mut self, hpos: u16) {
        if self.run < 0 && !hpos.is_multiple_of(2) {
            self.run = 1;
            self.cycle = 0;
        }
    }

    fn original_comparators(&mut self, input: DisplayDmaInputs) {
        // Stop observes the run before a coincident pending start latches on.
        if input.hpos == input.stop && self.run > 0 && self.stopping == 0 {
            self.stopping = 1;
        }
        self.latch_start(input.hpos);
        if input.hpos == 0x18 {
            self.hard_closed = false;
        }
        if input.hpos == 0xd7 && self.run != 0 && self.stopping == 0 {
            self.stopping = 1;
        }
        if !self.hard_closed
            && input.hpos == input.start
            && self.run == 0
            && input.dma
            && input.vertical
        {
            self.run = -1;
        }
        self.clock_disable(input);
    }

    fn clock_disable(&mut self, input: DisplayDmaInputs) {
        // The onoff1 A500 captures bracket the vertical-only stop inside a
        // lores fetch unit.
        let lores_close = input.fetch_start == 8 && input.dma && !input.vertical;
        let stop_boundary = self.cycle.is_multiple_of(4);
        if self.run == 2 && (!lores_close || stop_boundary) {
            self.run = 0;
            if self.stopping == 1 {
                self.stopping = 2;
            }
        }

        if self.run == 1 && (!input.dma || !input.vertical) {
            self.run = 2;
            if self.stopping == 1 {
                self.stopping = 2;
                self.run = 0;
            } else if lores_close && stop_boundary {
                self.run = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resting_sequencer_does_nothing() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut random = move |below: u32| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u32 % below
        };
        for (enhanced, alice) in [(false, false), (true, false), (true, true)] {
            let mut sequencer = DisplayDmaSequencer::default();
            let (mut dma, mut vertical, mut hard_limit_disabled) = (true, true, false);
            let (mut start, mut stop) = (0x38, 0xd0);
            let (mut resting, mut requested) = (0, 0);
            for clock in 0..2_000_000_u32 {
                if random(300) == 0 {
                    match random(5) {
                        0 => dma = random(4) != 0,
                        1 => vertical = random(3) != 0,
                        2 => hard_limit_disabled = random(4) == 0,
                        3 => start = random(0xe4) as u16,
                        _ => stop = random(0xe4) as u16,
                    }
                }
                let hpos = (clock % 227) as u16;
                let rests = sequencer.rests(
                    hpos,
                    start,
                    stop,
                    enhanced,
                    dma,
                    vertical,
                    hard_limit_disabled,
                );
                let before = sequencer;
                let request = sequencer.tick(DisplayDmaInputs {
                    hpos,
                    clock: hpos != 226,
                    enhanced,
                    alice,
                    dma,
                    vertical,
                    hard_limit_disabled,
                    start,
                    stop,
                    fetch_unit: 8,
                    fetch_start: 8,
                    max_planes: 8,
                    planes: 5,
                    width_words: 1,
                    fmode: 0,
                });
                requested += u32::from(request.is_some());
                if rests {
                    resting += 1;
                    assert!(request.is_none(), "requested at h={hpos:#x}");
                    assert_eq!(before, sequencer, "changed at h={hpos:#x}");
                }
            }
            assert!(resting > 400_000, "{resting}");
            assert!(requested > 100_000, "{requested}");
        }
    }

    fn last_plane_one_request(
        enhanced: bool,
        alice: bool,
        vertical_end: u16,
        dma_end: u16,
    ) -> Option<u16> {
        let mut sequencer = DisplayDmaSequencer::default();
        let mut last = None;
        for hpos in 0..0x90 {
            let request = sequencer.tick(DisplayDmaInputs {
                hpos,
                clock: true,
                enhanced,
                alice,
                dma: hpos < dma_end,
                vertical: hpos < vertical_end,
                hard_limit_disabled: false,
                start: 0x18,
                stop: 0xd0,
                fetch_unit: 8,
                fetch_start: 8,
                max_planes: 8,
                planes: 1,
                width_words: 1,
                fmode: 0,
            });
            if request.is_some_and(|request| request.channel == DisplayDmaChannel::Bitplane(0)) {
                last = Some(hpos);
            }
        }
        last
    }

    #[test]
    fn vertical_close_brackets_the_final_plane_one_request() {
        // Dirk W. Hoffmann, vAmigaTS, onoff1 A500 OCS, ECS and A1200 photos.
        // The blue line $E6 closes two CCKs before purple line $86.
        // These inputs reproduce the emulator trace for those writes.
        for (enhanced, alice) in [(false, false), (true, false), (true, true)] {
            for (close, last) in [(0x74, 0x71), (0x76, 0x79), (0x78, 0x79)] {
                assert_eq!(
                    last_plane_one_request(enhanced, alice, close, u16::MAX),
                    Some(last),
                    "vertical close at h=${close:02x}, enhanced={enhanced}, alice={alice}"
                );
            }
        }
    }

    #[test]
    fn dma_disable_keeps_its_stop_timing() {
        for (enhanced, alice) in [(false, false), (true, false), (true, true)] {
            assert_eq!(
                last_plane_one_request(enhanced, alice, u16::MAX, 0x76),
                Some(0x71)
            );
        }
    }

    /// Run two 227-CCK lines of one lores plane on an 8372A, with BPLEN given
    /// per line and CCK. Returns the second line's requests as (h, modulo).
    fn second_line(bplen: impl Fn(u8, u16) -> bool) -> Vec<(u16, bool)> {
        let mut sequencer = DisplayDmaSequencer::default();
        let mut requests = Vec::new();
        for line in 0..2 {
            for hpos in 0..227 {
                let request = sequencer.tick(DisplayDmaInputs {
                    hpos,
                    clock: true,
                    enhanced: true,
                    alice: false,
                    dma: bplen(line, hpos),
                    vertical: true,
                    hard_limit_disabled: false,
                    start: 0x38,
                    stop: 0xd0,
                    fetch_unit: 8,
                    fetch_start: 8,
                    max_planes: 8,
                    planes: 1,
                    width_words: 1,
                    fmode: 0,
                });
                if line == 1
                    && let Some(request) = request
                {
                    requests.push((hpos, request.add_modulo));
                }
            }
        }
        requests
    }

    // Dirk W. Hoffmann, vAmigaTS, bplen1 A500 ECS photo. BPLEN is cleared on
    // lines $70 and $80 and set again on lines $78 and $88. The picture data
    // gives the words each late line fetched; these inputs reproduce the
    // emulator trace for those writes.
    #[test]
    fn a_cut_inside_a_fetch_unit_leaves_its_stop_request() {
        let late = second_line(|line, h| if line == 0 { h < 0x92 } else { h >= 0x86 });
        assert_eq!(late, [(0x8f, false), (0x97, true)]);
    }

    #[test]
    fn a_cut_one_clock_before_the_unit_ends_leaves_the_stop_itself() {
        let late = second_line(|line, h| if line == 0 { h < 0x96 } else { h >= 0x8a });
        assert_eq!(late, [(0x93, true)]);
    }

    #[test]
    fn a_run_opened_for_one_clock_still_shortens_the_next() {
        // bplen1 ends its frame by clearing BPLEN as DDFSTRT matches, and the
        // photo's next frame starts with a shortened line.
        let opened = second_line(|line, h| line == 1 || h < 0x38);
        assert_eq!(opened, [(0x41, false), (0x49, true)]);

        let never_opened = second_line(|line, h| line == 1 || h < 0x36);
        assert_eq!(never_opened.len(), 20);
    }

    #[test]
    fn the_gate_delay_packs_into_six_bits() {
        for bits in 0..=u8::MAX {
            let delay = GateDelay::from_bits(bits);
            assert_eq!(delay.is_some(), bits < 0x40);
            assert!(delay.is_none_or(|delay| delay.to_bits() == bits));
        }
    }

    #[test]
    fn an_older_save_settles_into_the_current_run_states() {
        // (run, soft_enable, previous_enable) as the older model saved them.
        for (old, new) in [
            ((-1, 1, true), (0, 1, false)),
            ((0, 0, false), (0, 0, false)),
            ((1, -1, true), (1, 0, true)),
            ((2, 1, false), (1, 1, true)),
        ] {
            let mut sequencer = DisplayDmaSequencer {
                run: old.0,
                soft_enable: old.1,
                previous_enable: old.2,
                ..DisplayDmaSequencer::default()
            };
            sequencer.settle_enhanced(true, false);
            assert_eq!(
                (
                    sequencer.run,
                    sequencer.soft_enable,
                    sequencer.previous_enable
                ),
                new
            );
            assert_eq!(sequencer.delay.to_bits(), 0x03);
        }
    }

    #[test]
    fn an_older_save_made_during_a_cut_still_leaves_its_stop() {
        let mut sequencer = DisplayDmaSequencer {
            run: 2,
            cycle: 3,
            soft_enable: 1,
            ..DisplayDmaSequencer::default()
        };
        sequencer.settle_enhanced(false, true);
        sequencer.tick(DisplayDmaInputs {
            hpos: 0x7b,
            clock: true,
            enhanced: true,
            alice: false,
            dma: false,
            vertical: true,
            hard_limit_disabled: false,
            start: 0x38,
            stop: 0xd0,
            fetch_unit: 8,
            fetch_start: 8,
            max_planes: 8,
            planes: 1,
            width_words: 1,
            fmode: 0,
        });
        assert_eq!((sequencer.run, sequencer.stopping), (0, 1));
    }
}
