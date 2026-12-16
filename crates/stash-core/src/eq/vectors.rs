//! The equalizer's shared test vectors, `tests/fixtures/eq-vectors.json` (version 2): what this engine works out
//! (filter coefficients, curves, room, a burst through three chains, the order of a change's steps, the ten bands'
//! solve, Bass and Treble, the looks, the compare level, and the move from every app's version 1), written out so the
//! Android and web ports can prove they work out the same. The file is made here and checked here, so it never parts
//! from eq.rs unnoticed. After a deliberate change to eq.rs, write it again with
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
const SHA256: &str = "1a8394b2ff93c2b2f71619e693aee50c9dab6f8bb0c4a530da7d8ac1f8161458";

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
const BURST_CASES: [&str; 3] = [
    "android-preset-bass",
    "apo-example-headphone",
    "v2-look-bass-bass-plus-2-treble-minus-1",
];

const NOTES: [&str; 20] = [
    "Generated by stash-desktop crates/stash-core/src/eq/vectors.rs from crates/stash-core/src/eq.rs, the reference \
     engine of stash-eq v2 (the ten-band equalizer, the shared spec 14-eq-b-spec.md). The test \
     eq::vectors::the_committed_vectors_are_what_eq_rs_computes fails when this file and eq.rs part (numbers compared \
     to 1e-9, relative above 1, so another platform's last-bit differences in sin, cos or pow do not fail it); \
     eq::vectors::write_the_vectors (ignored) writes it again. Its SHA-256 is pinned in that test and in the Android \
     and web copies: a change lands in all three repos at once. Version 2 keeps every section of version 1 (now \
     worked out by the v2 engine: every chain that is not flat starts with the ten bands) and adds graphic_solve, \
     tone, looks, compare_level and migration.",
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
     0..floor(48*log2(rate/4)), each played filter's own hz (also a filter at 0 dB: the ten band centres, 105 and \
     6000 Hz are always among the points of a chain that is not flat) and rate/2 (points above rate/2 dropped, sorted, \
     duplicates removed); the largest of those, and for every point other than the first and the last that is >= \
     both neighbours, a golden-section search for the highest value on ln(hz) between those neighbours (ratio \
     (sqrt(5)-1)/2, 40 rounds, the larger of the last two values). A port with another search agrees to about 1e-6 dB; \
     to match to 1e-9, port this one.",
    "Room (eq.rs room_db): 0 when flat (off, or every band, Bass and Treble at 0 and no correction); otherwise max(peak_db > 0.05 \
     ? peak_db + 1 : 0, -preamp_db, 0), preamp_db being the set's own preamp (an APO file's Preamp lines added up). A \
     positive preamp is never applied. preamp_gain = 10^(-room_db/20), multiplied into the samples before the first \
     filter. Every song at the four rates (and at an unknown rate) gets this one room; a file at another rate whose \
     own curve, without the filters it leaves out, rises higher gets max(room_db, its peak + 1).",
    "Chain (eq.rs Eq::slots): every chain that is not flat is, in order, the ten bands (g0..g9, peaks at their solved \
     gains, see graphic_solve), Bass (a low shelf at 105 Hz Q 0.71) and Treble (a high shelf at 6000 Hz Q 0.71), each \
     -6..+6 dB in steps of 0.5, then the desktop's correction (c0..), where the ports will put phase 3's headphone \
     filters. All twelve are there at 0 dB when not set, so cases.*.filters list them; at 0 dB a filter changes \
     nothing (b == a exactly). The desktop's version 1 Bass and Treble less/as-is/more were -4/0/+4 and -3/0/+3 dB of \
     these same shelves: the desktop-tone-* cases are those states.",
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
     preamp_gain and db are the values as sent, both rounded to 9 decimals (a filter's width is written with 9 \
     decimals too, its frequency with 3).",
    "Smoothing rule: no moment of a change is louder than the room allows. Same filters (kinds, hz, widths): the \
     preamp first goes down to the lower of the two gains (lower still while a steep shelf changes: a shelf with Q \
     > 0.72, a slope > 1 or a width in octaves, as low as the highest peak of the in-between states, filter by filter \
     in send order, plus 1 dB needs) and is waited for; then the filters whose gain falls, then those whose gain \
     rises, in one send; then, after a wait of 0, the preamp up to its new gain. Other filters: down to flat (every \
     filter to 0 dB, preamp to 1) and a wait, the new chain written at flat, then up as above. From nothing: written \
     at flat, then up. To nothing: down to flat, a wait, then frames only. Nothing to change: no steps.",
    "Graphic solve (eq.rs solve; graphic_solve): the sliders are targets t[0..9] at hz [31.25, 62.5, 125, 250, 500, \
     1000, 2000, 4000, 8000, 16000], -12..+12 dB in steps of 0.5. g = t; then exactly 8 rounds, each: R[j] = the sum \
     over k = 0..9 in order (starting from 0) of the dB at hz[j] of peak k (RBJ, gain g[k], Q sqrt(2) = \
     1.4142135623730951) at 48000 Hz, every filter's coefficients from that round's g; then g[j] = (g[j] + t[j]) - R[j] \
     for every j, all from the same R. After the 8 rounds each g is clamped to -18..+18. The peaks then play at g, at \
     every stream rate (no solve per rate). All-zero targets give exactly all-zero gains. gains_by_round lists g after \
     each round, before the clamp; heard_db is the ten peaks' curve at the ten centres at 48 kHz.",
    "Steps: a slider value v (bands -12..12, Bass and Treble -6..6) is kept as round(v*2)/2 clamped to its range, \
     rounding a half away from zero, and never -0.",
    "Tone (tone): Bass and Treble pairs alone (bands at 0): the two shelves' coefficients at each room rate, the curve \
     at 48 kHz on grid_hz (the whole chain: at 0 dB the ten peaks add exactly 0), the peak, the room and the preamp gain.",
    "Looks (looks): the built-in looks, ids kept and never shown, names the copy, in the order shown. A look sets the ten \
     bands only. A saved look: a name of 1 to 24 characters (trimmed), at most 12. The look shown is the one chosen \
     last while its bands are still exactly these, else the first built-in then saved look with exactly these bands, \
     else none (custom).",
    "Compare level (eq.rs Eq::compare_db; compare_level): C(f) = the whole chain's curve at 48 kHz in dB (its sum in \
     chain order, as response_db) minus room_db; L = 10*log10(S/120), S the sum over grid_hz in order (k = 0..119, \
     starting from 0) of 10^(C(f)/10); then min(L, 0). 0 when flat. While held, every filter goes to 0 dB and the \
     preamp to 10^(L/20) (compare_gain) instead of the room's gain; the change is a glide like any other (smoothing \
     compare-hold, compare-release).",
    "Migration (migration): Android and web version 1 (5 peaks Q 1 at 60/230/910/3600/14000 Hz, Android's bass a low \
     shelf 100 Hz Q 0.7 at 0..+15 dB, the web's a low shelf 100 Hz slope 1 at -12..+12 dB, a preamp): old_curve_db = \
     the 5 peaks then the shelf, summed in that order, in dB at the ten centres at 48 kHz (the preamp left out); \
     bands = each rounded to 0.5 (round(x*2)/2, a half away from zero; no value here is a half) and clamped to \
     -12..+12, never -0; Bass = Treble = 0; look = the first built-in look whose bands equal these exactly, else null; \
     on kept; the preamp dropped. Desktop version 1: Bass less/as-is/more = -4/0/+4 dB, Treble -3/0/+3 dB (the same \
     shelves, so the sound is unchanged), bands flat, look flat, on and the APO file kept.",
    "Desktop safety (eq.rs SAFETY, desktop only): after every filter, FFmpeg acompressor as a peak catcher with no \
     delay: gain exactly 1 below -0.3 dBFS (a hard knee), 20:1 above from the sample that goes over, no makeup gain, \
     in the path only while the equalizer changes something. The ports keep their own phase 1 limiter.",
];

/// A JSON value written in a fixed order, numbers in the shortest form that reads back to the same double.
enum J {
    Null,
    Bool(bool),
    Int(i64),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl<T: Into<J>> From<Option<T>> for J {
    fn from(value: Option<T>) -> J {
        value.map_or(J::Null, Into::into)
    }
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
            J::Null => out.push_str("null"),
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
        "version": 2u32,
        "generated_by": "stash-desktop crates/stash-core/src/eq/vectors.rs (test eq::vectors::write_the_vectors; \
                         checked by eq::vectors::the_committed_vectors_are_what_eq_rs_computes)",
        "engine": "stash-desktop crates/stash-core/src/eq.rs",
        "notes": NOTES.to_vec(),
        "constants": constants(),
        "coefficients": coefficients(),
        "cases": cases_json(&cases),
        "burst": burst(&cases),
        "smoothing": smoothing(&cases),
        "graphic_solve": graphic_solve(),
        "tone": tone_pairs(),
        "looks": looks(),
        "compare_level": compare_level(),
        "migration": migration(),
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
        "bass": obj! {
            "kind": "low-shelf", "hz": BASS.0, "q": BASS.1, "most_db": TONE_MOST, "step_db": STEP_DB,
            "v1_step_db": V1_TONE_DB.0,
        },
        "treble": obj! {
            "kind": "high-shelf", "hz": TREBLE.0, "q": TREBLE.1, "most_db": TONE_MOST, "step_db": STEP_DB,
            "v1_step_db": V1_TONE_DB.1,
        },
        "graphic": obj! {
            "kind": "peak", "hz": GRAPHIC_HZ.to_vec(), "q": GRAPHIC_Q, "most_db": BAND_MOST, "step_db": STEP_DB,
            "solve_rounds": SOLVE_ROUNDS, "solve_rate": SOLVE_RATE, "solved_most_db": SOLVED_MOST,
        },
        "compare_grid": "grid_hz: 20*2^(k/12) Hz, k = 0..119, at 48000 Hz",
        "looks_most": MOST_LOOKS,
        "look_name_most": LOOK_NAME_MOST,
        "desktop_safety": obj! {"filter": SAFETY, "threshold_dbfs": SAFETY_DBFS},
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

/// Version 1's tone words for a dB of Bass (`step` 4) or Treble (`step` 3).
fn tilt_name(db: f64, step: f64) -> &'static str {
    if db == -step {
        "less"
    } else if db == step {
        "more"
    } else {
        assert_eq!(db, 0.0, "a version 1 tone is less, as is or more");
        "as-is"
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

fn with(correction: Option<Correction>, bass: f64, treble: f64) -> Eq {
    Eq {
        on: true,
        bass,
        treble,
        correction,
        ..Eq::default()
    }
}

/// On, with these bands, Bass and Treble.
fn v2(bands: [f64; 10], bass: f64, treble: f64) -> Eq {
    Eq {
        on: true,
        bands,
        bass,
        treble,
        ..Eq::default()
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
        with(None, 0.0, 0.0),
    )];
    for (id, name, gains) in ANDROID_PRESETS {
        cases.push(case(
            format!("android-preset-{id}"),
            format!(
                "Android's built-in preset \"{name}\" (PresetCatalog.kt): the 5 peaks, the 100 Hz shelf at 0 dB, no \
                 preamp."
            ),
            with(Some(android(gains, 0.0, 0.0)), 0.0, 0.0),
        ));
    }
    for (name, about, gains, bass, preamp) in ANDROID_EXTREMES {
        cases.push(case(
            name.into(),
            about.into(),
            with(Some(android(gains, bass, preamp)), 0.0, 0.0),
        ));
    }
    for (id, name, gains, preamp, bass) in WEB_PRESETS {
        cases.push(case(
            format!("web-preset-{id}"),
            format!(
                "The web player's preset \"{name}\" (eq.ts): the 5 peaks, the 100 Hz Web Audio shelf at {bass} dB, \
                 its preamp of {preamp} dB."
            ),
            with(Some(web(gains, bass, preamp)), 0.0, 0.0),
        ));
    }
    let (bass_step, treble_step) = V1_TONE_DB;
    for bass in [-bass_step, 0.0, bass_step] {
        for treble in [-treble_step, 0.0, treble_step] {
            cases.push(case(
                format!(
                    "desktop-tone-bass-{}-treble-{}",
                    tilt_name(bass, bass_step),
                    tilt_name(treble, treble_step)
                ),
                "The desktop's version 1 Bass and Treble (Less / As is / More: -4/0/+4 and -3/0/+3 dB) as version 2 \
                 plays them, bands flat, no correction."
                    .into(),
                with(None, bass, treble),
            ));
        }
    }
    let v2_cases: [(&str, &str, Eq); 4] = [
        (
            "v2-look-warm",
            "The built-in look Warm alone.",
            v2(BUILT_IN[2].2, 0.0, 0.0),
        ),
        (
            "v2-look-bass-bass-plus-2-treble-minus-1",
            "The built-in look Bass, Bass +2 dB and Treble -1 dB.",
            v2(BUILT_IN[1].2, 2.0, -1.0),
        ),
        (
            "v2-all-plus-6",
            "Every band at +6 dB: the solve's gains give about +6 everywhere, so the room is about 7 dB.",
            v2([6.0; 10], 0.0, 0.0),
        ),
        (
            "v2-zigzag-tones-max",
            "Bands alternating +12 and -12 from 31 Hz, Bass +6, Treble -6: the solve's clamp and the most a curve \
             can ask.",
            v2(
                std::array::from_fn(|j| if j % 2 == 0 { 12.0 } else { -12.0 }),
                6.0,
                -6.0,
            ),
        ),
    ];
    for (name, about, eq) in v2_cases {
        cases.push(case(name.into(), about.into(), eq));
    }
    cases.push(Case {
        name: "apo-example-headphone".into(),
        about: "A made-up headphone correction shaped like a ParametricEQ file (invented values), read by eq.rs \
                read_apo; Bass and Treble as is."
            .into(),
        eq: with(Some(headphone()), 0.0, 0.0),
        apo: Some((HEADPHONE_FILE, HEADPHONE)),
    });
    cases.push(case(
        "apo-example-headphone-bass-more".into(),
        "The made-up headphone correction with Bass at More.".into(),
        with(Some(headphone()), 4.0, 0.0),
    ));
    cases.push(Case {
        name: "apo-conversions".into(),
        about: "A made-up APO file with every width APO gives (Q, BW Oct, slope in dB) and LS/HS corners, read by \
                eq.rs read_apo; Bass and Treble as is."
            .into(),
        eq: with(
            Some(read_apo(CONVERSIONS.as_bytes(), CONVERSIONS_FILE).unwrap()),
            0.0,
            0.0,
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
    let grid = compare_grid();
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
        "bands": eq.bands.to_vec(),
        "tone": obj! {"bass": eq.bass, "treble": eq.treble},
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
        "about": "Filter sets as eq.rs plays them at 48 kHz: filters in chain order (the ten bands at their solved \
                  gains, Bass, Treble, then the set's own as the desktop's correction), the curve on grid_hz, the \
                  peak, the room and the preamp gain eq.rs applies. bands are the sliders, tone Bass and Treble in dB.",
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
        0.0,
        0.0,
    ));
    let held = find(cases, "v2-look-bass-bass-plus-2-treble-minus-1")
        .eq
        .clone();
    let pairs: Vec<(&str, &str, Option<Chain>, Option<Chain>)> = vec![
        (
            "bass-less-to-more",
            "More room: the preamp goes down first and is waited for, then Bass rises.",
            Some(tone(-4.0, 0.0)),
            Some(tone(4.0, 0.0)),
        ),
        (
            "bass-more-to-less",
            "Less room: Bass falls first, then (after a wait of 0) the preamp goes up.",
            Some(tone(4.0, 0.0)),
            Some(tone(-4.0, 0.0)),
        ),
        (
            "headphone-bass-more-treble-less-to-bass-less-treble-more",
            "The same filters, one falling and one rising: the falling one is sent first.",
            Some(phones(4.0, -3.0)),
            Some(phones(-4.0, 3.0)),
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
        (
            "look-warm-to-vocal",
            "Another look: the same twelve filters, so by commands alone; the solved gains that fall go first.",
            Some(plan(&v2(BUILT_IN[2].2, 0.0, 0.0))),
            Some(plan(&v2(BUILT_IN[4].2, 0.0, 0.0))),
        ),
        (
            "compare-hold",
            "Hold to compare: every filter to 0 dB and the preamp to the compare level, as any change.",
            Some(plan(&held)),
            Chain::compare(&held, Some(RATE)),
        ),
        (
            "compare-release",
            "Let go: back to the equalizer, as any change.",
            Chain::compare(&held, Some(RATE)),
            Some(plan(&held)),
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

/// The ten bands' labels, as the apps show them.
const LABELS: [&str; 10] = [
    "31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];

/// The whole chain's curve at 48 kHz on the grid, in dB: 0 everywhere when flat.
fn response(eq: &Eq) -> Vec<f64> {
    let rate = f64::from(RATE);
    let filters: Vec<Biquad> = Chain::plan(eq, Some(RATE)).map_or(Vec::new(), |c| {
        c.slots.iter().map(|s| s.band.biquad(rate)).collect()
    });
    grid()
        .iter()
        .map(|&hz| {
            if filters.is_empty() {
                0.0
            } else {
                filters.iter().map(|f| f.db_at(hz, rate)).sum::<f64>()
            }
        })
        .collect()
}

/// The peak, the room and the preamp gain of an equalizer, as fields to add.
fn room_fields(out: J, eq: &Eq) -> J {
    out.and("peak_db", eq.peak_db())
        .and("room_db", eq.room_db())
        .and(
            "preamp_gain",
            Chain::plan(eq, Some(RATE)).map_or(1.0, |c| c.gain),
        )
}

/// eq.rs `solve`, keeping the gains after each round (before the clamp).
fn solve_by_round(targets: &[f64; 10]) -> Vec<[f64; 10]> {
    let mut gains = *targets;
    let mut rounds = Vec::new();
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
        rounds.push(gains);
    }
    let last = rounds
        .last()
        .unwrap()
        .map(|g| g.clamp(-SOLVED_MOST, SOLVED_MOST));
    assert_eq!(last, solve(targets), "the vectors' solve is eq.rs's");
    rounds
}

fn graphic_solve() -> J {
    let mut sets: Vec<(String, String, [f64; 10])> = BUILT_IN
        .iter()
        .map(|(id, name, bands)| {
            (
                format!("look-{id}"),
                format!("The built-in look {name}."),
                *bands,
            )
        })
        .collect();
    let zigzag = |first: f64| -> [f64; 10] {
        std::array::from_fn(|j| if j % 2 == 0 { first } else { -first })
    };
    for (name, about, bands) in [
        ("all-plus-6", "Every band at +6 dB.", [6.0; 10]),
        ("all-plus-12", "Every band at its top, +12 dB.", [12.0; 10]),
        (
            "all-minus-12",
            "Every band at its bottom, -12 dB.",
            [-12.0; 10],
        ),
        (
            "alternating-plus-12-from-31",
            "+12, -12, +12, ... from 31 Hz: more than overlapping bands can give; the gains are clamped to 18.",
            zigzag(12.0),
        ),
        (
            "alternating-minus-12-from-31",
            "-12, +12, -12, ... from 31 Hz.",
            zigzag(-12.0),
        ),
        (
            "mixed-halves",
            "A curve of the listener's own, with half steps.",
            [0.5, -1.5, 3.0, -0.5, 0.0, 2.5, -4.0, 1.0, 6.5, -12.0],
        ),
    ] {
        sets.push((name.into(), about.into(), bands));
    }
    for (j, label) in LABELS.iter().enumerate() {
        let mut one = [0.0; 10];
        one[j] = 12.0;
        sets.push((
            format!("single-{label}-plus-12"),
            format!("The {label} band alone at +12 dB."),
            one,
        ));
    }
    for (j, label) in [(0, "31"), (9, "16k")] {
        let mut one = [0.0; 10];
        one[j] = -12.0;
        sets.push((
            format!("single-{label}-minus-12"),
            format!("The {label} band alone at -12 dB."),
            one,
        ));
    }
    let list: Vec<J> = sets
        .iter()
        .map(|(name, about, targets)| {
            let rounds = solve_by_round(targets);
            let gains = solve(targets);
            let eq = v2(*targets, 0.0, 0.0);
            let heard: Vec<f64> = GRAPHIC_HZ
                .iter()
                .map(|&hz| {
                    graphic_bands(&gains)
                        .iter()
                        .map(|b| b.response_db(hz, SOLVE_RATE))
                        .sum::<f64>()
                })
                .collect();
            let out = obj! {
                "name": name.as_str(),
                "about": about.as_str(),
                "targets": targets.to_vec(),
                "gains": gains.to_vec(),
                "gains_by_round": rounds.iter().map(|r| r.to_vec()).collect::<Vec<Vec<f64>>>(),
                "heard_db": heard,
                "response_db": response(&eq),
            };
            room_fields(out, &eq)
        })
        .collect();
    obj! {
        "about": "The ten sliders (targets) solved to the peaks' gains (see notes), the curve heard at the ten centres \
                  and on grid_hz at 48 kHz (the whole chain: bands alone, Bass and Treble at 0), and the room of that \
                  equalizer.",
        "hz": GRAPHIC_HZ.to_vec(),
        "labels": LABELS.to_vec(),
        "q": GRAPHIC_Q,
        "rate": SOLVE_RATE,
        "rounds": SOLVE_ROUNDS,
        "solved_most_db": SOLVED_MOST,
        "list": list,
    }
}

fn tone_pairs() -> J {
    let pairs = [
        (-6.0, -6.0),
        (-6.0, 6.0),
        (6.0, -6.0),
        (6.0, 6.0),
        (0.5, 0.0),
        (0.0, -0.5),
        (2.0, -1.0),
        (-4.0, 0.0),
        (0.0, 3.0),
        (-2.5, 4.5),
    ];
    let list: Vec<J> = pairs
        .iter()
        .map(|&(bass, treble)| {
            let eq = v2([0.0; 10], bass, treble);
            let shelves: Vec<J> = [
                ("bass", tone(Kind::LowShelf, BASS, bass)),
                ("treble", tone(Kind::HighShelf, TREBLE, treble)),
            ]
            .iter()
            .map(|(id, band)| {
                let by_rate = J::Obj(
                    RATES_HZ
                        .iter()
                        .map(|&r| {
                            (
                                r.to_string(),
                                J::from(normalised(band, f64::from(r)).to_vec()),
                            )
                        })
                        .collect(),
                );
                band_json(band)
                    .and("id", *id)
                    .and("b0_b1_b2_a1_a2_by_rate", by_rate)
            })
            .collect();
            let out = obj! {
                "name": format!("bass-{bass}-treble-{treble}"),
                "bass": bass,
                "treble": treble,
                "shelves": shelves,
                "response_db": response(&eq),
            };
            room_fields(out, &eq)
        })
        .collect();
    obj! {
        "about": "Bass and Treble alone (bands at 0): each shelf's coefficients at every room rate (b0, b1, b2, a1, \
                  a2, divided by a0), the curve at 48 kHz on grid_hz, the peak, the room and the preamp gain.",
        "list": list,
    }
}

fn looks() -> J {
    let built_in: Vec<J> = BUILT_IN
        .iter()
        .map(|(id, name, bands)| obj! {"id": *id, "name": *name, "bands": bands.to_vec()})
        .collect();
    let mut warm_moved = BUILT_IN[2].2;
    warm_moved[0] += 0.5;
    let saved = vec![Look {
        id: "my-0001".into(),
        name: "Late night".into(),
        bands: BUILT_IN[2].2,
    }];
    let shown: Vec<J> = [
        ("Warm's bands, nothing chosen", BUILT_IN[2].2, None),
        ("Warm's bands, Warm chosen", BUILT_IN[2].2, Some("warm")),
        (
            "Warm's bands, the saved look with the same bands chosen",
            BUILT_IN[2].2,
            Some("my-0001"),
        ),
        (
            "Warm with 31 Hz moved +0.5, Warm chosen before",
            warm_moved,
            Some("warm"),
        ),
        ("All 0, nothing chosen", [0.0; 10], None),
        (
            "Bass's bands, Vocal chosen before",
            BUILT_IN[1].2,
            Some("vocal"),
        ),
    ]
    .iter()
    .map(|(about, bands, chosen)| {
        let eq = Eq {
            look: chosen.map(str::to_string),
            ..v2(*bands, 0.0, 0.0)
        };
        obj! {
            "about": *about,
            "bands": bands.to_vec(),
            "chosen": chosen.map(str::to_string),
            "shown": eq.look_of(&saved),
        }
    })
    .collect();
    obj! {
        "about": "The built-in looks in the order shown (ids kept, names the copy), and which look is shown for some \
                  bands, with one saved look (saved) whose bands are Warm's.",
        "built_in": built_in,
        "saved_most": MOST_LOOKS,
        "name_most": LOOK_NAME_MOST,
        "saved": saved
            .iter()
            .map(|l| obj! {"id": l.id.as_str(), "name": l.name.as_str(), "bands": l.bands.to_vec()})
            .collect::<Vec<J>>(),
        "shown": shown,
    }
}

fn compare_level() -> J {
    let mut states: Vec<(String, Eq)> = BUILT_IN
        .iter()
        .map(|(id, _, bands)| (format!("look-{id}"), v2(*bands, 0.0, 0.0)))
        .collect();
    let zigzag: [f64; 10] = std::array::from_fn(|j| if j % 2 == 0 { 12.0 } else { -12.0 });
    for (name, eq) in [
        ("all-plus-6", v2([6.0; 10], 0.0, 0.0)),
        ("all-minus-6", v2([-6.0; 10], 0.0, 0.0)),
        ("all-plus-12", v2([12.0; 10], 0.0, 0.0)),
        ("all-minus-12", v2([-12.0; 10], 0.0, 0.0)),
        ("alternating-plus-12-from-31", v2(zigzag, 0.0, 0.0)),
        ("bass-plus-6", v2([0.0; 10], 6.0, 0.0)),
        ("treble-minus-6", v2([0.0; 10], 0.0, -6.0)),
        ("bass-minus-6-treble-plus-6", v2([0.0; 10], -6.0, 6.0)),
        (
            "look-warm-bass-plus-2-treble-minus-1",
            v2(BUILT_IN[2].2, 2.0, -1.0),
        ),
        (
            "look-bass-bass-plus-2-treble-minus-1",
            v2(BUILT_IN[1].2, 2.0, -1.0),
        ),
        (
            "look-quiet-bass-plus-1.5-treble-plus-1.5",
            v2(BUILT_IN[5].2, 1.5, 1.5),
        ),
        (
            "mixed-halves-bass-minus-3",
            v2(
                [0.5, -1.5, 3.0, -0.5, 0.0, 2.5, -4.0, 1.0, 6.5, -12.0],
                -3.0,
                0.0,
            ),
        ),
    ] {
        states.push((name.into(), eq));
    }
    let list: Vec<J> = states
        .iter()
        .map(|(name, eq)| {
            let level = eq.compare_db();
            let held = Chain::compare(eq, Some(RATE));
            let out = obj! {
                "name": name.as_str(),
                "bands": eq.bands.to_vec(),
                "bass": eq.bass,
                "treble": eq.treble,
                "response_db": response(eq),
            };
            room_fields(out, eq)
                .and("compare_db", level)
                .and("compare_gain", held.map_or(1.0, |c| c.gain))
        })
        .collect();
    obj! {
        "about": "The compare level L (see notes) for equalizers of bands, Bass and Treble: response_db is the curve \
                  before the room; compare_gain the preamp while held, 10^(L/20), every filter at 0 dB.",
        "list": list,
    }
}

/// Android's or the web's version 1 curve at the ten centres at 48 kHz (the 5 peaks then the shelf), and the bands it
/// moves to.
fn from_five_bands(old: &Correction) -> (Vec<f64>, [f64; 10]) {
    let filters: Vec<Biquad> = old.bands.iter().map(|b| b.biquad(SOLVE_RATE)).collect();
    let curve: Vec<f64> = GRAPHIC_HZ
        .iter()
        .map(|&hz| filters.iter().map(|f| f.db_at(hz, SOLVE_RATE)).sum::<f64>())
        .collect();
    for x in &curve {
        assert!((x * 2.0).fract().abs() != 0.5, "no value is a half: {x}");
    }
    let bands = std::array::from_fn(|j| stepped(curve[j], BAND_MOST).unwrap());
    (curve, bands)
}

fn migration() -> J {
    let built_in_look = |bands: &[f64; 10]| {
        BUILT_IN
            .iter()
            .find(|(_, _, b)| b == bands)
            .map(|(id, _, _)| (*id).to_string())
    };
    let five =
        |name: String, on: bool, gains: [f64; 5], bass: f64, preamp: f64, old: Correction| {
            let (curve, bands) = from_five_bands(&old);
            obj! {
                "name": name,
                "v1": obj! {"on": on, "bands": gains.to_vec(), "bass": bass, "preamp": preamp},
                "old_curve_db": curve,
                "v2": obj! {
                    "on": on,
                    "bands": bands.to_vec(),
                    "bass": 0.0,
                    "treble": 0.0,
                    "look": built_in_look(&bands),
                },
            }
        };
    let mut android_states: Vec<(String, bool, [f64; 5], f64, f64)> = ANDROID_PRESETS
        .iter()
        .map(|(id, _, gains)| (format!("android-preset-{id}"), true, *gains, 0.0, 0.0))
        .collect();
    for (name, _, gains, bass, preamp) in ANDROID_EXTREMES {
        android_states.push((name.into(), true, gains, bass, preamp));
    }
    android_states.push((
        "android-custom-off".into(),
        false,
        [1.5, -2.0, 0.5, 3.0, -1.0],
        6.0,
        -3.0,
    ));
    android_states.push(("android-bass-only-7.5".into(), true, [0.0; 5], 7.5, 0.0));
    let android_list: Vec<J> = android_states
        .into_iter()
        .map(|(name, on, gains, bass, preamp)| {
            five(name, on, gains, bass, preamp, android(gains, bass, preamp))
        })
        .collect();
    let mut web_states: Vec<(String, bool, [f64; 5], f64, f64)> = WEB_PRESETS
        .iter()
        .map(|(id, _, gains, preamp, bass)| {
            (format!("web-preset-{id}"), true, *gains, *bass, *preamp)
        })
        .collect();
    web_states.push(("web-bands-max-bass-max".into(), true, [12.0; 5], 12.0, 0.0));
    web_states.push((
        "web-bands-min-bass-min".into(),
        true,
        [-12.0; 5],
        -12.0,
        0.0,
    ));
    web_states.push((
        "web-custom-off".into(),
        false,
        [-1.0, 2.5, 0.0, -3.5, 4.0],
        -2.0,
        -1.0,
    ));
    let web_list: Vec<J> = web_states
        .into_iter()
        .map(|(name, on, gains, bass, preamp)| {
            five(name, on, gains, bass, preamp, web(gains, bass, preamp))
        })
        .collect();
    // The desktop's: each version 1 record read by eq.rs Book::from_json, as the app reads its kept book.
    let mut desktop_list = Vec::new();
    for on in [true, false] {
        for bass in ["less", "as-is", "more"] {
            for treble in ["less", "as-is", "more"] {
                let file = on && bass == "more" && treble == "less";
                if !on && (bass, treble) != ("more", "as-is") {
                    continue;
                }
                let mut record = serde_json::json!({
                    "description": "Headphones (made up)", "on": on, "bass": bass, "treble": treble,
                });
                if file {
                    record["correction"] = serde_json::json!({
                        "name": "Made-up Headphone (test only)", "file": HEADPHONE_FILE, "source": HEADPHONE,
                    });
                }
                let book = serde_json::json!({"v": 1, "last": null, "outputs": {"wasapi/{made-up}": record}});
                let eq = Book::from_json(&book.to_string()).get("wasapi/{made-up}");
                desktop_list.push(obj! {
                    "name": format!("desktop-{}-bass-{bass}-treble-{treble}{}", if on { "on" } else { "off" }, if file { "-apo-file" } else { "" }),
                    "v1": obj! {"on": on, "bass": bass, "treble": treble, "apo_file": file},
                    "v2": obj! {
                        "on": eq.on,
                        "bands": eq.bands.to_vec(),
                        "bass": eq.bass,
                        "treble": eq.treble,
                        "look": eq.look.clone(),
                        "apo_file": eq.correction.is_some(),
                    },
                });
            }
        }
    }
    obj! {
        "about": "Version 1 states of each app and the version 2 they move to, once, on first read (see notes). \
                  Android's and the web's old_curve_db is the old curve at the ten centres before rounding.",
        "android": android_list,
        "web": web_list,
        "desktop": desktop_list,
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
