//! slotPlus 3.4: a DS game keeps a deeper sound reserve (100 ms, not 67), so its slowest
//! scenes don't empty it; any other game keeps the usual one.

use slot::audio::{ring_capacity, set_deep, Ring};

#[test]
fn a_ds_game_keeps_a_deeper_reserve_and_the_next_game_the_usual_one() {
    set_deep(false);
    assert_eq!(ring_capacity(48_000), 6_400, "the usual: 8/60 s");
    let ring = Ring::new(ring_capacity(48_000));
    ring.reopen(48_000);
    assert_eq!(ring.capacity_frames(), 6_400);

    // A DS game opens with the output still open from the last game.
    set_deep(true);
    ring.fit();
    assert_eq!(ring.capacity_frames(), 9_600, "12/60 s for a DS game");
    assert_eq!(
        ring.queued_frames(),
        4_800,
        "starts half full, as a reopen does"
    );

    // Then another system.
    set_deep(false);
    ring.fit();
    assert_eq!(ring.capacity_frames(), 6_400);
    // And nothing changes when it already fits.
    ring.fit();
    assert_eq!(ring.capacity_frames(), 6_400);
}
