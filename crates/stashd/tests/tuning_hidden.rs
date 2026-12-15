//! Tuning is not available in this build: a Tuning kept from an earlier run does not act, the API says it is not
//! available, and what is kept stays kept (it comes back when Tuning does). Nothing of Tuning's stands between the file
//! and the output either: a song reaches the output in its own format (the tuner kept while Tuning is available would
//! hand it on as floats). Needs libmpv for the player parts.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use stash_core::Library;
use stash_core::audio::Output;
use stash_core::scan::scan_folder;
use stashd::serve::{Core, Options};

fn engine() -> Option<PathBuf> {
    stash_core::audio::find_library().or_else(|| {
        let name = if cfg!(windows) { "libmpv-2.dll" } else { "libmpv.so.2" };
        let bundled = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../third_party/mpv")
            .join(name);
        bundled.is_file().then_some(bundled)
    })
}

/// A WAV of `seconds` of a quiet tone, 16-bit stereo at 44.1 kHz.
fn tone(path: &Path, seconds: u32) {
    let frames = 44_100 * seconds;
    let data = frames * 4;
    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&44_100u32.to_le_bytes());
    bytes.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for n in 0..frames {
        let s = (3000.0 * (std::f64::consts::TAU * 441.0 * n as f64 / 44_100.0).sin()) as i16;
        bytes.extend_from_slice(&s.to_le_bytes());
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn a_kept_tuning_does_not_act_and_the_api_refuses_a_new_one() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED: no libmpv found");
        return;
    };
    let dir = std::env::temp_dir().join(format!("stash-tuning-hidden-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let music = dir.join("music");
    std::fs::create_dir_all(&music).unwrap();
    tone(&music.join("tone.wav"), 10);
    let db = dir.join("library.db");
    // A 432 kept by an earlier run, and a song to play.
    let id = {
        let mut library = Library::open(&db).unwrap();
        library.set_setting("tuning", "432").unwrap();
        scan_folder(&mut library, &music, |_| {}).unwrap();
        library.track_ids_at(0, 10).unwrap()[0]
    };

    let core = Core::bind(Options {
        db: db.clone(),
        ui: None,
        port: 0,
        bench_out: None,
        audio: Some(Output::Silent),
        mpv: Some(engine),
        play_counts_between_seconds: None,
    })
    .unwrap();
    let base = format!("http://127.0.0.1:{}", core.port());
    std::thread::spawn(move || core.run());
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into();

    let mut state = agent.get(&format!("{base}/api/player")).call().unwrap();
    let state: Value = state.body_mut().read_json().unwrap();
    // `tuning` is read from mpv's own pitch, so a stored 432 that leaked into the engine at startup would show here.
    assert_eq!(state["tuning"], 440.0);
    assert_eq!(state["tuning_available"], false);

    let mut answer = agent
        .post(&format!("{base}/api/player/tuning"))
        .send_json(json!({ "hz": 444 }))
        .unwrap();
    assert_eq!(answer.status().as_u16(), 409);
    let answer: Value = answer.body_mut().read_json().unwrap();
    assert_eq!(answer["error"]["message"], "Tuning is not available yet");

    // Speed still works.
    let mut sped = agent
        .post(&format!("{base}/api/player/speed"))
        .send_json(json!({ "speed": 1.25 }))
        .unwrap();
    assert_eq!(sped.status().as_u16(), 200);
    let sped: Value = sped.body_mut().read_json().unwrap();
    assert_eq!((sped["speed"].as_f64(), sped["tuning"].as_f64()), (Some(1.25), Some(440.0)));

    // At the speed as recorded, a song plays in its own format, from the decoder to the output (another speed has mpv
    // stretch it, in floats).
    let mut back = agent
        .post(&format!("{base}/api/player/speed"))
        .send_json(json!({ "speed": 1 }))
        .unwrap();
    assert_eq!(back.status().as_u16(), 200);
    let back: Value = back.body_mut().read_json().unwrap();
    assert_eq!(back["speed"].as_f64(), Some(1.0));
    let played = agent
        .post(&format!("{base}/api/player/play"))
        .send_json(json!({ "ids": [id] }))
        .unwrap();
    assert_eq!(played.status().as_u16(), 200);
    let deadline = Instant::now() + Duration::from_secs(10);
    let signal = loop {
        let mut state = agent.get(&format!("{base}/api/player")).call().unwrap();
        let state: Value = state.body_mut().read_json().unwrap();
        if state["status"] == "playing" && state["signal"]["output"]["format"].is_string() {
            break state["signal"].clone();
        }
        assert!(
            Instant::now() < deadline,
            "waited 10 s for the song to play: {state}"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(
        (signal["converted"].as_bool(), signal["equalized"].as_bool()),
        (Some(false), Some(false)),
        "{signal}"
    );
    assert_eq!(signal["decoded"]["format"], "s16", "{signal}");
    let _ = agent
        .post(&format!("{base}/api/player/stop"))
        .send_json(json!({}));

    // The kept value is untouched.
    assert_eq!(
        Library::open(&db).unwrap().setting("tuning").unwrap().as_deref(),
        Some("432")
    );
    let _ = std::fs::remove_dir_all(&dir);
}
