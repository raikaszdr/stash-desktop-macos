//! The library's orders: Library › Artists (A to Z, most songs, most played, played last, added last) and the table's
//! Last played and Liked columns with its liked songs only. Each on a library made here, with ties, songs never played, names in
//! any case and with accents, an artist who is only an album's, and pages read one after another.

use std::collections::{HashMap, HashSet};

use serde_json::json;
use stash_core::library::ArtistSort;
use stash_core::link::mirror::merge::PlayRec;
use stash_core::link::mirror::song::song_in;
use stash_core::table::{SortBy, TableAsk, TableRow};
use stash_core::{Library, NewTrack, Origin};

fn song(title: &str, artist: &str, album: &str, album_artist: Option<&str>, track_no: u32, added_at: i64) -> NewTrack {
    NewTrack {
        title: title.into(),
        artist: artist.into(),
        album_artist: album_artist.map(String::from),
        album: Some(album.into()),
        year: None,
        disc_no: 1,
        track_no,
        duration_ms: 200_000,
        isrc: None,
        origin: Origin::File,
        addon_id: None,
        locator: format!("C:/music/{artist}/{title}.flac"),
        codec: Some("flac".into()),
        sample_rate: Some(44_100),
        bit_depth: Some(16),
        added_at,
        file_size: Some(1),
        file_mtime: Some(1),
    }
}

/// Seven artists: two with two songs each ("Alpha", and "beta band" in lower case), "The Gamma" (by "gamma"), "Delta" (whose
/// file has gone: not on this computer), "Éclair" (an accent: after Z, as the A to Z list has it), "Zeta" (on a compilation),
/// and "Various Artists", the compilation's artist, with no song of their own. Plays at fixed times (ms), likes at fixed times.
fn library() -> (Library, HashMap<String, i64>) {
    let mut library = Library::open_in_memory().unwrap();
    library
        .add_tracks([
            song("b1", "beta band", "Beta LP", None, 1, 100),
            song("b2", "beta band", "Beta LP", None, 2, 300),
            song("a1", "Alpha", "Alpha LP", None, 1, 300),
            song("a2", "Alpha", "Alpha LP", None, 2, 100),
            song("g1", "The Gamma", "Gamma LP", None, 1, 300),
            song("d1", "Delta", "Delta LP", None, 1, 50),
            song("e1", "Éclair", "Éclair LP", None, 1, 50),
            song("z1", "Zeta", "Hits", Some("Various Artists"), 1, 20),
        ])
        .unwrap();
    let ids: HashMap<String, i64> = library
        .table_at(&TableAsk::default(), SortBy::Title, false, 0, 50)
        .unwrap()
        .into_iter()
        .map(|r| (r.title, r.id))
        .collect();
    assert_eq!(ids.len(), 8);
    // beta band: 3 plays, the last at 5000. Alpha: 3 plays, the last at 4000. The Gamma: one, at 5000 too. Éclair: one, at 3000.
    for (title, at) in [("b1", 1_000), ("b1", 2_000), ("b2", 5_000), ("a1", 1_100), ("a1", 1_200), ("a1", 4_000), ("g1", 5_000), ("e1", 3_000)] {
        assert!(library.record_play(ids[title], at).unwrap());
    }
    // Liked: b1 and g1 at the same moment, then z1, and a2 first of all.
    for (title, at) in [("a2", 10), ("z1", 20), ("g1", 30), ("b1", 30)] {
        assert!(library.set_liked(ids[title], true, at).unwrap());
    }
    // Delta's file is no longer there.
    assert_eq!(library.mark_missing("C:/music/Delta/", &HashSet::new(), 9).unwrap(), 1);
    (library, ids)
}

fn names(library: &Library, sort: ArtistSort, here: bool) -> Vec<String> {
    library.artists_sorted_at(0, 50, sort, here).unwrap().into_iter().map(|a| a.name).collect()
}

/// Every page of `size` read one after another, as the grid reads them: the same artists as one read, none twice.
fn paged(library: &Library, sort: ArtistSort, here: bool, size: usize) -> Vec<String> {
    let mut out = Vec::new();
    loop {
        let page = library.artists_sorted_at(out.len(), size, sort, here).unwrap();
        let last = page.len() < size;
        out.extend(page.into_iter().map(|a| a.name));
        if last {
            return out;
        }
    }
}

const ALL: [ArtistSort; 5] = [ArtistSort::Name, ArtistSort::Songs, ArtistSort::Plays, ArtistSort::Played, ArtistSort::Added];

#[test]
fn artists_come_in_each_order_ties_by_name_the_unknown_last() {
    let (library, _) = library();
    // A to Z as it always was: any case, "The" left out, an accented letter after Z (the name's sort key).
    assert_eq!(names(&library, ArtistSort::Name, false), ["Alpha", "beta band", "Delta", "The Gamma", "Various Artists", "Zeta", "Éclair"]);
    assert_eq!(library.artists_sorted_at(0, 50, ArtistSort::Name, false).unwrap(), library.artists_at(0, 50).unwrap());
    // Most songs: two each, then one each, then the album's artist with none; each tie in the A to Z order.
    assert_eq!(names(&library, ArtistSort::Songs, false), ["Alpha", "beta band", "Delta", "The Gamma", "Zeta", "Éclair", "Various Artists"]);
    // Most played: three each, then one each, then those never played.
    assert_eq!(names(&library, ArtistSort::Plays, false), ["Alpha", "beta band", "The Gamma", "Éclair", "Delta", "Various Artists", "Zeta"]);
    // Played last: beta band and The Gamma at the same moment, then Alpha and Éclair; never played after every one played.
    assert_eq!(names(&library, ArtistSort::Played, false), ["beta band", "The Gamma", "Alpha", "Éclair", "Delta", "Various Artists", "Zeta"]);
    // Added last: by their newest song (Alpha, beta band and The Gamma all at 300); the artist with no song of their own last.
    assert_eq!(names(&library, ArtistSort::Added, false), ["Alpha", "beta band", "The Gamma", "Delta", "Éclair", "Zeta", "Various Artists"]);

    // The rows are the same as A to Z gives them, only in another order (the album-only artist has an album and no song).
    let various = library.artists_sorted_at(0, 50, ArtistSort::Songs, false).unwrap().pop().unwrap();
    assert_eq!((various.name.as_str(), various.tracks, various.albums), ("Various Artists", 0, 1));
}

#[test]
fn pages_of_artists_in_any_order_skip_none_and_repeat_none() {
    let (library, _) = library();
    for sort in ALL {
        for here in [false, true] {
            let whole = names(&library, sort, here);
            for size in [1, 2, 3] {
                assert_eq!(paged(&library, sort, here, size), whole, "{sort:?}, here {here}, pages of {size}");
            }
            let set: HashSet<&String> = whole.iter().collect();
            assert_eq!(set.len(), whole.len(), "{sort:?}: an artist twice");
        }
    }
}

#[test]
fn on_this_computer_the_artists_are_those_with_a_file_here_in_each_order() {
    let (library, _) = library();
    // Delta's file has gone; the compilation's artist stays (their album has a file here).
    let here: Vec<String> = library.artists_here_at(0, 50).unwrap().into_iter().map(|a| a.name).collect();
    assert_eq!(here, ["Alpha", "beta band", "The Gamma", "Various Artists", "Zeta", "Éclair"]);
    for sort in ALL {
        let sorted = names(&library, sort, true);
        let mut a = sorted.clone();
        let mut b = here.clone();
        a.sort();
        b.sort();
        assert_eq!(a, b, "{sort:?}: the same artists as artists_here_at");
    }
    assert_eq!(names(&library, ArtistSort::Played, true), ["beta band", "The Gamma", "Alpha", "Éclair", "Various Artists", "Zeta"]);
    assert_eq!(names(&library, ArtistSort::Songs, true), ["Alpha", "beta band", "The Gamma", "Zeta", "Éclair", "Various Artists"]);
}

#[test]
fn another_devices_plays_count_for_no_order() {
    let mut library = Library::open_in_memory().unwrap();
    library.add_tracks([song("x", "Xenon", "X", None, 1, 1), song("y", "Yttrium", "Y", None, 1, 2)]).unwrap();
    // Yttrium's song played three times on the phone (the account's mirror), never here.
    let phone = |at: i64| PlayRec {
        s: song_in(&json!({ "title": "y", "artist": "Yttrium", "durationMs": 200_000 }), 1_800_000_000_000).unwrap(),
        played_at: at,
        origin: Some("d_phonephonephone".to_string()),
    };
    assert_eq!(library.mirror_add_plays(&[phone(1_000), phone(2_000), phone(3_000)]).unwrap(), 3);
    assert!(library.mirrored_plays_at(0, 10).unwrap().iter().all(|p| p.row.is_some()), "linked to the library's song");
    // Only this computer's plays count: none here, so both orders are A to Z.
    assert_eq!(names(&library, ArtistSort::Plays, false), ["Xenon", "Yttrium"]);
    assert_eq!(names(&library, ArtistSort::Played, false), ["Xenon", "Yttrium"]);
    let y = library.table_at(&TableAsk::default(), SortBy::Played, true, 0, 50).unwrap().into_iter().find(|r| r.title == "y").unwrap();
    assert_eq!((y.plays, y.last_played_ms), (0, None));
}

fn titles(rows: &[TableRow]) -> Vec<&str> {
    rows.iter().map(|r| r.title.as_str()).collect()
}

/// Every page of `size` of the table, one after another.
fn table_paged(library: &Library, ask: &TableAsk, by: SortBy, down: bool, size: usize) -> Vec<String> {
    let mut out = Vec::new();
    loop {
        let page = library.table_at(ask, by, down, out.len(), size).unwrap();
        let last = page.len() < size;
        out.extend(page.into_iter().map(|r| r.title));
        if last {
            return out;
        }
    }
}

#[test]
fn the_table_sorts_by_when_a_song_was_last_played_never_played_last_both_ways() {
    let (library, ids) = library();
    let all = TableAsk::default();
    let down = library.table_at(&all, SortBy::Played, true, 0, 50).unwrap();
    // b2 and g1 at the same moment: by artist (beta band, then gamma). The ones never played after, by artist.
    assert_eq!(titles(&down), ["b2", "g1", "a1", "e1", "b1", "a2", "d1", "z1"]);
    let up = library.table_at(&all, SortBy::Played, false, 0, 50).unwrap();
    assert_eq!(titles(&up), ["b1", "e1", "a1", "b2", "g1", "a2", "d1", "z1"]);
    // Each row says how many plays and when the last one was, as `plays` has them.
    let b1 = down.iter().find(|r| r.title == "b1").unwrap();
    assert_eq!((b1.plays, b1.last_played_ms), (2, Some(2_000)));
    let a2 = down.iter().find(|r| r.title == "a2").unwrap();
    assert_eq!((a2.plays, a2.last_played_ms), (0, None));
    // Pages across every boundary, and what plays from a row, in the same order.
    for size in [1, 3, 5] {
        assert_eq!(table_paged(&library, &all, SortBy::Played, true, size), titles(&down));
        assert_eq!(table_paged(&library, &all, SortBy::Played, false, size), titles(&up));
    }
    let from_third = library.table_ids(&all, SortBy::Played, true, 2, 100).unwrap();
    assert_eq!(from_third, ["a1", "e1", "b1", "a2", "d1", "z1"].map(|t| ids[t]));
}

#[test]
fn the_liked_songs_as_a_table_newest_like_first_with_their_plays() {
    let (library, ids) = library();
    let liked = TableAsk { liked: true, ..Default::default() };
    assert_eq!(library.table_count(&liked).unwrap(), 4);
    // Newest like first (b1 and g1 at the same moment: by artist); oldest first the other way.
    let down = library.table_at(&liked, SortBy::Liked, true, 0, 50).unwrap();
    assert_eq!(titles(&down), ["b1", "g1", "z1", "a2"]);
    assert!(down.iter().all(|r| r.liked && r.liked_at_ms.is_some()));
    assert_eq!(down[2].liked_at_ms, Some(20));
    let up = library.table_at(&liked, SortBy::Liked, false, 0, 50).unwrap();
    assert_eq!(titles(&up), ["a2", "z1", "b1", "g1"]);
    for size in [1, 3] {
        assert_eq!(table_paged(&library, &liked, SortBy::Liked, true, size), titles(&down));
    }
    assert_eq!(library.table_ids(&liked, SortBy::Liked, true, 0, 100).unwrap(), ["b1", "g1", "z1", "a2"].map(|t| ids[t]));
    // Any other column too, with the plays this computer counts.
    let plays = library.table_at(&liked, SortBy::Plays, true, 0, 50).unwrap();
    assert_eq!(titles(&plays), ["b1", "g1", "a2", "z1"]);
    assert_eq!(plays.iter().map(|r| r.plays).collect::<Vec<_>>(), [2, 1, 0, 0]);
    // With the text filter too.
    let found = TableAsk { liked: true, text: Some("Gamma".into()), ..Default::default() };
    assert_eq!(titles(&library.table_at(&found, SortBy::Liked, true, 0, 50).unwrap()), ["g1"]);
    // Without the filter, songs never liked come last either way.
    let all = library.table_at(&TableAsk::default(), SortBy::Liked, false, 0, 50).unwrap();
    assert_eq!(titles(&all)[..4], ["a2", "z1", "b1", "g1"]);
    assert!(all[4..].iter().all(|r| r.liked_at_ms.is_none()));
}
