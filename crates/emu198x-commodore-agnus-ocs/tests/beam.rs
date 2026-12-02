//! Phase 1 characterization tests — Agnus beam counter + frame timing.
//!
//! Per HRM Chapter 6 (Display Hardware) and Appendix A (Beam Counter).
//! PAL: every line is 227 CCKs. NTSC: lines alternate 227 and 228 CCKs.
//!
//! The 1985 HRM gives the fields as 312 and 313 lines for PAL, and 262
//! and 263 for NTSC. VPOSR's LOF ("long frame") bit selects the long
//! field, and BPLCON0 LACE is only its "auto toggle control bit". With
//! LACE clear LOF holds, so a non-interlaced display repeats one field
//! length: long (313 PAL, 263 NTSC, 49.92 Hz and 59.83 Hz) while LOF is
//! set, as it is from reset. Interlace alternates long and short fields.

use emu198x_commodore_agnus_ocs::{
    Agnus, AgnusRegion, NTSC_LINES_PER_FRAME, PAL_CCKS_PER_LINE, PAL_LINES_PER_FRAME,
};

const PAL_CCKS_PER_FRAME: u64 = PAL_CCKS_PER_LINE as u64 * PAL_LINES_PER_FRAME as u64;
const PAL_CCKS_PER_LONG_FRAME: u64 = PAL_CCKS_PER_FRAME + PAL_CCKS_PER_LINE as u64;

/// Tick from the start of a field to the start of the next, counting the
/// lines the beam enters on the way, as the CIA-B TOD counter counts
/// horizontal syncs between two vertical-blank interrupts.
fn lines_in_next_field(a: &mut Agnus) -> u32 {
    assert_eq!((a.vpos, a.hpos), (0, 0), "start at the top of a field");
    let starting_vbl = a.vbl_count;
    let mut lines = 0;
    while a.vbl_count == starting_vbl {
        a.tick_cck();
        if a.hpos == 0 {
            lines += 1;
        }
    }
    lines
}

#[test]
fn pal_constants_match_hardware_reference() {
    assert_eq!(PAL_CCKS_PER_LINE, 227);
    assert_eq!(PAL_LINES_PER_FRAME, 312);
    assert_eq!(PAL_CCKS_PER_FRAME, 70_824);
    assert_eq!(PAL_CCKS_PER_LONG_FRAME, 71_051);
}

#[test]
fn tick_advances_hpos_then_wraps_to_vpos() {
    let mut a = Agnus::new();
    for _ in 0..PAL_CCKS_PER_LINE {
        a.tick_cck();
    }
    assert_eq!(a.hpos, 0);
    assert_eq!(a.vpos, 1);
}

#[test]
fn vpos_wraps_at_end_of_frame_non_interlace() {
    let mut a = Agnus::new();
    for _ in 0..PAL_CCKS_PER_FRAME {
        a.tick_cck();
    }
    assert_eq!(a.vpos, PAL_LINES_PER_FRAME, "the long field has line 312");
    for _ in 0..PAL_CCKS_PER_LINE {
        a.tick_cck();
    }
    assert_eq!(a.vpos, 0);
    assert_eq!(a.hpos, 0);
}

#[test]
fn ten_frames_traverses_exactly_ten_frame_periods() {
    let mut a = Agnus::new();
    for _ in 0..(10 * PAL_CCKS_PER_LONG_FRAME) {
        a.tick_cck();
    }
    assert_eq!(a.vpos, 0);
    assert_eq!(a.hpos, 0);
    assert_eq!(a.vbl_count, 10);
}

#[test]
fn mid_frame_position_is_reachable_and_correct() {
    let mut a = Agnus::new();
    // Beam at vpos=50, hpos=42.
    let ticks = 50 * u64::from(PAL_CCKS_PER_LINE) + 42;
    for _ in 0..ticks {
        a.tick_cck();
    }
    assert_eq!(a.vpos, 50);
    assert_eq!(a.hpos, 42);
}

// ─── Interlace / LOF ───────────────────────────────────────────────

#[test]
fn interlace_toggles_lof_every_frame_and_long_frame_has_extra_line() {
    let mut a = Agnus::new();
    a.bplcon0 = 0x0004; // LACE enabled
    assert!(a.lof, "starts in long (odd) frame");

    // Long frame: 313 lines × 227 CCKs.
    let long_frame = (u64::from(PAL_LINES_PER_FRAME) + 1) * u64::from(PAL_CCKS_PER_LINE);
    for _ in 0..long_frame {
        a.tick_cck();
    }
    assert!(!a.lof, "LOF toggles to short frame after long frame");
    assert_eq!(a.vpos, 0);

    // Short frame: 312 × 227.
    let short_frame = u64::from(PAL_LINES_PER_FRAME) * u64::from(PAL_CCKS_PER_LINE);
    for _ in 0..short_frame {
        a.tick_cck();
    }
    assert!(a.lof, "LOF toggles back to long after short");
}

#[test]
fn non_interlaced_fields_follow_the_held_lof_bit() {
    for (region, short_field) in [
        (AgnusRegion::Pal, u32::from(PAL_LINES_PER_FRAME)),
        (AgnusRegion::Ntsc, u32::from(NTSC_LINES_PER_FRAME)),
    ] {
        // From reset LOF is set, so every field is the long field.
        let mut a = Agnus::new_with_region(region);
        for field in 0..4 {
            assert_eq!(
                lines_in_next_field(&mut a),
                short_field + 1,
                "{region:?} non-interlaced field {field} with LOF set",
            );
            assert!(a.lof, "{region:?}: LOF must hold without LACE");
        }

        // With LOF clear, every field is the short field.
        let mut a = Agnus::new_with_region(region);
        a.lof = false;
        for field in 0..4 {
            assert_eq!(
                lines_in_next_field(&mut a),
                short_field,
                "{region:?} non-interlaced field {field} with LOF clear",
            );
            assert!(!a.lof, "{region:?}: LOF must hold without LACE");
        }
    }
}

#[test]
fn interlaced_fields_alternate_long_and_short() {
    for (region, short_field) in [
        (AgnusRegion::Pal, u32::from(PAL_LINES_PER_FRAME)),
        (AgnusRegion::Ntsc, u32::from(NTSC_LINES_PER_FRAME)),
    ] {
        let mut a = Agnus::new_with_region(region);
        a.bplcon0 = 0x0004; // LACE
        let fields: Vec<u32> = (0..4).map(|_| lines_in_next_field(&mut a)).collect();
        assert_eq!(
            fields,
            [short_field + 1, short_field, short_field + 1, short_field],
            "{region:?} interlaced fields",
        );
    }
}

#[test]
fn leaving_interlace_keeps_the_field_length_lof_last_selected() {
    let mut a = Agnus::new();
    a.bplcon0 = 0x0004; // LACE
    assert_eq!(lines_in_next_field(&mut a), 313);
    assert!(!a.lof, "the long field toggles LOF to the short field");

    a.bplcon0 = 0;
    for _ in 0..3 {
        assert_eq!(lines_in_next_field(&mut a), 312);
    }
}

// ─── NTSC region ───────────────────────────────────────────────────

#[test]
fn ntsc_region_uses_262_lines() {
    let mut a = Agnus::new_with_region_lines(262);
    a.lof = false;
    // Short field: 262 × 227 = 59,474 CCKs on this PAL-length line.
    for _ in 0..(262 * 227) {
        a.tick_cck();
    }
    assert_eq!(a.vpos, 0);
}
