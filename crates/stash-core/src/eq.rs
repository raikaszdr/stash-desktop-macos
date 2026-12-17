//! The equalizer (stash-eq, version 2 of the shared spec): ten graphic bands whose sliders are what is heard, Bass and
//! Treble from −6 to +6 dB, and a correction from a file made for the listener's headphones or speakers (Equalizer
//! APO's text, as autoeq.app and Room EQ Wizard write it). Each output keeps its own, in the book, and the looks the
//! listener saves are kept there for every output.
//!
//! Off, or nothing set, means no filter at all, so the music reaches the output as it was made. On, the engine's
//! filter list holds three entries: `@frames`, which hands the music on in float frames of 256 samples; `@eq`: a
//! preamp that glides (at 1, unless the correction's file brings its own preamp down, or while held to compare), the
//! ten bands' filters, the Bass and Treble shelves, the correction's filters, and float out; and `@limit`, a look-ahead
//! limiter that holds only the peaks a boost takes over −0.3 dBFS and hands every other sample on exactly. Nothing is
//! made quieter to leave room: a boost is louder, as on any equalizer, and the limiter keeps it from clipping.
//! `@frames` and `@limit` hold audio, so neither is taken out mid-song.
//!
//! A change while a song plays glides in through the filters' own commands; another correction goes through flat,
//! where the entry can be swapped without a sound. Everything here is worked out on paper: the player carries the steps
//! out.

use std::collections::BTreeMap;
use std::f64::consts::{LN_2, PI, SQRT_2};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, Result};

/// Bass: a low shelf at this many Hz with this Q, from −`TONE_MOST` to +`TONE_MOST` dB.
pub const BASS: (f64, f64) = (105.0, 0.71);
/// Treble: a high shelf, the same way.
pub const TREBLE: (f64, f64) = (6000.0, 0.71);
/// How far Bass and Treble go either way, in dB.
pub const TONE_MOST: f64 = 6.0;
/// What version 1's Less and More were, in dB (Bass, then Treble): a version 1 book is read with these, so the sound
/// is the same as before.
pub const V1_TONE_DB: (f64, f64) = (4.0, 3.0);
/// The ten graphic bands' frequencies, in Hz (ISO octaves from 31.25 Hz).
pub const GRAPHIC_HZ: [f64; 10] = [
    31.25, 62.5, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16_000.0,
];
/// The graphic bands' Q: an octave wide, as the bands are an octave apart.
pub const GRAPHIC_Q: f64 = SQRT_2;
/// How far a band's slider goes either way, in dB.
pub const BAND_MOST: f64 = 12.0;
/// The step of every slider, the bands' and Bass's and Treble's, in dB.
pub const STEP_DB: f64 = 0.5;
/// How far a band's own filter may go once its gain is solved, in dB.
pub const SOLVED_MOST: f64 = 18.0;
/// The rounds of the solve, and the rate it is worked out at (the same gains are played at every rate).
pub const SOLVE_ROUNDS: usize = 8;
pub const SOLVE_RATE: f64 = 48_000.0;
/// The most looks the listener can save, and the longest name one can have, in characters.
pub const MOST_LOOKS: usize = 12;
pub const LOOK_NAME_MOST: usize = 24;
/// The looks Stash comes with: their ids (kept, never shown), their names, and their ten bands in dB.
pub const BUILT_IN: [(&str, &str, [f64; 10]); 6] = [
    ("flat", "Flat", [0.0; 10]),
    (
        "bass",
        "Bass",
        [4.5, 4.5, 3.5, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ),
    (
        "warm",
        "Warm",
        [2.0, 2.0, 2.0, 1.5, 0.5, 0.0, -0.5, -1.0, -1.5, -2.0],
    ),
    (
        "bright",
        "Bright",
        [-0.5, -0.5, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.5],
    ),
    (
        "vocal",
        "Vocal",
        [-2.0, -2.0, -1.5, -0.5, 1.0, 2.5, 3.0, 2.0, 0.5, 0.0],
    ),
    (
        "quiet",
        "Quiet listening",
        [4.0, 3.5, 2.0, 0.5, 0.0, 0.0, 0.0, 1.0, 2.0, 2.5],
    ),
];
/// The limiter after every filter, the list's last entry (`@limit`): FFmpeg's `alimiter`, a true look-ahead limiter.
/// It looks 5 ms ahead (attack 5) and brings the gain down over those 5 ms, so a peak that a boost takes over the
/// ceiling (−0.3 dBFS, `limit=0.966051`) comes out at the ceiling, never over it; it lets go over 80 ms (release 80:
/// measured, 80 ms has less distortion on a bass boost than 50 and keeps more level than 100). It adds no level of its
/// own (`level=0`: no auto level, no makeup), holds the channels together (one gain, from the loudest), and takes its
/// own delay back out (`latency=1`), so the music comes out in time, sample for sample; below the ceiling every sample
/// comes out exactly as it went in. Its auto release (`asc`) measured the same as without, so it is off. It ends in
/// float. The equalizer's commands never reach it: its ceiling alone is changed, by `ceiling`.
pub const LIMIT: &str = "@limit:lavfi=%131%alimiter@ceiling=level_in=1:level_out=1:limit=0.966051:attack=5:release=80:asc=0:level=0:latency=1,aformat@limited=sample_fmts=fltp";
/// The label of the limiter's entry, and the limiter in it, for its commands.
pub const LIMIT_LABEL: &str = "limit";
pub const LIMITER: &str = "alimiter@ceiling";
/// Where the limiter holds the peaks, in dBFS, and as the sample value written in `LIMIT`.
pub const CEILING_DBFS: f64 = -0.3;
pub const CEILING: &str = "0.966051";
/// The ceiling of the limiter left alone in the list once the equalizer has gone mid-song (see `LINGER`): full scale,
/// which no sample of a song as it was made goes over (16 and 24-bit music never reaches it), so it changes nothing.
pub const FULL_SCALE: &str = "1";
/// The most the compare level may raise or lower the song while held, in dB.
pub const COMPARE_MOST: f64 = 12.0;
/// The most filters a correction holds.
pub const MOST_FILTERS: usize = 31;
/// The largest equalizer file read, in bytes.
pub const FILE_MOST: u64 = 64 * 1024;
/// The name of the engine's filter entry the commands go to (`af-command eq …`).
pub const LABEL: &str = "eq";
/// The first entry of the filter list: fixed frames of 256 samples and no padding, so the glide is smooth and the same
/// for every codec, in 32-bit float whatever the codec gives (16 and 24-bit samples fit exactly, as `@eq` makes them
/// float anyway), so the
/// entries after it always take the same format with or without `@eq` (the engine builds an entry again when its
/// input's format changes: the limiter would lose the ceiling sent to it). It is an entry of its own, so swapping
/// `@eq` never frees the samples it holds.
pub const FRAMES: &str = "@frames:lavfi=%54%asetnsamples=n=256:p=0,aformat@framed=sample_fmts=fltp";
/// What stays in the list when the equalizer goes mid-song: the frames and the limiter, which hold audio (taking the
/// limiter out would drop the 5 ms it looks ahead: a click). The next seam (the next song, a seek) clears them.
pub const LINGER: &str = "@frames:lavfi=%54%asetnsamples=n=256:p=0,aformat@framed=sample_fmts=fltp,@limit:lavfi=%131%alimiter@ceiling=level_in=1:level_out=1:limit=0.966051:attack=5:release=80:asc=0:level=0:latency=1,aformat@limited=sample_fmts=fltp";

/// The most lines an equalizer file has.
const LINES_MOST: usize = 2000;
/// The most a correction may raise the sound anywhere, in dB.
const BOOST_MOST: f64 = 24.0;
/// The most a file's preamp may lower the sound, in dB (its Preamp lines added up).
const PREAMP_MOST: f64 = 60.0;
/// The slope Equalizer APO gives a shelf that names neither a Q nor a slope.
const SHELF_SLOPE: f64 = 0.9;
/// The rates a file's highest boost is worked out at (`peak_of`), the largest taken.
const RATES: [f64; 4] = [44_100.0, 48_000.0, 96_000.0, 192_000.0];
/// A filter at or above this share of a file's rate is left out for that file.
const NYQUIST_SHARE: f64 = 0.49;
/// How fast the preamp glides, in linear gain per second (1024/rate for each frame of 256 samples).
const GLIDE_PER_SECOND: f64 = 4.0;
/// The decimals a filter's width and gain are written to mpv with (the frequency has three).
const DECIMALS: usize = 9;
/// The format of the book as kept: 2 since the ten bands (1 had Bass and Treble as Less, As is or More).
pub const BOOK_VERSION: u32 = 2;

const TOO_BIG: &str = "That file is too big to be an equalizer file";
const GRAPHIC: &str = "This file is a graphic EQ (GraphicEQ). Stash reads the parametric kind: on autoeq.app, download it for Equalizer APO as ParametricEQ.";
const NOTHING: &str = "This file has no filters Stash can use (Preamp and Filter lines, as Equalizer APO writes them).";

/// The kind of filter: a peak (a bell around its frequency), or a shelf that raises or lowers everything below (low)
/// or above (high) it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Peak,
    LowShelf,
    HighShelf,
}

/// How wide a filter is: by its Q, in octaves, or (a shelf) by its slope, where 1 is the steepest without a bump.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Width {
    Q(f64),
    Octaves(f64),
    Slope(f64),
}

/// One filter: its kind, its frequency in Hz, its width, and how many dB it raises (below 0, lowers) the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub kind: Kind,
    pub hz: f64,
    pub width: Width,
    pub db: f64,
}

impl Band {
    /// A filter Stash plays exactly: 10 Hz to 24 kHz, at most 30 dB either way, and a Q of 0.05 to 30, 0.05 to 8
    /// octaves, or a slope of 0.05 to 2. Anything else is refused in the listener's words.
    pub fn new(kind: Kind, hz: f64, width: Width, db: f64) -> Result<Band> {
        let (Width::Q(w) | Width::Octaves(w) | Width::Slope(w)) = width;
        if !(hz.is_finite() && db.is_finite() && w.is_finite()) {
            return refused("a number in this filter cannot be used.");
        }
        let range = "(Stash takes 10 Hz to 24 kHz)";
        if hz > 24_000.0 {
            return refused(format!(
                "{} is above what music holds {range}.",
                hz_words(hz)
            ));
        }
        if hz < 10.0 {
            return refused(format!(
                "{} is below what music holds {range}.",
                hz_words(hz)
            ));
        }
        if db.abs() > 30.0 {
            return refused(format!(
                "a gain of {} dB is beyond what Stash takes (Stash takes −30 dB to +30 dB).",
                words_of(db)
            ));
        }
        match width {
            Width::Q(q) if !(0.05..=30.0).contains(&q) => refused(format!(
                "a Q of {} is outside what Stash takes (Stash takes Q 0.05 to 30).",
                words_of(q)
            )),
            Width::Octaves(o) if !(0.05..=8.0).contains(&o) => refused(format!(
                "a bandwidth of {} octaves is outside what Stash takes (Stash takes 0.05 to 8 octaves).",
                words_of(o)
            )),
            Width::Slope(s) if !(0.05..=2.0).contains(&s) => refused(format!(
                "a slope of {} dB is outside what Stash takes (Stash takes 0.6 dB to 24 dB).",
                words_of(s * 12.0)
            )),
            Width::Slope(s) if slope_root(s, db) < 0.0 => refused(format!(
                "a slope of {} dB is too steep for a gain of {} dB.",
                words_of(s * 12.0),
                words_of(db)
            )),
            _ => Ok(Band {
                kind,
                hz,
                width,
                db,
            }),
        }
    }

    /// How many dB this filter raises the sound at `at_hz` in a file of `rate` Hz: the RBJ cookbook's filters, whose
    /// formulas FFmpeg's af_biquads.c (which plays them) and Equalizer APO's BiQuad.cpp (which the files are written
    /// for) share.
    pub fn response_db(&self, at_hz: f64, rate: f64) -> f64 {
        self.biquad(rate).db_at(at_hz, rate)
    }

    /// The filter's coefficients at `rate`, worked out as FFmpeg works them out.
    fn biquad(&self, rate: f64) -> Biquad {
        let amp = 10f64.powf(self.db / 40.0);
        let w0 = 2.0 * PI * self.hz / rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = match self.width {
            Width::Q(q) => sin / (2.0 * q),
            Width::Octaves(o) => sin * (LN_2 / 2.0 * o * w0 / sin).sinh(),
            Width::Slope(s) => sin / 2.0 * slope_root(s, self.db).sqrt(),
        };
        let root = 2.0 * amp.sqrt() * alpha;
        let (up, down) = (amp + 1.0, amp - 1.0);
        match self.kind {
            Kind::Peak => Biquad {
                num: [1.0 + alpha * amp, -2.0 * cos, 1.0 - alpha * amp],
                den: [1.0 + alpha / amp, -2.0 * cos, 1.0 - alpha / amp],
            },
            Kind::LowShelf => Biquad {
                num: [
                    amp * (up - down * cos + root),
                    2.0 * amp * (down - up * cos),
                    amp * (up - down * cos - root),
                ],
                den: [
                    up + down * cos + root,
                    -2.0 * (down + up * cos),
                    up + down * cos - root,
                ],
            },
            Kind::HighShelf => Biquad {
                num: [
                    amp * (up + down * cos + root),
                    -2.0 * amp * (down + up * cos),
                    amp * (up + down * cos - root),
                ],
                den: [
                    up - down * cos + root,
                    2.0 * (down - up * cos),
                    up - down * cos - root,
                ],
            },
        }
    }
}

/// What the cookbook takes the square root of for a shelf of slope `s` and gain `db`: below 0, no shelf has that slope
/// at that gain (the steepest, 2, holds up to about 22.9 dB).
fn slope_root(s: f64, db: f64) -> f64 {
    let amp = 10f64.powf(db / 40.0);
    (amp + 1.0 / amp) * (1.0 / s - 1.0) + 2.0
}

/// A filter's coefficients: its numerator's and its denominator's, as FFmpeg keeps them (not divided by the first).
struct Biquad {
    num: [f64; 3],
    den: [f64; 3],
}

impl Biquad {
    /// The filter's gain in dB at `hz` in a file of `rate` Hz.
    fn db_at(&self, hz: f64, rate: f64) -> f64 {
        let (sin, cos) = (2.0 * PI * hz / rate).sin_cos();
        // |c0 + c1·e^-jw + c2·e^-2jw| is |(c0 + c2)·cos w + c1 + j·(c0 − c2)·sin w| (the same, times e^jw).
        let power =
            |c: &[f64; 3]| ((c[0] + c[2]) * cos + c[1]).powi(2) + ((c[0] - c[2]) * sin).powi(2);
        10.0 * (power(&self.num) / power(&self.den)).log10()
    }
}

/// A correction brought in from a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Correction {
    /// The name the window shows ("Sennheiser HD 650"), from the file's name.
    pub name: String,
    /// The file's own name ("Sennheiser HD 650 ParametricEQ.txt").
    pub file: String,
    /// The file's text, kept and read again at every start, so a fix to the reader reaches kept corrections.
    pub source: String,
    /// The file's Preamp lines added up, in dB.
    pub preamp_db: f64,
    /// Its filters, in file order.
    pub bands: Vec<Band>,
    /// Filters the file itself switched off (OFF), left out.
    pub switched_off: usize,
    /// Lines Equalizer APO passes over too: notes, comments, empty lines, other programs' headers.
    pub passed_over: usize,
}

/// A look: a name for ten band values. Stash's own (`BUILT_IN`) and the ones the listener saves.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Look {
    pub id: String,
    pub name: String,
    pub bands: [f64; 10],
}

/// Stash's own looks, in the order they are shown.
pub fn built_in() -> Vec<Look> {
    BUILT_IN
        .iter()
        .map(|(id, name, bands)| Look {
            id: (*id).to_string(),
            name: (*name).to_string(),
            bands: *bands,
        })
        .collect()
}

/// `x` on a slider: to the nearest step of 0.5 dB (a tie away from zero), within ±`most`, and never −0. None when it
/// is not a number.
pub fn stepped(x: f64, most: f64) -> Option<f64> {
    x.is_finite()
        .then(|| ((x * 2.0).round() / 2.0).clamp(-most, most) + 0.0)
}

/// The filters' gains for the ten sliders, so that what is heard at each band's frequency is its slider's value: the
/// bands overlap, so each one's gain is what its slider says, less what its neighbours add there. Worked out at
/// 48 kHz in `SOLVE_ROUNDS` rounds, each from the same curve: R[j] is the ten peaks' curve at band j's frequency, and
/// g[j] becomes g[j] + t[j] − R[j]. Then each gain is held within ±`SOLVED_MOST`. All zero gives all zero, exactly.
pub fn solve(targets: &[f64; 10]) -> [f64; 10] {
    let mut gains = *targets;
    for _ in 0..SOLVE_ROUNDS {
        let filters: Vec<Biquad> = graphic_bands(&gains)
            .iter()
            .map(|b| b.biquad(SOLVE_RATE))
            .collect();
        let heard: Vec<f64> = GRAPHIC_HZ
            .iter()
            .map(|&hz| filters.iter().map(|f| f.db_at(hz, SOLVE_RATE)).sum::<f64>())
            .collect();
        for j in 0..10 {
            gains[j] = gains[j] + targets[j] - heard[j];
        }
    }
    gains.map(|g| g.clamp(-SOLVED_MOST, SOLVED_MOST))
}

/// The ten graphic peaks at these gains.
pub fn graphic_bands(gains: &[f64; 10]) -> [Band; 10] {
    std::array::from_fn(|j| Band {
        kind: Kind::Peak,
        hz: GRAPHIC_HZ[j],
        width: Width::Q(GRAPHIC_Q),
        db: gains[j],
    })
}

/// "+2", "−0.5", "0": a value in dB as the sliders show it, one decimal where needed.
pub fn db_words(db: f64) -> String {
    let tenths = (db * 10.0).round() / 10.0 + 0.0;
    if tenths == 0.0 {
        return "0".to_string();
    }
    let size = tenths.abs();
    let text = if size.fract() == 0.0 {
        format!("{size:.0}")
    } else {
        format!("{size:.1}")
    };
    format!("{}{text}", if tenths > 0.0 { "+" } else { "−" })
}

/// One output's equalizer: the switch, the ten bands (the sliders' values), Bass and Treble in dB, the look chosen
/// last (kept so that of two looks with the same bands the one chosen is shown), and the correction.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Eq {
    pub on: bool,
    pub bands: [f64; 10],
    pub bass: f64,
    pub treble: f64,
    pub look: Option<String>,
    pub correction: Option<Correction>,
}

impl Eq {
    /// True when something is set: a band, Bass or Treble away from 0, or a correction.
    pub fn is_set(&self) -> bool {
        self.correction.is_some()
            || self.bass != 0.0
            || self.treble != 0.0
            || self.bands.iter().any(|b| *b != 0.0)
    }

    /// True when the equalizer changes nothing: it is off, or nothing is set.
    pub fn is_flat(&self) -> bool {
        !self.on || !self.is_set()
    }

    /// The look the bands are: the one chosen last while its bands still are these, else the first of Stash's own and
    /// then of `saved` with exactly these bands; none when the bands were moved off every look (a curve of the
    /// listener's own).
    pub fn look_of(&self, saved: &[Look]) -> Option<String> {
        let looks: Vec<Look> = built_in()
            .into_iter()
            .chain(saved.iter().cloned())
            .collect();
        let chosen = self
            .look
            .as_ref()
            .and_then(|id| looks.iter().find(|l| &l.id == id))
            .filter(|l| l.bands == self.bands);
        chosen
            .or_else(|| looks.iter().find(|l| l.bands == self.bands))
            .map(|l| l.id.clone())
    }

    /// The compare level L, in dB: how loud the curve as played is for music with as much in each octave as in the
    /// next. The curve C(f) (every filter played at 48 kHz, and the file's own preamp, `preamp_db`) is taken on the
    /// 1/12-octave grid from 20 Hz (`compare_grid`), and L = 10·log10 of the mean of 10^(C/10), held to ±12
    /// (`COMPARE_MOST`). Held to compare, the filters go flat and the preamp goes to L, so the song without the
    /// equalizer is as loud as with it: louder than as it was made when the curve boosts (L above 0), through the same
    /// limiter. 0 when flat.
    pub fn compare_db(&self) -> f64 {
        if self.is_flat() {
            return 0.0;
        }
        let preamp = self.preamp_db();
        let filters: Vec<Biquad> = self
            .slots()
            .iter()
            .filter(|s| holds(SOLVE_RATE, s.band.hz))
            .map(|s| s.band.biquad(SOLVE_RATE))
            .collect();
        let grid = compare_grid();
        let power = grid
            .iter()
            .map(|&hz| {
                let c = filters.iter().map(|f| f.db_at(hz, SOLVE_RATE)).sum::<f64>() + preamp;
                10f64.powf(c / 10.0)
            })
            .sum::<f64>()
            / grid.len() as f64;
        (10.0 * power.log10()).clamp(-COMPARE_MOST, COMPARE_MOST)
    }

    /// The preamp played in front of the filters, in dB: the correction's own when its file brings the sound down
    /// (0 or below; a file's positive preamp is not applied). Nothing else makes the sound quieter: the bands, Bass
    /// and Treble are heard as set, and the limiter holds what goes over. 0 when flat or with no correction.
    pub fn preamp_db(&self) -> f64 {
        if self.is_flat() {
            return 0.0;
        }
        self.correction
            .as_ref()
            .map_or(0.0, |c| c.preamp_db.min(0.0))
    }

    /// The equalizer in a few words, for the badge: "Warm, bass +2, Sennheiser HD 650" (the look, or "your curve" for
    /// bands of the listener's own; Bass and Treble when not 0; the correction). None when flat.
    pub fn describe(&self, saved: &[Look]) -> Option<String> {
        if self.is_flat() {
            return None;
        }
        let mut words = Vec::new();
        if self.bands.iter().any(|b| *b != 0.0) {
            let looks: Vec<Look> = built_in()
                .into_iter()
                .chain(saved.iter().cloned())
                .collect();
            words.push(
                self.look_of(saved)
                    .and_then(|id| looks.into_iter().find(|l| l.id == id))
                    .map_or_else(|| "your curve".to_string(), |l| l.name),
            );
        }
        for (name, db) in [("bass", self.bass), ("treble", self.treble)] {
            if db != 0.0 {
                words.push(format!("{name} {}", db_words(db)));
            }
        }
        words.extend(self.correction.iter().map(|c| c.name.clone()));
        Some(words.join(", "))
    }

    /// Everything set, switched on or not, as an Equalizer APO file: the preamp Stash plays (`preamp_db`), then every
    /// filter that changes something, in the order Stash plays them (the ten bands at their solved gains, Bass,
    /// Treble, the correction). Stash and Equalizer APO read it back as the same curve.
    pub fn apo_text(&self) -> String {
        let on = Eq {
            on: true,
            ..self.clone()
        };
        let mut lines = vec![
            "# Stash equalizer".to_string(),
            format!("Preamp: {} dB", apo_number(on.preamp_db())),
        ];
        let filters = on.slots().into_iter().filter(|s| s.band.db != 0.0);
        for (n, slot) in filters.enumerate() {
            let band = slot.band;
            let hz = apo_number(band.hz);
            // A frequency with three decimals is read in thousands ("105.000" is 105 kHz): one more keeps it in Hz.
            let hz = match hz.split_once('.') {
                Some((_, decimals)) if decimals.len() == 3 => format!("{hz}0"),
                _ => hz,
            };
            let gain = apo_number(band.db);
            let kind = match band.kind {
                Kind::Peak => "PK",
                Kind::LowShelf => "LSC",
                Kind::HighShelf => "HSC",
            };
            let line = match band.width {
                Width::Q(q) => format!("{kind} Fc {hz} Hz Gain {gain} dB Q {}", apo_number(q)),
                Width::Octaves(o) => {
                    format!("{kind} Fc {hz} Hz Gain {gain} dB BW Oct {}", apo_number(o))
                }
                Width::Slope(s) => {
                    format!(
                        "{kind} {} dB Fc {hz} Hz Gain {gain} dB",
                        apo_number(s * 12.0)
                    )
                }
            };
            lines.push(format!("Filter {}: ON {line}", n + 1));
        }
        lines.join("\r\n") + "\r\n"
    }

    /// Every filter the equalizer plays, in the order it plays them: the ten bands at their solved gains ("g0" to
    /// "g9"), "bass" and "treble" (at 0 dB when not set), then the correction's in file order ("c0", "c1", …).
    pub fn slots(&self) -> Vec<Slot> {
        let gains = solve(&self.bands);
        let mut slots: Vec<Slot> = graphic_bands(&gains)
            .into_iter()
            .enumerate()
            .map(|(j, band)| Slot {
                id: format!("g{j}"),
                band,
            })
            .collect();
        slots.push(Slot {
            id: "bass".to_string(),
            band: tone(Kind::LowShelf, BASS, self.bass),
        });
        slots.push(Slot {
            id: "treble".to_string(),
            band: tone(Kind::HighShelf, TREBLE, self.treble),
        });
        let correction = self.correction.iter().flat_map(|c| &c.bands);
        slots.extend(correction.enumerate().map(|(i, band)| Slot {
            id: format!("c{i}"),
            band: *band,
        }));
        slots
    }
}

/// Bass or Treble as a shelf of `db` dB at its frequency and Q.
pub fn tone(kind: Kind, (hz, q): (f64, f64), db: f64) -> Band {
    Band {
        kind,
        hz,
        width: Width::Q(q),
        db,
    }
}

/// The grid the compare level is the mean over (and the vectors' curves are on): 20·2^(k/12) Hz for k = 0 to 119,
/// 1/12 octave apart from 20 Hz to 19.3 kHz.
pub fn compare_grid() -> Vec<f64> {
    (0..120)
        .map(|k| 20.0 * 2f64.powf(f64::from(k) / 12.0))
        .collect()
}

/// The highest point, in dB, of all these filters together, at each of `RATES`, the largest taken (see `peak_at`).
fn peak_of(bands: &[Band]) -> f64 {
    RATES
        .iter()
        .map(|&rate| peak_at(bands, rate))
        .fold(f64::NEG_INFINITY, f64::max)
}

/// The highest point, in dB, of all these filters together in a file of `rate` Hz: at 0 Hz (where a low shelf has its
/// whole gain), at half the rate (where a high shelf has its whole gain, above what is heard but not above what is
/// played), at each filter's own frequency, and on a grid of 1/48 octave from 2 Hz up, each high point of the grid
/// then sought out between its neighbours (a narrow shelf's bump falls between them). A filter the rate cannot hold
/// is left out, as it is when played.
fn peak_at(bands: &[Band], rate: f64) -> f64 {
    let held: Vec<&Band> = bands.iter().filter(|b| holds(rate, b.hz)).collect();
    let filters: Vec<Biquad> = held.iter().map(|b| b.biquad(rate)).collect();
    let at = |hz: f64| filters.iter().map(|f| f.db_at(hz, rate)).sum::<f64>();
    let top = rate / 2.0;
    let steps = (48.0 * (top / 2.0).log2()).floor() as i32;
    let mut points: Vec<f64> = (0..=steps)
        .map(|k| 2.0 * 2f64.powf(f64::from(k) / 48.0))
        .chain(held.iter().map(|b| b.hz))
        .chain([top])
        .filter(|hz| *hz <= top)
        .collect();
    points.sort_by(f64::total_cmp);
    points.dedup();
    let values: Vec<f64> = points.iter().map(|&hz| at(hz)).collect();
    let mut peak = values.iter().copied().fold(at(0.0), f64::max);
    for i in 1..values.len().saturating_sub(1) {
        if values[i] >= values[i - 1] && values[i] >= values[i + 1] {
            peak = peak.max(highest_between(&at, points[i - 1], points[i + 1]));
        }
    }
    peak
}

/// The highest value of `at` between `low` and `high` Hz, sought by golden section on a log scale (one high point
/// there, as between a grid point's neighbours).
fn highest_between(at: &impl Fn(f64) -> f64, low: f64, high: f64) -> f64 {
    let golden = (5f64.sqrt() - 1.0) / 2.0;
    let (mut a, mut b) = (low.ln(), high.ln());
    let mut c = b - golden * (b - a);
    let mut d = a + golden * (b - a);
    let (mut fc, mut fd) = (at(c.exp()), at(d.exp()));
    for _ in 0..40 {
        if fc >= fd {
            b = d;
            d = c;
            fd = fc;
            c = b - golden * (b - a);
            fc = at(c.exp());
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + golden * (b - a);
            fd = at(d.exp());
        }
    }
    fc.max(fd)
}

/// Whether a file of `rate` Hz holds a filter at `hz`: it is below 0.49 of the rate. (FFmpeg passes over only a filter
/// above half the rate, and one exactly there silences the music.)
fn holds(rate: f64, hz: f64) -> bool {
    hz < NYQUIST_SHARE * rate
}

/// Reads an Equalizer APO file (AutoEq's ParametricEQ.txt is one) by APO's own rules. What Stash cannot play exactly
/// is refused in the listener's words, naming the line ("Line 7 has a high-pass filter …"); nothing is taken in part.
pub fn read_apo(bytes: &[u8], file_name: &str) -> Result<Correction> {
    if bytes.len() as u64 > FILE_MOST {
        return refused(TOO_BIG);
    }
    read_text(decode(bytes), file_name)
}

/// Reads a file's text, once decoded. A kept correction is read again from here: its file's size was checked when it
/// was brought in, and the same text can take more bytes as kept (a "€" of the Windows code page takes three), so a
/// correction that came in is never refused as too big later.
fn read_text(source: String, file_name: &str) -> Result<Correction> {
    let text = source.replace('\r', "");
    if text.lines().count() > LINES_MOST {
        return refused(TOO_BIG);
    }
    let mut reading = Reading::default();
    for (i, line) in text.lines().enumerate() {
        reading.line(i + 1, line)?;
    }
    reading.correction(file_name, source)
}

/// "Read 10 filters and a preamp of −6.4 dB from Sennheiser HD 650 ParametricEQ.txt."
pub fn summary(c: &Correction) -> String {
    let filters = match c.bands.len() {
        1 => "1 filter".to_string(),
        n => format!("{n} filters"),
    };
    let preamp = words_of(c.preamp_db);
    if preamp == "0" {
        format!("Read {filters} from {}.", c.file)
    } else {
        format!(
            "Read {filters} and a preamp of {preamp} dB from {}.",
            c.file
        )
    }
}

/// The output the engine opened, from its line "Selecting device '{id}' (Headphones (USB Audio))" (logged by
/// `ao/wasapi`): its name ("wasapi/{id}", as `audio-device-list` names it) and its name for the listener. None for any
/// other line, "Selecting device by id: …" among them.
pub fn opened_output(prefix: &str, text: &str) -> Option<(String, String)> {
    if prefix != "ao/wasapi" {
        return None;
    }
    let rest = text.trim_end().strip_prefix("Selecting device '")?;
    let (id, name) = rest.split_once("' (")?;
    let name = name.strip_suffix(')')?;
    (!id.is_empty()).then(|| (format!("wasapi/{id}"), name.to_string()))
}

/// One filter of the engine's chain, under its name there: "c0" to "c30" for the correction's, "bass", "treble".
#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub id: String,
    pub band: Band,
}

impl Slot {
    /// The filter's name in the graph and in commands: "equalizer@c0", "lowshelf@bass".
    fn target(&self) -> String {
        let filter = match self.band.kind {
            Kind::Peak => "equalizer",
            Kind::LowShelf => "lowshelf",
            Kind::HighShelf => "highshelf",
        };
        format!("{filter}@{}", self.id)
    }

    /// The filter as the graph writes it, in 64-bit floats. The width and the gain have nine decimals, so a solved
    /// gain and the bands' Q of √2 play as worked out (to 1e-9).
    fn filter(&self) -> String {
        let (t, w) = match self.band.width {
            Width::Q(q) => ("q", q),
            Width::Octaves(o) => ("o", o),
            Width::Slope(s) => ("s", s),
        };
        format!(
            "{}=f={}:t={t}:w={}:g={}:r=f64",
            self.target(),
            fixed(self.band.hz, 3),
            fixed(w, DECIMALS),
            fixed(self.band.db, DECIMALS)
        )
    }
}

/// What the engine plays for an equalizer in a file of a given rate: the preamp's gain (1 is untouched) and the
/// filters, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    pub gain: f64,
    pub slots: Vec<Slot>,
}

impl Chain {
    /// The chain for `eq` in a file of `rate` Hz; None when flat. A filter at or above 0.49 of the rate is left out
    /// (an unknown rate leaves none out); the ten bands, Bass and Treble are always there, at 0 dB when not set, unless
    /// the rate is too low to hold them.
    pub fn plan(eq: &Eq, rate: Option<u32>) -> Option<Chain> {
        if eq.is_flat() {
            return None;
        }
        let slots = eq
            .slots()
            .into_iter()
            .filter(|s| rate.is_none_or(|rate| holds(f64::from(rate), s.band.hz)))
            .collect();
        Some(Chain {
            gain: 10f64.powf(eq.preamp_db() / 20.0),
            slots,
        })
    }

    /// The chain while the listener holds to compare: the same filters, every one at 0 dB, and the preamp at the
    /// compare level (`Eq::compare_db`), so the song without the equalizer is as loud as with it (louder than as it
    /// was made when the curve boosts; the limiter holds what that takes over). It has the plan's shape, so it is
    /// reached and left by commands alone. None when flat.
    pub fn compare(eq: &Eq, rate: Option<u32>) -> Option<Chain> {
        let plan = Chain::plan(eq, rate)?;
        Some(Chain {
            gain: 10f64.powf(eq.compare_db() / 20.0),
            ..plan.flat()
        })
    }

    /// The same filters at 0 dB and the preamp at 1: the music passes through as it came in.
    pub fn flat(&self) -> Chain {
        let slots = self
            .slots
            .iter()
            .map(|s| Slot {
                id: s.id.clone(),
                band: Band { db: 0.0, ..s.band },
            })
            .collect();
        Chain { gain: 1.0, slots }
    }

    /// The same filters (names, kinds, frequencies and widths), whatever their gains and the preamp's: one can become
    /// the other by commands alone.
    pub fn same_shape(&self, other: &Chain) -> bool {
        self.slots.len() == other.slots.len()
            && self.slots.iter().zip(&other.slots).all(|(a, b)| {
                a.id == b.id
                    && a.band.kind == b.band.kind
                    && a.band.hz == b.band.hz
                    && a.band.width == b.band.width
            })
    }

    /// The `@eq` entry: the gliding preamp, the filters and float out, in mpv's length quoting ("%<bytes>%").
    pub fn entry(&self) -> String {
        let mut graph = format!(
            "volume@pre=volume='{}':eval=frame:precision=double",
            glide(self.gain)
        );
        for slot in &self.slots {
            graph.push(',');
            graph.push_str(&slot.filter());
        }
        graph.push_str(",aformat@out=sample_fmts=fltp");
        format!("@eq:lavfi=%{}%{graph}", graph.len())
    }

    /// The whole filter list: the frames, the entry, then the limiter.
    pub fn af(&self) -> String {
        format!("{FRAMES},{},{LIMIT}", self.entry())
    }
}

/// The preamp's expression for a gain `gain`. Built from a string, the chain starts at `gain` at once (`volume` is
/// not a number at the first frame); sent as a command, the gain moves from where it is toward `gain` by 1024/rate a
/// frame of 256 samples (4.0 a second at every rate) and ends exactly on it, so at 1 the music passes untouched.
pub fn glide(gain: f64) -> String {
    let g = fixed(gain, 9);
    format!(
        "if(isnan(volume)+lte(abs({g}-volume),1024/sample_rate),{g},volume+1024/sample_rate*sgn({g}-volume))"
    )
}

/// A command to one filter of an entry of the list: `["af-command", label, command, argument, target]` (the label
/// `LABEL` for the equalizer's filters, `LIMIT_LABEL` for the limiter).
#[derive(Clone, Debug, PartialEq)]
pub struct Cmd {
    pub label: &'static str,
    pub command: &'static str,
    pub argument: String,
    pub target: String,
}

/// The limiter's ceiling as a command: `CEILING` while the equalizer is in the list, `FULL_SCALE` while the limiter
/// stays alone (`LINGER`).
pub fn ceiling(value: &str) -> Cmd {
    Cmd {
        label: LIMIT_LABEL,
        command: "limit",
        argument: value.to_string(),
        target: LIMITER.to_string(),
    }
}

/// One step of a change, for the player to carry out in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Write the filter list (`["af", "set", …]`).
    Write(String),
    /// Send these commands.
    Send(Vec<Cmd>),
    /// Wait this many seconds of glide before the next step; the player adds the time the queued audio takes.
    Wait(f64),
}

/// The steps from the chain playing to another, so that nothing is heard but the change itself:
/// - from none, the new one is written at flat (which passes the music through as it came in), then glided to;
/// - to none, the chain glides to flat and is then taken out, leaving the frames and the limiter (`LINGER`);
/// - to the same shape, by commands alone (see `steps`), sending only what changes;
/// - to another shape, through flat: down to it, the new one written at flat, then up to it.
pub fn transition(from: Option<&Chain>, to: Option<&Chain>) -> Vec<Step> {
    match (from, to) {
        (None, None) => Vec::new(),
        (None, Some(b)) => [vec![Step::Write(b.flat().af())], steps(&b.flat(), b)].concat(),
        (Some(a), None) => [to_flat(a), vec![Step::Write(LINGER.to_string())]].concat(),
        (Some(a), Some(b)) if a.same_shape(b) => steps(a, b),
        (Some(a), Some(b)) => [
            to_flat(a),
            vec![Step::Write(b.flat().af())],
            steps(&b.flat(), b),
        ]
        .concat(),
    }
}

/// From `a` down to flat, then a wait until that is heard, so the entry passes the music unchanged when it goes.
fn to_flat(a: &Chain) -> Vec<Step> {
    let mut out = steps(a, &a.flat());
    if !out.is_empty() {
        out.push(Step::Wait(glide_seconds(a.gain, 1.0)));
    }
    out
}

/// From `a` to `b` of the same shape: a preamp that falls goes first and is waited for; then the filters, those whose
/// gain falls before those whose gain rises; then, after a wait, a preamp that rises. A peak's dB, and a gentle
/// shelf's, only grows with its gain and the dBs add, so every moment between stays at or below the louder of the two
/// ends; whatever goes over full scale on the way, the limiter holds.
fn steps(a: &Chain, b: &Chain) -> Vec<Step> {
    let changes = filter_changes(a, b);
    let low = a.gain.min(b.gain);
    let mut out = Vec::new();
    if fixed(low, 9) != fixed(a.gain, 9) && low < a.gain {
        out.push(Step::Send(vec![preamp_to(low)]));
        out.push(Step::Wait(glide_seconds(a.gain, low)));
    }
    let sent = !changes.is_empty();
    if sent {
        out.push(Step::Send(
            changes.iter().map(|(_, y)| gain_to(y)).collect(),
        ));
    }
    if fixed(b.gain, 9) != fixed(low, 9) && b.gain > low {
        if sent {
            out.push(Step::Wait(0.0));
        }
        out.push(Step::Send(vec![preamp_to(b.gain)]));
    }
    out
}

/// The filters whose gain changes from `a` to `b`, as they are in each: those that fall, then those that rise.
fn filter_changes<'a>(a: &'a Chain, b: &'a Chain) -> Vec<(&'a Slot, &'a Slot)> {
    let changed: Vec<(&Slot, &Slot)> = a
        .slots
        .iter()
        .zip(&b.slots)
        .filter(|(x, y)| fixed(x.band.db, DECIMALS) != fixed(y.band.db, DECIMALS))
        .collect();
    let falling = changed.iter().filter(|(x, y)| y.band.db < x.band.db);
    let rising = changed.iter().filter(|(x, y)| y.band.db > x.band.db);
    falling.chain(rising).copied().collect()
}

fn preamp_to(gain: f64) -> Cmd {
    Cmd {
        label: LABEL,
        command: "volume",
        argument: glide(gain),
        target: "volume@pre".to_string(),
    }
}

fn gain_to(slot: &Slot) -> Cmd {
    Cmd {
        label: LABEL,
        command: "g",
        argument: fixed(slot.band.db, DECIMALS),
        target: slot.target(),
    }
}

/// How long the preamp takes to glide from one gain to another, in seconds.
fn glide_seconds(from: f64, to: f64) -> f64 {
    (to - from).abs() / GLIDE_PER_SECOND
}

/// The equalizer of each output, under the engine's own name for it ("wasapi/{endpoint id}", or "auto" where the
/// engine names none), the output opened last (the guess at start, until the engine says which it opened), and the
/// looks the listener saved, which every output offers.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub v: u32,
    pub last: Option<String>,
    pub looks: Vec<Look>,
    pub outputs: BTreeMap<String, Kept>,
}

impl Default for Book {
    fn default() -> Book {
        Book {
            v: BOOK_VERSION,
            last: None,
            looks: Vec::new(),
            outputs: BTreeMap::new(),
        }
    }
}

/// One output's equalizer, with the output's name for the listener and, when it had to be turned off, why.
#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub description: String,
    pub eq: Eq,
    /// Why this equalizer was turned off on its own; not kept across starts.
    pub trouble: Option<String>,
    /// A kept correction whose text no longer reads: kept as it was, so a later Stash that reads it brings it back,
    /// until the listener changes this output's equalizer.
    unread: Option<StoredCorrection>,
}

/// The book as kept: `{"v":2,"last":…,"looks":[{id,name,bands}],"outputs":{name:{…}}}`. Version 1 had no looks.
#[derive(Serialize, Deserialize)]
struct Stored<T> {
    #[serde(default)]
    v: u32,
    last: Option<String>,
    #[serde(default)]
    looks: Vec<Value>,
    outputs: BTreeMap<String, T>,
}

/// One output as kept (version 2): the switch, the ten bands, Bass and Treble in dB, the look chosen last, and the
/// correction by its name, its file's name and its whole text, never its filters.
#[derive(Serialize)]
struct StoredOutput {
    description: String,
    on: bool,
    bands: [f64; 10],
    bass: f64,
    treble: f64,
    look: Option<String>,
    correction: Option<StoredCorrection>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct StoredCorrection {
    name: String,
    file: String,
    source: String,
}

/// A tone as kept: a number of dB (version 2), or version 1's "less", "as-is" or "more", which were `v1_db` dB down, 0
/// and `v1_db` dB up. Anything else is 0.
fn tone_kept(value: Option<&Value>, v1_db: f64) -> f64 {
    match value {
        Some(Value::Number(n)) => n
            .as_f64()
            .and_then(|db| stepped(db, TONE_MOST))
            .unwrap_or(0.0),
        Some(Value::String(word)) => match word.as_str() {
            "less" => -v1_db,
            "more" => v1_db,
            _ => 0.0,
        },
        _ => 0.0,
    }
}

/// Ten band values as kept, each on its slider's steps; None unless it is a list of ten numbers.
fn bands_kept(value: Option<&Value>) -> Option<[f64; 10]> {
    let list = value?.as_array()?;
    if list.len() != 10 {
        return None;
    }
    let mut bands = [0.0; 10];
    for (band, item) in bands.iter_mut().zip(list) {
        *band = stepped(item.as_f64()?, BAND_MOST)?;
    }
    Some(bands)
}

/// A look's name as the listener gives it: trimmed, 1 to `LOOK_NAME_MOST` characters; or why not.
pub fn look_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return refused("Give the look a name");
    }
    if name.chars().count() > LOOK_NAME_MOST {
        return refused(format!(
            "A look's name has at most {LOOK_NAME_MOST} characters"
        ));
    }
    Ok(name.to_string())
}

impl Book {
    /// The book as kept, version 2 or version 1 (moved to version 2 on the way: Less and More become their exact dB,
    /// so the sound is the same, the bands are flat and the look is Flat). It never fails: a text that cannot be read
    /// is an empty book, an output or a look that cannot be read is left out, and a correction whose text no longer
    /// reads turns that output off, its `trouble` saying why.
    pub fn from_json(text: &str) -> Book {
        let Ok(stored) = serde_json::from_str::<Stored<Value>>(text) else {
            return Book::default();
        };
        let outputs = stored
            .outputs
            .into_iter()
            .filter_map(|(name, value)| Some((name, Kept::from_stored(&value)?)))
            .collect();
        let mut looks: Vec<Look> = Vec::new();
        for value in &stored.looks {
            let id = value.get("id").and_then(Value::as_str).unwrap_or_default();
            let name = value
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let (Ok(name), Some(bands)) = (look_name(name), bands_kept(value.get("bands"))) else {
                continue;
            };
            let taken =
                BUILT_IN.iter().any(|(b, _, _)| *b == id) || looks.iter().any(|l| l.id == id);
            if !id.is_empty() && !taken && looks.len() < MOST_LOOKS {
                looks.push(Look {
                    id: id.to_string(),
                    name,
                    bands,
                });
            }
        }
        Book {
            v: BOOK_VERSION,
            last: stored.last,
            looks,
            outputs,
        }
    }

    /// The book to keep (version 2).
    pub fn to_json(&self) -> String {
        let outputs: BTreeMap<String, StoredOutput> = self
            .outputs
            .iter()
            .map(|(name, kept)| (name.clone(), kept.stored()))
            .collect();
        let stored = Stored {
            v: BOOK_VERSION,
            last: self.last.clone(),
            looks: self
                .looks
                .iter()
                .map(|l| serde_json::to_value(l).expect("a look is plain data"))
                .collect(),
            outputs,
        };
        serde_json::to_string(&stored).expect("a book is plain data")
    }

    /// Saves `bands` as a look named `name`, after the others; its id is new. Refused past `MOST_LOOKS`, or for a
    /// name that is empty or too long.
    pub fn save_look(&mut self, name: &str, bands: [f64; 10]) -> Result<String> {
        let name = look_name(name)?;
        if self.looks.len() >= MOST_LOOKS {
            return refused(format!(
                "You can keep up to {MOST_LOOKS} looks of your own. Delete one to save this one"
            ));
        }
        let id = loop {
            let mut bytes = [0u8; 4];
            getrandom::fill(&mut bytes).map_err(|e| Error::Refused(e.to_string()))?;
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            let id = format!("my-{hex}");
            if !self.looks.iter().any(|l| l.id == id) {
                break id;
            }
        };
        self.looks.push(Look {
            id: id.clone(),
            name,
            bands: bands.map(|b| stepped(b, BAND_MOST).unwrap_or(0.0)),
        });
        Ok(id)
    }

    /// Gives a saved look another name.
    pub fn rename_look(&mut self, id: &str, name: &str) -> Result<()> {
        let name = look_name(name)?;
        match self.looks.iter_mut().find(|l| l.id == id) {
            Some(look) => {
                look.name = name;
                Ok(())
            }
            None => refused("That look is not one of yours"),
        }
    }

    /// Deletes a saved look. An output whose bands it set keeps them, as a curve of its own.
    pub fn delete_look(&mut self, id: &str) -> Result<()> {
        let before = self.looks.len();
        self.looks.retain(|l| l.id != id);
        if self.looks.len() == before {
            return refused("That look is not one of yours");
        }
        for kept in self.outputs.values_mut() {
            if kept.eq.look.as_deref() == Some(id) {
                kept.eq.look = None;
            }
        }
        Ok(())
    }

    /// A look by its id: Stash's own or a saved one.
    pub fn look(&self, id: &str) -> Option<Look> {
        built_in()
            .into_iter()
            .chain(self.looks.iter().cloned())
            .find(|l| l.id == id)
    }

    /// The equalizer of `output`; off when it has none.
    pub fn get(&self, output: &str) -> Eq {
        self.outputs
            .get(output)
            .map(|kept| kept.eq.clone())
            .unwrap_or_default()
    }

    /// Keeps `eq` for `output` (`description` is its name for the listener). An equalizer that is off with nothing in
    /// it removes the entry, so the book stays small. A correction that could not be read again goes: the listener
    /// has changed this output's equalizer since being told.
    pub fn put(&mut self, output: &str, description: &str, eq: Eq) {
        if !eq.on && !eq.is_set() {
            self.outputs.remove(output);
            return;
        }
        let kept = Kept {
            description: description.to_string(),
            eq,
            trouble: None,
            unread: None,
        };
        self.outputs.insert(output.to_string(), kept);
    }
}

impl Kept {
    /// One output as kept, version 2 or version 1 (see `Book::from_json`); None when it is not an object.
    fn from_stored(stored: &Value) -> Option<Kept> {
        let stored = stored.as_object()?;
        let field = |name: &str| stored.get(name);
        let (bands, look) = match bands_kept(field("bands")) {
            Some(bands) => (
                bands,
                field("look").and_then(Value::as_str).map(str::to_string),
            ),
            // Version 1 had no bands: flat, which is the look Flat.
            None => ([0.0; 10], Some("flat".to_string())),
        };
        let mut eq = Eq {
            on: field("on").and_then(Value::as_bool).unwrap_or(false),
            bands,
            bass: tone_kept(field("bass"), V1_TONE_DB.0),
            treble: tone_kept(field("treble"), V1_TONE_DB.1),
            look,
            correction: None,
        };
        let description = field("description")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let correction = field("correction")
            .cloned()
            .and_then(|c| serde_json::from_value::<StoredCorrection>(c).ok());
        let mut trouble = None;
        let mut unread = None;
        if let Some(kept) = correction {
            match read_text(kept.source.clone(), &kept.file) {
                Ok(correction) => {
                    eq.correction = Some(Correction {
                        name: kept.name,
                        ..correction
                    })
                }
                Err(why) => {
                    eq.on = false;
                    let why = why.to_string();
                    trouble = Some(format!(
                        "Your correction “{}” could not be read again: {}.",
                        kept.name,
                        why.trim_end_matches('.')
                    ));
                    unread = Some(kept);
                }
            }
        }
        Some(Kept {
            description,
            eq,
            trouble,
            unread,
        })
    }

    fn stored(&self) -> StoredOutput {
        StoredOutput {
            description: self.description.clone(),
            on: self.eq.on,
            bands: self.eq.bands,
            bass: self.eq.bass,
            treble: self.eq.treble,
            look: self.eq.look.clone(),
            correction: self
                .eq
                .correction
                .as_ref()
                .map(|c| StoredCorrection {
                    name: c.name.clone(),
                    file: c.file.clone(),
                    source: c.source.clone(),
                })
                .or_else(|| self.unread.clone()),
        }
    }
}

/// What a file has said so far.
#[derive(Default)]
struct Reading {
    preamp_db: f64,
    bands: Vec<Band>,
    switched_off: usize,
    passed_over: usize,
}

impl Reading {
    /// Reads line `n` (counted from 1), split at its first ":" into a key and a value: a preamp or a filter is taken,
    /// a line Equalizer APO passes over is counted, and a line that changes what the file means is refused. Keys and
    /// filter types are told apart by case, as in APO. A line without ":", an empty one among them, is passed over.
    fn line(&mut self, n: usize, line: &str) -> Result<()> {
        let Some((key, value)) = line.split_once(':') else {
            self.passed_over += 1;
            return Ok(());
        };
        let (key, value) = (key.trim(), value.trim());
        match key {
            _ if key.starts_with('#') => self.passed_over += 1,
            // Several Preamp lines add up, as in APO 0.8 and later.
            "Preamp" => match preamp(value) {
                Some(db) => self.preamp_db += db,
                None => self.passed_over += 1,
            },
            "GraphicEQ" => return refused(GRAPHIC),
            // "Filter", "Filter 1", "Filter1": the number is not read.
            _ if key.starts_with("Filter") => match filter(n, value)? {
                FilterLine::Band(band) => self.bands.push(band),
                FilterLine::Off => self.switched_off += 1,
                FilterLine::Over => self.passed_over += 1,
            },
            "Channel" | "Device" if value == "all" => {}
            _ => match command(key) {
                Some((does, why)) => {
                    let said = if value.is_empty() {
                        key.to_string()
                    } else {
                        format!("{key}: {value}")
                    };
                    // The line as the file has it, cut short: a refusal is a sentence, not the file.
                    let said = match said.char_indices().nth(60) {
                        Some((at, _)) => format!("{}…", &said[..at]),
                        None => said,
                    };
                    return refused(format!(
                        "Line {n} {does} ({said}). {why}, so the file was not brought in."
                    ));
                }
                // Another program's line, such as Room EQ Wizard's "Dated:" and "Equaliser:".
                None => self.passed_over += 1,
            },
        }
        Ok(())
    }

    /// The correction the whole file makes, or why there is none.
    fn correction(self, file_name: &str, source: String) -> Result<Correction> {
        let count = self.bands.len();
        if count > MOST_FILTERS {
            return refused(format!(
                "This file has {count} filters; Stash takes up to {MOST_FILTERS}."
            ));
        }
        if count == 0 {
            // A preamp alone changes only the level, which is the volume's job.
            return refused(NOTHING);
        }
        if !(-PREAMP_MOST..=30.0).contains(&self.preamp_db) {
            let shown = if self.preamp_db.is_finite() {
                format!(" of {} dB", words_of(self.preamp_db))
            } else {
                String::new()
            };
            return refused(format!(
                "This file's preamp{shown} is beyond what Stash takes (−{} dB to +30 dB).",
                words_of(PREAMP_MOST)
            ));
        }
        let boost = peak_of(&self.bands);
        if boost > BOOST_MOST + 1e-9 {
            // Rounded up to a tenth, so it never reads as the limit itself.
            let shown = ((boost - 1e-9) * 10.0).ceil() / 10.0;
            return refused(format!(
                "This file boosts up to {} dB; Stash takes up to {}.",
                words_of(shown),
                words_of(BOOST_MOST)
            ));
        }
        Ok(Correction {
            name: name_of(file_name),
            file: file_name.to_string(),
            source,
            preamp_db: self.preamp_db,
            bands: self.bands,
            switched_off: self.switched_off,
            passed_over: self.passed_over,
        })
    }
}

/// What one Filter line comes to.
enum FilterLine {
    Band(Band),
    /// Switched off in the file (OFF).
    Off,
    /// Passed over, as APO passes it over: type "None", or no "ON <type>" at its start.
    Over,
}

/// A Filter line's value ("ON PK Fc 105 Hz Gain 6.5 dB Q 0.70" and its kin), commas read as decimal points.
fn filter(n: usize, value: &str) -> Result<FilterLine> {
    let text = value.replace(',', ".");
    let words: Vec<&str> = text.split_whitespace().collect();
    let (Some(&"ON"), Some(&kind)) = (words.first(), words.get(1)) else {
        return Ok(if words.first() == Some(&"OFF") {
            FilterLine::Off
        } else {
            FilterLine::Over
        });
    };
    let rest = &words[2..];
    match kind {
        "PK" | "PEQ" | "Modal" => peak(n, rest).map(FilterLine::Band),
        "LSC" | "HSC" | "LS" | "HS" => shelf(n, kind, rest).map(FilterLine::Band),
        "None" => Ok(FilterLine::Over),
        _ => {
            let what = unplayable(kind).unwrap_or("a filter type Stash does not know");
            let kind: String = kind.chars().take(20).collect();
            refused(format!(
                "Line {n} has {what} ({kind}). Stash's equalizer reads peaking (PK) and shelf (LS, HS, LSC, HSC) filters."
            ))
        }
    }
}

/// A filter type Stash does not play, in words.
fn unplayable(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "HP" | "HPQ" => "a high-pass filter",
        "LP" | "LPQ" => "a low-pass filter",
        "BP" => "a band-pass filter",
        "NO" => "a notch filter",
        "AP" => "an all-pass filter",
        "IIR" => "a filter of its own coefficients",
        _ => return None,
    })
}

/// What a command Stash does not follow does, and why Stash does not follow it.
fn command(key: &str) -> Option<(&'static str, &'static str)> {
    const ONLY: &str = "Stash reads only the preamp and the filters";
    Some(match key {
        "Channel" => ("picks channels", "Stash puts one correction on both sides"),
        "Device" => (
            "picks a device",
            "Stash keeps a correction for each output itself",
        ),
        "Include" => ("brings in another file", ONLY),
        "Convolution" => ("uses a convolution", ONLY),
        "Delay" => ("delays the sound", ONLY),
        "Copy" => ("mixes channels", ONLY),
        "Eval" => ("works out values of its own", ONLY),
        "If" | "ElseIf" | "Else" | "EndIf" => ("has a condition", ONLY),
        "Stage" => ("picks a stage", ONLY),
        "LoudnessCorrection" => ("corrects loudness", ONLY),
        "VSTPlugin" => ("uses a plug-in", ONLY),
        _ => return None,
    })
}

/// A peak (PK, PEQ, Modal): a frequency, a gain, and a Q or a bandwidth in octaves.
fn peak(n: usize, words: &[&str]) -> Result<Band> {
    let said = Said::of(words);
    let (hz, db) = said.frequency_and_gain(n)?;
    let width = match (said.q, said.octaves) {
        (Some(q), _) => Width::Q(q),
        (None, Some(o)) => Width::Octaves(o),
        (None, None) => {
            return refused(format!("Line {n}: no Q, slope or bandwidth for this peak."));
        }
    };
    on_line(n, Band::new(Kind::Peak, hz, width, db))
}

/// A shelf (LSC, HSC, LS, HS): a frequency, a gain, and a slope ("<n> dB" right after the type, S = n/12), a Q, or
/// neither (APO's slope 0.9, at the frequency given). LS and HS with a slope or a Q name the corner: the shelf's
/// centre is 10^(|G|/(80·S)) above it for LS and below it for HS, S from the Q as 1/((1/Q² − 2)/(A + 1/A) + 1).
fn shelf(n: usize, name: &str, words: &[&str]) -> Result<Band> {
    let said = Said::of(words);
    let (hz, db) = said.frequency_and_gain(n)?;
    let kind = if name.starts_with('L') {
        Kind::LowShelf
    } else {
        Kind::HighShelf
    };
    let slope = with_unit(words, "dB").and_then(number).map(|x| x / 12.0);
    let (width, s) = match (slope, said.q) {
        (Some(s), _) => (Width::Slope(s), s),
        (None, Some(q)) => (Width::Q(q), slope_of_q(q, db)),
        (None, None) => return on_line(n, Band::new(kind, hz, Width::Slope(SHELF_SLOPE), db)),
    };
    let band = on_line(n, Band::new(kind, hz, width, db))?;
    if name == "LSC" || name == "HSC" {
        return Ok(band);
    }
    if !(s.is_finite() && s > 0.0) {
        return refused(format!("Line {n}: this shelf's slope cannot be used."));
    }
    let shift = 10f64.powf(db.abs() / (80.0 * s));
    let centre = if kind == Kind::LowShelf {
        hz * shift
    } else {
        hz / shift
    };
    on_line(n, Band::new(kind, centre, width, db))
}

/// A shelf's slope S from its Q and gain (the cookbook's 1/Q = √((A + 1/A)(1/S − 1) + 2), turned round).
fn slope_of_q(q: f64, db: f64) -> f64 {
    let amp = 10f64.powf(db / 40.0);
    1.0 / ((1.0 / (q * q) - 2.0) / (amp + 1.0 / amp) + 1.0)
}

/// The values a Filter line gives after its type: "Fc <n> Hz", "Gain <n> dB", "Q <n>", "BW Oct <n>". A word that is
/// none of these is passed over.
#[derive(Default)]
struct Said {
    hz: Option<f64>,
    db: Option<f64>,
    q: Option<f64>,
    octaves: Option<f64>,
}

impl Said {
    fn of(words: &[&str]) -> Said {
        let mut said = Said::default();
        for (i, word) in words.iter().enumerate() {
            let after = &words[i + 1..];
            match *word {
                "Fc" => said.hz = with_unit(after, "Hz").and_then(frequency).or(said.hz),
                "Gain" => said.db = with_unit(after, "dB").and_then(number).or(said.db),
                "Q" => said.q = after.first().and_then(|w| number(w)).or(said.q),
                "BW" if after.first() == Some(&"Oct") => {
                    said.octaves = after.get(1).and_then(|w| number(w)).or(said.octaves)
                }
                _ => {}
            }
        }
        said
    }

    /// The frequency and the gain every filter needs, or the line's refusal.
    fn frequency_and_gain(&self, n: usize) -> Result<(f64, f64)> {
        let Some(hz) = self.hz else {
            return refused(format!("Line {n}: no frequency (Fc … Hz)."));
        };
        let Some(db) = self.db else {
            return refused(format!("Line {n}: no gain (Gain … dB)."));
        };
        Ok((hz, db))
    }
}

/// A Preamp line's value: "<n> dB", commas read as decimal points.
fn preamp(value: &str) -> Option<f64> {
    let text = value.replace(',', ".");
    let words: Vec<&str> = text.split_whitespace().collect();
    with_unit(&words, "dB").and_then(number)
}

/// The number at the start of `words` that `unit` follows, as a word of its own or joined to it ("105 Hz", "105Hz").
fn with_unit<'a>(words: &[&'a str], unit: &str) -> Option<&'a str> {
    let first = *words.first()?;
    match first.strip_suffix(unit) {
        Some(number) if !number.is_empty() => Some(number),
        _ => (words.get(1).copied() == Some(unit)).then_some(first),
    }
}

/// A frequency by APO's thousands rule: a value of 5 or more characters, without "e", whose 4th character from the
/// end is "." is read in thousands, so "1.000" is 1000 Hz (and "105.000" is 105 kHz).
fn frequency(text: &str) -> Option<f64> {
    let hz = number(text)?;
    let chars: Vec<char> = text.chars().collect();
    let thousands = chars.len() >= 5 && !text.contains(['e', 'E']) && chars[chars.len() - 4] == '.';
    Some(if thousands { hz * 1000.0 } else { hz })
}

/// A plain decimal number ("-3.5", "1e3"); not "inf" or "NaN", and never one too large to hold.
fn number(text: &str) -> Option<f64> {
    let plain = text.bytes().any(|b| b.is_ascii_digit())
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b));
    if !plain {
        return None;
    }
    text.parse::<f64>().ok().filter(|x| x.is_finite())
}

/// A refusal of a filter, said of line `n`.
fn on_line(n: usize, band: Result<Band>) -> Result<Band> {
    band.map_err(|why| Error::Refused(format!("Line {n}: {why}")))
}

/// The correction's name from its file's: without ".txt" or a trailing "ParametricEQ" (AutoEq's ending, in any case,
/// as one word or two, after a space or not), trimmed, at most 60 characters; "Correction" when nothing is left.
fn name_of(file_name: &str) -> String {
    let mut name = file_name.trim();
    if let Some(stem) = strip_suffix_ignore_case(name, ".txt") {
        name = stem;
    }
    for ending in [" parametric eq", "parametriceq"] {
        if let Some(stem) = strip_suffix_ignore_case(name, ending) {
            name = stem;
            break;
        }
    }
    let name: String = name.trim().chars().take(60).collect();
    match name.trim_end() {
        "" => "Correction".to_string(),
        name => name.to_string(),
    }
}

fn strip_suffix_ignore_case<'a>(text: &'a str, suffix: &str) -> Option<&'a str> {
    let at = text.len().checked_sub(suffix.len())?;
    (text.is_char_boundary(at) && text[at..].eq_ignore_ascii_case(suffix)).then(|| &text[..at])
}

/// A file's text: UTF-16 after its byte-order mark, else UTF-8 (a mark stripped), else the Windows code page APO falls
/// back to.
fn decode(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(b"\xFF\xFE") {
        return utf16(rest, u16::from_le_bytes);
    }
    if let Some(rest) = bytes.strip_prefix(b"\xFE\xFF") {
        return utf16(rest, u16::from_be_bytes);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|&b| windows_1252(b)).collect(),
    }
}

fn utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> String {
    let units = bytes.as_chunks::<2>().0.iter().map(|pair| unit(*pair));
    char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

/// A byte of the Windows code page 1252 as a character (its 0x80–0x9F differ from Latin-1).
fn windows_1252(b: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž',
        '\u{8F}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}',
        'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9F => HIGH[usize::from(b - 0x80)],
        _ => char::from(b),
    }
}

/// `x` with this many decimals, as the engine reads numbers: never an exponent, always a point, no minus on a zero.
fn fixed(x: f64, decimals: usize) -> String {
    let text = format!("{x:.decimals$}");
    match text.strip_prefix('-') {
        Some(rest) if rest.bytes().all(|b| b == b'0' || b == b'.') => rest.to_string(),
        _ => text,
    }
}

/// A number as an Equalizer APO file writes it: at most four decimals, no trailing zeros, a plain minus ("-6.4").
fn apo_number(x: f64) -> String {
    let text = fixed(x, 4);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text.is_empty() || text == "-" {
        "0".to_string()
    } else {
        text.to_string()
    }
}

/// A number as the listener reads it: at most three decimals, no trailing zeros, and a true minus sign ("−6.4").
fn words_of(x: f64) -> String {
    let text = fixed(x, 3);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text.strip_prefix('-') {
        Some(rest) => format!("−{rest}"),
        None => text.to_string(),
    }
}

/// A frequency as the listener reads it: "25 kHz", "5 Hz".
fn hz_words(hz: f64) -> String {
    if hz.abs() >= 1000.0 {
        format!("{} kHz", words_of(hz / 1000.0))
    } else {
        format!("{} Hz", words_of(hz))
    }
}

fn refused<T>(words: impl Into<String>) -> Result<T> {
    Err(Error::Refused(words.into()))
}

/// The shared test vectors the Android and web ports pass (`tests/fixtures/eq-vectors.json`).
#[cfg(test)]
mod vectors;

#[cfg(test)]
mod tests {
    use super::*;

    fn pk(hz: f64, db: f64, q: f64) -> Band {
        Band::new(Kind::Peak, hz, Width::Q(q), db).unwrap()
    }

    fn made_up(bands: Vec<Band>, preamp_db: f64) -> Correction {
        Correction {
            name: "Test Phones".into(),
            file: "Test Phones ParametricEQ.txt".into(),
            source: String::new(),
            preamp_db,
            bands,
            switched_off: 0,
            passed_over: 0,
        }
    }

    /// On, with Bass and Treble in dB (version 1's More was +4 and +3, Less −4 and −3) and the bands flat.
    fn on(correction: Option<Correction>, bass: f64, treble: f64) -> Eq {
        Eq {
            on: true,
            bass,
            treble,
            correction,
            ..Eq::default()
        }
    }

    /// On, with these bands and nothing else.
    fn bands(bands: [f64; 10]) -> Eq {
        Eq {
            on: true,
            bands,
            ..Eq::default()
        }
    }

    fn refusal<T: std::fmt::Debug>(result: Result<T>) -> String {
        match result {
            Err(Error::Refused(words)) => words,
            other => panic!("not refused: {other:?}"),
        }
    }

    /// A complex number, for the port below.
    #[derive(Clone, Copy)]
    struct Complex {
        re: f64,
        im: f64,
    }

    impl Complex {
        fn plus(self, o: Complex) -> Complex {
            Complex {
                re: self.re + o.re,
                im: self.im + o.im,
            }
        }
        fn times(self, o: Complex) -> Complex {
            Complex {
                re: self.re * o.re - self.im * o.im,
                im: self.re * o.im + self.im * o.re,
            }
        }
        fn scaled(self, k: f64) -> Complex {
            Complex {
                re: self.re * k,
                im: self.im * k,
            }
        }
        fn over(self, o: Complex) -> Complex {
            let d = o.re * o.re + o.im * o.im;
            Complex {
                re: (self.re * o.re + self.im * o.im) / d,
                im: (self.im * o.re - self.re * o.im) / d,
            }
        }
    }

    /// Equalizer APO's BiQuad.cpp, ported on its own: the RBJ cookbook's coefficients divided by a0 (as APO keeps
    /// them), then |H(e^jw)| by complex arithmetic, z^-2 as z^-1 squared.
    fn apo_db(kind: Kind, db: f64, hz: f64, width: Width, rate: f64, at_hz: f64) -> f64 {
        let a = 10f64.powf(db / 40.0);
        let omega = 2.0 * PI * hz / rate;
        let (sn, cs) = (omega.sin(), omega.cos());
        let alpha = match width {
            Width::Q(q) => sn / (2.0 * q),
            Width::Slope(s) => sn / 2.0 * ((a + 1.0 / a) * (1.0 / s - 1.0) + 2.0).sqrt(),
            Width::Octaves(bw) => sn * (LN_2 / 2.0 * bw * omega / sn).sinh(),
        };
        let beta = 2.0 * a.sqrt() * alpha;
        let (b0, b1, b2, a0, a1, a2) = match kind {
            Kind::Peak => (
                1.0 + alpha * a,
                -2.0 * cs,
                1.0 - alpha * a,
                1.0 + alpha / a,
                -2.0 * cs,
                1.0 - alpha / a,
            ),
            Kind::LowShelf => (
                a * ((a + 1.0) - (a - 1.0) * cs + beta),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cs),
                a * ((a + 1.0) - (a - 1.0) * cs - beta),
                (a + 1.0) + (a - 1.0) * cs + beta,
                -2.0 * ((a - 1.0) + (a + 1.0) * cs),
                (a + 1.0) + (a - 1.0) * cs - beta,
            ),
            Kind::HighShelf => (
                a * ((a + 1.0) + (a - 1.0) * cs + beta),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cs),
                a * ((a + 1.0) + (a - 1.0) * cs - beta),
                (a + 1.0) - (a - 1.0) * cs + beta,
                2.0 * ((a - 1.0) - (a + 1.0) * cs),
                (a + 1.0) - (a - 1.0) * cs - beta,
            ),
        };
        let w = 2.0 * PI * at_hz / rate;
        let one = Complex { re: 1.0, im: 0.0 };
        let z1 = Complex {
            re: w.cos(),
            im: -w.sin(),
        };
        let z2 = z1.times(z1);
        let num = one
            .scaled(b0 / a0)
            .plus(z1.scaled(b1 / a0))
            .plus(z2.scaled(b2 / a0));
        let den = one.plus(z1.scaled(a1 / a0)).plus(z2.scaled(a2 / a0));
        let h = num.over(den);
        20.0 * h.re.hypot(h.im).log10()
    }

    #[test]
    fn the_formulas_are_equalizer_apo_s_own() {
        let text = "Preamp: -7 dB\n\
            Filter 1: ON PK Fc 1000 Hz Gain 5 dB Q 1.41\n\
            Filter 2: ON PK Fc 3000 Hz Gain -4 dB BW Oct 1.5\n\
            Filter 3: ON LSC Fc 400 Hz Gain 6 dB Q 0.7\n\
            Filter 4: ON HSC 9 dB Fc 5000 Hz Gain -3 dB\n\
            Filter 5: ON LS Fc 300 Hz Gain 5 dB Q 0.9\n\
            Filter 6: ON HS 12 dB Fc 8000 Hz Gain 4 dB\n\
            Filter 7: ON LSC 6 dB Fc 320 Hz Gain 4 dB\n\
            Filter 8: ON HSC Fc 7000 Hz Gain -2 dB Q 0.8\n";
        let read = read_apo(text.as_bytes(), "Port Test.txt").unwrap();
        // What APO makes of each line. "9 dB" is S = 9/12 = 0.75, "12 dB" is S = 1 and "6 dB" is S = 0.5. LS and HS
        // name the corner: the centre is 10^(|G|/(80·S)) above (LS) or below (HS) it, S from the Q as
        // 1/((1/Q² − 2)/(A + 1/A) + 1). LSC and HSC name the centre itself, with a slope or with a Q.
        let a5 = 10f64.powf(5.0 / 40.0);
        let s5 = 1.0 / ((1.0 / (0.9 * 0.9) - 2.0) / (a5 + 1.0 / a5) + 1.0);
        let apo = [
            (Kind::Peak, 5.0, 1000.0, Width::Q(1.41)),
            (Kind::Peak, -4.0, 3000.0, Width::Octaves(1.5)),
            (Kind::LowShelf, 6.0, 400.0, Width::Q(0.7)),
            (Kind::HighShelf, -3.0, 5000.0, Width::Slope(0.75)),
            (
                Kind::LowShelf,
                5.0,
                300.0 * 10f64.powf(5.0 / (80.0 * s5)),
                Width::Q(0.9),
            ),
            (
                Kind::HighShelf,
                4.0,
                8000.0 / 10f64.powf(4.0 / 80.0),
                Width::Slope(1.0),
            ),
            (Kind::LowShelf, 4.0, 320.0, Width::Slope(0.5)),
            (Kind::HighShelf, -2.0, 7000.0, Width::Q(0.8)),
        ];
        assert_eq!(read.bands.len(), apo.len());
        for (band, &(kind, db, hz, width)) in read.bands.iter().zip(&apo) {
            assert_eq!((band.kind, band.db, band.width), (kind, db, width));
            assert!((band.hz - hz).abs() < 1e-9 * hz, "{band:?} against {hz}");
            for rate in [44_100.0, 192_000.0] {
                let grid = (0..=120).map(|k| 20.0 * 2f64.powf(f64::from(k) / 12.0));
                for at in grid.chain([hz]) {
                    let ours = band.response_db(at, rate);
                    let theirs = apo_db(kind, db, hz, width, rate, at);
                    assert!(
                        (ours - theirs).abs() < 1e-9,
                        "{band:?} at {at} Hz in {rate} Hz: {ours} against {theirs}"
                    );
                }
            }
        }
        // A peak reads its gain at its own frequency and nothing at 0 Hz; a shelf reaches its whole gain at 0 Hz
        // (low) or at half the rate (high): the cookbook's H(1) and H(−1) are exactly A².
        let peak = read.bands[0];
        assert!((peak.response_db(1000.0, 44_100.0) - 5.0).abs() < 1e-9);
        assert!(peak.response_db(0.0, 44_100.0).abs() < 1e-9);
        assert!((read.bands[2].response_db(0.0, 44_100.0) - 6.0).abs() < 1e-9);
        assert!((read.bands[3].response_db(22_050.0, 44_100.0) + 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_file_is_read_by_equalizer_apo_s_rules() {
        // Shaped like an AutoEq file, with made-up numbers, its filters not in frequency order.
        let autoeq = "Preamp: -6.2 dB\n\
            Filter 1: ON LSC Fc 105 Hz Gain 5.5 dB Q 0.70\n\
            Filter 2: ON PK Fc 2400 Hz Gain -3.1 dB Q 1.20\n\
            Filter 3: ON PK Fc 160 Hz Gain -2.4 dB Q 0.55\n\
            Filter 4: ON HSC Fc 10000 Hz Gain -4.0 dB Q 0.70\n\
            Filter 5: ON PK Fc 5800 Hz Gain 4.2 dB Q 3.10\n\
            Filter 6: ON PK Fc 950 Hz Gain 1.3 dB Q 1.90\n\
            Filter 7: ON PK Fc 3500 Hz Gain -2.0 dB Q 4.00\n\
            Filter 8: ON PK Fc 60 Hz Gain -0.8 dB Q 2.20\n\
            Filter 9: ON PK Fc 7600 Hz Gain 2.5 dB Q 5.50\n\
            Filter 10: ON PK Fc 13000 Hz Gain -1.7 dB Q 1.10\n";
        let want = [
            (Kind::LowShelf, 105.0, 0.7, 5.5),
            (Kind::Peak, 2400.0, 1.2, -3.1),
            (Kind::Peak, 160.0, 0.55, -2.4),
            (Kind::HighShelf, 10_000.0, 0.7, -4.0),
            (Kind::Peak, 5800.0, 3.1, 4.2),
            (Kind::Peak, 950.0, 1.9, 1.3),
            (Kind::Peak, 3500.0, 4.0, -2.0),
            (Kind::Peak, 60.0, 2.2, -0.8),
            (Kind::Peak, 7600.0, 5.5, 2.5),
            (Kind::Peak, 13_000.0, 1.1, -1.7),
        ];
        for text in [autoeq.to_string(), autoeq.replace('\n', "\r\n")] {
            let c = read_apo(text.as_bytes(), "Test Phones ParametricEQ.txt").unwrap();
            assert_eq!(
                (c.name.as_str(), c.file.as_str(), c.source.as_str()),
                ("Test Phones", "Test Phones ParametricEQ.txt", text.as_str())
            );
            assert_eq!((c.preamp_db, c.switched_off, c.passed_over), (-6.2, 0, 0));
            let got: Vec<_> = c
                .bands
                .iter()
                .map(|b| (b.kind, b.hz, b.width, b.db))
                .collect();
            let want: Vec<_> = want
                .iter()
                .map(|&(kind, hz, q, db)| (kind, hz, Width::Q(q), db))
                .collect();
            assert_eq!(got, want);
            assert_eq!(
                summary(&c),
                "Read 10 filters and a preamp of −6.2 dB from Test Phones ParametricEQ.txt."
            );
        }

        // Room EQ Wizard's header, notes and comments are passed over and counted (the empty line too), as are
        // "None" and keys APO does not know; OFF is counted apart; the Preamp lines add up (−3 − 2.5).
        let rew = "Dated: Nov 16, 2026 10:00:00\n\
            Equaliser: Generic\n\
            Notes: made up for this test\n\
            # a comment: with a colon\n\
            a line without a colon\n\
            \n\
            Preamp: -3 dB\n\
            Preamp: -2,5 dB\n\
            Filter 1: ON PK Fc 1.000 Hz Gain -3,5 dB Q 1\n\
            Filter 2: OFF PK Fc 500 Hz Gain 2 dB Q 1\n\
            Filter 3: ON None\n\
            Filter 4: ON LSC 12 dB Fc 200 Hz Gain 3 dB\n\
            Filter 5: ON LS Fc 100 Hz Gain 6 dB Q 1\n\
            Filter 6: ON LS Fc 80 Hz Gain 2 dB\n\
            Something: else\n";
        let c = read_apo(rew.as_bytes(), "Room Test.txt").unwrap();
        assert_eq!(c.name, "Room Test");
        assert_eq!((c.preamp_db, c.switched_off, c.passed_over), (-5.5, 1, 8));
        assert_eq!(c.bands.len(), 4);
        // "Fc 1.000 Hz" is 1000 Hz by APO's thousands rule; "Gain -3,5 dB" is −3.5.
        assert_eq!(c.bands[0], pk(1000.0, -3.5, 1.0));
        // "LSC 12 dB" is a slope of S = 12/12 = 1 at the frequency given.
        assert_eq!(
            c.bands[1],
            Band {
                kind: Kind::LowShelf,
                hz: 200.0,
                width: Width::Slope(1.0),
                db: 3.0
            }
        );
        // LS with Q 1 at +6 dB: A = 10^(6/40) = 1.41254, A + 1/A = 2.12048, S = 1/((1 − 2)/2.12048 + 1) = 1.89247,
        // so the centre is 100 × 10^(6/(80 × 1.89247)) = 100 × 10^0.039631 = 109.555 Hz.
        let shifted = c.bands[2];
        let a6 = 10f64.powf(6.0 / 40.0);
        let s = 1.0 / ((1.0 - 2.0) / (a6 + 1.0 / a6) + 1.0);
        assert!((shifted.hz - 100.0 * 10f64.powf(6.0 / (80.0 * s))).abs() < 1e-9);
        assert!((shifted.hz - 109.555).abs() < 0.01, "{}", shifted.hz);
        assert_eq!(
            (shifted.kind, shifted.width, shifted.db),
            (Kind::LowShelf, Width::Q(1.0), 6.0)
        );
        // A bare LS is APO's slope 0.9, at the frequency given.
        assert_eq!(
            c.bands[3],
            Band {
                kind: Kind::LowShelf,
                hz: 80.0,
                width: Width::Slope(0.9),
                db: 2.0
            }
        );
        assert_eq!(
            summary(&c),
            "Read 4 filters and a preamp of −5.5 dB from Room Test.txt."
        );
        let one = read_apo(b"Filter 1: ON PK Fc 1000 Hz Gain -2 dB Q 1\n", "One.txt").unwrap();
        assert_eq!(summary(&one), "Read 1 filter from One.txt.");
        // By the same rule "105.000" is 105 kHz, which no music holds.
        assert_eq!(
            refusal(read_apo(
                b"Filter 1: ON PK Fc 105.000 Hz Gain -3 dB Q 1\n",
                "x.txt"
            )),
            "Line 1: 105 kHz is above what music holds (Stash takes 10 Hz to 24 kHz)."
        );

        // UTF-8 with a mark, UTF-16 both ways round, and the Windows code page.
        let plain = "Preamp: -2 dB\nFilter 1: ON PK Fc 1000 Hz Gain -2 dB Q 1\n";
        let mut marked = b"\xEF\xBB\xBF".to_vec();
        marked.extend_from_slice(plain.as_bytes());
        let (mut le, mut be) = (vec![0xFF, 0xFE], vec![0xFE, 0xFF]);
        for unit in plain.encode_utf16() {
            le.extend(unit.to_le_bytes());
            be.extend(unit.to_be_bytes());
        }
        for bytes in [marked, le, be] {
            let c = read_apo(&bytes, "Test Phones.txt").unwrap();
            assert_eq!(c.source, plain);
            assert_eq!(
                (c.preamp_db, c.bands.clone()),
                (-2.0, vec![pk(1000.0, -2.0, 1.0)])
            );
        }
        // In the Windows code page "ö" is 0xF6 and "–" is 0x96; neither is UTF-8 there.
        let ansi =
            b"Notes: Kopfh\xF6rer \x96 erfunden\nFilter 1: ON PK Fc 1000 Hz Gain -2 dB Q 1\n";
        let c = read_apo(ansi, "Alt.txt").unwrap();
        assert!(
            c.source.starts_with("Notes: Kopfhörer – erfunden\n"),
            "{}",
            c.source
        );
        assert_eq!((c.bands.len(), c.passed_over), (1, 1));

        // The name.
        assert_eq!(name_of("Test Phones ParametricEq.txt"), "Test Phones");
        assert_eq!(name_of("Test Phones Parametric EQ.TXT"), "Test Phones");
        assert_eq!(name_of("Test PhonesParametricEQ.txt"), "Test Phones");
        assert_eq!(name_of("Desk Speakers.txt"), "Desk Speakers");
        assert_eq!(name_of(" ParametricEQ.txt"), "Correction");
        assert_eq!(name_of(&format!("{}.txt", "x".repeat(80))), "x".repeat(60));
    }

    #[test]
    fn every_refusal_names_its_line_in_the_listener_s_words() {
        let read = |text: &str| refusal(read_apo(text.as_bytes(), "Test Phones.txt"));
        let pk_line = "Filter 1: ON PK Fc 1000 Hz Gain -3 dB Q 1\n";
        let reads = " Stash's equalizer reads peaking (PK) and shelf (LS, HS, LSC, HSC) filters.";
        assert_eq!(
            read("Preamp: -3 dB\nFilter 1: ON HP Fc 30 Hz\n"),
            format!("Line 2 has a high-pass filter (HP).{reads}")
        );
        for (kind, what) in [
            ("LP", "a low-pass filter"),
            ("LPQ", "a low-pass filter"),
            ("HPQ", "a high-pass filter"),
            ("BP", "a band-pass filter"),
            ("NO", "a notch filter"),
            ("AP", "an all-pass filter"),
            ("IIR", "a filter of its own coefficients"),
        ] {
            assert_eq!(
                read(&format!("{pk_line}Filter 2: ON {kind} Fc 100 Hz Q 1\n")),
                format!("Line 2 has {what} ({kind}).{reads}")
            );
        }
        assert_eq!(
            read(&format!("{pk_line}GraphicEQ: 20 -3; 40 -2\n")),
            "This file is a graphic EQ (GraphicEQ). Stash reads the parametric kind: on autoeq.app, download it for Equalizer APO as ParametricEQ."
        );
        assert_eq!(
            read(&format!("Preamp: -3 dB\n{pk_line}Channel: L\n")),
            "Line 3 picks channels (Channel: L). Stash puts one correction on both sides, so the file was not brought in."
        );
        // "Channel: all" is every channel, as with no Channel line.
        assert!(read_apo(format!("Channel: all\n{pk_line}").as_bytes(), "x.txt").is_ok());
        assert_eq!(
            read("Device: Speakers\n"),
            "Line 1 picks a device (Device: Speakers). Stash keeps a correction for each output itself, so the file was not brought in."
        );
        assert_eq!(
            read(&format!("{pk_line}Include: other.txt\n")),
            "Line 2 brings in another file (Include: other.txt). Stash reads only the preamp and the filters, so the file was not brought in."
        );
        for key in [
            "Convolution",
            "Delay",
            "Copy",
            "Eval",
            "If",
            "ElseIf",
            "Else",
            "EndIf",
            "Stage",
            "LoudnessCorrection",
            "VSTPlugin",
        ] {
            let words = read(&format!("{key}: x\n{pk_line}"));
            assert!(
                words.starts_with("Line 1 ")
                    && words.contains(&format!(" ({key}: x). "))
                    && words.ends_with(", so the file was not brought in."),
                "{words}"
            );
        }
        // A value missing, counted from line 1.
        assert_eq!(
            read("Filter 1: ON PK Fc 1000 Hz Q 1\n"),
            "Line 1: no gain (Gain … dB)."
        );
        assert_eq!(
            read("Preamp: -1 dB\n\n# notes\nFilter 1: ON PK Gain -3 dB Q 1\n"),
            "Line 4: no frequency (Fc … Hz)."
        );
        assert_eq!(
            read("Filter 1: ON PK Fc 1000 Hz Gain -3 dB\n"),
            "Line 1: no Q, slope or bandwidth for this peak."
        );
        // Out of range.
        assert_eq!(
            read(&format!(
                "Preamp: -1 dB\n{pk_line}{pk_line}{pk_line}Filter 5: ON PK Fc 25000 Hz Gain -3 dB Q 1\n"
            )),
            "Line 5: 25 kHz is above what music holds (Stash takes 10 Hz to 24 kHz)."
        );
        assert_eq!(
            read("Filter 1: ON PK Fc 5 Hz Gain -3 dB Q 1\n"),
            "Line 1: 5 Hz is below what music holds (Stash takes 10 Hz to 24 kHz)."
        );
        assert_eq!(
            read("Filter 1: ON PK Fc 1000 Hz Gain -35 dB Q 1\n"),
            "Line 1: a gain of −35 dB is beyond what Stash takes (Stash takes −30 dB to +30 dB)."
        );
        assert_eq!(
            read("Filter 1: ON PK Fc 1000 Hz Gain -3 dB Q 40\n"),
            "Line 1: a Q of 40 is outside what Stash takes (Stash takes Q 0.05 to 30)."
        );
        assert_eq!(
            read("Filter 1: ON LSC 30 dB Fc 100 Hz Gain 3 dB\n"),
            "Line 1: a slope of 30 dB is outside what Stash takes (Stash takes 0.6 dB to 24 dB)."
        );
        // S = 24/12 = 2 at +30 dB: A + 1/A = 10^0.75 + 10^−0.75 = 5.80, and 5.80 × (1/2 − 1) + 2 < 0, so the
        // cookbook's square root has no value there.
        assert_eq!(
            read("Filter 1: ON LSC 24 dB Fc 100 Hz Gain 30 dB\n"),
            "Line 1: a slope of 24 dB is too steep for a gain of 30 dB."
        );
        // Too many filters, too much boost (a +28 dB peak is exactly 28 dB at its own frequency), nothing to play.
        let many: String = (1..=34)
            .map(|i| format!("Filter {i}: ON PK Fc {} Hz Gain -1 dB Q 1\n", 100 * i))
            .collect();
        assert_eq!(
            read(&many),
            "This file has 34 filters; Stash takes up to 31."
        );
        assert_eq!(
            read("Filter 1: ON PK Fc 1000 Hz Gain 28 dB Q 1\n"),
            "This file boosts up to 28 dB; Stash takes up to 24."
        );
        let nothing = "This file has no filters Stash can use (Preamp and Filter lines, as Equalizer APO writes them).";
        assert_eq!(read("Preamp: -6 dB\n"), nothing);
        assert_eq!(
            read("Filter 1: OFF PK Fc 1000 Hz Gain -3 dB Q 1\n"),
            nothing
        );
        assert_eq!(read(""), nothing);
        // At most 64 KiB and 2,000 lines.
        let too_big = "That file is too big to be an equalizer file";
        let mut big = format!("{pk_line}#").into_bytes();
        big.resize(FILE_MOST as usize, b'x');
        assert!(read_apo(&big, "x.txt").is_ok());
        big.push(b'x');
        assert_eq!(refusal(read_apo(&big, "x.txt")), too_big);
        let lines = format!("{pk_line}{}", "#\n".repeat(1999));
        assert!(read_apo(lines.as_bytes(), "x.txt").is_ok());
        assert_eq!(read(&format!("{lines}#\n")), too_big);
    }

    #[test]
    fn flat_means_nothing_and_only_a_file_s_own_preamp_lowers_the_sound() {
        let six = made_up(vec![pk(1000.0, 6.0, 1.41)], 0.0);
        let off = Eq {
            correction: Some(six.clone()),
            bass: 4.0,
            ..Eq::default()
        };
        assert!(off.is_flat());
        assert_eq!((off.preamp_db(), off.describe(&[])), (0.0, None));
        assert_eq!(Chain::plan(&off, Some(44_100)), None);
        assert!(on(None, 0.0, 0.0).is_flat());
        // Boosts are heard as set, never made quieter to leave room: +6 at 1 kHz, More bass, every band +6, the most a
        // curve can ask all play at a preamp of 1, at every rate.
        let one = on(Some(six.clone()), 0.0, 0.0);
        let mut boosts = vec![one.clone(), on(None, 4.0, 0.0), bands([6.0; 10])];
        boosts.push(Eq {
            bass: 6.0,
            treble: 6.0,
            ..bands([12.0; 10])
        });
        for eq in &boosts {
            assert_eq!(eq.preamp_db(), 0.0, "{eq:?}");
            for rate in [
                None,
                Some(22_050),
                Some(44_100),
                Some(48_000),
                Some(192_000),
            ] {
                assert_eq!(
                    Chain::plan(eq, rate).unwrap().gain,
                    1.0,
                    "{eq:?} at {rate:?}"
                );
            }
        }
        // Cuts the same.
        let cuts = made_up(vec![pk(1000.0, -6.0, 1.41), pk(3000.0, -2.0, 2.0)], 0.0);
        assert_eq!(on(Some(cuts), -4.0, -3.0).preamp_db(), 0.0);
        // A file's own preamp is the file's: −10 is played as −10, whatever its filters.
        let preamp = on(Some(made_up(vec![pk(1000.0, 6.2, 1.41)], -10.0)), 0.0, 0.0);
        assert_eq!(preamp.preamp_db(), -10.0);
        assert_eq!(
            Chain::plan(&preamp, Some(44_100)).unwrap().gain,
            10f64.powf(-10.0 / 20.0)
        );
        // A positive preamp is not applied.
        let louder = on(Some(made_up(vec![pk(1000.0, 6.0, 1.41)], 3.0)), 0.0, 0.0);
        assert_eq!(louder.preamp_db(), 0.0);
        // The file's highest boost is still worked out (a file that boosts more than Stash takes is refused): +6
        // peaks at 6 (a peak's dB at its own frequency is its gain exactly), and two alike add to 12.
        assert!((peak_of(&six.bands) - 6.0).abs() < 0.01);
        let two = [pk(1000.0, 6.0, 1.41), pk(1000.0, 6.0, 1.41)];
        assert!((peak_of(&two) - 12.0).abs() < 0.01);
        // In words.
        assert_eq!(one.describe(&[]).as_deref(), Some("Test Phones"));
        let more = on(Some(six), 4.0, 0.0);
        assert_eq!(more.describe(&[]).as_deref(), Some("bass +4, Test Phones"));
        let tones = on(None, -4.0, 3.0);
        assert_eq!(tones.describe(&[]).as_deref(), Some("bass −4, treble +3"));
    }

    #[test]
    fn a_plan_names_its_filters_in_file_order_and_leaves_out_what_a_rate_cannot_hold() {
        let c = made_up(
            vec![
                pk(3000.0, -3.0, 1.0),
                pk(100.0, 2.0, 1.0),
                pk(16_000.0, -2.0, 1.0),
                pk(20_000.0, -1.0, 1.0),
            ],
            -4.0,
        );
        let eq = on(Some(c.clone()), 4.0, 0.0);
        let ids = |rate| -> Vec<String> {
            let chain = Chain::plan(&eq, rate).unwrap();
            chain.slots.iter().map(|s| s.id.clone()).collect()
        };
        let graphic: Vec<String> = (0..10).map(|j| format!("g{j}")).collect();
        let all: Vec<String> = [
            graphic.clone(),
            ["bass", "treble", "c0", "c1", "c2", "c3"]
                .map(String::from)
                .to_vec(),
        ]
        .concat();
        assert_eq!(ids(None), all);
        // 0.49 × 44.1 kHz is 21,609 Hz, so 20 kHz is kept; 0.49 × 32 kHz is 15,680 Hz, so 16 kHz (and 20) are not.
        assert_eq!(ids(Some(44_100)), all);
        let low: Vec<String> = [
            graphic[..9].to_vec(),
            ["bass", "treble", "c0", "c1"].map(String::from).to_vec(),
        ]
        .concat();
        assert_eq!(
            ids(Some(32_000)),
            low,
            "16 kHz is not held at 32 kHz either"
        );
        let chain = Chain::plan(&eq, None).unwrap();
        assert_eq!(chain.slots[13].band, c.bands[1]);
        assert_eq!(
            (chain.slots[10].band.db, chain.slots[11].band.db),
            (V1_TONE_DB.0, 0.0)
        );
        // The file's preamp of −4 is played; nothing else lowers the sound.
        assert_eq!(eq.preamp_db(), -4.0);
        assert_eq!(chain.gain, 10f64.powf(-4.0 / 20.0));
        // The shape is the filters, whatever their gains and the preamp.
        let other = Correction {
            preamp_db: -9.0,
            bands: c.bands.iter().map(|b| Band { db: -b.db, ..*b }).collect(),
            ..c.clone()
        };
        let other = Chain::plan(&on(Some(other), -4.0, 3.0), None).unwrap();
        assert!(chain.same_shape(&other) && chain.same_shape(&chain.flat()));
        let mut moved = c.clone();
        moved.bands[0].hz = 3100.0;
        let moved = Chain::plan(&on(Some(moved), 4.0, 0.0), None).unwrap();
        assert!(!chain.same_shape(&moved));
        // Flat: the same filters at 0 dB, the preamp at 1.
        let flat = chain.flat();
        assert!(flat.gain == 1.0 && flat.slots.iter().all(|s| s.band.db == 0.0));
    }

    /// No number written with an exponent: no digit followed by "e" or "E" and then a digit or a sign.
    fn no_exponent(text: &str) -> bool {
        text.as_bytes().windows(3).all(|w| {
            !(w[0].is_ascii_digit()
                && (w[1] == b'e' || w[1] == b'E')
                && (w[2].is_ascii_digit() || w[2] == b'-' || w[2] == b'+'))
        })
    }

    #[test]
    fn the_strings_mpv_reads_are_exact() {
        // More bass alone: a +4 dB shelf, heard as set, so the preamp is 1. The ten bands are there at 0 dB, which
        // passes the music through exactly. The graph after "%942%" is 942 bytes: the preamp 19 + 123 (the glide with
        // an 11-character gain) + 29, the bands 604, the shelves 61 and 65, aformat 28, and 13 commas. The limiter's
        // entry comes last.
        let more_bass = Chain::plan(&on(None, 4.0, 0.0), Some(44_100)).unwrap();
        assert_eq!(more_bass.gain, 1.0);
        assert_eq!(
            more_bass.af(),
            "@frames:lavfi=%54%asetnsamples=n=256:p=0,aformat@framed=sample_fmts=fltp,@eq:lavfi=%942%volume@pre=volume='if(isnan(volume)+lte(abs(1.000000000-volume),1024/sample_rate),1.000000000,volume+1024/sample_rate*sgn(1.000000000-volume))':eval=frame:precision=double,equalizer@g0=f=31.250:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g1=f=62.500:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g2=f=125.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g3=f=250.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g4=f=500.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g5=f=1000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g6=f=2000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g7=f=4000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g8=f=8000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g9=f=16000.000:t=q:w=1.414213562:g=0.000000000:r=f64,lowshelf@bass=f=105.000:t=q:w=0.710000000:g=4.000000000:r=f64,highshelf@treble=f=6000.000:t=q:w=0.710000000:g=0.000000000:r=f64,aformat@out=sample_fmts=fltp,@limit:lavfi=%131%alimiter@ceiling=level_in=1:level_out=1:limit=0.966051:attack=5:release=80:asc=0:level=0:latency=1,aformat@limited=sample_fmts=fltp"
        );
        // A cut alone: the preamp is 1 too. Its graph is 1005 bytes (the peak's 62 and one more comma).
        let cut = made_up(vec![pk(1000.0, -3.0, 1.41)], 0.0);
        let cut = Chain::plan(&on(Some(cut), 0.0, 0.0), Some(44_100)).unwrap();
        assert_eq!(cut.gain, 1.0);
        assert_eq!(
            cut.af(),
            "@frames:lavfi=%54%asetnsamples=n=256:p=0,aformat@framed=sample_fmts=fltp,@eq:lavfi=%1005%volume@pre=volume='if(isnan(volume)+lte(abs(1.000000000-volume),1024/sample_rate),1.000000000,volume+1024/sample_rate*sgn(1.000000000-volume))':eval=frame:precision=double,equalizer@g0=f=31.250:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g1=f=62.500:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g2=f=125.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g3=f=250.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g4=f=500.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g5=f=1000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g6=f=2000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g7=f=4000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g8=f=8000.000:t=q:w=1.414213562:g=0.000000000:r=f64,equalizer@g9=f=16000.000:t=q:w=1.414213562:g=0.000000000:r=f64,lowshelf@bass=f=105.000:t=q:w=0.710000000:g=0.000000000:r=f64,highshelf@treble=f=6000.000:t=q:w=0.710000000:g=0.000000000:r=f64,equalizer@c0=f=1000.000:t=q:w=1.410000000:g=-3.000000000:r=f64,aformat@out=sample_fmts=fltp,@limit:lavfi=%131%alimiter@ceiling=level_in=1:level_out=1:limit=0.966051:attack=5:release=80:asc=0:level=0:latency=1,aformat@limited=sample_fmts=fltp"
        );
        // Far ends of what a filter may be, and every width.
        let far = made_up(
            vec![
                Band::new(Kind::Peak, 10.0, Width::Octaves(0.05), 0.0001).unwrap(),
                Band::new(Kind::LowShelf, 23_999.9, Width::Slope(2.0), -20.0).unwrap(),
                Band::new(Kind::HighShelf, 12_345.678, Width::Q(30.0), 29.9999).unwrap(),
            ],
            -0.0001,
        );
        let far = Chain::plan(&on(Some(far), -4.0, 3.0), Some(192_000)).unwrap();
        for chain in [&more_bass, &cut, &far] {
            // %n% is the byte count of what follows it, in each entry.
            for entry in [FRAMES.to_string(), chain.entry(), LIMIT.to_string()] {
                let (_, rest) = entry.split_once(":lavfi=%").unwrap();
                let (n, graph) = rest.split_once('%').unwrap();
                assert_eq!(n.parse::<usize>().unwrap(), graph.len(), "{entry}");
            }
            let af = chain.af();
            assert!(
                no_exponent(&af) && !af.contains('[') && !af.contains(']'),
                "{af}"
            );
            assert!(af.starts_with(&format!("{FRAMES},")) && af.ends_with(&format!(",{LIMIT}")));
        }
        // What stays when the equalizer goes mid-song is the list's first and last entries, as they are written with
        // it, so the engine keeps both (it keeps an entry written the same way); the limiter's ceiling is the one in
        // its entry, and its commands go to it by name.
        assert_eq!(LINGER, format!("{FRAMES},{LIMIT}"));
        assert!(
            LIMIT.contains(&format!("{LIMITER}=")) && LIMIT.contains(&format!("limit={CEILING}:"))
        );
        assert!(LIMIT.starts_with(&format!("@{LIMIT_LABEL}:")));
        assert!((10f64.powf(CEILING_DBFS / 20.0) - CEILING.parse::<f64>().unwrap()).abs() < 1e-6);
        assert_eq!(
            ceiling(FULL_SCALE),
            Cmd {
                label: "limit",
                command: "limit",
                argument: "1".into(),
                target: "alimiter@ceiling".into()
            }
        );
        assert!(no_exponent(&glide(1e-12)) && glide(1e-12).contains("0.000000000-volume"));
        for zero in [-0.0, -1e-7, 1e-7] {
            assert_eq!(fixed(zero, 3), "0.000");
        }
        assert_eq!(fixed(-4.0, 3), "-4.000");
    }

    /// The highest point of a chain's curve through its preamp, in dB (0 for none: the music as it was made).
    fn loudest(slots: &[Slot], gain: f64) -> f64 {
        let bands: Vec<Band> = slots.iter().map(|s| s.band).collect();
        let peak = if bands.is_empty() {
            0.0
        } else {
            peak_of(&bands)
        };
        peak + 20.0 * gain.log10()
    }

    /// Plays `steps` from `from` on paper. After each command it checks that the curve as it stands, through the
    /// preamp in effect, rises no higher than the louder of the two ends (`check`: a steep shelf's bump between them
    /// is the limiter's); a glide's gain is in effect at the larger of its two ends until a wait as long as the glide.
    /// At the end it checks the chain is `to`.
    fn play_on_paper(from: Option<&Chain>, to: Option<&Chain>, steps: &[Step]) {
        play_on_paper_checked(from, to, steps, true);
    }

    fn play_on_paper_checked(
        from: Option<&Chain>,
        to: Option<&Chain>,
        steps: &[Step],
        check: bool,
    ) {
        let ends = |c: Option<&Chain>| c.map_or(0.0, |c| loudest(&c.slots, c.gain));
        let most = ends(from).max(ends(to));
        let mut slots: Vec<Slot> = from.map(|c| c.slots.clone()).unwrap_or_default();
        let mut gain = from.map_or(1.0, |c| c.gain);
        let mut gliding_from: Option<f64> = None;
        for step in steps {
            match step {
                Step::Write(af) if af == LINGER => {
                    (slots, gain, gliding_from) = (Vec::new(), 1.0, None)
                }
                Step::Write(af) => {
                    let flat = to
                        .expect("a write of filters writes the chain to come")
                        .flat();
                    assert_eq!(af, &flat.af());
                    (slots, gain, gliding_from) = (flat.slots, 1.0, None);
                }
                Step::Wait(seconds) => {
                    // The gain here is read back from the command's nine decimals, while the wait was worked out
                    // from the gain itself, so the glide on paper can be up to 1.25e-10 s longer than the wait.
                    if gliding_from
                        .is_some_and(|before| *seconds + 1e-9 >= glide_seconds(before, gain))
                    {
                        gliding_from = None;
                    }
                }
                Step::Send(cmds) => {
                    for cmd in cmds {
                        if cmd.target == "volume@pre" {
                            let g: f64 = cmd
                                .argument
                                .strip_prefix("if(isnan(volume)+lte(abs(")
                                .and_then(|rest| rest.split('-').next())
                                .unwrap()
                                .parse()
                                .unwrap();
                            assert_eq!((cmd.command, &cmd.argument), ("volume", &glide(g)));
                            gliding_from =
                                Some(gliding_from.map_or(gain, |before| before.max(gain)));
                            gain = g;
                        } else {
                            let id = cmd.target.split_once('@').unwrap().1;
                            let slot = slots.iter_mut().find(|s| s.id == id).unwrap();
                            assert_eq!((cmd.command, &cmd.target), ("g", &slot.target()));
                            slot.band.db = cmd.argument.parse().unwrap();
                        }
                        assert_eq!(cmd.label, LABEL, "{cmd:?}");
                        let in_effect = gliding_from.map_or(gain, |before| before.max(gain));
                        let now = loudest(&slots, in_effect);
                        assert!(
                            !check || now <= most + 1e-6,
                            "after {cmd:?}: {now} dB, louder than both ends ({most} dB)"
                        );
                    }
                }
            }
        }
        let dbs = |slots: &[Slot]| -> Vec<(String, String)> {
            slots
                .iter()
                .map(|s| (s.id.clone(), fixed(s.band.db, DECIMALS)))
                .collect()
        };
        match to {
            None => assert!(slots.is_empty()),
            Some(to) => {
                assert_eq!(fixed(gain, 9), fixed(to.gain, 9));
                assert_eq!(dbs(&slots), dbs(&to.slots));
            }
        }
    }

    #[test]
    fn changes_glide_in_and_out_in_order() {
        let plan = |eq: &Eq| Chain::plan(eq, Some(44_100)).unwrap();
        let check = |from: Option<&Chain>, to: Option<&Chain>| {
            let steps = transition(from, to);
            play_on_paper(from, to, &steps);
            steps
        };
        let pre = |chain: &Chain| Cmd {
            label: LABEL,
            command: "volume",
            argument: glide(chain.gain),
            target: "volume@pre".into(),
        };
        let g = |target: &str, db: &str| Cmd {
            label: LABEL,
            command: "g",
            argument: db.into(),
            target: target.into(),
        };
        // Boosts alone: no preamp to move, so on is the list written at flat and the filters sent (the falling one
        // first; Bass and Treble stay at 0 dB and are not sent), and off is the filters back to 0 dB, a wait of 0,
        // and the list without the equalizer.
        let boosts = made_up(vec![pk(100.0, 6.0, 1.0), pk(3000.0, -3.0, 2.0)], 0.0);
        let loud = plan(&on(Some(boosts), 0.0, 0.0));
        assert_eq!(loud.gain, 1.0);
        assert_eq!(
            check(None, Some(&loud)),
            [
                Step::Write(loud.flat().af()),
                Step::Send(vec![
                    g("equalizer@c1", "-3.000000000"),
                    g("equalizer@c0", "6.000000000")
                ]),
            ]
        );
        assert_eq!(
            check(Some(&loud), None),
            [
                Step::Send(vec![
                    g("equalizer@c0", "0.000000000"),
                    g("equalizer@c1", "0.000000000")
                ]),
                Step::Wait(0.0),
                Step::Write(LINGER.to_string()),
            ]
        );
        // A file with its own preamp of −4 dB.
        let c = made_up(vec![pk(100.0, 6.0, 1.0), pk(3000.0, -3.0, 2.0)], -4.0);
        let b = plan(&on(Some(c.clone()), 0.0, 0.0));
        assert!(b.gain < 1.0);

        // On: written at flat, then the preamp falls and is waited for, then the filters move, the falling one
        // first.
        assert_eq!(
            check(None, Some(&b)),
            [
                Step::Write(b.flat().af()),
                Step::Send(vec![pre(&b)]),
                Step::Wait((1.0 - b.gain).abs() / 4.0),
                Step::Send(vec![
                    g("equalizer@c1", "-3.000000000"),
                    g("equalizer@c0", "6.000000000")
                ]),
            ]
        );
        // Off: the filters go to 0 dB, falling first; the preamp rises after a wait; once that glide is heard the
        // entry goes, and the frames and the limiter stay.
        assert_eq!(
            check(Some(&b), None),
            [
                Step::Send(vec![
                    g("equalizer@c0", "0.000000000"),
                    g("equalizer@c1", "0.000000000")
                ]),
                Step::Wait(0.0),
                Step::Send(vec![pre(&b.flat())]),
                Step::Wait((1.0 - b.gain).abs() / 4.0),
                Step::Write(LINGER.to_string()),
            ]
        );
        // More bass is louder near 100 Hz and nothing else: the preamp stays, and only Bass is sent; and back.
        let more = plan(&on(Some(c.clone()), 4.0, 0.0));
        assert_eq!(more.gain, b.gain);
        assert_eq!(
            check(Some(&b), Some(&more)),
            [Step::Send(vec![g("lowshelf@bass", "4.000000000")])]
        );
        assert_eq!(
            check(Some(&more), Some(&b)),
            [Step::Send(vec![g("lowshelf@bass", "0.000000000")])]
        );
        // Held to compare (the preamp moves while the filters go flat): a preamp that falls goes first and is waited
        // for; one that rises goes last, after a wait.
        let held = Chain::compare(&on(Some(c.clone()), 4.0, 0.0), Some(44_100)).unwrap();
        assert!(held.gain > more.gain);
        let steps = check(Some(&more), Some(&held));
        assert!(
            matches!(&steps[..], [Step::Send(_), Step::Wait(w), Step::Send(p)] if *w == 0.0 && p[0] == pre(&held))
        );
        let steps = check(Some(&held), Some(&more));
        assert!(
            matches!(&steps[..], [Step::Send(p), Step::Wait(_), Step::Send(_)] if p[0] == pre(&more))
        );
        // In one send, the gains that fall go before those that rise.
        let up = plan(&on(Some(c.clone()), 4.0, -3.0));
        let down = plan(&on(Some(c.clone()), -4.0, 3.0));
        let filters: Vec<Vec<Cmd>> = check(Some(&up), Some(&down))
            .into_iter()
            .filter_map(|step| match step {
                Step::Send(cmds) if cmds[0].target != "volume@pre" => Some(cmds),
                _ => None,
            })
            .collect();
        assert_eq!(
            filters,
            [vec![
                g("lowshelf@bass", "-4.000000000"),
                g("highshelf@treble", "3.000000000")
            ]]
        );
        // Another correction goes through flat: down to flat and a wait, as for off, then the new one written at
        // flat, then up to it, as for on.
        let other = plan(&on(
            Some(made_up(vec![pk(250.0, 5.0, 1.4)], -2.0)),
            4.0,
            0.0,
        ));
        assert!(!more.same_shape(&other));
        let steps = check(Some(&more), Some(&other));
        let write = steps
            .iter()
            .position(|s| *s == Step::Write(other.flat().af()))
            .unwrap();
        let off = transition(Some(&more), None);
        assert!(matches!(steps[write - 1], Step::Wait(_)));
        assert_eq!(steps[..write], off[..off.len() - 1]);
        assert_eq!(steps[write + 1..], transition(None, Some(&other))[1..]);
        // Nothing to change sends nothing.
        assert!(check(Some(&more), Some(&more)).is_empty());
        assert!(check(None, None).is_empty());
    }

    #[test]
    fn the_glide_and_the_book_are_kept_as_written() {
        assert_eq!(
            glide(0.5),
            "if(isnan(volume)+lte(abs(0.500000000-volume),1024/sample_rate),0.500000000,volume+1024/sample_rate*sgn(0.500000000-volume))"
        );

        let text = "Preamp: -4 dB\nFilter 1: ON PK Fc 1000 Hz Gain 3 dB Q 1\n";
        let correction = read_apo(text.as_bytes(), "Test Phones ParametricEQ.txt").unwrap();
        let phones = Eq {
            on: true,
            bands: [1.0, 1.5, 0.0, 0.0, -0.5, 0.0, 0.0, 2.0, 0.0, -12.0],
            bass: 4.0,
            treble: 0.0,
            look: None,
            correction: Some(correction),
        };
        let mut book = Book {
            last: Some("wasapi/{a}".into()),
            ..Book::default()
        };
        book.put("wasapi/{a}", "Headphones (Test)", phones.clone());
        book.put(
            "auto",
            "Autoselect device",
            Eq {
                treble: -3.0,
                ..Eq::default()
            },
        );
        let json = book.to_json();
        assert_eq!(Book::from_json(&json), book);
        let kept: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            (&kept["v"], &kept["last"]),
            (&serde_json::json!(2), &serde_json::json!("wasapi/{a}"))
        );
        assert_eq!(
            kept["outputs"]["wasapi/{a}"],
            serde_json::json!({
                "description": "Headphones (Test)", "on": true,
                "bands": [1.0, 1.5, 0.0, 0.0, -0.5, 0.0, 0.0, 2.0, 0.0, -12.0], "bass": 4.0, "treble": 0.0, "look": null,
                "correction": {"name": "Test Phones", "file": "Test Phones ParametricEQ.txt", "source": text}
            })
        );
        assert_eq!(kept["outputs"]["auto"]["treble"], -3.0);
        assert_eq!(kept["looks"], serde_json::json!([]));
        assert!(kept["outputs"]["auto"]["correction"].is_null());
        assert!(!json.contains("trouble"));

        // An output with nothing kept is off; keeping nothing for one removes it.
        assert_eq!(book.get("wasapi/{gone}"), Eq::default());
        assert_eq!(book.get("wasapi/{a}"), phones);
        book.put("auto", "Autoselect device", Eq::default());
        assert!(!book.outputs.contains_key("auto"));

        // Garbage is an empty book.
        for garbage in [
            "",
            "not json",
            "[1,2]",
            r#"{"v":1,"last":null,"outputs":5}"#,
        ] {
            let empty = Book::from_json(garbage);
            assert!(
                empty.outputs.is_empty() && empty.last.is_none() && empty.v == BOOK_VERSION,
                "{garbage}"
            );
        }

        // A kept correction whose text no longer reads: that output is off, its tone choices stay, and it says why.
        let old = r#"{"v":1,"last":null,"outputs":{"wasapi/{b}":{"description":"Speakers (Test)","on":true,"bass":"more","treble":"as-is","correction":{"name":"Old Phones","file":"Old Phones.txt","source":"Filter 1: ON HP Fc 30 Hz\n"}}}}"#;
        let read = Book::from_json(old);
        let kept = &read.outputs["wasapi/{b}"];
        assert_eq!(
            kept.eq,
            Eq {
                bass: 4.0,
                look: Some("flat".into()),
                ..Eq::default()
            }
        );
        assert_eq!(kept.description, "Speakers (Test)");
        assert_eq!(
            kept.trouble.as_deref(),
            Some(
                "Your correction “Old Phones” could not be read again: Line 1 has a high-pass filter (HP). Stash's equalizer reads peaking (PK) and shelf (LS, HS, LSC, HSC) filters."
            )
        );

        // A file at the size limit in the Windows code page takes more bytes as kept ("€" is one byte there and three
        // in UTF-8); it is read again all the same.
        let mut ansi = b"Filter 1: ON PK Fc 1000 Hz Gain -2 dB Q 1\n#".to_vec();
        ansi.resize(FILE_MOST as usize, 0x80);
        let euros = Eq {
            on: true,
            correction: Some(read_apo(&ansi, "Euro Phones.txt").unwrap()),
            ..Eq::default()
        };
        assert!(euros.correction.as_ref().unwrap().source.len() > FILE_MOST as usize);
        book.put("wasapi/{c}", "Headphones (Test)", euros.clone());
        let again = Book::from_json(&book.to_json());
        assert_eq!(again.outputs["wasapi/{c}"].trouble, None);
        assert_eq!(again.get("wasapi/{c}"), euros);
    }

    #[test]
    fn the_opened_output_is_read_from_mpv_s_line() {
        assert_eq!(
            opened_output(
                "ao/wasapi",
                "Selecting device '{made-up-guid}' (Headphones (USB Audio))\n"
            ),
            Some((
                "wasapi/{made-up-guid}".to_string(),
                "Headphones (USB Audio)".to_string()
            ))
        );
        for (prefix, text) in [
            (
                "ao/wasapi",
                "Selecting device by id: '{0.0.0.00000000}.{made-up-id}'\n",
            ),
            ("ao/wasapi", "No device specified. Selecting default.\n"),
            ("ao/wasapi", "Selecting device '' (Speakers)\n"),
            ("ao/wasapi", "Selecting device '{x}'\n"),
            ("cplayer", "Selecting device '{x}' (Speakers)\n"),
        ] {
            assert_eq!(opened_output(prefix, text), None, "{text}");
        }
    }

    /// The highest point by brute force: every 1/2000 octave from 1 Hz to half the rate, and 0 Hz.
    fn brute_peak(bands: &[Band], rate: f64) -> f64 {
        let held: Vec<&Band> = bands.iter().filter(|b| holds(rate, b.hz)).collect();
        let at = |hz: f64| held.iter().map(|b| b.response_db(hz, rate)).sum::<f64>();
        let steps = (2000.0 * (rate / 2.0).log2()).floor() as i32;
        (0..=steps)
            .map(|k| at(2f64.powf(f64::from(k) / 2000.0)))
            .chain([at(0.0), at(rate / 2.0)])
            .fold(f64::NEG_INFINITY, f64::max)
    }

    #[test]
    fn the_peak_is_found_wherever_it_is() {
        let shelf = |kind, hz, width, db| Band::new(kind, hz, width, db).unwrap();
        // A high shelf keeps rising to half the rate, past what is heard: +12 dB at 19 kHz reaches 12 at 22.05 kHz.
        let high = [shelf(Kind::HighShelf, 19_000.0, Width::Q(0.71), 12.0)];
        let at_44 = peak_at(&high, 44_100.0);
        assert!((at_44 - 12.0).abs() < 0.01, "{at_44}");
        // So +30 dB at 20 kHz is refused: it boosts 30, not the 15 heard at 20 kHz.
        let said = refusal(read_apo(
            b"Filter 1: ON HSC Fc 20000 Hz Gain 30 dB Q 0.71\n",
            "x.txt",
        ));
        assert!(said.starts_with("This file boosts up to 30"), "{said}");
        // A steep shelf's bump falls between the grid's points; it is sought out there, within 0.01 dB of a search
        // forty times finer, at every rate.
        for bands in [
            vec![shelf(Kind::LowShelf, 1000.0, Width::Q(30.0), 1.0)],
            vec![
                shelf(Kind::LowShelf, 1000.0, Width::Q(30.0), 1.0),
                shelf(Kind::LowShelf, 1000.0, Width::Q(30.0), 1.0),
            ],
            vec![shelf(Kind::HighShelf, 3000.0, Width::Q(12.0), -6.0)],
            vec![pk(1000.0, 6.0, 30.0), pk(1013.0, 6.0, 30.0)],
        ] {
            for rate in RATES {
                let (found, brute) = (peak_at(&bands, rate), brute_peak(&bands, rate));
                assert!(
                    found >= brute - 0.01,
                    "{bands:?} at {rate}: {found} against {brute}"
                );
            }
        }
    }

    #[test]
    fn a_steep_shelf_s_bump_on_the_way_is_left_to_the_limiter() {
        // Two exact opposites: flat together, so a preamp of 1 at both ends. Sent one after the other, the first alone
        // (the falling one) has a bump of several dB for a moment: nothing dips the sound for it (the limiter holds
        // what goes over), so no preamp is sent at all.
        let steep = |db| Band::new(Kind::LowShelf, 1000.0, Width::Q(5.0), db).unwrap();
        let c = made_up(vec![steep(-6.0), steep(6.0)], 0.0);
        let b = Chain::plan(&on(Some(c), 0.0, 0.0), Some(44_100)).unwrap();
        assert_eq!(b.gain, 1.0);
        for (from, to) in [(None, Some(&b)), (Some(&b), None)] {
            let steps = transition(from, to);
            play_on_paper_checked(from, to, &steps, false);
            assert!(
                !steps
                    .iter()
                    .any(|s| matches!(s, Step::Send(cmds) if cmds[0].target == "volume@pre")),
                "{steps:?}"
            );
        }
        // Bass and Treble (Q 0.71) are gentle: no moment between two of theirs is louder than both ends.
        let plain = Chain::plan(&on(None, 4.0, 3.0), Some(44_100)).unwrap();
        let less = Chain::plan(&on(None, -4.0, 3.0), Some(44_100)).unwrap();
        let steps = transition(Some(&plain), Some(&less));
        play_on_paper(Some(&plain), Some(&less), &steps);
    }

    #[test]
    fn what_a_file_says_past_what_stash_takes_is_refused() {
        // "E" is an exponent as "e" is: 1.5E1 Hz is 15 Hz, never 15 kHz by the thousands rule.
        assert_eq!(frequency("1.5E1"), Some(15.0));
        assert_eq!(frequency("1.5e1"), Some(15.0));
        assert_eq!(frequency("1.000"), Some(1000.0));
        // A preamp beyond −60 dB (or one that adds up past what a number holds) is refused.
        let filter = "Filter 1: ON PK Fc 1000 Hz Gain -2 dB Q 1\n";
        assert_eq!(
            refusal(read_apo(
                format!("Preamp: -61 dB\n{filter}").as_bytes(),
                "x.txt"
            )),
            "This file's preamp of −61 dB is beyond what Stash takes (−60 dB to +30 dB)."
        );
        let huge = format!("Preamp: -1e308 dB\nPreamp: -1e308 dB\n{filter}");
        assert_eq!(
            refusal(read_apo(huge.as_bytes(), "x.txt")),
            "This file's preamp is beyond what Stash takes (−60 dB to +30 dB)."
        );
        assert!(read_apo(format!("Preamp: -60 dB\n{filter}").as_bytes(), "x.txt").is_ok());
        // A filter type Stash does not know is refused, not passed over (nothing is taken in part); "None" is
        // passed over, as APO does.
        assert_eq!(
            refusal(read_apo(
                b"Filter 1: ON pk Fc 1000 Hz Gain 2 dB Q 1\n",
                "x.txt"
            )),
            "Line 1 has a filter type Stash does not know (pk). Stash's equalizer reads peaking (PK) and shelf (LS, HS, LSC, HSC) filters."
        );
        let none = read_apo(format!("Filter 2: ON None\n{filter}").as_bytes(), "x.txt").unwrap();
        assert_eq!((none.bands.len(), none.passed_over), (1, 1));
        // "Device: all" is every device, as "Channel: all" is every channel: nothing to refuse.
        assert!(read_apo(format!("Device: all\n{filter}").as_bytes(), "x.txt").is_ok());
        // A refused line is quoted cut short.
        let long = format!("Include: {}\n{filter}", "a".repeat(5000));
        let said = refusal(read_apo(long.as_bytes(), "x.txt"));
        assert!(said.chars().count() < 200 && said.contains("…)"), "{said}");
    }

    #[test]
    fn a_correction_that_cannot_be_read_again_is_kept_until_the_listener_changes_it() {
        let source = "Filter 1: ON HP Fc 30 Hz\nFilter 2: ON PK Fc 1000 Hz Gain -2 dB Q 1\n";
        let kept = serde_json::json!({
            "v": 1,
            "last": "wasapi/{a}",
            "outputs": {
                "wasapi/{a}": {
                    "description": "Headphones (Test)",
                    "on": true,
                    "bass": "more",
                    "treble": "as-is",
                    "correction": {"name": "Old Phones", "file": "Old Phones.txt", "source": source}
                }
            }
        })
        .to_string();
        let book = Book::from_json(&kept);
        let here = &book.outputs["wasapi/{a}"];
        assert!(!here.eq.on && here.eq.correction.is_none() && here.trouble.is_some());
        // Kept again as it was (an automatic save: the output opened last, say), and said again at the next start.
        let mut again = Book::from_json(&book.to_json());
        assert_eq!(again, book);
        assert!(again.to_json().contains("Old Phones"));
        // Once the listener changes this output's equalizer, it goes.
        let eq = Eq {
            on: true,
            bass: -4.0,
            ..again.get("wasapi/{a}")
        };
        again.put("wasapi/{a}", "Headphones (Test)", eq);
        assert!(!again.to_json().contains("Old Phones"));
    }

    /// What the ten peaks at `gains` raise the sound by at each band's frequency, at 48 kHz.
    fn heard(gains: &[f64; 10]) -> [f64; 10] {
        let bands = graphic_bands(gains);
        std::array::from_fn(|j| {
            bands
                .iter()
                .map(|b| b.response_db(GRAPHIC_HZ[j], SOLVE_RATE))
                .sum()
        })
    }

    #[test]
    fn the_solve_makes_each_slider_what_is_heard_at_its_band() {
        // All zero is all zero, exactly: nothing to solve.
        assert_eq!(solve(&[0.0; 10]), [0.0; 10]);
        // Every look Stash comes with, and a few hard ones a listener can make: each band's slider is heard at its
        // frequency within a twentieth of a dB.
        let mut targets: Vec<[f64; 10]> = BUILT_IN.iter().map(|(_, _, b)| *b).collect();
        targets.push([6.0; 10]);
        targets.push([-12.0; 10]);
        for j in 0..10 {
            let mut one = [0.0; 10];
            one[j] = 12.0;
            targets.push(one);
        }
        for t in &targets {
            let g = solve(t);
            let h = heard(&g);
            for j in 0..10 {
                assert!(
                    (h[j] - t[j]).abs() < 0.05,
                    "{t:?}: band {j} heard {} for {}",
                    h[j],
                    t[j]
                );
            }
            // Each band's own filter is held within ±18 dB.
            assert!(g.iter().all(|x| x.abs() <= SOLVED_MOST));
        }
        // Sliders that zigzag ±12 cannot all be heard (the bands overlap): the gains are held at ±18.
        let zigzag: [f64; 10] = std::array::from_fn(|j| if j % 2 == 0 { 12.0 } else { -12.0 });
        let g = solve(&zigzag);
        assert!(g.iter().any(|x| x.abs() == SOLVED_MOST), "{g:?}");
        assert!(g.iter().all(|x| x.abs() <= SOLVED_MOST));
        // The same gains at every rate: the chain at 44.1 kHz plays what the solve worked out at 48.
        let warm = bands(BUILT_IN[2].2);
        let chain = Chain::plan(&warm, Some(44_100)).unwrap();
        let solved = solve(&warm.bands);
        for j in 0..10 {
            assert_eq!(chain.slots[j].band.db, solved[j]);
            assert_eq!(chain.slots[j].band.width, Width::Q(SQRT_2));
        }
    }

    #[test]
    fn a_slider_moves_in_half_decibels_within_its_range() {
        assert_eq!(stepped(0.25, BAND_MOST), Some(0.5));
        assert_eq!(stepped(-0.25, BAND_MOST), Some(-0.5));
        assert_eq!(stepped(0.2, BAND_MOST), Some(0.0));
        assert_eq!(stepped(13.0, BAND_MOST), Some(12.0));
        assert_eq!(stepped(-7.0, TONE_MOST), Some(-6.0));
        assert_eq!(stepped(f64::NAN, TONE_MOST), None);
        assert!(stepped(-0.1, TONE_MOST).unwrap().is_sign_positive());
        assert_eq!(
            [2.0, -0.5, 0.0, -0.0, 12.0, 0.04].map(db_words),
            ["+2", "−0.5", "0", "0", "+12", "0"]
        );
    }

    #[test]
    fn a_look_is_named_by_its_bands_and_the_words_say_what_is_on() {
        let saved = vec![Look {
            id: "my-1".into(),
            name: "Night".into(),
            bands: BUILT_IN[2].2,
        }];
        let mut eq = bands(BUILT_IN[2].2);
        // The same bands as Warm: Warm, unless the listener chose the saved one.
        assert_eq!(eq.look_of(&saved).as_deref(), Some("warm"));
        eq.look = Some("my-1".into());
        assert_eq!(eq.look_of(&saved).as_deref(), Some("my-1"));
        assert_eq!(eq.describe(&saved).as_deref(), Some("Night"));
        // A band moved: a curve of the listener's own.
        eq.bands[0] += 0.5;
        assert_eq!(eq.look_of(&saved), None);
        assert_eq!(eq.describe(&saved).as_deref(), Some("your curve"));
        let all = Eq {
            bass: 2.0,
            treble: -1.5,
            correction: Some(made_up(vec![pk(1000.0, -3.0, 1.0)], 0.0)),
            ..bands(BUILT_IN[1].2)
        };
        assert_eq!(
            all.describe(&[]).as_deref(),
            Some("Bass, bass +2, treble −1.5, Test Phones")
        );
        assert_eq!(bands([0.0; 10]).describe(&[]), None);
        assert_eq!(bands([0.0; 10]).look_of(&[]).as_deref(), Some("flat"));
    }

    #[test]
    fn holding_to_compare_plays_the_song_flat_at_the_curve_s_loudness() {
        // Flat: nothing to compare.
        assert_eq!(bands([0.0; 10]).compare_db(), 0.0);
        assert_eq!(Chain::compare(&bands([0.0; 10]), Some(44_100)), None);
        // Every band +6: the curve is +6 over most of the grid (less at its ends): the song with it is about 5 dB
        // louder than as it was made, so held, the song as it was made plays about 5 dB louder.
        let up = bands([6.0; 10]);
        let level = up.compare_db();
        assert!((4.5..=6.0).contains(&level), "{level}");
        // Cuts only: the song with them is about as much quieter as the cuts take away.
        let down = bands([-6.0; 10]);
        assert!(
            (-5.5..=-4.5).contains(&down.compare_db()),
            "{}",
            down.compare_db()
        );
        // A look that boosts compares louder, one that cuts as much as it boosts about level.
        assert!(bands(BUILT_IN[1].2).compare_db() > 0.5);
        // Held to ±12 dB: every band +12 with Bass and Treble +6 is louder than 12 dB, and a file's preamp of −20
        // quieter than −12.
        let most = Eq {
            bass: 6.0,
            treble: 6.0,
            ..bands([12.0; 10])
        };
        assert_eq!(most.compare_db(), COMPARE_MOST);
        let quiet = on(Some(made_up(vec![pk(1000.0, -1.0, 1.41)], -20.0)), 0.0, 0.0);
        assert_eq!(quiet.compare_db(), -COMPARE_MOST);
        // The file's own preamp counts: the same filters with a preamp of −4 compare 4 dB lower.
        let filters = vec![pk(1000.0, 3.0, 1.41)];
        let (plain, lower) = (
            on(Some(made_up(filters.clone(), 0.0)), 0.0, 0.0),
            on(Some(made_up(filters, -4.0)), 0.0, 0.0),
        );
        assert!((plain.compare_db() - lower.compare_db() - 4.0).abs() < 1e-9);
        // Held: the plan's filters, all at 0 dB, and the preamp at the level, so the change is a glide.
        let plan = Chain::plan(&up, Some(44_100)).unwrap();
        let held = Chain::compare(&up, Some(44_100)).unwrap();
        assert!(plan.same_shape(&held));
        assert!(held.slots.iter().all(|s| s.band.db == 0.0));
        assert!((held.gain - 10f64.powf(level / 20.0)).abs() < 1e-12);
        let steps = transition(Some(&plan), Some(&held));
        assert!(!steps.iter().any(|s| matches!(s, Step::Write(_))));
        play_on_paper(Some(&plan), Some(&held), &steps);
        let back = transition(Some(&held), Some(&plan));
        play_on_paper(Some(&held), Some(&plan), &back);
    }

    #[test]
    fn band_changes_glide_from_look_to_look_never_louder_than_both_ends() {
        // From Flat's chain (a tone keeps it on) through every look and back, one glide at a time.
        let at = |b: [f64; 10]| {
            Chain::plan(
                &Eq {
                    treble: 0.5,
                    ..bands(b)
                },
                Some(44_100),
            )
            .unwrap()
        };
        let mut from = at([0.0; 10]);
        let mut looks: Vec<[f64; 10]> = BUILT_IN.iter().map(|(_, _, b)| *b).collect();
        looks.push(std::array::from_fn(
            |j| if j % 2 == 0 { 12.0 } else { -12.0 },
        ));
        looks.push([0.0; 10]);
        for b in looks {
            let to = at(b);
            assert!(from.same_shape(&to));
            let steps = transition(Some(&from), Some(&to));
            play_on_paper(Some(&from), Some(&to), &steps);
            from = to;
        }
    }

    #[test]
    fn version_1_books_move_to_version_2_and_sound_the_same() {
        let text = "Preamp: -4 dB\nFilter 1: ON PK Fc 1000 Hz Gain 3 dB Q 1\n";
        for (bass, bass_db) in [("less", -4.0), ("as-is", 0.0), ("more", 4.0)] {
            for (treble, treble_db) in [("less", -3.0), ("as-is", 0.0), ("more", 3.0)] {
                let kept = serde_json::json!({
                    "v": 1, "last": "wasapi/{a}",
                    "outputs": {"wasapi/{a}": {
                        "description": "Headphones (Test)", "on": true, "bass": bass, "treble": treble,
                        "correction": {"name": "Test Phones", "file": "Test Phones.txt", "source": text}
                    }}
                });
                let book = Book::from_json(&kept.to_string());
                let eq = book.get("wasapi/{a}");
                assert_eq!(
                    (eq.on, eq.bands, eq.bass, eq.treble, eq.look.as_deref()),
                    (true, [0.0; 10], bass_db, treble_db, Some("flat"))
                );
                assert_eq!(eq.correction.as_ref().unwrap().name, "Test Phones");
                assert_eq!(book.last.as_deref(), Some("wasapi/{a}"));
                // Kept again, it is version 2.
                let again: serde_json::Value = serde_json::from_str(&book.to_json()).unwrap();
                assert_eq!(again["v"], 2);
                assert_eq!(again["outputs"]["wasapi/{a}"]["bass"], bass_db);
                assert_eq!(Book::from_json(&book.to_json()), book);
            }
        }
        // Version 1's shelves were these exact filters, so the sound is the same: More bass is a +4 dB low shelf at
        // 105 Hz, Q 0.71.
        let more = Book::from_json(
            r#"{"v":1,"last":null,"outputs":{"auto":{"description":"","on":true,"bass":"more","treble":"as-is"}}}"#,
        )
        .get("auto");
        let chain = Chain::plan(&more, Some(48_000)).unwrap();
        let shelf = chain.slots.iter().find(|s| s.id == "bass").unwrap().band;
        assert_eq!(
            shelf,
            Band::new(Kind::LowShelf, 105.0, Width::Q(0.71), 4.0).unwrap()
        );
        assert!(
            chain
                .slots
                .iter()
                .filter(|s| s.id.starts_with('g'))
                .all(|s| s.band.db == 0.0)
        );
        // Read with care: a value that cannot be one is left at 0, a band list that is not ten numbers is flat.
        let odd = Book::from_json(
            r#"{"v":2,"last":null,"looks":[],"outputs":{"auto":{"on":true,"bands":[1,2],"bass":"loud","treble":40}}}"#,
        )
        .get("auto");
        assert_eq!((odd.bands, odd.bass, odd.treble), ([0.0; 10], 0.0, 6.0));
        let steps = Book::from_json(
            r#"{"v":2,"last":null,"outputs":{"auto":{"on":true,"bands":[0.3,0,0,0,0,0,0,0,0,30],"bass":0.2,"treble":0,"look":"bass"}}}"#,
        )
        .get("auto");
        assert_eq!(
            (
                steps.bands[0],
                steps.bands[9],
                steps.bass,
                steps.look.as_deref()
            ),
            (0.5, 12.0, 0.0, Some("bass"))
        );
    }

    #[test]
    fn looks_are_saved_renamed_and_deleted_for_every_output() {
        let mut book = Book::default();
        let warm = BUILT_IN[2].2;
        let id = book.save_look("  Late night ", warm).unwrap();
        assert!(id.starts_with("my-") && id.len() == 11, "{id}");
        assert_eq!(book.looks[0].name, "Late night");
        assert_eq!(book.look(&id).unwrap().bands, warm);
        assert_eq!(book.look("vocal").unwrap().name, "Vocal");
        // Names: 1 to 24 characters.
        assert_eq!(refusal(book.save_look("   ", warm)), "Give the look a name");
        assert_eq!(
            refusal(book.save_look(&"x".repeat(25), warm)),
            "A look's name has at most 24 characters"
        );
        assert!(book.save_look(&"é".repeat(24), warm).is_ok());
        // At most 12.
        for n in 2..12 {
            book.save_look(&format!("Look {n}"), [0.5; 10]).unwrap();
        }
        assert_eq!(book.looks.len(), MOST_LOOKS);
        assert_eq!(
            refusal(book.save_look("One more", warm)),
            "You can keep up to 12 looks of your own. Delete one to save this one"
        );
        // Kept with the book, in order.
        let again = Book::from_json(&book.to_json());
        assert_eq!(again.looks, book.looks);
        // Renamed; Stash's own cannot be.
        book.rename_look(&id, "Night").unwrap();
        assert_eq!(book.look(&id).unwrap().name, "Night");
        assert_eq!(
            refusal(book.rename_look("warm", "Mine")),
            "That look is not one of yours"
        );
        // Deleted: an output it set keeps the bands, as its own curve.
        book.put(
            "auto",
            "",
            Eq {
                look: Some(id.clone()),
                ..bands(warm)
            },
        );
        book.delete_look(&id).unwrap();
        assert!(book.look(&id).is_none());
        let eq = book.get("auto");
        assert_eq!((eq.bands, eq.look), (warm, None));
        assert_eq!(
            refusal(book.delete_look(&id)),
            "That look is not one of yours"
        );
        // A kept look under one of Stash's own ids, a second under the same id, or one past 12, is left out.
        let kept = r#"{"v":2,"last":null,"looks":[{"id":"warm","name":"Mine","bands":[0,0,0,0,0,0,0,0,0,0]},{"id":"my-a","name":"A","bands":[1,1,1,1,1,1,1,1,1,1]},{"id":"my-a","name":"B","bands":[0,0,0,0,0,0,0,0,0,0]},{"id":"my-b","name":"","bands":[0,0,0,0,0,0,0,0,0,0]}],"outputs":{}}"#;
        let read = Book::from_json(kept);
        assert_eq!(read.looks.len(), 1);
        assert_eq!(read.looks[0].name, "A");
    }

    #[test]
    fn the_equalizer_is_written_as_a_file_equalizer_apo_reads_back() {
        let eq = Eq {
            on: false,
            bass: 2.5,
            treble: -1.0,
            correction: Some(made_up(
                vec![
                    pk(105.123, -3.0, 1.0),
                    Band::new(Kind::HighShelf, 9000.0, Width::Slope(1.0), 2.0).unwrap(),
                    Band::new(Kind::Peak, 3000.0, Width::Octaves(1.5), -2.0).unwrap(),
                ],
                0.0,
            )),
            ..bands(BUILT_IN[3].2)
        };
        let text = eq.apo_text();
        assert!(text.contains("Filter 1: ON PK Fc 31.25 Hz Gain "), "{text}");
        assert!(text.contains("PK Fc 105.1230 Hz Gain -3 dB Q 1"), "{text}");
        assert!(text.contains("HSC 12 dB Fc 9000 Hz Gain 2 dB"), "{text}");
        assert!(text.contains("BW Oct 1.5"), "{text}");
        let back = read_apo(text.as_bytes(), "Stash.txt").unwrap();
        let on = Eq {
            on: true,
            ..eq.clone()
        };
        let played: Vec<Band> = on
            .slots()
            .into_iter()
            .map(|s| s.band)
            .filter(|b| b.db != 0.0)
            .collect();
        assert_eq!(back.bands.len(), played.len());
        for (a, b) in back.bands.iter().zip(&played) {
            let width = |w: Width| match w {
                Width::Q(x) => ("q", x),
                Width::Octaves(x) => ("o", x),
                Width::Slope(x) => ("s", x),
            };
            let ((wa, xa), (wb, xb)) = (width(a.width), width(b.width));
            assert!(
                a.kind == b.kind && wa == wb && (xa - xb).abs() < 1e-4,
                "{a:?} {b:?}"
            );
            assert!(
                (a.hz - b.hz).abs() < 1e-3 && (a.db - b.db).abs() < 1e-4,
                "{a:?} {b:?}"
            );
        }
        // The preamp written is the one Stash plays: none here, so the file read back is not made quieter either.
        assert!((back.preamp_db - on.preamp_db()).abs() < 1e-4 && back.preamp_db == 0.0);
        // A file's own preamp goes out as it came in.
        let quieter = Eq {
            correction: Some(made_up(vec![pk(1000.0, 3.0, 1.41)], -5.5)),
            ..on.clone()
        };
        let back = read_apo(quieter.apo_text().as_bytes(), "Stash.txt").unwrap();
        assert!((back.preamp_db + 5.5).abs() < 1e-4, "{}", back.preamp_db);
    }
}
