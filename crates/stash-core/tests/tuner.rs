//! The engine's own tuner (`audio::TUNER`, kept while Tuning is available) through the real engine: it goes in and
//! out of the filter list at seams only, as the pitch asks; with a pitch set, mpv stretches with it and adds no tuner
//! of its own (without it, mpv adds one); left in the list at a pitch of 1 (the rest of a song after Tuning went back
//! to 440 in mid-song), it hands on the song's own values, as floats. Needs libmpv (see `common::library`); without it
//! the tests say so and pass.

mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{RATE, Wav, library, read_wav, scratch, signal, write_wav};
use stash_core::audio::{EndReason, Engine, Event, Output, TUNER};
use stash_core::eq::FRAMES;

/// The samples of a WAV the engine wrote, as floats: 16-bit or float.
fn floats(wav: &Wav) -> Vec<f32> {
    match (wav.format, wav.bits) {
        (3, 32) => wav
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect(),
        (1, 16) => wav.samples().iter().map(|s| *s as f32 / 32768.0).collect(),
        other => panic!("a WAV of format {other:?}"),
    }
}

/// Plays `song` to `out` on an engine readied by `ready`: the engine's log, and the whole list it held.
fn play(
    library: &Path,
    song: &Path,
    out: &Path,
    ready: impl FnOnce(&mut Engine),
) -> (Vec<String>, String) {
    let mut engine = Engine::start(library, &Output::PcmFile(out.to_path_buf()), "v").unwrap();
    ready(&mut engine);
    let list = engine.mpv().get("af").unwrap_or_default();
    engine.play_now(song.to_str().unwrap()).unwrap();
    let mut log = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        assert!(
            Instant::now() < deadline,
            "the engine did not finish in 30 s:\n{}",
            log.join("\n")
        );
        match engine.next_event(0.5) {
            Event::EndFile(reason) => {
                assert!(
                    matches!(reason, EndReason::Eof),
                    "the song ended with {reason:?}:\n{}",
                    log.join("\n")
                );
                break;
            }
            Event::Shutdown => break,
            Event::Log { prefix, text, .. } => log.push(format!("[{prefix}] {text}")),
            _ => {}
        }
    }
    drop(engine); // closes the output: the WAV is complete from here on
    (log, list)
}

#[test]
fn the_tuner_goes_in_and_out_at_seams_only_as_the_pitch_asks() {
    let Some(library) = library() else { return };
    let whole = |engine: &Engine| engine.mpv().get("af").unwrap_or_default();
    // Not kept (Tuning not available): never in the list, whatever the pitch.
    let plain = Engine::start(&library, &Output::Null, "no").unwrap();
    plain.mpv().set("pitch", "0.981818").unwrap();
    assert!(!plain.tuner_due());
    plain.set_filters_at_seam(None).unwrap();
    assert_eq!(whole(&plain), "");
    plain.set_filters_at_seam(Some(FRAMES)).unwrap();
    assert!(!whole(&plain).contains("@tune"), "{}", whole(&plain));
    drop(plain);

    let mut engine = Engine::start(&library, &Output::Null, "no").unwrap();
    engine.keep_tuner();
    assert_eq!(whole(&engine), "", "kept, but the pitch is 1");
    assert!(!engine.tuner_due());
    engine.set_filters_at_seam(Some(FRAMES)).unwrap();
    assert!(whole(&engine).starts_with("@frames:"), "{}", whole(&engine));
    // Tuned: not in yet, and a write between seams leaves it out.
    engine.mpv().set("pitch", "0.981818").unwrap();
    assert!(engine.tuner_due());
    engine.set_filters(None).unwrap();
    assert_eq!(whole(&engine), "", "between seams it stays out");
    // At a seam it goes in front, and the read-back leaves it out.
    engine.set_filters_at_seam(Some(FRAMES)).unwrap();
    assert!(!engine.tuner_due());
    assert!(
        whole(&engine).starts_with(&format!("{TUNER},@frames:")),
        "{}",
        whole(&engine)
    );
    assert!(
        engine.filters().starts_with("@frames:"),
        "{}",
        engine.filters()
    );
    engine.set_filters(None).unwrap();
    assert_eq!(
        whole(&engine),
        TUNER,
        "cleared between seams: the tuner stays"
    );
    assert_eq!(engine.filters(), "");
    // Back at 1: it stays until a seam, then comes out.
    engine.mpv().set("pitch", "1.000000").unwrap();
    assert!(engine.tuner_due());
    engine.set_filters(Some(FRAMES)).unwrap();
    assert_eq!(whole(&engine).matches("@tune:").count(), 1);
    assert!(whole(&engine).starts_with(TUNER), "{}", whole(&engine));
    engine.set_filters_at_seam(None).unwrap();
    assert_eq!(whole(&engine), "", "out at the seam");
    assert!(!engine.tuner_due());
}

#[test]
fn with_a_pitch_mpv_stretches_with_the_tuner_and_adds_none_of_its_own() {
    let Some(library) = library() else { return };
    let dir = scratch("tuner-pitch");
    let song = dir.join("song.wav");
    let input = signal(RATE as usize * 3);
    write_wav(&song, RATE, &input);
    let frames = input.len() / 2;
    // 432 Hz: mpv plays the samples slower (lower) and a stretcher brings the length back.
    for (tuner, name) in [(true, "tuned.wav"), (false, "own.wav")] {
        let out = dir.join(name);
        let (log, list) = play(&library, &song, &out, |engine| {
            if tuner {
                engine.keep_tuner();
            }
            engine.mpv().set("pitch", "0.981818").unwrap();
            // The seam the player makes as a file opens.
            engine.set_filters_at_seam(None).unwrap();
        });
        let added = log.iter().any(|l| l.contains("adding scaletempo"));
        let wav = read_wav(&out);
        let got = floats(&wav).len() / 2;
        let off = (got as f64 / frames as f64 - 1.0).abs();
        if tuner {
            assert_eq!(list, TUNER, "the list the engine held");
            assert!(!added, "mpv added a tuner of its own:\n{}", log.join("\n"));
        } else {
            assert_eq!(list, "", "no list without the tuner");
            // The check above means something: without the tuner, mpv says it adds its own.
            assert!(
                added,
                "mpv did not say it adds its own:\n{}",
                log.join("\n")
            );
        }
        // Not stretched, the song would last 1.85 % longer.
        assert!(
            off < 0.005,
            "{name}: {got} frames for {frames} in ({:.2} % off)",
            off * 100.0
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn left_in_at_a_pitch_of_one_the_tuner_hands_on_the_songs_own_values() {
    let Some(library) = library() else { return };
    let dir = scratch("tuner-one");
    let input = signal(RATE as usize * 3);
    let song = dir.join("song.wav");
    write_wav(&song, RATE, &input);
    let out = dir.join("out.wav");
    // Tuned, then back at 440 with no seam since: the tuner is still in the list.
    let (_, list) = play(&library, &song, &out, |engine| {
        engine.keep_tuner();
        engine.mpv().set("pitch", "0.981818").unwrap();
        engine.set_filters_at_seam(None).unwrap();
        engine.mpv().set("pitch", "1.000000").unwrap();
    });
    assert_eq!(list, TUNER);
    let wav = read_wav(&out);
    // The values are the song's own, but no longer in its format: the tuner works in floats and hands them on so.
    assert_eq!((wav.format, wav.bits), (3, 32), "the format handed on");
    let got = floats(&wav);
    let want: Vec<f32> = input.iter().map(|s| *s as f32 / 32768.0).collect();
    if let Some(at) = got.iter().zip(&want).position(|(g, w)| g != w) {
        panic!(
            "the output differs from the song at sample {at} (frame {}): {} for {}",
            at / 2,
            got[at],
            want[at]
        );
    }
    // At the very end of what plays the tuner keeps the last frame back (measured: one frame); nothing else is
    // missing, and nothing is added.
    assert!(
        got.len() <= want.len() && want.len() - got.len() <= 2,
        "{} frames out for {} in",
        got.len() / 2,
        want.len() / 2
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Plays `a` then `b` gapless to `out`, the tuner kept, the pitch `start` from the first sample and `then` once `a`
/// plays; at each file's start the list is written at a seam, as the player does (its `on_preloaded` hook). How many
/// times the output opened, the frames written, and the whole list as each file started.
fn join(
    library: &Path,
    (a, b): (&Path, &Path),
    out: &Path,
    start: &str,
    then: &str,
) -> (usize, usize, Vec<String>) {
    let mut engine = Engine::start(library, &Output::PcmFile(out.to_path_buf()), "v").unwrap();
    engine.keep_tuner();
    engine.mpv().hook_add("on_preloaded", 0).unwrap();
    engine.mpv().set("pitch", start).unwrap();
    engine.play_now(a.to_str().unwrap()).unwrap();
    engine.play_next(b.to_str().unwrap()).unwrap();
    let (mut opened, mut ended, mut restarted) = (0, 0, false);
    let mut lists = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(30);
    while ended < 2 {
        assert!(
            Instant::now() < deadline,
            "the engine did not finish in 30 s"
        );
        match engine.next_event(0.5) {
            Event::Hook { id, .. } => {
                engine.set_filters_at_seam(None).unwrap();
                lists.push(engine.mpv().get("af").unwrap_or_default());
                engine.mpv().hook_continue(id).unwrap();
            }
            Event::PlaybackRestart if !restarted => {
                restarted = true;
                engine.mpv().set("pitch", then).unwrap();
            }
            Event::EndFile(reason) => {
                assert!(matches!(reason, EndReason::Eof), "{reason:?}");
                ended += 1;
            }
            // mpv says "AO: [pcm] 44100Hz stereo 2ch s16" each time it opens an audio output.
            Event::Log { text, .. } if text.starts_with("AO: [") => opened += 1,
            _ => {}
        }
    }
    drop(engine); // closes the output: the WAV is complete from here on
    (opened, floats(&read_wav(out)).len() / 2, lists)
}

#[test]
fn tuning_turned_on_or_off_in_mid_song_keeps_the_next_join_gapless() {
    // The tuner goes in or comes out at the next join; the output is not opened again for it (it keeps the format it
    // opened with, and the samples are converted to it), and nothing of either song is lost.
    let Some(library) = library() else { return };
    let dir = scratch("tuner-joins");
    let input = signal(RATE as usize * 6);
    let cut = input.len() / 2;
    let (a, b) = (dir.join("a.wav"), dir.join("b.wav"));
    write_wav(&a, RATE, &input[..cut]);
    write_wav(&b, RATE, &input[cut..]);
    let (at_440, at_432) = ("1.000000", "0.981818");
    for (start, then, lists, what) in [
        (at_440, at_440, ["", ""], "440 throughout"),
        (at_432, at_432, [TUNER, TUNER], "432 throughout"),
        (at_432, at_440, [TUNER, ""], "back to 440 in mid-song"),
        (at_440, at_432, ["", TUNER], "tuned in mid-song"),
    ] {
        let out = dir.join("out.wav");
        let (opened, frames, written) = join(&library, (&a, &b), &out, start, then);
        assert_eq!(written, lists, "{what}: the list as each song started");
        assert_eq!(opened, 1, "{what}: the output opened once");
        // A stretcher keeps the length. A pitch changed in mid-song moves it a little: mpv changes the resampling and
        // the stretching at slightly different places in what it holds (measured up to 801 frames, 18 ms, playing as
        // fast as the decoder goes). An output opened again would have started the file over (half of it gone).
        let off = (frames as f64 / (input.len() / 2) as f64 - 1.0).abs();
        assert!(
            off < 0.01,
            "{what}: {frames} frames written for {} in",
            input.len() / 2
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
