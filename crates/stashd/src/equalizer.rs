//! The equalizer of the output in use (see `stash_core::eq`): the player bar's Equalizer and Settings › Sound.
//!
//! POST /api/player/eq `{on?, bands?, bass?, treble?, look?, reset?, correction?: null}` changes it: `bands` the ten
//! sliders (31 Hz to 16 kHz, −12 to +12 dB), `bass` and `treble` −6 to +6 dB, each on steps of 0.5 dB; `look` sets the
//! ten bands to a look's (Stash's own or a saved one); `reset: true` sets the bands, Bass and Treble to 0 (the look
//! Flat); a correction can only be removed here. Something set away from flat turns the switch on, unless `on` is
//! given too. POST /api/player/eq/compare `{held}`: held, the song is heard without the equalizer at the same loudness;
//! let go, with it again. POST /api/player/eq/looks `{name}` saves the bands of the output in use as a look;
//! /looks/rename `{id, name}` and /looks/delete `{id}` change a saved one. POST /api/player/eq/output `{name, on}`
//! turns the equalizer of an output on or off (the list of outputs in Settings › Sound). POST /api/player/eq/pick: the
//! system's own dialog, for an equalizer file; answers its path (null when none was chosen). POST
//! /api/player/eq/file `{path}`: reads that file as Equalizer APO reads it (AutoEq's "ParametricEQ.txt" files are that
//! kind) and puts it on the output in use, switched on. POST /api/player/eq/export: the system's dialog to save
//! everything set as an Equalizer APO file; answers its path (null when none was chosen). Each change answers the
//! player's state. What each output keeps is kept in the library (`eq2`), one write a change; the version 1 book
//! (`eq`) is read once when there is no `eq2` yet, and left as it is for an older Stash.

use std::io::Read;
use std::path::Path;
use std::sync::Mutex;

use anyhow::Result;
use serde_json::{Value, json};
use stash_core::eq;
use stash_core::player::Player;
use tiny_http::{Method, Request};

use crate::serve::{Reply, State, body_json, player_reply, refuse, reply_json};

/// Where what each output keeps is kept (version 2).
pub(crate) const SETTING: &str = "eq2";
/// Where version 1 kept it: read when there is nothing at `SETTING` yet, and never written again.
pub(crate) const SETTING_V1: &str = "eq";

/// One change at a time: each reads the equalizer, changes it and keeps it, and two at once (the window and the mini
/// player) would lose one.
static CHANGING: Mutex<()> = Mutex::new(());

pub(crate) fn route(state: &State, request: &mut Request, path: &str) -> Result<Option<Reply>> {
    if *request.method() != Method::Post {
        return Ok(None);
    }
    let reply = match path {
        "/api/player/eq/pick" => {
            let picked = rfd::FileDialog::new()
                .set_title("Choose an equalizer file")
                .add_filter("Equalizer APO files", &["txt"])
                .add_filter("All files", &["*"])
                .pick_file()
                .map(|file| file.to_string_lossy().into_owned());
            reply_json(200, json!({ "path": picked }))
        }
        "/api/player/eq/export" => with_player(state, export)?,
        "/api/player/eq/file" => with_player(state, |player| from_file(state, player, request))?,
        "/api/player/eq" => with_player(state, |player| change(state, player, request))?,
        "/api/player/eq/compare" => with_player(state, |player| compare(state, player, request))?,
        "/api/player/eq/looks" => with_player(state, |player| save_look(state, player, request))?,
        "/api/player/eq/looks/rename" => {
            with_player(state, |player| rename_look(state, player, request))?
        }
        "/api/player/eq/looks/delete" => {
            with_player(state, |player| delete_look(state, player, request))?
        }
        "/api/player/eq/output" => with_player(state, |player| output_on(state, player, request))?,
        _ => return Ok(None),
    };
    Ok(Some(reply))
}

fn with_player(state: &State, act: impl FnOnce(&Player) -> Result<Reply>) -> Result<Reply> {
    match &state.player {
        Ok(player) => act(player),
        Err(why) => Ok(refuse(409, why)),
    }
}

/// Keeps what each output keeps, then answers the player's state.
fn kept(state: &State, player: &Player) -> Result<Reply> {
    state
        .library
        .lock()
        .unwrap()
        .set_setting(SETTING, &player.equalizers().to_json())?;
    Ok(player_reply(state))
}

/// What the core refused, in its words; anything else is an error.
fn refused_or(result: stash_core::Result<()>) -> Result<Option<Reply>> {
    match result {
        Ok(()) => Ok(None),
        Err(stash_core::Error::Refused(words)) => Ok(Some(refuse(400, &words))),
        Err(e) => Err(e.into()),
    }
}

/// A slider's value in `body` under `name`: a number, kept on the slider's steps within ±`most`.
fn slider(body: &Value, name: &str, most: f64) -> std::result::Result<Option<f64>, String> {
    match body.get(name) {
        None => Ok(None),
        Some(value) => value
            .as_f64()
            .and_then(|db| eq::stepped(db, most))
            .map(Some)
            .ok_or_else(|| format!("{name} is a number of dB")),
    }
}

/// `POST /api/player/eq`.
fn change(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let tones = (
        slider(&body, "bass", eq::TONE_MOST),
        slider(&body, "treble", eq::TONE_MOST),
    );
    let (bass, treble) = match tones {
        (Err(words), _) | (_, Err(words)) => return Ok(refuse(400, &words)),
        (Ok(bass), Ok(treble)) => (bass, treble),
    };
    let bands = match body.get("bands") {
        None => None,
        Some(list) => {
            let values: Option<Vec<f64>> = list.as_array().and_then(|items| {
                items
                    .iter()
                    .map(|v| v.as_f64().and_then(|db| eq::stepped(db, eq::BAND_MOST)))
                    .collect()
            });
            match values.and_then(|v| <[f64; 10]>::try_from(v).ok()) {
                Some(bands) => Some(bands),
                None => return Ok(refuse(400, "bands are ten numbers of dB")),
            }
        }
    };
    let on = match body.get("on") {
        None => None,
        Some(Value::Bool(on)) => Some(*on),
        Some(_) => return Ok(refuse(400, "on is true or false")),
    };
    let look = match body.get("look") {
        None => None,
        Some(Value::String(id)) => Some(id.clone()),
        Some(_) => return Ok(refuse(400, "look is a look's id")),
    };
    let reset = match body.get("reset") {
        None | Some(Value::Bool(false)) => false,
        Some(Value::Bool(true)) => true,
        Some(_) => return Ok(refuse(400, "reset is true")),
    };
    let remove = match body.get("correction") {
        None => false,
        Some(Value::Null) => true,
        Some(_) => {
            return Ok(refuse(
                400,
                "A correction comes from a file; here it can only be removed (null)",
            ));
        }
    };
    if on.is_none()
        && bands.is_none()
        && bass.is_none()
        && treble.is_none()
        && look.is_none()
        && !reset
        && !remove
    {
        return Ok(refuse(
            400,
            "say on, bands, bass, treble, look, reset or correction",
        ));
    }
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    let mut eq = player.eq();
    if reset {
        eq.bands = [0.0; 10];
        eq.bass = 0.0;
        eq.treble = 0.0;
        eq.look = Some("flat".into());
    }
    if let Some(id) = &look {
        let Some(chosen) = player.equalizers().look(id) else {
            return Ok(refuse(400, "That look is not there any more"));
        };
        eq.bands = chosen.bands;
        eq.look = Some(chosen.id);
    }
    if let Some(bands) = bands {
        eq.bands = bands;
    }
    if let Some(bass) = bass {
        eq.bass = bass;
    }
    if let Some(treble) = treble {
        eq.treble = treble;
    }
    if remove {
        eq.correction = None;
    }
    // Something set away from flat turns the equalizer on, unless the same request says otherwise.
    let shaped = bands.is_some_and(|b| b.iter().any(|db| *db != 0.0))
        || look.is_some() && eq.bands.iter().any(|db| *db != 0.0)
        || [bass, treble].iter().any(|t| t.is_some_and(|db| db != 0.0));
    eq.on = on.unwrap_or(eq.on || shaped);
    player.set_eq(eq)?;
    kept(state, player)
}

/// `POST /api/player/eq/compare`.
fn compare(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let Some(held) = body.get("held").and_then(Value::as_bool) else {
        return Ok(refuse(400, "held is true or false"));
    };
    player.compare_eq(held)?;
    Ok(player_reply(state))
}

fn text<'a>(body: &'a Value, name: &str) -> Option<&'a str> {
    body.get(name).and_then(Value::as_str)
}

/// `POST /api/player/eq/looks`.
fn save_look(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let Some(name) = text(&body, "name") else {
        return Ok(refuse(400, "Give the look a name"));
    };
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(refused) = refused_or(player.save_look(name).map(|_| ()))? {
        return Ok(refused);
    }
    kept(state, player)
}

/// `POST /api/player/eq/looks/rename`.
fn rename_look(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let (Some(id), Some(name)) = (text(&body, "id"), text(&body, "name")) else {
        return Ok(refuse(400, "say id and name"));
    };
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(refused) = refused_or(player.rename_look(id, name))? {
        return Ok(refused);
    }
    kept(state, player)
}

/// `POST /api/player/eq/looks/delete`.
fn delete_look(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let Some(id) = text(&body, "id") else {
        return Ok(refuse(400, "say id"));
    };
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(refused) = refused_or(player.delete_look(id))? {
        return Ok(refused);
    }
    kept(state, player)
}

/// `POST /api/player/eq/output`.
fn output_on(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let (Some(name), Some(on)) = (text(&body, "name"), body.get("on").and_then(Value::as_bool))
    else {
        return Ok(refuse(400, "say name and on"));
    };
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(refused) = refused_or(player.set_eq_on_for(name, on))? {
        return Ok(refused);
    }
    kept(state, player)
}

/// `POST /api/player/eq/export`.
fn export(player: &Player) -> Result<Reply> {
    let eq = player.eq();
    let name = eq.correction.as_ref().map_or_else(
        || "Stash equalizer".to_string(),
        |c| format!("Stash equalizer ({})", c.name),
    );
    let picked = rfd::FileDialog::new()
        .set_title("Save the equalizer as a file")
        .add_filter("Equalizer APO files", &["txt"])
        .set_file_name(format!("{name}.txt"))
        .save_file();
    let Some(file) = picked else {
        return Ok(reply_json(200, json!({ "path": null })));
    };
    if std::fs::write(&file, eq.apo_text()).is_err() {
        return Ok(refuse(400, "That file could not be written"));
    }
    Ok(reply_json(200, json!({ "path": file.to_string_lossy() })))
}

/// `POST /api/player/eq/file`.
fn from_file(state: &State, player: &Player, request: &mut Request) -> Result<Reply> {
    let body = body_json(request)?;
    let Some(path) = body
        .get("path")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|p| !p.is_empty())
    else {
        return Ok(refuse(400, "Choose an equalizer file"));
    };
    let file = Path::new(path);
    let Ok(meta) = std::fs::metadata(file) else {
        return Ok(refuse(400, "That file was not found"));
    };
    if !meta.is_file() {
        return Ok(refuse(400, "That file was not found"));
    }
    if meta.len() > eq::FILE_MOST {
        return Ok(refuse(400, "That file is too big to be an equalizer file"));
    }
    // No more is read than an equalizer file may hold, whatever the file says of its size (a file still growing, or
    // one of a kind that says 0).
    let mut bytes = Vec::new();
    let read = std::fs::File::open(file)
        .and_then(|opened| opened.take(eq::FILE_MOST + 1).read_to_end(&mut bytes));
    if read.is_err() {
        return Ok(refuse(400, "That file could not be read"));
    }
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let correction = match eq::read_apo(&bytes, &name) {
        Ok(correction) => correction,
        Err(stash_core::Error::Refused(words)) => return Ok(refuse(400, &words)),
        Err(e) => return Err(e.into()),
    };
    let _one = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    let mut eq = player.eq();
    eq.correction = Some(correction);
    eq.on = true;
    player.set_eq(eq)?;
    kept(state, player)
}

/// Brings back what each output keeps (when the core starts): version 2, else version 1 moved to version 2 (kept as
/// version 2 at the first change). The keeper keeps what changes by itself: the output opened last, or an equalizer
/// the engine could not use and turned off.
pub(crate) fn bring_back(player: &Player, kept: Option<String>, kept_v1: Option<String>) {
    let text = kept.or(kept_v1).unwrap_or_default();
    player.set_equalizers(eq::Book::from_json(&text));
}
