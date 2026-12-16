//! The catch-up of like origins (stash-player `docs/sync-v1.md` §7.1 rule 10), as the covers' catch-up (`engine_covers.rs`):
//! a record saved before origins were kept read the log's likes without them, so this computer would show another device's
//! service likes as Stash likes for good. Once, from `likes_upto` to `seen`, the log is read again for `like` ops alone (past a
//! compaction, the snapshot's likes), and they **fill** (rule 4's fill alone: never a newer or older record, never a song it
//! lacks) the base, the view and the library (where it holds that song's like with unknown origins).
//!
//! Saved after each page. What can't be opened or read is passed over (it stays unknown); any other failure ends the catch-up
//! where it got to, for the next run; only a key to settle or this device removed stops the run.

use super::covers_run::stops;
use super::*;
use crate::link::mirror::merge::fill_likes;
use crate::link::mirror::view::{ViewLike, fill_view_likes};

impl<H: Host> Run<'_, H> {
    pub(super) fn catch_up_likes(&mut self) -> R<()> {
        match self.catch_up_like_pages() {
            Err(stop) if stops(&stop) => Err(stop),
            // Where it got to is kept: the next run reads on from there.
            _ => Ok(()),
        }
    }

    fn catch_up_like_pages(&mut self) -> R<()> {
        for _ in 0..LOG_PAGES {
            if self.r.likes_upto >= self.r.seen {
                break;
            }
            let path = format!("/spaces/{}/log/after/{}", self.sid(), self.r.likes_upto);
            let page = match self.call("GET", &path, None, None) {
                Ok((_, page)) => page,
                Err(Stop::Api(r)) if r.code == "snapshot" => {
                    self.info = self.space()?;
                    let meta = self.info["snapshot"].clone();
                    if meta["parts"].as_i64().unwrap_or(0) < 1 {
                        return Err(Stop::Api(r));
                    }
                    self.catch_up_like_snapshot(&meta)?;
                    self.save()?;
                    continue;
                }
                Err(e) => return Err(e),
            };
            let entries = page["entries"].as_array().cloned().unwrap_or_default();
            let mut upto = self.r.likes_upto;
            let mut reads: Vec<LikeRec<MSong>> = Vec::new();
            for x in &entries {
                let (Some(seq), Some(device), Some(server_at), Ok(env)) =
                    (x["seq"].as_i64(), x["device"].as_str(), x["serverAt"].as_i64(), serde_json::from_value::<Envelope>(x["env"].clone()))
                else {
                    continue;
                };
                if seq <= upto {
                    continue;
                }
                // Past what the pull has seen: the catch-up is done (the pull reads on from there, with origins).
                if seq > self.r.seen {
                    upto = self.r.seen;
                    break;
                }
                // One that won't open or read (a key no longer held, a changed byte, a newer format) is passed over.
                if let Some(key) = self.data_key(env.e)
                    && let Some((who, ops)) = open(&key, self.sid(), place::LOG, &env).ok().and_then(|doc| read_ops(&doc, self.wall()).ok())
                    && who == device
                {
                    for op in ops {
                        if let MirrorOp::Like { s, on, at, liked_on } = op
                            && !from_the_future(&at, server_at)
                        {
                            reads.push(LikeRec::new(s, on, at, liked_on));
                        }
                    }
                }
                upto = seq;
            }
            // The page's fills first; only then the mark that says they are done.
            self.fill_read_likes(&reads)?;
            self.r.likes_upto = upto;
            self.save()?;
            if page["more"].as_bool() != Some(true) || entries.is_empty() {
                break;
            }
        }
        self.r.likes_upto = self.r.likes_upto.max(self.r.seen);
        Ok(())
    }

    /// A snapshot read for its likes' origins alone (`catch_up_like_pages`). One that won't open or read, or is under a key this
    /// computer never held, is passed over: what it holds stays unknown.
    fn catch_up_like_snapshot(&mut self, meta: &Value) -> R<()> {
        let upto = meta["uptoSeq"].as_i64().unwrap_or(0);
        match self.fetch_snapshot(meta) {
            Ok(Some(st)) => {
                let reads: Vec<LikeRec<MSong>> =
                    st.likes.iter().map(|l| LikeRec::new(l.s.clone(), l.on, l.at.clone(), l.liked_on)).collect();
                self.fill_read_likes(&reads)?;
            }
            Ok(None) | Err(Stop::Bad(_) | Stop::Newer) => {}
            Err(e) => return Err(e),
        }
        self.r.likes_upto = self.r.likes_upto.max(upto);
        Ok(())
    }

    /// Like records read again: they fill the base and the view (rule 4's fill alone), and the library takes the origins of each
    /// base record filled where it holds that song's like unknown (rule 8: the computer receives a record's origins), unless the
    /// song changed here and was not sent yet.
    fn fill_read_likes(&mut self, reads: &[LikeRec<MSong>]) -> R<()> {
        if reads.is_empty() {
            return Ok(());
        }
        let (base, filled) = fill_likes(&self.r.base_likes, reads);
        let again: Vec<ViewLike> = reads
            .iter()
            .map(|r| ViewLike { s: r.s.clone(), on: r.on, at: r.at.clone(), seq: 0, liked_on: r.liked_on })
            .collect();
        fill_view_likes(&mut self.r.view.likes, &again);
        if self.joined_now(Kind::Likes) && applies(self.cfg.likes.dir) {
            let fills: Vec<(MSong, Origins)> = filled
                .iter()
                .filter(|i| !self.pending.as_ref().is_some_and(|p| p.has(&base[**i].s)))
                .filter_map(|i| Some((base[*i].s.clone(), base[*i].liked_on?)))
                .collect();
            // The library first: a run cut short reads these again, and fills what is still unknown.
            self.fill_likes_here(&fills)?;
        }
        self.r.base_likes = base;
        Ok(())
    }
}
