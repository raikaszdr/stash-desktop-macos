// How long the library's orders take on a large library made up here (Library › Artists' orders, the table's Last played and
// Liked orders): a scratch library in the folder given (it must be empty or not there yet; nothing else is touched), with
// 60,000 songs by default, a play history and likes. Each question is asked several times and the median is said.
//
//     cargo run --release -p stash-core --example sort_timings -- C:\scratch\sort-timings [songs] [plays]
use std::collections::HashSet;
use std::time::Instant;

use stash_core::library::ArtistSort;
use stash_core::table::{SortBy, TableAsk};
use stash_core::{Library, NewTrack, Origin};

/// A small fixed random sequence (xorshift): the same library every run.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

fn median_ms(runs: usize, mut f: impl FnMut()) -> f64 {
    f(); // warm
    let mut t: Vec<f64> = (0..runs)
        .map(|_| {
            let at = Instant::now();
            f();
            at.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    t[runs / 2]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(dir) = args.first().map(std::path::PathBuf::from) else {
        eprintln!("usage: sort_timings <scratch folder> [songs] [plays]");
        std::process::exit(2);
    };
    let songs: usize = args.get(1).and_then(|n| n.parse().ok()).unwrap_or(60_000);
    let plays: usize = args.get(2).and_then(|n| n.parse().ok()).unwrap_or(150_000);
    if dir.exists() && std::fs::read_dir(&dir).map(|mut d| d.next().is_some()).unwrap_or(true) {
        eprintln!("{} is not empty: give a new folder", dir.display());
        std::process::exit(2);
    }
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("library.db");

    // Songs: artists with from 1 to 40 songs, albums of about 10, one in 15 on a compilation ("Various Artists 1..50"), added over
    // five years, a name in three in lower case, some with accents.
    let mut dice = Dice(0x5eed_1234_abcd_0001);
    let mut library = Library::open(&db).unwrap();
    let started = Instant::now();
    let mut tracks = Vec::with_capacity(songs);
    let (mut artist, mut left) = (0usize, 0u64);
    for n in 0..songs {
        if left == 0 {
            artist += 1;
            left = 1 + dice.below(40);
        }
        left -= 1;
        let name = match artist % 6 {
            0 => format!("the artist {artist}"),
            1 => format!("Élan {artist}"),
            _ => format!("Artist {artist}"),
        };
        let compilation = dice.below(15) == 0;
        tracks.push(NewTrack {
            title: format!("Song {n}"),
            artist: name.clone(),
            album_artist: compilation.then(|| format!("Various Artists {}", 1 + dice.below(50))),
            album: Some(if compilation { format!("Hits {}", dice.below(200)) } else { format!("{name} album {}", n / 10) }),
            year: Some(1960 + dice.below(65) as i32),
            disc_no: 1,
            track_no: (n % 10) as u32 + 1,
            duration_ms: 120_000 + dice.below(300_000),
            isrc: None,
            origin: Origin::File,
            addon_id: None,
            locator: format!("C:/scratch-music/{artist}/{n}.flac"),
            codec: Some("flac".into()),
            sample_rate: Some(44_100),
            bit_depth: Some(16),
            added_at: 1_640_000_000 + dice.below(5 * 365 * 86_400) as i64,
            file_size: Some(1),
            file_mtime: Some(1),
        });
    }
    library.add_tracks(tracks).unwrap();
    println!("{songs} songs by {artist} artists made in {:.1} s", started.elapsed().as_secs_f64());

    // Plays and likes, written straight into the scratch file in one go (as `record_play` and `set_liked` keep them): a
    // song in three is played at all, the popular ones much more.
    let started = Instant::now();
    {
        let mut conn = rusqlite::Connection::open(&db).unwrap();
        let tx = conn.transaction().unwrap();
        let ids: Vec<i64> = tx.prepare("SELECT id FROM tracks").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        let played: Vec<i64> = ids.iter().copied().filter(|_| dice.below(3) == 0).collect();
        let mut seen = HashSet::new();
        {
            let mut put = tx.prepare("INSERT OR IGNORE INTO plays(track_id, played_at_ms) VALUES (?1, ?2)").unwrap();
            for _ in 0..plays {
                // Squared: the first songs of the list are played far more often.
                let r = dice.below(1_000_000) as f64 / 1_000_000.0;
                let id = played[((r * r) * played.len() as f64) as usize];
                let at = 1_700_000_000_000 + dice.below(400 * 86_400_000) as i64;
                if seen.insert((id, at)) {
                    put.execute(rusqlite::params![id, at]).unwrap();
                }
            }
            let mut like = tx.prepare("UPDATE tracks SET liked_at_ms = ?2 WHERE id = ?1").unwrap();
            for id in &ids {
                if dice.below(12) == 0 {
                    like.execute(rusqlite::params![id, 1_700_000_000_000 + dice.below(400 * 86_400_000) as i64]).unwrap();
                }
            }
        }
        // No ANALYZE: the core never runs one, so the planner here is the one a listener's library has.
        tx.execute_batch(
            "UPDATE tracks SET play_count = (SELECT COUNT(*) FROM plays WHERE track_id = tracks.id),
                               last_played_at = (SELECT MAX(played_at_ms) / 1000 FROM plays WHERE track_id = tracks.id);",
        )
        .unwrap();
        tx.commit().unwrap();
        let count = |sql: &str| -> i64 { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
        println!(
            "{} plays of {} songs, {} likes, {} artists ({} with an album's credit only), written in {:.1} s",
            count("SELECT COUNT(*) FROM plays"),
            count("SELECT COUNT(DISTINCT track_id) FROM plays"),
            count("SELECT COUNT(*) FROM tracks WHERE liked_at_ms IS NOT NULL"),
            count("SELECT COUNT(*) FROM artists"),
            count("SELECT COUNT(*) FROM artists a WHERE NOT EXISTS (SELECT 1 FROM tracks t WHERE t.artist_id = a.id)"),
            started.elapsed().as_secs_f64()
        );
    }
    // Opened again, as the core opens it.
    drop(library);
    let library = Library::open(&db).unwrap();
    let artists: usize = library.counts().unwrap().artists as usize;

    println!("\nLibrary › Artists, a page of 120 (median of 7, ms):");
    println!("{:<10} {:>8} {:>8} {:>8} {:>8}", "order", "first", "last", "here 1st", "here last");
    for (name, sort) in [("A to Z", ArtistSort::Name), ("songs", ArtistSort::Songs), ("plays", ArtistSort::Plays), ("played", ArtistSort::Played), ("added", ArtistSort::Added)] {
        let at = |offset: usize, here: bool| median_ms(7, || {
            library.artists_sorted_at(offset, 120, sort, here).unwrap();
        });
        let last = artists.saturating_sub(120);
        println!("{name:<10} {:>8.1} {:>8.1} {:>8.1} {:>8.1}", at(0, false), at(last, false), at(0, true), at(last, true));
    }

    println!("\nThe table, a page of 200 (median of 7, ms):");
    println!("{:<26} {:>8} {:>8} {:>8}", "order", "first", "last", "ids 1000");
    let all = TableAsk::default();
    let liked = TableAsk { liked: true, ..Default::default() };
    let liked_n = library.table_count(&liked).unwrap();
    for (name, ask, by, down, n) in [
        ("title (before)", &all, SortBy::Title, false, songs),
        ("added, newest (before)", &all, SortBy::Added, true, songs),
        ("plays, most (before)", &all, SortBy::Plays, true, songs),
        ("last played, newest", &all, SortBy::Played, true, songs),
        ("last played, oldest", &all, SortBy::Played, false, songs),
        ("liked only, newest like", &liked, SortBy::Liked, true, liked_n),
        ("liked only, most played", &liked, SortBy::Plays, true, liked_n),
    ] {
        let page = |offset: usize| median_ms(7, || {
            library.table_at(ask, by, down, offset, 200).unwrap();
        });
        let ids = median_ms(7, || {
            library.table_ids(ask, by, down, 0, 1000).unwrap();
        });
        println!("{name:<26} {:>8.1} {:>8.1} {:>8.1}", page(0), page(n.saturating_sub(200)), ids);
    }
    println!("count of the liked songs: {:.1} ms", median_ms(7, || {
        library.table_count(&liked).unwrap();
    }));

    // The artists' play orders read from `plays` (as built) against the per-song columns kept beside them (`play_count`,
    // `last_played_at`): the order alone, a page of ids.
    let conn = rusqlite::Connection::open(&db).unwrap();
    let ids = |sql: &str| median_ms(7, || {
        conn.prepare_cached(sql).unwrap().query_map([], |r| r.get::<_, i64>(0)).unwrap().for_each(drop);
    });
    let from_plays = ids(
        "SELECT x.id FROM artists x LEFT JOIN (SELECT t.artist_id AS aid, COUNT(*) AS plays, MAX(p.played_at_ms) AS last
         FROM plays p JOIN tracks t ON t.id = p.track_id GROUP BY t.artist_id) pl ON pl.aid = x.id
         ORDER BY pl.last IS NULL, pl.last DESC, x.sort_key, x.id LIMIT 120",
    );
    let from_columns = ids(
        "SELECT x.id FROM artists x LEFT JOIN (SELECT artist_id AS aid, SUM(play_count) AS plays, MAX(last_played_at) AS last
         FROM tracks GROUP BY artist_id) pl ON pl.aid = x.id
         ORDER BY pl.last IS NULL, pl.last DESC, x.sort_key, x.id LIMIT 120",
    );
    println!("\nartists by last play, the order only: from plays {from_plays:.1} ms, from the songs' columns {from_columns:.1} ms");
}
