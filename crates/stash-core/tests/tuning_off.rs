//! Tuning is not available in this build (the first PC release): whatever Tuning is asked for, mpv's `pitch` stays 1
//! and the player says 440, and the engine's own tuner is never put in the filter list: the list is the equalizer's
//! alone, as before. Needs libmpv (see `common::library`); without it the test says so and passes.

mod common;

use common::library;
use stash_core::audio::Output;
use stash_core::eq::{Eq, Tilt};
use stash_core::player::{Player, STANDARD_HZ, tuning_available};

#[test]
fn a_tuning_asked_for_leaves_the_pitch_at_one_while_tuning_is_off() {
    // The switch is read once per process; this file never turns it on.
    assert!(!tuning_available());
    let Some(library) = library() else { return };
    let player = Player::start(&library, &Output::Silent).unwrap();
    assert_eq!(player.pitch(), Some(1.0));
    assert_eq!(player.whole_filters(), "", "no filter at the start");
    // What a stored 432 does at startup, and a change from the window.
    for hz in [432.0, 444.0, 392.0, f64::NAN] {
        player.set_tuning(hz).unwrap();
        assert_eq!(player.pitch(), Some(1.0), "after asking for {hz}");
        let state = player.state();
        assert_eq!(
            (state.tuning, state.tuning_available),
            (STANDARD_HZ, false),
            "after asking for {hz}"
        );
        assert_eq!(player.whole_filters(), "", "after asking for {hz}");
    }
    // Speed is untouched by all this.
    player.set_speed(1.25).unwrap();
    assert_eq!(player.state().speed, 1.25);
    assert_eq!(player.pitch(), Some(1.0));
    // The equalizer writes and clears the list as it always did: nothing of the tuner's in it.
    let more_bass = Eq {
        on: true,
        bass: Tilt::More,
        treble: Tilt::AsIs,
        correction: None,
    };
    player.set_eq(more_bass.clone()).unwrap();
    let whole = player.whole_filters();
    assert!(
        whole.starts_with("@frames:") && whole.contains("@eq:") && !whole.contains("@tune"),
        "the equalizer's list alone: {whole}"
    );
    assert_eq!(player.filters(), whole, "read back as it is");
    player
        .set_eq(Eq {
            on: false,
            ..more_bass
        })
        .unwrap();
    assert_eq!(player.whole_filters(), "", "cleared to none");
}
