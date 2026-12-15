//! With `STASH_TUNING=1` (a debug build only; for development) Tuning works as it did: a tuning is mpv's `pitch` = hz / 440, and the
//! player reports it. The engine's own tuner (`audio::TUNER`) goes in front of the filter list while the pitch is not 1
//! and comes out when it is 1, only at seams (a song opens, a seek, nothing playing), whatever the equalizer writes
//! there or clears; the equalizer reads back only its own part. At 440 a song reaches the output untouched, as with
//! Tuning hidden. Needs libmpv; without it the tests say so and pass.

mod common;

use std::sync::Once;
use std::time::{Duration, Instant};

use common::{RATE, library, read_wav, scratch, signal, write_wav};
use stash_core::audio::{Output, TUNER};
use stash_core::eq::{Eq, Tilt};
use stash_core::player::{Player, PlayerState, QueueItem, tuning_available};

/// Turns the switch on, before anything reads it (it is read once per process). False in a release build, where the
/// override is ignored (there is nothing to test then).
fn switch_on() -> bool {
    if !cfg!(debug_assertions) {
        eprintln!("SKIPPED: STASH_TUNING is ignored in a release build");
        return false;
    }
    static ON: Once = Once::new();
    // Every test of this file comes through here before it starts a player.
    ON.call_once(|| unsafe { std::env::set_var("STASH_TUNING", "1") });
    assert!(tuning_available());
    true
}

fn until(player: &Player, what: &str, wanted: impl Fn(&PlayerState) -> bool) -> PlayerState {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let state = player.state();
        if wanted(&state) {
            return state;
        }
        assert!(
            Instant::now() < deadline,
            "waited 30 s for: {what}; the player says {state:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The whole list holds the tuner once, in front, and the equalizer's part (read back without it) is `eq_part`.
fn tuner_in_front(player: &Player, eq_part: &str, when: &str) {
    let whole = player.whole_filters();
    assert!(whole.starts_with(TUNER), "{when}: the tuner leads: {whole}");
    assert_eq!(
        whole.matches("@tune:").count(),
        1,
        "{when}: the tuner once: {whole}"
    );
    let theirs = player.filters();
    assert!(
        !theirs.contains("@tune"),
        "{when}: the equalizer reads back its own: {theirs}"
    );
    if eq_part.is_empty() {
        assert_eq!(theirs, "", "{when}: the tuner alone: {whole}");
    } else {
        assert!(
            theirs.starts_with(eq_part),
            "{when}: the equalizer's part: {theirs}"
        );
    }
}

/// No tuner in the list, and the equalizer's part is `eq_part`.
fn no_tuner(player: &Player, eq_part: &str, when: &str) {
    let whole = player.whole_filters();
    assert!(!whole.contains("@tune"), "{when}: no tuner: {whole}");
    if eq_part.is_empty() {
        assert_eq!(whole, "", "{when}: no filter at all");
    } else {
        assert!(whole.starts_with(eq_part), "{when}: {whole}");
    }
}

fn item(id: i64, locator: &str) -> QueueItem {
    QueueItem {
        id: Some(id),
        addon: None,
        title: format!("Tone {id}"),
        artist: "Sine".into(),
        album: None,
        locator: locator.to_string(),
        art: None,
        duration_ms: None,
        qid: 0,
    }
}

#[test]
fn with_the_switch_on_a_tuning_sets_the_pitch_as_before() {
    if !switch_on() {
        return;
    }
    let Some(library) = library() else { return };
    let player = Player::start(&library, &Output::Silent).unwrap();
    no_tuner(&player, "", "at the start");
    assert_eq!(player.pitch(), Some(1.0));
    player.set_tuning(432.0).unwrap();
    assert!((player.pitch().expect("mpv says its pitch") - 432.0 / 440.0).abs() < 1e-6);
    let state = player.state();
    assert_eq!((state.tuning, state.tuning_available), (432.0, true));
    player.set_tuning(440.0).unwrap();
    assert_eq!(player.pitch(), Some(1.0));

    // Nothing playing, at 440: the equalizer's list alone, written and cleared as always.
    let more_bass = Eq {
        on: true,
        bass: Tilt::More,
        treble: Tilt::AsIs,
        correction: None,
    };
    let off = Eq {
        on: false,
        ..more_bass.clone()
    };
    player.set_eq(more_bass.clone()).unwrap();
    no_tuner(
        &player,
        "@frames:",
        "the equalizer on at 440, nothing playing",
    );
    player.set_eq(off.clone()).unwrap();
    no_tuner(&player, "", "the equalizer off at 440, nothing playing");
    // At 432 nothing is written by the tuning itself; the next write with nothing playing (a seam) puts it in.
    player.set_tuning(432.0).unwrap();
    no_tuner(&player, "", "tuned, nothing written yet");
    player.set_eq(more_bass.clone()).unwrap();
    tuner_in_front(
        &player,
        "@frames:",
        "the equalizer on at 432, nothing playing",
    );
    assert!(player.filters().contains("@eq:"), "{}", player.filters());
    player.set_eq(off.clone()).unwrap();
    tuner_in_front(&player, "", "the equalizer off at 432, nothing playing");

    // A song at 432: the tuner is in from its start, and the readout says the samples are converted (it works in
    // floats). The equalizer turned on goes in behind it; turned off, it glides out (leaving its frames).
    let dir = scratch("tuning-on");
    let song = dir.join("song.wav");
    write_wav(&song, RATE, &signal(RATE as usize * 20));
    let song = song.to_str().unwrap().to_string();
    player.play(vec![item(1, &song)]).unwrap();
    until(&player, "the song playing, converted", |s| {
        s.status == "playing"
            && s.position_ms > 300
            && s.signal.as_ref().is_some_and(|g| g.converted)
    });
    tuner_in_front(&player, "", "playing at 432, the equalizer off");
    player.set_eq(more_bass).unwrap();
    until(&player, "the song equalized", |s| {
        s.signal.as_ref().is_some_and(|g| g.equalized)
    });
    tuner_in_front(&player, "@frames:", "the equalizer turned on while playing");
    player.set_eq(off).unwrap();
    until(&player, "the equalizer glided out", |_| {
        !player.filters().contains("@eq:")
    });
    tuner_in_front(&player, "@frames:", "the equalizer glided out");

    // Back at 440 in mid-song: nothing is rebuilt while the song plays, so the tuner stays (at a pitch of 1) until a
    // seam. A seek is one: the tuner and the equalizer's frames go. The output keeps the format it opened with (float,
    // for the song tuned), so until it opens again the readout says the samples are converted (their values are the
    // song's own: see tests/tuner.rs).
    player.set_tuning(440.0).unwrap();
    assert_eq!(player.pitch(), Some(1.0));
    tuner_in_front(&player, "@frames:", "back at 440 in mid-song");
    player.seek_to(10.0).unwrap();
    no_tuner(&player, "", "after the seek");
    until(&player, "the song playing on after the seek", |s| {
        s.status == "playing"
            && s.position_ms >= 10_000
            && s.signal
                .as_ref()
                .is_some_and(|g| g.converted && !g.equalized)
    });
    // A stop and a new song do not open it again (measured); the output opened again (here: chosen again, which an
    // output change does; in exclusive mode every pause and play does it too) takes the song untouched.
    player.set_device("auto").unwrap();
    let untouched = until(
        &player,
        "the song untouched once the output opened again",
        |s| {
            s.status == "playing"
                && s.signal.as_ref().is_some_and(|g| {
                    g.output.format.is_some()
                        && !g.converted
                        && !g.equalized
                        && !g.scaled
                        && !g.resampled
                })
        },
    );
    assert_eq!(untouched.speed, 1.0);
    no_tuner(&player, "", "the output opened again at 440");
    // At 432 in mid-song: the list is left alone (mpv's own tuner shifts the rest of the song); the next song opens
    // with the tuner in.
    player.set_tuning(432.0).unwrap();
    no_tuner(&player, "", "tuned in mid-song");
    player.play(vec![item(2, &song)]).unwrap();
    until(&player, "the next song playing", |s| {
        s.status == "playing"
            && s.track.as_ref().and_then(|t| t.id) == Some(2)
            && s.position_ms > 300
    });
    tuner_in_front(&player, "", "the next song");
    assert!((player.pitch().expect("mpv says its pitch") - 432.0 / 440.0).abs() < 1e-6);
    assert_eq!(player.state().tuning, 432.0);
    player.stop().unwrap();
    drop(player);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn at_440_a_song_reaches_the_output_untouched() {
    if !switch_on() {
        return;
    }
    let Some(library) = library() else { return };
    let dir = scratch("tuning-on-440");
    let song = dir.join("song.wav");
    let input = signal(RATE as usize * 3);
    write_wav(&song, RATE, &input);
    let out = dir.join("out.wav");
    let player = Player::start(&library, &Output::PcmFile(out.clone())).unwrap();
    // A listener who had 432 and went back to 440.
    player.set_tuning(432.0).unwrap();
    player.set_tuning(440.0).unwrap();
    player.play(vec![item(1, song.to_str().unwrap())]).unwrap();
    until(&player, "the end", |s| s.resting);
    no_tuner(&player, "", "after the song");
    player.stop().unwrap();
    drop(player); // closes the output: the WAV is complete from here on
    let wav = read_wav(&out);
    assert_eq!(
        (wav.format, wav.channels, wav.rate, wav.bits),
        (1, 2, RATE, 16),
        "the song's own format"
    );
    let got = wav.samples();
    assert_eq!(got.len(), input.len(), "no sample added or dropped");
    if let Some(at) = got.iter().zip(&input).position(|(g, w)| g != w) {
        panic!("the output differs from the song at sample {at}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
