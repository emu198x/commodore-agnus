# ERSY beam readback without external sync

1. In the shared OCS Agnus implementation, add a regression for both beam
   registers across ERSY enable, repeated writes and disable. Run it against
   the original code to confirm it detects the moving readback.
2. Follow the native BPLCON0 write and beam read paths shared by Agnus and
   Alice. Use the Kickstart 1.3 probe as the register-level oracle and the
   vendored Copperline and FS-UAE references to check the absent-sync case.
3. After agreement on persistence and publication, qualify the latch through
   the public crates and the Amiga runtime's compatible snapshot envelope.
   Boot stock OCS, ECS and AGA ROMs, including NTSC, and compare the region
   and genlock flags with the captured baseline.
