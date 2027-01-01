//! What a late bitplane fetch does when it lands on a memory-refresh slot.
//!
//! The Alice cases come from Dirk Hoffmann's photographs of an A1200 running
//! the vAmigaTS programs `diwv12`, `diwv13`, `diwv14` and `doublematch1`. The
//! addresses are the ones those programs reach at the clash.

use emu198x_commodore_agnus_ocs::{
    Agnus, DisplayDmaChannel, DisplayDmaReservation, DmaStrobe, DmaTransfer, DmaTransferTarget,
};

const ALICE: u16 = 0x2300;
const ECS_8372A: u16 = 0x2000;
const ORIGINAL: u16 = 0;

const PLANE_1: u32 = 0x07_02d6;
const PLANE_2: u32 = 0x07_42d6;

fn agnus(id: u16) -> Agnus {
    let mut agnus = Agnus::new();
    agnus.agnus_id = id;
    agnus.bpl_pt[0] = PLANE_1;
    agnus.bpl_pt[1] = PLANE_2;
    agnus
}

fn edge(agnus: &mut Agnus) {
    agnus.tick_cck();
    if let Some(reservation) = agnus.begin_dma_cck() {
        agnus.sample_bitplane_dma_address(reservation);
    }
}

/// Fetch one word for `plane` in a slot refresh also claims, and return the
/// address the shared slot put on the bus.
fn clash(agnus: &mut Agnus, plane: u8, fixed: DmaTransferTarget) -> u32 {
    let reservation = DisplayDmaReservation {
        channel: DisplayDmaChannel::Bitplane(plane),
        width_words: agnus.bpl_fetch_width(),
        fmode: agnus.fmode,
        add_modulo: true,
    };
    assert!(agnus.reserve_display_dma(reservation));
    edge(agnus);
    assert!(agnus.admit_refresh_dma(DmaTransfer {
        target: fixed,
        address: agnus.refresh_dma_pointer(),
    }));
    edge(agnus);
    let transfer = agnus.claim_dma_service().expect("shared slot");
    agnus.service_combined_refresh_dma(transfer);
    agnus.service_displaced_display_dma(transfer);
    transfer.address
}

const LINE_START: DmaTransferTarget = DmaTransferTarget::Strobe(DmaStrobe::Horizontal);

/// `diwv12` and `diwv13`: plane 1 loses the fetch but stays where it was, so
/// its column does not move.
#[test]
fn alice_bitplane_keeps_its_place_when_it_shares_a_refresh_slot() {
    for fixed in [LINE_START, DmaTransferTarget::Refresh] {
        let mut agnus = agnus(ALICE);
        agnus.bpl1mod = 40;
        assert_eq!(clash(&mut agnus, 0, fixed), PLANE_1);
        assert_eq!(agnus.bpl_pt[0], PLANE_1);
        assert_eq!(agnus.bpl_pt[1], PLANE_2);
    }
}

/// `diwv14`: both planes share a refresh slot on one line. Refresh carries
/// plane 2's address into plane 1, and the two columns land together in red.
#[test]
fn alice_refresh_carries_one_planes_address_into_the_next() {
    let mut agnus = agnus(ALICE);
    assert_eq!(clash(&mut agnus, 1, LINE_START), PLANE_2);
    assert_eq!(
        clash(&mut agnus, 0, DmaTransferTarget::Refresh),
        PLANE_1 | PLANE_2
    );
    assert_eq!(agnus.bpl_pt[0], PLANE_2);
    assert_eq!(agnus.bpl_pt[1], PLANE_2);
}

/// `doublematch1`: repeated clashes fill the refresh pointer with ones, and
/// each later line starts at that same word instead of the one after it.
#[test]
fn alice_bitplane_does_not_step_past_a_full_refresh_pointer() {
    let mut agnus = agnus(ALICE);
    agnus.write_refptr(0xffff);
    assert_eq!(agnus.refresh_dma_pointer(), 0x1f_fffe);
    assert_eq!(clash(&mut agnus, 0, DmaTransferTarget::Refresh), 0x1f_fffe);
    assert_eq!(agnus.bpl_pt[0], 0x1f_fffe);
}

/// The A500 ECS photograph of `diwv13` shows noise: the plane takes the
/// refresh address and steps on from it.
#[test]
fn ecs_8372a_bitplane_takes_the_refresh_address() {
    let mut agnus = agnus(ECS_8372A);
    let refresh = agnus.refresh_dma_pointer();
    assert_eq!(clash(&mut agnus, 0, LINE_START), refresh);
    assert_eq!(agnus.bpl_pt[0], refresh + 2);
    assert_eq!(agnus.bpl_pt[1], PLANE_2);
}

/// `hwstop1`, `hwstop2` and `hwstop7`, A500 OCS photographs: with DDFSTRT and
/// DDFSTOP both $00 in hires, plane 1 shares a refresh slot and still shows its
/// own data, so the refresh pointer cannot have replaced its address.
///
/// The plane steps because this slot's timing strobe suppresses its word. In a
/// plain refresh slot the word is read, and the plane's pointer stays put.
#[test]
fn original_agnus_bitplane_ors_its_address_with_refresh() {
    let mut agnus = agnus(ORIGINAL);
    agnus.write_refptr(0x1000);
    assert_eq!(clash(&mut agnus, 0, LINE_START), PLANE_1 | 0x1000);
    assert_eq!(agnus.bpl_pt[0], (PLANE_1 | 0x1000) + 2);
    assert_eq!(agnus.refresh_dma_pointer(), (PLANE_1 | 0x1000) + 2);
    assert_eq!(agnus.bpl_pt[1], PLANE_2);
}
