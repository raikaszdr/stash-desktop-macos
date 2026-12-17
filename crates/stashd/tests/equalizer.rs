//! The equalizer over HTTP: the ten bands, Bass and Treble, looks, holding to compare, a correction from a file, the
//! switch, each output's own, what is refused and in which words, what is kept for the next run, and a version 1 book
//! read as version 2. The core plays to the silent output; without libmpv the tests say so and
//! pass. The equalizer files here are made up in the test.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use stash_core::Library;
use stash_core::audio::Output;
use stash_core::scan::scan_folder;
use stashd::serve::{Core, Options};

fn engine() -> Option<PathBuf> {
    if let Some(path) = stash_core::audio::find_library() {
        return Some(path);
    }
    let name = if cfg!(windows) {
        "libmpv-2.dll"
    } else if cfg!(target_os = "macos") {
        "libmpv.2.dylib"
    } else {
        "libmpv.so.2"
    };
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../third_party/mpv")
        .join(name);
    bundled.is_file().then_some(bundled)
}

/// A WAV of `seconds` of silence, 16-bit stereo at 44.1 kHz.
fn silence(path: &Path, seconds: u32) {
    let data: u32 = 44_100 * 4 * seconds;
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
    bytes.resize(44 + data as usize, 0);
    std::fs::write(path, bytes).unwrap();
}

struct Client {
    agent: ureq::Agent,
    base: String,
}

impl Client {
    fn get(&self, path: &str) -> Value {
        let mut response = self
            .agent
            .get(&format!("{}{path}", self.base))
            .call()
            .unwrap();
        response.body_mut().read_json().unwrap_or(Value::Null)
    }

    /// A POST, whatever its status.
    fn send(&self, path: &str, body: Value) -> (u16, Value) {
        let mut response = self
            .agent
            .post(&format!("{}{path}", self.base))
            .send_json(body)
            .unwrap();
        (
            response.status().as_u16(),
            response.body_mut().read_json().unwrap_or(Value::Null),
        )
    }

    fn post(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.send(path, body);
        assert_eq!(status, 200, "{path}: {answer}");
        answer
    }

    fn player_until(&self, what: &str, wanted: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let state = self.get("/api/player");
            if wanted(&state) {
                return state;
            }
            assert!(
                Instant::now() < deadline,
                "waited 8 s for: {what}; the player says {state}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// A core on the database `db`, playing to the silent output.
fn open(db: &Path, engine: &Path) -> Client {
    let core = Core::bind(Options {
        db: db.to_path_buf(),
        ui: None,
        port: 0,
        bench_out: None,
        audio: Some(Output::Silent),
        mpv: Some(engine.to_path_buf()),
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
    Client { agent, base }
}

/// A scratch folder with a library of one song, "quiet"; its database and the song's id.
fn library_of_one(name: &str) -> (PathBuf, PathBuf, i64) {
    let dir = std::env::temp_dir().join(format!("stash-api-eq-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let music = dir.join("music");
    std::fs::create_dir_all(&music).unwrap();
    silence(&music.join("quiet.wav"), 30);
    let db = dir.join("library.db");
    let mut library = Library::open(&db).unwrap();
    scan_folder(&mut library, &music, |_| {}).unwrap();
    let id = library.track_ids_at(0, 10).unwrap()[0];
    (dir, db, id)
}

/// What the library keeps of the equalizer (version 2).
fn kept(db: &Path) -> Option<String> {
    Library::open(db).unwrap().setting("eq2").unwrap()
}

/// What version 1 kept, left for an older Stash.
fn kept_v1(db: &Path) -> Option<String> {
    Library::open(db).unwrap().setting("eq").unwrap()
}

fn numbers(value: &Value) -> Vec<f64> {
    value
        .as_array()
        .map(|list| list.iter().filter_map(Value::as_f64).collect())
        .unwrap_or_default()
}

/// An equalizer file as AutoEq writes them for Equalizer APO, made up: three filters.
const PHONES: &str = "Preamp: -4.2 dB\nFilter 1: ON LSC Fc 105 Hz Gain 3.5 dB Q 0.70\nFilter 2: ON PK Fc 2400 Hz Gain -2.1 dB Q 1.80\nFilter 3: ON HSC Fc 10000 Hz Gain 1.5 dB Q 0.70\n";

const WARM: [f64; 10] = [2.0, 2.0, 2.0, 1.5, 0.5, 0.0, -0.5, -1.0, -1.5, -2.0];

#[test]
fn bands_bass_and_treble_are_set_kept_and_heard() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED the equalizer: no libmpv found");
        return;
    };
    let (dir, db, id) = library_of_one("tones");
    let first = open(&db, &engine);
    let idle = first.get("/api/player");
    assert_eq!(
        (
            idle["eq"]["on"].as_bool(),
            idle["eq"]["output"]["name"].as_str(),
            idle["eq"]["look"].as_str()
        ),
        (Some(false), Some("auto"), Some("flat")),
        "off on every output at first: {}",
        idle["eq"]
    );
    assert_eq!(
        idle["eq"]["looks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["Flat", "Bass", "Warm", "Bright", "Vocal", "Quiet listening"]
    );
    let set = first.post("/api/player/eq", json!({ "bass": 4 }));
    assert_eq!(
        (
            set["eq"]["on"].as_bool(),
            set["eq"]["bass"].as_f64(),
            set["eq"]["treble"].as_f64(),
            set["eq"].get("softer_db")
        ),
        (Some(true), Some(4.0), Some(0.0), None),
        "Bass away from 0 turns the equalizer on: {}",
        set["eq"]
    );
    first.post("/api/player/play", json!({ "ids": [id] }));
    let playing = first.player_until("the song equalized", |s| {
        s["status"] == "playing" && s["signal"]["equalized"] == true
    });
    assert_eq!(
        playing["signal"]["scaled"], false,
        "equalized is not scaled"
    );
    // Off: the switch alone, the rest kept for when it is on again.
    let off = first.post("/api/player/eq", json!({ "on": false }));
    assert_eq!(
        (off["eq"]["on"].as_bool(), off["eq"]["bass"].as_f64()),
        (Some(false), Some(4.0))
    );
    first.player_until("the song as it is", |s| s["signal"]["equalized"] == false);
    // A value set with "on" in the same request: the request says.
    let quiet = first.post("/api/player/eq", json!({ "treble": -3, "on": false }));
    assert_eq!(
        (quiet["eq"]["on"].as_bool(), quiet["eq"]["treble"].as_f64()),
        (Some(false), Some(-3.0))
    );
    // A look: the ten bands, Bass and Treble as they were; on.
    let warm = first.post("/api/player/eq", json!({ "look": "warm" }));
    assert_eq!(numbers(&warm["eq"]["bands"]), WARM);
    assert_eq!(
        (
            warm["eq"]["on"].as_bool(),
            warm["eq"]["look"].as_str(),
            warm["eq"]["bass"].as_f64()
        ),
        (Some(true), Some("warm"), Some(4.0))
    );
    assert_eq!(
        warm["eq"]["describe"].as_str(),
        Some("Warm, bass +4, treble −3")
    );
    // A band moved: the curve is the listener's own, edited from Warm. Values go on the sliders' steps.
    let mut moved = WARM;
    moved[5] = 2.3;
    let edited = first.post("/api/player/eq", json!({ "bands": moved }));
    assert_eq!(numbers(&edited["eq"]["bands"])[5], 2.5);
    assert_eq!(
        (
            edited["eq"]["look"].as_str(),
            edited["eq"]["edited"].as_str()
        ),
        (None, Some("warm"))
    );
    let filters = edited["eq"]["filters"].as_array().unwrap();
    assert_eq!(filters.len(), 12, "ten bands, Bass and Treble: {filters:?}");
    assert_eq!(
        (
            filters[0]["from"].as_str(),
            filters[0]["hz"].as_f64(),
            filters[10]["from"].as_str()
        ),
        (Some("band"), Some(31.25), Some("bass"))
    );
    // Too far: held at the ends.
    let far = first.post(
        "/api/player/eq",
        json!({ "bass": 9, "bands": [13, -20, 0, 0, 0, 0, 0, 0, 0, 0] }),
    );
    assert_eq!(far["eq"]["bass"].as_f64(), Some(6.0));
    assert_eq!(&numbers(&far["eq"]["bands"])[..2], [12.0, -12.0]);
    // Reset: everything to 0, the look Flat, the switch as it was.
    let reset = first.post("/api/player/eq", json!({ "reset": true }));
    assert_eq!(numbers(&reset["eq"]["bands"]), [0.0; 10]);
    assert_eq!(
        (
            reset["eq"]["bass"].as_f64(),
            reset["eq"]["treble"].as_f64(),
            reset["eq"]["look"].as_str(),
            reset["eq"]["on"].as_bool(),
            reset["eq"]["compare_db"].as_f64()
        ),
        (Some(0.0), Some(0.0), Some("flat"), Some(true), Some(0.0))
    );

    // Twenty in a row: the last is the one heard and kept.
    for n in 0..20 {
        let mut bands = [0.0; 10];
        bands[n % 10] = n as f64 / 2.0;
        first.post(
            "/api/player/eq",
            json!({ "bands": bands, "bass": (n % 13) as f64 - 6.0, "treble": 6.0 - (n % 7) as f64 }),
        );
    }
    let last = first.get("/api/player");
    let mut bands = [0.0; 10];
    bands[9] = 9.5;
    assert_eq!(numbers(&last["eq"]["bands"]), bands);
    assert_eq!(
        (last["eq"]["bass"].as_f64(), last["eq"]["treble"].as_f64()),
        (Some(0.0), Some(1.0))
    );
    first.post("/api/player/stop", json!({}));
    assert!(
        kept_v1(&db).is_none(),
        "nothing is written where version 1 kept it"
    );

    // The next run: the same.
    let second = open(&db, &engine);
    let again = second.get("/api/player");
    assert_eq!(numbers(&again["eq"]["bands"]), bands);
    assert_eq!(
        (
            again["eq"]["on"].as_bool(),
            again["eq"]["bass"].as_f64(),
            again["eq"]["treble"].as_f64()
        ),
        (Some(true), Some(0.0), Some(1.0)),
        "{}",
        again["eq"]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn looks_are_saved_renamed_deleted_and_held_to_compare() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED the equalizer: no libmpv found");
        return;
    };
    let (dir, db, id) = library_of_one("looks");
    let client = open(&db, &engine);
    let mut mine = WARM;
    mine[9] = 4.0;
    client.post("/api/player/eq", json!({ "bands": mine }));
    let saved = client.post("/api/player/eq/looks", json!({ "name": "  Late night " }));
    let looks = saved["eq"]["looks"].as_array().unwrap().clone();
    assert_eq!(looks.len(), 7);
    let own = &looks[6];
    assert_eq!(
        (
            own["name"].as_str(),
            own["own"].as_bool(),
            numbers(&own["bands"])
        ),
        (Some("Late night"), Some(true), mine.to_vec())
    );
    let look = own["id"].as_str().unwrap().to_string();
    assert_eq!(
        saved["eq"]["look"].as_str(),
        Some(look.as_str()),
        "the bands are that look now"
    );
    // Kept for every output, and for the next run.
    assert!(kept(&db).unwrap().contains("Late night"));
    let renamed = client.post(
        "/api/player/eq/looks/rename",
        json!({ "id": look, "name": "Night" }),
    );
    assert_eq!(renamed["eq"]["looks"][6]["name"].as_str(), Some("Night"));
    assert_eq!(renamed["eq"]["describe"].as_str(), Some("Night"));
    // Chosen from another look, then again.
    client.post("/api/player/eq", json!({ "look": "flat" }));
    let back = client.post("/api/player/eq", json!({ "look": look }));
    assert_eq!(numbers(&back["eq"]["bands"]), mine);

    // Held to compare while it plays: said in the state; let go, not.
    client.post("/api/player/play", json!({ "ids": [id] }));
    client.player_until("the song equalized", |s| s["signal"]["equalized"] == true);
    let held = client.post("/api/player/eq/compare", json!({ "held": true }));
    assert_eq!(held["eq"]["comparing"].as_bool(), Some(true));
    let level = held["eq"]["compare_db"].as_f64().unwrap();
    assert!(
        level > 0.0 && level <= 12.0,
        "a curve that raises the sound is louder, so the song as it was made plays louder to compare: {level}"
    );
    let free = client.post("/api/player/eq/compare", json!({ "held": false }));
    assert_eq!(free["eq"]["comparing"].as_bool(), Some(false));
    // A change lets go too.
    client.post("/api/player/eq/compare", json!({ "held": true }));
    let changed = client.post("/api/player/eq", json!({ "bass": 1 }));
    assert_eq!(changed["eq"]["comparing"].as_bool(), Some(false));
    client.post("/api/player/stop", json!({}));

    // Deleted: the output keeps the bands, as its own curve.
    let deleted = client.post("/api/player/eq/looks/delete", json!({ "id": look }));
    assert_eq!(deleted["eq"]["looks"].as_array().unwrap().len(), 6);
    assert_eq!(numbers(&deleted["eq"]["bands"]), mine);
    assert!(deleted["eq"]["look"].is_null() && deleted["eq"]["edited"].is_null());
    assert!(!kept(&db).unwrap().contains("Night"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_is_refused_is_said_and_changes_nothing() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED the equalizer: no libmpv found");
        return;
    };
    let (dir, db, _) = library_of_one("refused");
    let client = open(&db, &engine);
    client.post("/api/player/eq", json!({ "bass": -4 }));
    let before = kept(&db);
    assert!(before.is_some());
    let say = "say on, bands, bass, treble, look, reset or correction";
    for (body, words) in [
        (json!({ "bass": "loud" }), "bass is a number of dB"),
        (json!({ "treble": "more" }), "treble is a number of dB"),
        (json!({ "bands": [1, 2] }), "bands are ten numbers of dB"),
        (
            json!({ "bands": [0, 0, 0, 0, 0, 0, 0, 0, 0, "x"] }),
            "bands are ten numbers of dB",
        ),
        (json!({ "look": 5 }), "look is a look's id"),
        (json!({ "look": "loud" }), "That look is not there any more"),
        (json!({ "reset": "yes" }), "reset is true"),
        (json!({ "on": "yes" }), "on is true or false"),
        (
            json!({ "correction": {} }),
            "A correction comes from a file; here it can only be removed (null)",
        ),
        (json!({}), say),
        (json!([true]), say),
        (json!("on"), say),
        (json!({ "loud": true }), say),
    ] {
        let (status, answer) = client.send("/api/player/eq", body.clone());
        assert_eq!(
            (status, answer["error"]["message"].as_str()),
            (400, Some(words)),
            "{body}: {answer}"
        );
    }
    for (path, body, words) in [
        ("/api/player/eq/compare", json!({}), "held is true or false"),
        ("/api/player/eq/looks", json!({}), "Give the look a name"),
        (
            "/api/player/eq/looks",
            json!({ "name": "  " }),
            "Give the look a name",
        ),
        (
            "/api/player/eq/looks",
            json!({ "name": "x".repeat(25) }),
            "A look's name has at most 24 characters",
        ),
        (
            "/api/player/eq/looks/rename",
            json!({ "id": "warm", "name": "Mine" }),
            "That look is not one of yours",
        ),
        (
            "/api/player/eq/looks/rename",
            json!({ "id": "warm" }),
            "say id and name",
        ),
        (
            "/api/player/eq/looks/delete",
            json!({ "id": "my-none" }),
            "That look is not one of yours",
        ),
        (
            "/api/player/eq/output",
            json!({ "name": "wasapi/{none}" }),
            "say name and on",
        ),
        (
            "/api/player/eq/output",
            json!({ "name": "wasapi/{none}", "on": true }),
            "Stash keeps no equalizer for that output",
        ),
    ] {
        let (status, answer) = client.send(path, body.clone());
        assert_eq!(
            (status, answer["error"]["message"].as_str()),
            (400, Some(words)),
            "{path} {body}: {answer}"
        );
    }

    // Files: a missing one, a graphic EQ, one that picks channels, one too big.
    let file = |name: &str, text: &str| {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    };
    let graphic = file("Graphic.txt", "GraphicEQ: 20 -3; 40 -2; 80 1\n");
    let channels = file(
        "Channels.txt",
        "Preamp: -3 dB\nFilter 1: ON PK Fc 100 Hz Gain 3 dB Q 1\nChannel: L\n",
    );
    let big = file("Big.txt", &"#".repeat(65 * 1024));
    let gone = dir.join("Gone.txt").to_string_lossy().into_owned();
    for (path, words) in [
        (String::new(), "Choose an equalizer file".to_string()),
        (gone, "That file was not found".to_string()),
        (
            dir.to_string_lossy().into_owned(),
            "That file was not found".to_string(),
        ),
        (
            graphic,
            "This file is a graphic EQ (GraphicEQ). Stash reads the parametric kind: on autoeq.app, download it for Equalizer APO as ParametricEQ.".to_string(),
        ),
        (
            channels,
            "Line 3 picks channels (Channel: L). Stash puts one correction on both sides, so the file was not brought in.".to_string(),
        ),
        (big, "That file is too big to be an equalizer file".to_string()),
    ] {
        let (status, answer) = client.send("/api/player/eq/file", json!({ "path": path }));
        assert_eq!(
            (status, answer["error"]["message"].as_str()),
            (400, Some(words.as_str())),
            "{path}: {answer}"
        );
    }
    assert_eq!(kept(&db), before, "nothing refused was kept");
    assert_eq!(client.get("/api/player")["eq"]["bass"].as_f64(), Some(-4.0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_correction_comes_from_a_file_and_is_kept() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED the equalizer: no libmpv found");
        return;
    };
    let (dir, db, _) = library_of_one("file");
    let client = open(&db, &engine);
    let path = dir.join("Test Phones ParametricEQ.txt");
    std::fs::write(&path, PHONES).unwrap();
    let brought = client.post(
        "/api/player/eq/file",
        json!({ "path": path.to_string_lossy() }),
    );
    let correction = &brought["eq"]["correction"];
    assert_eq!(
        (
            brought["eq"]["on"].as_bool(),
            correction["name"].as_str(),
            correction["file"].as_str(),
            correction["filters"].as_u64()
        ),
        (
            Some(true),
            Some("Test Phones"),
            Some("Test Phones ParametricEQ.txt"),
            Some(3)
        ),
        "{correction}"
    );
    assert_eq!(
        correction["summary"].as_str(),
        Some("Read 3 filters and a preamp of −4.2 dB from Test Phones ParametricEQ.txt.")
    );
    assert_eq!(brought["eq"]["describe"].as_str(), Some("Test Phones"));
    let filters = brought["eq"]["filters"].as_array().unwrap();
    assert_eq!(
        filters.len(),
        15,
        "ten bands, Bass, Treble and the file's three"
    );
    assert_eq!(
        (
            filters[12]["from"].as_str(),
            filters[12]["kind"].as_str(),
            filters[12]["hz"].as_f64()
        ),
        (Some("file"), Some("low-shelf"), Some(105.0))
    );

    // Room EQ Wizard's headers are passed over, as Equalizer APO passes them over.
    let rew = dir.join("Room.txt");
    std::fs::write(
        &rew,
        format!("Filter Settings file\n\nRoom EQ V5.20\nDated: Nov 16, 2026\n\nNotes:\n\nEqualiser: Generic\n{PHONES}"),
    )
    .unwrap();
    let room = client.post(
        "/api/player/eq/file",
        json!({ "path": rew.to_string_lossy() }),
    );
    assert_eq!(room["eq"]["correction"]["name"].as_str(), Some("Room"));
    assert!(
        room["eq"]["correction"]["passed_over"].as_u64().unwrap() >= 4,
        "{}",
        room["eq"]
    );

    // Kept for the next run.
    let next = open(&db, &engine);
    assert_eq!(
        next.get("/api/player")["eq"]["correction"]["name"].as_str(),
        Some("Room")
    );
    // Removed.
    let removed = next.post("/api/player/eq", json!({ "correction": null }));
    assert!(removed["eq"]["correction"].is_null(), "{}", removed["eq"]);
    assert!(
        !kept(&db).unwrap_or_default().contains("Room"),
        "the correction is no longer kept"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_version_1_book_is_read_as_version_2_and_left_for_an_older_stash() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED the equalizer: no libmpv found");
        return;
    };
    let (dir, db, _) = library_of_one("v1");
    let v1 = json!({
        "v": 1,
        "last": null,
        "outputs": {
            "auto": { "description": "Autoselect device", "on": true, "bass": "more", "treble": "less", "correction": null },
            "wasapi/{other}": { "description": "Speakers", "on": false, "bass": "less", "treble": "as-is", "correction": null }
        }
    })
    .to_string();
    Library::open(&db).unwrap().set_setting("eq", &v1).unwrap();
    let client = open(&db, &engine);
    let eq = client.get("/api/player")["eq"].clone();
    assert_eq!(numbers(&eq["bands"]), [0.0; 10]);
    assert_eq!(
        (
            eq["on"].as_bool(),
            eq["bass"].as_f64(),
            eq["treble"].as_f64(),
            eq["look"].as_str()
        ),
        (Some(true), Some(4.0), Some(-3.0), Some("flat")),
        "Less and More are their exact dB, so the sound is the same: {eq}"
    );
    let outputs = eq["outputs"].as_array().unwrap();
    assert_eq!(outputs.len(), 2, "{eq}");
    assert_eq!(
        (
            outputs[1]["name"].as_str(),
            outputs[1]["on"].as_bool(),
            outputs[1]["describe"].as_str()
        ),
        (Some("wasapi/{other}"), Some(false), Some("bass −4"))
    );
    // The first change keeps version 2 where version 2 is kept; version 1's stays as it was.
    client.post(
        "/api/player/eq/output",
        json!({ "name": "wasapi/{other}", "on": true }),
    );
    let kept_now: Value = serde_json::from_str(&kept(&db).unwrap()).unwrap();
    assert_eq!(kept_now["v"], 2);
    assert_eq!(kept_now["outputs"]["auto"]["bass"], 4.0);
    assert_eq!(kept_now["outputs"]["wasapi/{other}"]["on"], true);
    assert_eq!(kept_v1(&db).as_deref(), Some(v1.as_str()));
    // From then on, version 2 is what is read.
    let next = open(&db, &engine);
    assert_eq!(
        next.get("/api/player")["eq"]["outputs"][1]["on"].as_bool(),
        Some(true)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_is_kept_and_cannot_be_used_leaves_the_equalizer_off() {
    let Some(engine) = engine() else {
        eprintln!("SKIPPED the equalizer: no libmpv found");
        return;
    };
    let (dir, db, id) = library_of_one("garbage");
    // Garbage: the core starts, the equalizer is off, and songs play.
    Library::open(&db)
        .unwrap()
        .set_setting("eq2", "{not json")
        .unwrap();
    let client = open(&db, &engine);
    assert_eq!(client.get("/api/player")["eq"]["on"].as_bool(), Some(false));
    client.post("/api/player/play", json!({ "ids": [id] }));
    client.player_until("the song playing", |s| {
        s["status"] == "playing" && s["signal"]["equalized"] == false
    });
    client.post("/api/player/stop", json!({}));

    // An equalizer only for an output that is gone: the output in use has none.
    let book = json!({
        "v": 2,
        "last": null,
        "looks": [],
        "outputs": { "wasapi/{gone}": { "description": "Headphones", "on": true, "bands": WARM, "bass": 4, "treble": 0, "look": "warm", "correction": null } }
    });
    Library::open(&db)
        .unwrap()
        .set_setting("eq2", &book.to_string())
        .unwrap();
    let next = open(&db, &engine);
    let eq = next.get("/api/player")["eq"].clone();
    assert_eq!(
        (eq["output"]["name"].as_str(), eq["on"].as_bool()),
        (Some("auto"), Some(false)),
        "{eq}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
