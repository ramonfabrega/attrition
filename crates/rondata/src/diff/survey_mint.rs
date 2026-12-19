//! **The night survey's mint** (`tools/survey.py`, the night of
//! 2026-12-18): a wide sample of lobbies, taken outside the gate, to say
//! what the population of first partings is. Nothing here is a battery:
//! no file it writes is declared, pinned or read by a test of the suite.
//!
//! One opt-in test. `RON_SURVEY_DRAFTS=<dir>` holds the client's idle
//! drafts, `s<NNN>.rcx` (`client --record … --headless --page-of … --set …
//! --seat … --team … --frame 1`); `RON_SURVEY_OUT=<dir>` receives
//! `s<NNN>-24000.rcx` for each draft not already minted there.
//! `RON_SURVEY_FIGHT=<id,id>` names the drafts that are asked for a
//! building and fighting human: the recipe the thirty-third's mint walks
//! ([`building_rule`], then [`fought_walk`] with [`WAR_FROM_START`] and
//! the toggle pair). A draft the recipe refuses, or whose walk panics, is
//! minted idle and its line says why. The rest are the sweep's file run to
//! the battery's length: the frame-0 leader package and a closing package,
//! no order between (item 5362).
//!
//! Each draft prints one line, `SURVEY <id> <kind> …`, which `survey.py`
//! reads: `idle`, `fight <packages> over <frame|None>`, `refused <why>`
//! (minted idle), or `error <why>` (nothing written).
//!
//! [`building_rule`]: super::held_out::building_rule
//! [`fought_walk`]: super::held_fought::fought_walk
//! [`WAR_FROM_START`]: super::held_fought::WAR_FROM_START

#[cfg(test)]
mod tests {
    use crate::diff::held_fought::{WAR_FROM_START, fought_walk};
    use crate::diff::held_out::{Toggle, building_rule};
    use crate::diff::held_thirty_third::{THIRTY_THIRD_FRAMES, THIRTY_THIRD_ROUND_LAST};
    use std::path::Path;

    /// A panic's message, for a line.
    fn said(p: Box<dyn std::any::Any + Send>) -> String {
        p.downcast_ref::<String>()
            .cloned()
            .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "a panic".into())
            .replace('\n', " ")
    }

    /// The fighting human's orders for one draft, or why there are none.
    fn fought(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
    ) -> Result<(Vec<crate::recgame::Order>, Option<i32>), String> {
        let built = crate::checksum::playback::recording_start(loaded, rec);
        let human = building_rule(&built, THIRTY_THIRD_ROUND_LAST)?;
        let w = fought_walk(
            loaded,
            rec,
            &human,
            THIRTY_THIRD_ROUND_LAST,
            WAR_FROM_START,
            Toggle::Pair,
        );
        Ok((w.orders, w.over))
    }

    #[test]
    fn the_survey_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SURVEY_DRAFTS"),
            std::env::var_os("RON_SURVEY_OUT"),
        ) else {
            eprintln!("skipping: RON_SURVEY_DRAFTS and RON_SURVEY_OUT name nothing");
            return;
        };
        let fight: Vec<String> = std::env::var("RON_SURVEY_FIGHT")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let mut ids: Vec<String> = std::fs::read_dir(&drafts)
            .expect("the drafts")
            .filter_map(Result::ok)
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                n.strip_suffix(".rcx").map(str::to_string)
            })
            .collect();
        ids.sort();
        for id in ids {
            let path = Path::new(&out).join(format!("{id}-{THIRTY_THIRD_FRAMES}.rcx"));
            if path.exists() {
                continue;
            }
            let draft = Path::new(&drafts).join(format!("{id}.rcx"));
            let mut rec = match crate::recgame::read(&draft.to_string_lossy()) {
                Ok(r) => r,
                Err(e) => {
                    println!("SURVEY {id} error the draft: {e}");
                    continue;
                }
            };
            let Some(leader) = crate::commands::decode(&rec.packages[0].data)
                .ok()
                .and_then(|c| c.first().cloned())
            else {
                println!("SURVEY {id} error no frame-0 package");
                continue;
            };
            let mut word = "idle".to_string();
            let mut orders = Vec::new();
            if fight.contains(&id) {
                let walked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    fought(&loaded, &rec)
                }));
                match walked {
                    Ok(Ok((o, over))) => {
                        word = format!("fight {} over {over:?}", o.len());
                        orders = o;
                    }
                    Ok(Err(e)) => word = format!("refused {}", e.replace('\n', " ")),
                    Err(p) => word = format!("refused panic: {}", said(p)),
                }
            }
            match crate::recgame::minted_packages(leader.clone(), &orders, THIRTY_THIRD_FRAMES) {
                Ok(p) => rec.packages = p,
                Err(e) => {
                    word = format!("refused mint: {e}");
                    rec.packages =
                        crate::recgame::minted_packages(leader, &[], THIRTY_THIRD_FRAMES)
                            .expect("the idle mint");
                }
            }
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            println!("SURVEY {id} {word}");
        }
    }
}
