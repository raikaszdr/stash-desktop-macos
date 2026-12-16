//! Where a like was made (stash-player `docs/sync-v1.md` §7.1, `likedOn`): in Stash itself, or on a service whose
//! Liked Songs list holds the song. A like's origins are one of three things, and every reader keeps them apart:
//!
//! - unknown (`None` where an `Option<Origins>` is kept): a like from before origins were kept, or from a writer that
//!   does not say. It counts as made in Stash wherever origins are compared or shown ([`counts_as`]).
//! - [`Origins::NONE`] (`[]` on the wire): liked, but in no place this reader knows (not in Stash, no service it
//!   names). Shown under All only, never hearted.
//! - a set of known names, kept in [`Origins::NAMES`]'s order, each once.
//!
//! In the library a liked track keeps them in `tracks.liked_on`: NULL unknown, else the set's [`Origins::bits`] (0 for
//! `[]`). A track not liked keeps NULL.

use serde_json::Value;

/// A set of the origins this reader knows ([`Origins::NAMES`]): one bit each, so a set is in their order and holds
/// each once whatever order it was read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Origins(u8);

impl Origins {
    /// The names this reader knows, in the order a set is written in.
    pub const NAMES: [&'static str; 4] = ["stash", "spotify", "youtube", "soundcloud"];
    /// Liked in no place this reader knows (`[]`).
    pub const NONE: Origins = Origins(0);
    pub const STASH: Origins = Origins(1);
    pub const SPOTIFY: Origins = Origins(2);
    pub const YOUTUBE: Origins = Origins(4);
    pub const SOUNDCLOUD: Origins = Origins(8);
    const ALL: u8 = 0b1111;

    /// The one origin `name` names, if this reader knows it (names are lower case, as written).
    pub fn of_name(name: &str) -> Option<Origins> {
        Self::NAMES
            .iter()
            .position(|n| *n == name)
            .map(|i| Origins(1 << i))
    }

    /// The set of the known names among `names`; unknown ones are passed over.
    pub fn of_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Origins {
        names
            .into_iter()
            .filter_map(Origins::of_name)
            .fold(Origins::NONE, Origins::with)
    }

    /// The set kept as `bits` (as the library keeps it); bits for no known name are let go.
    pub fn from_bits(bits: i64) -> Origins {
        Origins((bits & Self::ALL as i64) as u8)
    }

    /// The set as the library keeps it.
    pub fn bits(self) -> i64 {
        self.0 as i64
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether every origin of `other` is in this set.
    pub fn has(self, other: Origins) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn with(self, other: Origins) -> Origins {
        Origins(self.0 | other.0)
    }

    pub fn without(self, other: Origins) -> Origins {
        Origins(self.0 & !other.0)
    }

    /// The names in the set, in [`Origins::NAMES`]'s order.
    pub fn names(self) -> Vec<&'static str> {
        Self::NAMES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.0 & (1 << i) != 0)
            .map(|(_, n)| *n)
            .collect()
    }

    /// The set as written: an array of its names.
    pub fn json(self) -> Value {
        Value::from(self.names())
    }

    /// A `likedOn` as read (sync-v1 §7.1 rule 2): an array is known, its known names kept (each once, in order; `[]`
    /// and an array of names this reader does not know are [`Origins::NONE`]); anything else (absent, null, a
    /// string, an object) is unknown. The caller reads it only on a like that is on.
    pub fn read(v: Option<&Value>) -> Option<Origins> {
        let items = v?.as_array()?;
        Some(Origins::of_names(items.iter().filter_map(Value::as_str)))
    }
}

/// What a like's origins count as wherever they are compared or shown: an unknown one as made in Stash.
pub fn counts_as(o: Option<Origins>) -> Origins {
    o.unwrap_or(Origins::STASH)
}

/// Whether a like with these origins is the heart's: made in Stash, or unknown (counted as made in Stash).
pub fn hearted(o: Option<Origins>) -> bool {
    counts_as(o).has(Origins::STASH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn read_keeps_known_names_once_in_order() {
        let read = |v: Value| Origins::read(Some(&v)).map(Origins::names);
        assert_eq!(read(json!(["youtube", "stash", "youtube"])), Some(vec!["stash", "youtube"]));
        assert_eq!(read(json!(["tidal", "Spotify", "spotify", 3])), Some(vec!["spotify"]));
        assert_eq!(read(json!(["tidal"])), Some(vec![]));
        assert_eq!(read(json!([])), Some(vec![]));
        assert_eq!(read(json!(null)), None);
        assert_eq!(read(json!("stash")), None);
        assert_eq!(read(json!({"stash": true})), None);
        assert_eq!(Origins::read(None), None);
    }

    #[test]
    fn bits_round_trip_and_unknown_counts_as_stash() {
        let o = Origins::of_names(["soundcloud", "spotify"]);
        assert_eq!(Origins::from_bits(o.bits()), o);
        assert_eq!(o.json(), json!(["spotify", "soundcloud"]));
        assert_eq!(counts_as(None), Origins::STASH);
        assert!(hearted(None));
        assert!(!hearted(Some(Origins::NONE)));
        assert!(hearted(Some(Origins::STASH.with(Origins::YOUTUBE))));
        assert!(!hearted(Some(Origins::SPOTIFY)));
    }
}
