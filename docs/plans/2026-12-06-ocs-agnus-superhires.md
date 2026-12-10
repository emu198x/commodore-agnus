# OCS Agnus and BPLCON0 bit 6

1. Add a test to `crates/emu198x-commodore-agnus-ocs/src/agnus.rs` comparing full bitplane reservation traces with bit 6 clear and set on the 8371 and 8372A. Check the older slot-inspection path using the documented 20-word lores and 40-word hires display windows.
2. Decode resolution from the DMA-stage BPLCON0 value with the SHRES input qualified by Agnus generation. Preserve the raw register and the existing delayed state. Use the qualified value in the request sequencer, the slot query and non-AGA plane decoding.
3. Run formatting, Clippy and workspace tests. Track the board replay in emu198x/emu198x#2499 after the Denise and Agnus releases are consumed.

The Amiga Hardware Reference Manual, 3rd edition (Commodore-Amiga / Addison-Wesley),
lists bit 6 as unused on OCS and SHRES on ECS and later. The same register
reaches Denise separately through the board mirror.

The 8371 requested 80 bitplane words instead of 20 in a normal lores
display window when bit 6 was set. After the fix the complete OCS lores
and hires request traces match with bit 6 set or clear. The 8372A still
requests words at the faster rate when SHRES is selected.
