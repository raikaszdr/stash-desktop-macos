//! The equalizer's shared test vectors, `tests/fixtures/eq-vectors.json`: what this engine works out (filter
//! coefficients, curves, room, a burst through two chains, the order of a change's steps), written out so the Android
//! and web ports can prove they work out the same. The file is made here and checked here, so it never parts from
//! eq.rs unnoticed. After a deliberate change to eq.rs, write it again with
//! `cargo test -p stash-core --lib eq::vectors::write_the_vectors -- --ignored`, then update its SHA-256 below and in
//! the Android and web copies, all at once.

use std::f64::consts::PI;

use serde_json::Value;

use super::*;

/// Where the vectors are kept.
const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/eq-vectors.json"
);
/// The SHA-256 of the kept file, pinned as the Android and web copies pin it.
const SHA256: &str = "4355a56b821599af7fe76f82a24d883293e3f5745269cdedbb6fbc5f936d6a52";

/// A made-up headphone correction, shaped like a headphone ParametricEQ file (a preamp, a 105 Hz low shelf of Q
/// 0.70, peaks, a 10 kHz high shelf of Q 0.70), its values invented and round: no measured data, as everywhere here.
const HEADPHONE_FILE: &str = "Made-up Headphone (test only) ParametricEQ.txt";
const HEADPHONE: &str = "Preamp: -5.5 dB\n\
    Filter 1: ON LSC Fc 105 Hz Gain 5.0 dB Q 0.70\n\
    Filter 2: ON PK Fc 60 Hz Gain -1.5 dB Q 2.00\n\
    Filter 3: ON PK Fc 250 Hz Gain -2.0 dB Q 0.80\n\
    Filter 4: ON PK Fc 1000 Hz Gain 1.0 dB Q 1.50\n\
    Filter 5: ON PK Fc 2500 Hz Gain -2.5 dB Q 3.00\n\
    Filter 6: ON PK Fc 4000 Hz Gain 2.0 dB Q 4.00\n\
    Filter 7: ON PK Fc 6000 Hz Gain -3.0 dB Q 5.00\n\
    Filter 8: ON PK Fc 8000 Hz Gain 4.0 dB Q 2.00\n\
    Filter 9: ON HSC Fc 10000 Hz Gain -2.0 dB Q 0.70\n";

/// A made-up file (eq.rs's own `the_formulas_are_equalizer_apo_s_own`) with every width an APO file can give: a Q, a
/// width in octaves, a shelf's slope in dB, and LS/HS, which name the corner rather than the centre.
const CONVERSIONS_FILE: &str = "Port Test.txt";
const CONVERSIONS: &str = "Preamp: -7 dB\n\
    Filter 1: ON PK Fc 1000 Hz Gain 5 dB Q 1.41\n\
    Filter 2: ON PK Fc 3000 Hz Gain -4 dB BW Oct 1.5\n\
    Filter 3: ON LSC Fc 400 Hz Gain 6 dB Q 0.7\n\
    Filter 4: ON HSC 9 dB Fc 5000 Hz Gain -3 dB\n\
    Filter 5: ON LS Fc 300 Hz Gain 5 dB Q 0.9\n\
    Filter 6: ON HS 12 dB Fc 8000 Hz Gain 4 dB\n\
    Filter 7: ON LSC 6 dB Fc 320 Hz Gain 4 dB\n\
    Filter 8: ON HSC Fc 7000 Hz Gain -2 dB Q 0.8\n";

/// The rates the room is worked out at, as whole numbers.
const RATES_HZ: [u32; 4] = [44_100, 48_000, 96_000, 192_000];
/// The rate of the curves, the burst and the steps.
const RATE: u32 = 48_000;

/// Android's five bands (FloatDspChain.kt `BAND_FREQS`, Q 1) and its bass shelf (100 Hz, Q 0.7), which the web player
/// shares (bus.ts, its shelf Web Audio's, of slope 1).
const FIVE_BANDS: [f64; 5] = [60.0, 230.0, 910.0, 3600.0, 14_000.0];
/// Android's built-in presets (PresetCatalog.kt): no preamp, no bass.
const ANDROID_PRESETS: [(&str, &str, [f64; 5]); 8] = [
    ("flat", "Flat", [0.0, 0.0, 0.0, 0.0, 0.0]),
    ("bass", "Bass Boost", [5.0, 3.0, 0.0, 0.0, 0.0]),
    ("treble", "Treble Boost", [0.0, 0.0, 0.0, 3.0, 5.0]),
    ("vocal", "Vocal", [-2.0, 0.0, 3.0, 2.0, 0.0]),
    ("rock", "Rock", [4.0, 2.0, -1.0, 2.0, 3.0]),
    ("pop", "Pop", [-1.0, 2.0, 3.0, 2.0, -1.0]),
    ("jazz", "Jazz", [3.0, 2.0, 0.0, 1.0, 3.0]),
    ("classical", "Classical", [4.0, 3.0, -2.0, 0.0, 2.0]),
];
/// Android's sliders at their ends (EqController.kt: bands and preamp -12 to +12 dB, bass 0 to +15 dB): name, about,
/// bands, bass, preamp.
const ANDROID_EXTREMES: [(&str, &str, [f64; 5], f64, f64); 7] = [
    (
        "android-bands-max",
        "Every Android band slider at its top, +12 dB.",
        [12.0; 5],
        0.0,
        0.0,
    ),
    (
        "android-bands-min",
        "Every Android band slider at its bottom, -12 dB.",
        [-12.0; 5],
        0.0,
        0.0,
    ),
    (
        "android-bass-boost-max",
        "Android's bass slider at its top: the 100 Hz shelf at +15 dB.",
        [0.0; 5],
        15.0,
        0.0,
    ),
    (
        "android-all-max",
        "Every Android band at +12 dB and the bass shelf at +15 dB.",
        [12.0; 5],
        15.0,
        0.0,
    ),
    (
        "android-preset-bass-plus-bass-boost-max",
        "Android's Bass Boost preset with the bass slider at +15 dB.",
        [5.0, 3.0, 0.0, 0.0, 0.0],
        15.0,
        0.0,
    ),
    (
        "android-preset-vocal-preamp-min",
        "Android's Vocal preset with the preamp at -12 dB: the set's own preamp asks for more room than its peak, so \
         the room is 12 dB.",
        [-2.0, 0.0, 3.0, 2.0, 0.0],
        0.0,
        -12.0,
    ),
    (
        "android-bands-min-preamp-max",
        "Every Android band at -12 dB with the preamp at +12 dB: a positive preamp is never applied, so no room and a \
         gain of 1.",
        [-12.0; 5],
        0.0,
        12.0,
    ),
];
/// The web player's presets (eq.ts): id, name, bands, preamp, bass.
const WEB_PRESETS: [(&str, &str, [f64; 5], f64, f64); 5] = [
    ("flat", "Flat", [0.0, 0.0, 0.0, 0.0, 0.0], 0.0, 0.0),
    ("bass", "Bass boost", [5.0, 3.0, 0.0, 0.0, 0.0], -3.0, 3.0),
    (
        "treble",
        "Treble boost",
        [0.0, 0.0, 0.0, 3.0, 5.0],
        -3.0,
        0.0,
    ),
    ("vocal", "Vocal", [-2.0, -1.0, 3.0, 3.0, 1.0], -2.0, 0.0),
    ("loud", "Loudness", [4.0, 1.0, -1.0, 1.0, 4.0], -3.0, 2.0),
];

/// The burst: its length, where the sine starts, the noise's seed and size, and the sine's frequency.
const LENGTH: usize = 4096;
const SINE_FROM: usize = 2048;
const SEED: u32 = 2_463_534_242;
const NOISE_AMPLITUDE: f64 = 0.25;
const SINE_HZ: f64 = 60.0;
/// The cases the burst goes through.
const BURST_CASES: [&str; 2] = ["android-preset-bass", "apo-example-headphone"];

const NOTES: [&str; 13] = [
    "Generated by stash-desktop crates/stash-core/src/eq/vectors.rs from crates/stash-core/src/eq.rs, the reference \
     engine of stash-eq v1. The test eq::vectors::the_committed_vectors_are_what_eq_rs_computes fails when this file \
     and eq.rs part (numbers compared to 1e-9, relative above 1, so another platform's last-bit differences in sin, \
     cos or pow do not fail it); eq::vectors::write_the_vectors (ignored) writes it again. Its SHA-256 is pinned in \
     that test and in the Android and web copies: a change lands in all three repos at once.",
    "Numbers are IEEE doubles written in the shortest form that reads back to the same double: read them with an \
     exact parser (JSON.parse, Kotlin's String.toDouble). Ports compute in doubles too; with the same operation \
     order they match to the last bit, otherwise to about 1e-12.",
    "Coefficients (eq.rs Band::biquad, the RBJ Audio EQ Cookbook as FFmpeg's af_biquads and Equalizer APO compute \
     it): A = 10^(db/40), w0 = 2*pi*hz/rate; alpha = sin(w0)/(2*Q) for a Q, sin(w0)*sinh(ln(2)/2*octaves*w0/sin(w0)) \
     for a width in octaves, sin(w0)/2*sqrt((A+1/A)*(1/S-1)+2) for a shelf of slope S; r = 2*sqrt(A)*alpha. Peak: \
     b = [1+alpha*A, -2*cos(w0), 1-alpha*A], a = [1+alpha/A, -2*cos(w0), 1-alpha/A]. Low shelf: b = \
     [A*((A+1)-(A-1)*cos(w0)+r), 2*A*((A-1)-(A+1)*cos(w0)), A*((A+1)-(A-1)*cos(w0)-r)], a = \
     [(A+1)+(A-1)*cos(w0)+r, -2*((A-1)+(A+1)*cos(w0)), (A+1)+(A-1)*cos(w0)-r]. High shelf: b = \
     [A*((A+1)+(A-1)*cos(w0)+r), -2*A*((A-1)+(A+1)*cos(w0)), A*((A+1)+(A-1)*cos(w0)-r)], a = \
     [(A+1)-(A-1)*cos(w0)+r, 2*((A-1)-(A+1)*cos(w0)), (A+1)-(A-1)*cos(w0)-r]. Written here as b0/a0, b1/a0, b2/a0, \
     a1/a0, a2/a0, each one division. A filter at 0 dB has b == a exactly: an exact identity.",
    "Skip rule (eq.rs holds): a filter plays at a rate only when hz < 0.49 * rate, that product in doubles, strictly \
     below. 0.49*44100 is exactly 21609.0 and 0.49*48000 exactly 23520.0 in doubles, so a filter right there is left \
     out (coefficients.skip_checks). eq.rs takes 10 Hz to 24 kHz, so nothing is left out at 96 or 192 kHz. A left-out \
     filter is also left out of the curve and the peak at that rate. Android's current limit is 0.45; the ports use \
     0.49.",
    "Curve (cases.*.response_db): at 48 kHz, the sum over the filters played at that rate, in chain order, of \
     10*log10(P(num)/P(den)) with P(c) = ((c0+c2)*cos(w) + c1)^2 + ((c0-c2)*sin(w))^2 and w = 2*pi*f/rate (eq.rs \
     Biquad::db_at, on the coefficients before the division by a0; the ratio is the same after it). The grid is \
     cases.grid_hz: 20*2^(k/12) Hz for k = 0..119, 20 Hz to 19.33 kHz.",
    "Peak (eq.rs peak_of): peak_db is the largest of peak_db_by_rate, worked out at 44100, 48000, 96000 and 192000 Hz \
     with the filters that rate plays. At one rate: the curve at 0 Hz, and at every point of 2*2^(k/48) Hz for k = \
     0..floor(48*log2(rate/4)), each played filter's own hz and rate/2 (points above rate/2 dropped, sorted, \
     duplicates removed); the largest of those, and for every point other than the first and the last that is >= \
     both neighbours, a golden-section search for the highest value on ln(hz) between those neighbours (ratio \
     (sqrt(5)-1)/2, 40 rounds, the larger of the last two values). A port with another search agrees to about 1e-6 dB; \
     to match to 1e-9, port this one.",
    "Room (eq.rs room_db): 0 when flat (off, or no correction and Bass and Treble as is); otherwise max(peak_db > 0.05 \
     ? peak_db + 1 : 0, -preamp_db, 0), preamp_db being the set's own preamp (an APO file's Preamp lines added up). A \
     positive preamp is never applied. preamp_gain = 10^(-room_db/20), multiplied into the samples before the first \
     filter. Every song at the four rates (and at an unknown rate) gets this one room; a file at another rate whose \
     own curve, without the filters it leaves out, rises higher gets max(room_db, its peak + 1).",
    "Tone (eq.rs BASS and TREBLE): every chain that is not flat ends with Bass, a low shelf at 105 Hz Q 0.71, and \
     Treble, a high shelf at 6000 Hz Q 0.71: -4/0/+4 dB and -3/0/+3 dB for less/as-is/more. They are there at 0 dB \
     when as is, so cases.*.filters list them; at 0 dB they change nothing.",
    "Android cases: PresetCatalog.kt and FloatDspChain.kt (5 peaks at 60/230/910/3600/14000 Hz Q 1, a 100 Hz low \
     shelf Q 0.7 for the bass slider 0..+15 dB, bands and preamp -12..+12 dB). Android passes these as 32-bit floats \
     (0.7f is 0.699999988...); the vectors use the decimal values as doubles, as the ports must. Web cases: eq.ts and \
     bus.ts, the same 5 peaks and a 100 Hz Web Audio lowshelf, whose Q is ignored (slope S = 1, width_type slope), \
     each preset with its own preamp. The room in every case is the eq.rs rule applied to that filter set, not what \
     Android (no automatic room, a soft clipper) or the web (the preset's preamp and a compressor) do today.",
    "APO cases: apo-example-headphone's apo.text is a made-up file shaped like a headphone ParametricEQ file (a \
     Preamp line, a 105 Hz LSC of Q 0.70, peaks, a 10 kHz HSC of Q 0.70; invented round values, no measured data), \
     and apo.bands what eq.rs read_apo makes of it. apo-conversions, made up too, covers what such files do not say: \
     BW Oct (a width in octaves), a slope in dB right after LSC/HSC/LS/HS (S = dB/12), LS and HS naming the corner \
     (centre = corner * 10^(|G|/(80*S)) for LS, / for HS, S from a Q as 1/((1/Q^2 - 2)/(A + 1/A) + 1)), LSC and HSC \
     naming the centre, a shelf with neither a Q nor a slope getting slope 0.9.",
    "Burst: eq.rs only plans the chain; mpv's FFmpeg filters play it (the preamp as volume with precision=double, \
     each filter af_biquads with r=f64 in FFmpeg's default form, which eq.rs does not set, float32 out at the end). \
     The outputs here are this test's own reference over eq.rs's coefficients: x * preamp_gain, then each stage in \
     order as Direct Form II Transposed in doubles, state starting at zero: y = b0*x + z1; z1 = (b1*x - a1*y) + z2; \
     z2 = b2*x - a2*y. The preamp gain holds from the first sample (a chain written at once starts at its gain). \
     Kept in doubles: the engine rounds its output to 32-bit floats.",
    "Smoothing: eq.rs transition(from, to) at 48 kHz, as the steps the player carries out in order. write: a whole \
     filter list, either flat-of-to (the chain to come with every filter at 0 dB and the preamp at 1, which passes \
     the music unchanged) or frames-only (the equalizer taken out). send: commands in order; preamp_gain is the \
     preamp's new target, which it glides to at 4.0 (linear gain) per second; db is a filter's new gain, applied at \
     once. wait: seconds of glide before the next step (the player adds the time of the audio already queued). \
     preamp_gain and db are the values as sent, rounded to 9 and 3 decimals.",
    "Smoothing rule: no moment of a change is louder than the room allows. Same filters (kinds, hz, widths): the \
     preamp first goes down to the lower of the two gains (lower still while a steep shelf changes: a shelf with Q \
     > 0.72, a slope > 1 or a width in octaves, as low as the highest peak of the in-between states, filter by filter \
     in send order, plus 1 dB needs) and is waited for; then the filters whose gain falls, then those whose gain \
     rises, in one send; then, after a wait of 0, the preamp up to its new gain. Other filters: down to flat (every \
     filter to 0 dB, preamp to 1) and a wait, the new chain written at flat, then up as above. From nothing: written \
     at flat, then up. To nothing: down to flat, a wait, then frames only. Nothing to change: no steps.",
];

/// A JSON value written in a fixed order, numbers in the shortest form that reads back to the same double.
enum J {
    Bool(bool),
    Int(i64),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl From<bool> for J {
    fn from(b: bool) -> J {
        J::Bool(b)
    }
}

impl From<u32> for J {
    fn from(n: u32) -> J {
        J::Int(i64::from(n))
    }
}

impl From<usize> for J {
    fn from(n: usize) -> J {
        J::Int(i64::try_from(n).expect("a small count"))
    }
}

impl From<f64> for J {
    fn from(x: f64) -> J {
        assert!(x.is_finite(), "every number in the vectors is finite");
        J::Num(x)
    }
}

impl From<&str> for J {
    fn from(s: &str) -> J {
        J::Str(s.to_string())
    }
}

impl From<String> for J {
    fn from(s: String) -> J {
        J::Str(s)
    }
}

impl<T: Into<J>> From<Vec<T>> for J {
    fn from(items: Vec<T>) -> J {
        J::Arr(items.into_iter().map(Into::into).collect())
    }
}

macro_rules! obj {
    ($($key:literal: $value:expr),* $(,)?) => {
        J::Obj(vec![$(($key.to_string(), J::from($value))),*])
    };
}

impl J {
    /// The same object with one more field.
    fn and(mut self, key: &str, value: impl Into<J>) -> J {
        if let J::Obj(fields) = &mut self {
            fields.push((key.to_string(), value.into()));
        }
        self
    }

    fn scalar(&self) -> bool {
        !matches!(self, J::Arr(_) | J::Obj(_))
    }

    fn number(&self) -> bool {
        matches!(self, J::Int(_) | J::Num(_))
    }

    /// Written on one line: a short list of numbers, or an object of single values and such lists.
    fn one_line(&self) -> bool {
        match self {
            J::Arr(items) => items.len() <= 12 && items.iter().all(J::number),
            J::Obj(fields) => fields
                .iter()
                .all(|(_, v)| v.scalar() || matches!(v, J::Arr(_)) && v.one_line()),
            _ => true,
        }
    }

    fn write(&self, depth: usize, out: &mut String) {
        let pad = |depth: usize| "  ".repeat(depth);
        match self {
            J::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            J::Int(n) => out.push_str(&n.to_string()),
            J::Num(x) => out.push_str(&serde_json::to_string(x).expect("a finite number")),
            J::Str(s) => out.push_str(&serde_json::to_string(s).expect("a string")),
            J::Arr(items) if items.is_empty() => out.push_str("[]"),
            J::Arr(items) if self.one_line() => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    item.write(depth, out);
                }
                out.push(']');
            }
            J::Obj(fields) if self.one_line() => {
                out.push('{');
                for (i, (key, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    J::Str(key.clone()).write(depth, out);
                    out.push_str(": ");
                    value.write(depth, out);
                }
                out.push('}');
            }
            J::Arr(items) if items.iter().all(J::number) => {
                out.push_str("[\n");
                for (i, line) in items.chunks(8).enumerate() {
                    if i > 0 {
                        out.push_str(",\n");
                    }
                    out.push_str(&pad(depth + 1));
                    for (j, item) in line.iter().enumerate() {
                        if j > 0 {
                            out.push_str(", ");
                        }
                        item.write(depth + 1, out);
                    }
                }
                out.push('\n');
                out.push_str(&pad(depth));
                out.push(']');
            }
            J::Arr(items) => {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(",\n");
                    }
                    out.push_str(&pad(depth + 1));
                    item.write(depth + 1, out);
                }
                out.push('\n');
                out.push_str(&pad(depth));
                out.push(']');
            }
            J::Obj(fields) => {
                out.push_str("{\n");
                for (i, (key, value)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push_str(",\n");
                    }
                    out.push_str(&pad(depth + 1));
                    J::Str(key.clone()).write(depth + 1, out);
                    out.push_str(": ");
                    value.write(depth + 1, out);
                }
                out.push('\n');
                out.push_str(&pad(depth));
                out.push('}');
            }
        }
    }
}

/// The whole file.
fn vectors() -> String {
    assert_eq!(RATES_HZ.map(f64::from), RATES);
    let cases = cases();
    let doc = obj! {
        "version": 1u32,
        "generated_by": "stash-desktop crates/stash-core/src/eq/vectors.rs (test eq::vectors::write_the_vectors; \
                         checked by eq::vectors::the_committed_vectors_are_what_eq_rs_computes)",
        "engine": "stash-desktop crates/stash-core/src/eq.rs",
        "notes": NOTES.to_vec(),
        "constants": constants(),
        "coefficients": coefficients(),
        "cases": cases_json(&cases),
        "burst": burst(&cases),
        "smoothing": smoothing(&cases),
    };
    let mut out = String::new();
    doc.write(0, &mut out);
    out.push('\n');
    out
}

fn constants() -> J {
    obj! {
        "margin_db": MARGIN_DB,
        "peak_threshold_db": 0.05,
        "nyquist_share": NYQUIST_SHARE,
        "room_rates": RATES_HZ.to_vec(),
        "bass": obj! {"kind": "low-shelf", "hz": BASS.0, "q": BASS.1, "step_db": BASS.2},
        "treble": obj! {"kind": "high-shelf", "hz": TREBLE.0, "q": TREBLE.1, "step_db": TREBLE.2},
        "glide_per_second": GLIDE_PER_SECOND,
        "apo_shelf_slope": SHELF_SLOPE,
        "most_filters": MOST_FILTERS,
        "boost_most_db": BOOST_MOST,
        "preamp_most_db": PREAMP_MOST,
        "filter_limits": obj! {
            "hz": vec![10.0, 24_000.0],
            "db": vec![-30.0, 30.0],
            "q": vec![0.05, 30.0],
            "octaves": vec![0.05, 8.0],
            "slope": vec![0.05, 2.0],
        },
        "steep_shelf": "a low or high shelf with Q > 0.72, slope > 1, or any width in octaves",
    }
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Peak => "peak",
        Kind::LowShelf => "low-shelf",
        Kind::HighShelf => "high-shelf",
    }
}

fn width_of(width: Width) -> (&'static str, f64) {
    match width {
        Width::Q(q) => ("q", q),
        Width::Octaves(o) => ("octaves", o),
        Width::Slope(s) => ("slope", s),
    }
}

fn tilt_name(tilt: Tilt) -> &'static str {
    match tilt {
        Tilt::Less => "less",
        Tilt::AsIs => "as-is",
        Tilt::More => "more",
    }
}

fn band_json(band: &Band) -> J {
    let (width_type, width) = width_of(band.width);
    obj! {
        "kind": kind_name(band.kind),
        "hz": band.hz,
        "width_type": width_type,
        "width": width,
        "db": band.db,
    }
}

fn slot_json(slot: &Slot) -> J {
    let (width_type, width) = width_of(slot.band.width);
    obj! {
        "id": slot.id.as_str(),
        "kind": kind_name(slot.band.kind),
        "hz": slot.band.hz,
        "width_type": width_type,
        "width": width,
        "db": slot.band.db,
    }
}

/// A filter's coefficients divided by a0: b0, b1, b2, a1, a2.
fn normalised(band: &Band, rate: f64) -> [f64; 5] {
    let Biquad { num, den } = band.biquad(rate);
    let a0 = den[0];
    [
        num[0] / a0,
        num[1] / a0,
        num[2] / a0,
        den[1] / a0,
        den[2] / a0,
    ]
}

fn coefficient(band: &Band, rate: u32) -> J {
    let (width_type, width) = width_of(band.width);
    let entry = obj! {
        "kind": kind_name(band.kind),
        "hz": band.hz,
        "width_type": width_type,
        "width": width,
        "db": band.db,
        "rate": rate,
    };
    if !holds(f64::from(rate), band.hz) {
        return entry.and("skipped", true);
    }
    let [b0, b1, b2, a1, a2] = normalised(band, f64::from(rate));
    entry
        .and("skipped", false)
        .and("b0", b0)
        .and("b1", b1)
        .and("b2", b2)
        .and("a1", a1)
        .and("a2", a2)
}

fn coefficients() -> J {
    let mut bands = Vec::new();
    for kind in [Kind::Peak, Kind::LowShelf, Kind::HighShelf] {
        for hz in [20.0, 1000.0, 10_000.0, 24_000.0] {
            for db in [-15.0, 0.0, 15.0] {
                for q in [0.5, 0.707, 1.0, 1.414, 4.0] {
                    bands.push(Band::new(kind, hz, Width::Q(q), db).unwrap());
                }
            }
        }
    }
    // The other widths an APO file can give.
    for hz in [1000.0, 10_000.0] {
        for db in [-15.0, 0.0, 15.0] {
            for octaves in [0.5, 1.5] {
                bands.push(Band::new(Kind::Peak, hz, Width::Octaves(octaves), db).unwrap());
            }
            for kind in [Kind::LowShelf, Kind::HighShelf] {
                for slope in [0.5, 1.0, 2.0] {
                    bands.push(Band::new(kind, hz, Width::Slope(slope), db).unwrap());
                }
            }
        }
    }
    let entries: Vec<J> = bands
        .iter()
        .flat_map(|band| RATES_HZ.map(|rate| coefficient(band, rate)))
        .collect();
    let skip_checks: Vec<J> = [
        (44_100, 21_609.0),
        (44_100, 21_608.999),
        (48_000, 23_520.0),
        (48_000, 23_519.999),
        (96_000, 24_000.0),
        (192_000, 24_000.0),
    ]
    .into_iter()
    .map(|(rate, hz): (u32, f64)| {
        obj! {
            "rate": rate,
            "hz": hz,
            "limit": NYQUIST_SHARE * f64::from(rate),
            "held": holds(f64::from(rate), hz),
        }
    })
    .collect();
    obj! {
        "about": "Every filter at every rate: skipped when the rate cannot hold it, else b0, b1, b2, a1, a2 divided \
                  by a0. width_type q, octaves or slope; db the gain; rate in Hz.",
        "rates": RATES_HZ.to_vec(),
        "skip_checks": skip_checks,
        "entries": entries,
    }
}

/// One filter set: its name, what it is, the equalizer eq.rs is given, and the APO file it came from.
struct Case {
    name: String,
    about: String,
    eq: Eq,
    apo: Option<(&'static str, &'static str)>,
}

fn with(correction: Option<Correction>, bass: Tilt, treble: Tilt) -> Eq {
    Eq {
        on: true,
        bass,
        treble,
        correction,
    }
}

fn made_up(name: &str, bands: Vec<Band>, preamp_db: f64) -> Correction {
    Correction {
        name: name.to_string(),
        file: format!("{name}.txt"),
        source: String::new(),
        preamp_db,
        bands,
        switched_off: 0,
        passed_over: 0,
    }
}

/// The five bands, then the 100 Hz shelf of `shelf` width.
fn five_bands(
    name: &str,
    gains: [f64; 5],
    shelf: Width,
    bass_db: f64,
    preamp_db: f64,
) -> Correction {
    let mut bands: Vec<Band> = FIVE_BANDS
        .iter()
        .zip(gains)
        .map(|(&hz, db)| Band::new(Kind::Peak, hz, Width::Q(1.0), db).unwrap())
        .collect();
    bands.push(Band::new(Kind::LowShelf, 100.0, shelf, bass_db).unwrap());
    made_up(name, bands, preamp_db)
}

fn android(gains: [f64; 5], bass_db: f64, preamp_db: f64) -> Correction {
    five_bands("Android", gains, Width::Q(0.7), bass_db, preamp_db)
}

fn web(gains: [f64; 5], bass_db: f64, preamp_db: f64) -> Correction {
    five_bands("Web", gains, Width::Slope(1.0), bass_db, preamp_db)
}

fn headphone() -> Correction {
    read_apo(HEADPHONE.as_bytes(), HEADPHONE_FILE).unwrap()
}

fn cases() -> Vec<Case> {
    let case = |name: String, about: String, eq: Eq| Case {
        name,
        about,
        eq,
        apo: None,
    };
    let mut cases = vec![case(
        "flat".into(),
        "Nothing set: no filter at all, no room.".into(),
        with(None, Tilt::AsIs, Tilt::AsIs),
    )];
    for (id, name, gains) in ANDROID_PRESETS {
        cases.push(case(
            format!("android-preset-{id}"),
            format!(
                "Android's built-in preset \"{name}\" (PresetCatalog.kt): the 5 peaks, the 100 Hz shelf at 0 dB, no \
                 preamp."
            ),
            with(Some(android(gains, 0.0, 0.0)), Tilt::AsIs, Tilt::AsIs),
        ));
    }
    for (name, about, gains, bass, preamp) in ANDROID_EXTREMES {
        cases.push(case(
            name.into(),
            about.into(),
            with(Some(android(gains, bass, preamp)), Tilt::AsIs, Tilt::AsIs),
        ));
    }
    for (id, name, gains, preamp, bass) in WEB_PRESETS {
        cases.push(case(
            format!("web-preset-{id}"),
            format!(
                "The web player's preset \"{name}\" (eq.ts): the 5 peaks, the 100 Hz Web Audio shelf at {bass} dB, \
                 its preamp of {preamp} dB."
            ),
            with(Some(web(gains, bass, preamp)), Tilt::AsIs, Tilt::AsIs),
        ));
    }
    for bass in [Tilt::Less, Tilt::AsIs, Tilt::More] {
        for treble in [Tilt::Less, Tilt::AsIs, Tilt::More] {
            cases.push(case(
                format!(
                    "desktop-tone-bass-{}-treble-{}",
                    tilt_name(bass),
                    tilt_name(treble)
                ),
                "Desktop's Bass and Treble alone (Less / As is / More), no correction.".into(),
                with(None, bass, treble),
            ));
        }
    }
    cases.push(Case {
        name: "apo-example-headphone".into(),
        about: "A made-up headphone correction shaped like a ParametricEQ file (invented values), read by eq.rs \
                read_apo; Bass and Treble as is."
            .into(),
        eq: with(Some(headphone()), Tilt::AsIs, Tilt::AsIs),
        apo: Some((HEADPHONE_FILE, HEADPHONE)),
    });
    cases.push(case(
        "apo-example-headphone-bass-more".into(),
        "The made-up headphone correction with Bass at More.".into(),
        with(Some(headphone()), Tilt::More, Tilt::AsIs),
    ));
    cases.push(Case {
        name: "apo-conversions".into(),
        about: "A made-up APO file with every width APO gives (Q, BW Oct, slope in dB) and LS/HS corners, read by \
                eq.rs read_apo; Bass and Treble as is."
            .into(),
        eq: with(
            Some(read_apo(CONVERSIONS.as_bytes(), CONVERSIONS_FILE).unwrap()),
            Tilt::AsIs,
            Tilt::AsIs,
        ),
        apo: Some((CONVERSIONS_FILE, CONVERSIONS)),
    });
    cases
}

fn find<'a>(cases: &'a [Case], name: &str) -> &'a Case {
    cases.iter().find(|c| c.name == name).unwrap()
}

/// 20 Hz to 20 kHz in steps of 1/12 octave.
fn grid() -> Vec<f64> {
    let grid: Vec<f64> = (0..120)
        .map(|k| 20.0 * 2f64.powf(f64::from(k) / 12.0))
        .collect();
    assert!(grid[119] <= 20_000.0 && 20.0 * 2f64.powf(120.0 / 12.0) > 20_000.0);
    grid
}

fn case_json(case: &Case) -> J {
    let eq = &case.eq;
    let rate = f64::from(RATE);
    let chain = Chain::plan(eq, Some(RATE));
    let slots = chain.as_ref().map_or(Vec::new(), |c| c.slots.clone());
    let filters: Vec<Biquad> = slots.iter().map(|s| s.band.biquad(rate)).collect();
    let response: Vec<f64> = grid()
        .iter()
        .map(|&hz| {
            if filters.is_empty() {
                0.0
            } else {
                filters.iter().map(|f| f.db_at(hz, rate)).sum::<f64>()
            }
        })
        .collect();
    let all: Vec<Band> = eq.slots().into_iter().map(|s| s.band).collect();
    let by_rate = J::Obj(
        RATES_HZ
            .iter()
            .map(|&r| {
                let peak = if eq.is_flat() {
                    0.0
                } else {
                    peak_at(&all, f64::from(r))
                };
                (r.to_string(), J::from(peak))
            })
            .collect(),
    );
    let out = obj! {
        "name": case.name.as_str(),
        "about": case.about.as_str(),
        "tone": obj! {"bass": tilt_name(eq.bass), "treble": tilt_name(eq.treble)},
        "preamp_db": eq.correction.as_ref().map_or(0.0, |c| c.preamp_db),
        "flat": eq.is_flat(),
        "filters": slots.iter().map(slot_json).collect::<Vec<J>>(),
        "response_db": response,
        "peak_db": eq.peak_db(),
        "peak_db_by_rate": by_rate,
        "room_db": eq.room_db(),
        "preamp_gain": chain.map_or(1.0, |c| c.gain),
    };
    match (case.apo, &eq.correction) {
        (Some((file, text)), Some(c)) => out.and(
            "apo",
            obj! {
                "file_name": file,
                "text": text,
                "name": c.name.as_str(),
                "preamp_db": c.preamp_db,
                "bands": c.bands.iter().map(band_json).collect::<Vec<J>>(),
                "switched_off": c.switched_off,
                "passed_over": c.passed_over,
            },
        ),
        _ => out,
    }
}

fn cases_json(cases: &[Case]) -> J {
    obj! {
        "about": "Filter sets as eq.rs plays them at 48 kHz: filters in chain order (the set's own, then Bass and \
                  Treble), the curve on grid_hz, the peak, the room and the preamp gain eq.rs applies.",
        "rate": RATE,
        "grid": "20*2^(k/12) Hz, k = 0..119",
        "grid_hz": grid(),
        "list": cases.iter().map(case_json).collect::<Vec<J>>(),
    }
}

/// The burst: an impulse, then xorshift32 noise, then a full-scale 60 Hz sine.
fn burst_input() -> Vec<f64> {
    let mut s = SEED;
    (0..LENGTH)
        .map(|n| {
            if n == 0 {
                1.0
            } else if n < SINE_FROM {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                (f64::from(s) / 2_147_483_648.0 - 1.0) * NOISE_AMPLITUDE
            } else {
                let m = f64::from(u32::try_from(n - SINE_FROM).unwrap());
                (2.0 * PI * SINE_HZ * m / f64::from(RATE)).sin()
            }
        })
        .collect()
}

/// The preamp, then each stage as Direct Form II Transposed, in doubles, from zero state.
fn df2t(stages: &[[f64; 5]], gain: f64, input: &[f64]) -> Vec<f64> {
    let mut state = vec![[0.0f64; 2]; stages.len()];
    input
        .iter()
        .map(|&x| {
            let mut v = gain * x;
            for ([b0, b1, b2, a1, a2], z) in stages.iter().zip(state.iter_mut()) {
                let y = b0 * v + z[0];
                z[0] = b1 * v - a1 * y + z[1];
                z[1] = b2 * v - a2 * y;
                v = y;
            }
            v
        })
        .collect()
}

fn burst(cases: &[Case]) -> J {
    let input = burst_input();
    let rate = f64::from(RATE);
    let runs: Vec<J> = BURST_CASES
        .iter()
        .map(|&name| {
            let chain = Chain::plan(&find(cases, name).eq, Some(RATE)).unwrap();
            let stages: Vec<[f64; 5]> = chain
                .slots
                .iter()
                .map(|s| normalised(&s.band, rate))
                .collect();
            let output = df2t(&stages, chain.gain, &input);
            let peak = output.iter().fold(0.0f64, |top, y| top.max(y.abs()));
            let stages: Vec<J> = chain
                .slots
                .iter()
                .zip(&stages)
                .map(|(slot, [b0, b1, b2, a1, a2])| {
                    obj! {
                        "id": slot.id.as_str(),
                        "b0": *b0,
                        "b1": *b1,
                        "b2": *b2,
                        "a1": *a1,
                        "a2": *a2,
                    }
                })
                .collect();
            obj! {
                "case": name,
                "preamp_gain": chain.gain,
                "stages": stages,
                "output_peak_abs": peak,
                "output": output,
            }
        })
        .collect();
    obj! {
        "about": "A 4096-sample mono signal at 48 kHz through two cases' chains: the preamp, then every stage in \
                  order as Direct Form II Transposed in doubles, state starting at zero.",
        "rate": RATE,
        "length": LENGTH,
        "signal": "x[0] = 1.0; for n = 1..2047, s = xorshift32(s) (s = seed at first, a u32: s ^= s << 13; \
                   s ^= s >> 17; s ^= s << 5; all mod 2^32, >> unsigned), x[n] = (s / 2^31 - 1) * 0.25 (exact in \
                   doubles; 0.25 is -12.04 dBFS); for n = 2048..4095, x[n] = sin(2*pi*60*(n - 2048)/48000), \
                   evaluated as (((2*pi)*60)*(n - 2048))/48000, a full-scale (0 dBFS) 60 Hz sine.",
        "seed": SEED,
        "noise_amplitude": NOISE_AMPLITUDE,
        "sine_hz": SINE_HZ,
        "sine_from": SINE_FROM,
        "input": input,
        "runs": runs,
    }
}

fn chain_json(chain: Option<&Chain>) -> J {
    match chain {
        None => J::Str("none".into()),
        Some(c) => obj! {
            "preamp_gain": c.gain,
            "filters": c.slots.iter().map(slot_json).collect::<Vec<J>>(),
        },
    }
}

fn command_json(cmd: &Cmd) -> J {
    if cmd.target == "volume@pre" {
        let gain: f64 = cmd
            .argument
            .strip_prefix("if(isnan(volume)+lte(abs(")
            .and_then(|rest| rest.split('-').next())
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(cmd.argument, glide(gain));
        obj! {
            "target": cmd.target.as_str(),
            "preamp_gain": gain,
            "command": cmd.command,
            "argument": cmd.argument.as_str(),
        }
    } else {
        let slot = cmd.target.split_once('@').unwrap().1;
        obj! {
            "target": cmd.target.as_str(),
            "slot": slot,
            "db": cmd.argument.parse::<f64>().unwrap(),
            "command": cmd.command,
            "argument": cmd.argument.as_str(),
        }
    }
}

fn step_json(step: &Step, to: Option<&Chain>) -> J {
    match step {
        Step::Write(af) if af == FRAMES => {
            obj! {"step": "write", "what": "frames-only", "af": af.as_str()}
        }
        Step::Write(af) => {
            assert_eq!(af, &to.unwrap().flat().af());
            obj! {"step": "write", "what": "flat-of-to", "af": af.as_str()}
        }
        Step::Send(cmds) => obj! {
            "step": "send",
            "commands": cmds.iter().map(command_json).collect::<Vec<J>>(),
        },
        Step::Wait(seconds) => obj! {"step": "wait", "seconds": *seconds},
    }
}

fn smoothing(cases: &[Case]) -> J {
    let plan = |eq: &Eq| Chain::plan(eq, Some(RATE)).unwrap();
    let tone = |bass, treble| plan(&with(None, bass, treble));
    let phones = |bass, treble| plan(&with(Some(headphone()), bass, treble));
    let steep = |db| Band::new(Kind::LowShelf, 1000.0, Width::Q(5.0), db).unwrap();
    let steep = plan(&with(
        Some(made_up("Steep", vec![steep(-6.0), steep(6.0)], 0.0)),
        Tilt::AsIs,
        Tilt::AsIs,
    ));
    let pairs: Vec<(&str, &str, Option<Chain>, Option<Chain>)> = vec![
        (
            "bass-less-to-more",
            "More room: the preamp goes down first and is waited for, then Bass rises.",
            Some(tone(Tilt::Less, Tilt::AsIs)),
            Some(tone(Tilt::More, Tilt::AsIs)),
        ),
        (
            "bass-more-to-less",
            "Less room: Bass falls first, then (after a wait of 0) the preamp goes up.",
            Some(tone(Tilt::More, Tilt::AsIs)),
            Some(tone(Tilt::Less, Tilt::AsIs)),
        ),
        (
            "headphone-bass-more-treble-less-to-bass-less-treble-more",
            "The same filters, one falling and one rising: the falling one is sent first.",
            Some(phones(Tilt::More, Tilt::Less)),
            Some(phones(Tilt::Less, Tilt::More)),
        ),
        (
            "off-to-headphone",
            "From nothing: written at flat, the preamp down, then the filters.",
            None,
            Some(plan(&find(cases, "apo-example-headphone").eq)),
        ),
        (
            "headphone-to-android-preset-bass",
            "Other filters: down to flat, a wait, the new chain written at flat, then up to it.",
            Some(plan(&find(cases, "apo-example-headphone").eq)),
            Some(plan(&find(cases, "android-preset-bass").eq)),
        ),
        (
            "off-to-steep-shelves",
            "Two steep shelves (Q 5) that cancel: no room at either end, but the first alone has a bump, so the \
             preamp dips while they change and comes back after.",
            None,
            Some(steep),
        ),
    ];
    let list: Vec<J> = pairs
        .iter()
        .map(|(name, about, from, to)| {
            let steps = transition(from.as_ref(), to.as_ref());
            obj! {
                "name": *name,
                "about": *about,
                "from": chain_json(from.as_ref()),
                "to": chain_json(to.as_ref()),
                "steps": steps.iter().map(|s| step_json(s, to.as_ref())).collect::<Vec<J>>(),
            }
        })
        .collect();
    obj! {
        "about": "eq.rs transition(from, to) at 48 kHz: the steps the player carries out, in order (see notes). \
                  from and to are the chains (\"none\" when off).",
        "rate": RATE,
        "pairs": list,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The kept file and the one eq.rs makes now agree: the same keys, lengths, strings and flags, and numbers within 1e-9
/// (relative above 1).
fn alike(kept: &Value, now: &Value, at: &str) {
    const AGAIN: &str = "if eq.rs changed on purpose, write the vectors again (cargo test -p stash-core \
                         --lib eq::vectors::write_the_vectors -- --ignored) and update every pin";
    match (kept, now) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            assert!(
                (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0),
                "eq-vectors.json{at} is {a}, eq.rs makes {b}: {AGAIN}"
            );
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "eq-vectors.json{at}'s length: {AGAIN}");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                alike(a, b, &format!("{at}[{i}]"));
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert!(a.keys().eq(b.keys()), "eq-vectors.json{at}'s keys: {AGAIN}");
            for (key, a) in a {
                alike(a, &b[key], &format!("{at}.{key}"));
            }
        }
        _ => assert_eq!(kept, now, "eq-vectors.json{at}: {AGAIN}"),
    }
}

#[test]
fn the_committed_vectors_are_what_eq_rs_computes() {
    let kept = std::fs::read(PATH).expect("tests/fixtures/eq-vectors.json is there");
    assert_eq!(
        hex(&crate::link::crypto::sha256(&kept)),
        SHA256,
        "eq-vectors.json is not the pinned copy (the Android and web copies pin the same SHA-256)"
    );
    let now = vectors();
    if kept == now.as_bytes() {
        return;
    }
    let kept: Value = serde_json::from_slice(&kept).unwrap();
    let now: Value = serde_json::from_str(&now).unwrap();
    alike(&kept, &now, "");
}

#[test]
#[ignore = "writes tests/fixtures/eq-vectors.json again, after a deliberate change to eq.rs"]
fn write_the_vectors() {
    std::fs::write(PATH, vectors()).expect("tests/fixtures can be written");
}
