//! The golden record's staged input, interpreted into the simulation.
//!
//! `docs/DECISIONS.md` entry 41 §3 and `docs/INPUT.md` §11. The rules track
//! runs on a game staged from `rontrace.cmd` — one line per staged frame,
//! handed to `ConsoleWin::parse_cmd` at `Game::do_frame`'s entry — and this
//! is the side of that channel the harness owns: the script read back, its
//! lines parsed into the fixed cheat set entry 41 lists, and each one
//! applied to a `sim::Sim` through the entry point the original's own case
//! calls.
//!
//! **A cheat is a modelled input here, and that is deliberate.**
//! `docs/INPUT.md` §8 argued the other way — capture ground truth without
//! cheats, because a recording of a cheat-staged run cannot be replayed —
//! and entry 41 reverses it for this track: the set is small, listed, and
//! every member is a state poke with a named target. ~~No console command
//! issues an order at all~~ — **one does**: `bird` hands gaia's new bird an
//! air patrol (`docs/ORACLE.md`, "The channel's vocabulary"), and that
//! order is the bird's own patrol point in `sim::gaia`, never
//! `sim::orders`. The players' orders come from the `.rcx` through
//! [`crate::input`], and the two halves never overlap.
//!
//! What this module is not: `ConsoleWin::parse_cmd`. It re-derives the
//! argument grammar of the cases it implements and refuses everything else
//! by name, the way [`crate::input::Applied`] refuses a command kind.

use std::collections::BTreeMap;

use crate::diff::Built;
use crate::load::Loaded;
use sim::Pos;

/// One line of a `rontrace.cmd` script.
///
/// `<sim-frame> <text>`, `#` comments, a `!` prefix selecting the
/// console-only half of `run_cmd`'s two switches. Lines run in file order
/// and **a frame below its predecessor is clamped** — `rontrace.dll`'s own
/// rule, reproduced by [`Script::parse`] so the harness stages the lines on
/// the frames the original staged them on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub frame: i64,
    /// `!`-prefixed: `from_chat = 0`, the console-only half.
    pub console: bool,
    /// The line with its frame and any `!` removed.
    pub text: String,
}

/// The cheats the golden record is allowed to use (`docs/DECISIONS.md` 41
/// §3), as parsed. Anything else is [`Cheat::Unmapped`] and is reported
/// rather than guessed at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cheat {
    /// `ai [on | off]`, console-only (table index 12). A bare `ai`
    /// toggles.
    Ai(Option<bool>),
    /// `age [age] [who]` — `Leader::set_age` and **nothing else**; the four
    /// epochs stay where they were (`docs/RUNS.md` run101–run105).
    Age { who: i32, level: i32 },
    /// `military`/`civic`/`commerce`/`science` — one epoch, by category.
    Epoch { who: i32, cat: i32, level: i32 },
    /// `library [level] [who]` — all four epochs **and** the age.
    Library { who: i32, level: i32 },
    /// `ally`/`peace`/`war [who | all]` → `Leader::set_diplo(console->who,
    /// target, 2 | 1 | 0)`. `None` for the target is the **bare** form,
    /// which prints the table and changes nothing.
    Diplo { level: i32, target: Option<Target> },
    /// `meet [who | all]`, `run_cmd` case 0x2f (item 4206): `Leader::
    /// treaty_on(console->who, target, 1)`, the met bit both ways. `all`
    /// walks every leader in play but the console's; a named target that
    /// is the console's own seat does nothing; the bare form prints the
    /// table and changes nothing (`007dd30f`).
    Meet { target: Option<Target> },
    /// `human`/`computer [who]`.
    Control { who: i32, human: bool },
    /// `add`/`insert [#] typename [who=RED] [x,y]`.
    Add {
        num: i32,
        name: String,
        who: i32,
        at: Option<Pos>,
    },
    /// `tech [who] [tech | all] [on | off]`.
    Tech { who: i32, name: String, on: bool },
    /// `bird`, table case `0x52`: a Wild Bird for owner 9 at the console's
    /// cursor, on an air patrol of the same point. It takes no argument.
    Bird,
    /// `resource [who=N] [good | all] [±]amount` → `LeaderData::bucket_set`
    /// ([`sim::Sim::cheat_resource`]). `good` is `None` for `all`, and for
    /// a line whose second token is neither a good nor `all`: that token is
    /// then the amount (`run_cmd` leaves the type at −1 and does not
    /// advance, and a negative type takes the `all` arm).
    Resource {
        who: i32,
        good: Option<usize>,
        amount: i32,
    },
    /// `be [who]`, chat table case 43: the console's seat, which
    /// [`Script`] carries ([`Script::apply`] acts on it; item 1182).
    Be(Option<i32>),
    /// `select <ob#> [who]`, table case `0x4f`'s sibling: the one-object
    /// form of the console's selection, which `finish` reads
    /// (`select_groups`, `Console::hurry_action@007c3810`). The type-name
    /// form and `+` are not modelled and stay [`Cheat::Unmapped`].
    Select { who: i32, o: i16 },
    /// `hurry` with `this != 0` (case `0x51`, one-token form): every
    /// selected building is activated and paid a train time
    /// ([`sim::Sim::cheat_finish`]).
    Finish,
    /// `finish` (case `0x4f`, item 2543): the same arms paid 500000
    /// ([`sim::Sim::cheat_finish_all`]).
    FinishAll,
    /// `die [o[,who] | select]` (`run_cmd`'s `die` arm, `007dde60`–
    /// `007ddf1d`): the object's vslot `+0x158` with `(0, −1, 0)` — a
    /// building's `Wall::die` → `Object::die`, which is `close` and the
    /// hold ([`sim::Sim::die_building`]; item 3901, `docs/GOLDEN.md` §157),
    /// a unit's `Unit::die` with `dtype` 0 ([`sim::Sim::cheat_die_unit`];
    /// item 3989, §182).
    /// `who` is `parse_who(·, console->who)`, so a bare number is a
    /// player. `None` is the `select` form (and the bare `die`): every
    /// selected object.
    Die(Option<(i32, i16)>),
    /// `eval create_unit(who, x, y, "type", num)` — `run_cmd`'s console-only
    /// `eval` (case 0x15) through the script's
    /// `ScenarioFuncSet::create_unit@009f4c50`, which is `add_unit(…, 0)`
    /// ([`sim::Sim::scenario_add_unit`]; item 3917, `docs/GOLDEN.md` §164).
    /// `who` is the script's 1-based player, kept as written; `at` is in
    /// quarter cells. Any other `eval` body is [`Cheat::Unmapped`].
    CreateUnit {
        who: i32,
        at: (i32, i32),
        name: String,
        num: i32,
    },
    /// A line the channel has and this interpreter does not model, or one
    /// whose arguments did not parse. The string is the command word.
    Unmapped(String),
}

/// `ally`/`peace`/`war`'s argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Who(i32),
    All,
}

/// What the interpreter did on one frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Lines whose effect reached the simulation.
    pub ran: usize,
    /// Units created by `add`, squad members included.
    pub units: usize,
    /// Buildings created by `add`.
    pub buildings: usize,
    /// Lines carried and not acted on, by command word and reason — the
    /// honest half, as [`crate::input::Applied::skipped`] is for commands.
    pub skipped: BTreeMap<(String, &'static str), usize>,
    /// Where each `add` landed: `add <type> who=W: W/o at (x,y)` a squad
    /// head (Loop 2970: the verb's coordinates are not tiles, a neighbour
    /// snaps to land by up to 400 units, and the walk never said where).
    pub landed: Vec<String>,
    /// What each issuer line reached at the pump: the units whose order
    /// stack changed under it, or `reached no unit` (Loop 2654, three
    /// reaches: a staged `@attack` refused for sight printed `skipped {}`).
    pub reached: Vec<String>,
}

impl Applied {
    fn skip(&mut self, word: &str, why: &'static str) {
        *self.skipped.entry((word.to_string(), why)).or_default() += 1;
    }

    pub fn merge(&mut self, other: &Applied) {
        self.ran += other.ran;
        self.units += other.units;
        self.buildings += other.buildings;
        for (k, n) in &other.skipped {
            *self.skipped.entry(k.clone()).or_default() += n;
        }
        self.landed.extend(other.landed.iter().cloned());
        self.reached.extend(other.reached.iter().cloned());
    }

    pub fn skipped_total(&self) -> usize {
        self.skipped.values().sum()
    }
}

/// The staged script, consumed in frame order.
#[derive(Clone, Debug, Default)]
pub struct Script {
    lines: Vec<Staged>,
    next: usize,
    /// Issuer lines run on an earlier frame, each with the frame whose
    /// tick first sees its command (see [`Script::apply`]).
    pending: Vec<(i64, Staged)>,
    /// **The console's seat**, `MiscAccess::console->who` and `->play`,
    /// which `be` moves (item 1182). The DLL refuses an issuer line whose
    /// player is not `console->play` (`tracer.c`, its refusal 1), and the
    /// pump drops one whose player is not the seat's when it walks the
    /// package ([`Script::pump`]), so a command to another player's units
    /// is staged as `be N` and the `@` line on one frame and `be 0` on the
    /// next.
    seat: i32,
    /// **The console's own seat at launch**, `MiscAccess::console->who`
    /// before any `be`: who 0 in every lobby but a reseated one (item
    /// 4313: `--human-who 1` seats the human at who 1, and `run_cmd`'s
    /// cheats default to and act from that seat). [`Script::seated_at`]
    /// sets it.
    home: i32,
    /// The console's selection, `(who, o)` pairs, which `select` sets and
    /// `finish` reads (item 2474).
    selected: Vec<(i32, i16)>,
    /// **The keys the lane's profile binds** (item 3912, `docs/GOLDEN.md`
    /// §159): `(vk, action)` off a chapter's `# bindkey ACTION=VK` comment
    /// lines, the `--bindkey` its capture recipe passes
    /// (`unattended_capture.py`, item 3442). An `@key` names a key, and the
    /// action is the profile's.
    binds: Vec<(i32, String)>,
}

impl Script {
    /// The script played from `who`'s seat (item 4313): a lobby whose
    /// human sits off who 0 (`unattended_capture.py --human-who`), where
    /// `MiscAccess::console->who` is `who` — the seat an issuer line must
    /// name, and the one `run_cmd`'s cheats act from (`ConsoleWin::run_cmd
    /// @007d6a70`: `Leader::set_diplo(leaders.list + console->who, w, ·)`
    /// for `ally`, `Leader::treaty_on(…)` for `meet`) and default to.
    pub fn seated_at(mut self, who: i32) -> Script {
        self.seat = who;
        self.home = who;
        self
    }

    /// Parses a `rontrace.cmd`. Unreadable lines are dropped the way the
    /// tracer drops them; the frame is clamped upward to its predecessor's.
    pub fn parse(text: &str) -> Script {
        let mut lines: Vec<Staged> = Vec::new();
        let mut binds: Vec<(i32, String)> = Vec::new();
        for raw in text.lines() {
            if let Some((action, vk)) = raw
                .trim_start()
                .strip_prefix('#')
                .and_then(|c| c.trim_start().strip_prefix("bindkey "))
                .and_then(|b| b.trim().split_once('='))
                && let Ok(vk) = vk.trim().parse::<i32>()
            {
                binds.push((vk, action.trim().to_string()));
            }
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((head, rest)) = line.split_once(char::is_whitespace) else {
                continue;
            };
            let Ok(frame) = head.trim().parse::<i64>() else {
                continue;
            };
            let rest = rest.trim();
            let (console, text) = match rest.strip_prefix('!') {
                Some(t) => (true, t.trim()),
                None => (false, rest),
            };
            if text.is_empty() {
                continue;
            }
            let frame = frame.max(lines.last().map_or(0, |l| l.frame));
            lines.push(Staged {
                frame,
                console,
                text: text.to_string(),
            });
        }
        Script {
            lines,
            next: 0,
            pending: Vec::new(),
            seat: CONSOLE_WHO,
            home: CONSOLE_WHO,
            selected: Vec::new(),
            binds,
        }
    }

    /// Every line written on a frame below its predecessor's, as `(line
    /// number, frame as written, the frame it is clamped to)`. The clamp
    /// is the tracer's own and is kept; a checked-in chapter that leans on
    /// it is refused by its test (parked 1094): chapter thirty-six's
    /// staging walk appended lines after the chapter's last, and they ran
    /// on its last frame in silence.
    pub fn backwards(text: &str) -> Vec<(usize, i64, i64)> {
        let mut out = Vec::new();
        let mut last = 0i64;
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            let Some((head, rest)) = line.split_once(char::is_whitespace) else {
                continue;
            };
            let Ok(frame) = head.trim().parse::<i64>() else {
                continue;
            };
            if rest.trim().trim_start_matches('!').trim().is_empty() {
                continue;
            }
            if frame < last {
                out.push((n + 1, frame, last));
            }
            last = last.max(frame);
        }
        out
    }

    /// Reads a script file. **A frame below its predecessor is refused**
    /// with the capture's own words (parked 1839): `live_session.
    /// parse_commands` refuses such a line and the tracer clamps it, so a
    /// staging that walked clean here died at the capture (run783, 640
    /// below 712). `parse` keeps the clamp for a text already captured.
    pub fn read(path: &std::path::Path) -> std::io::Result<Script> {
        let text = std::fs::read_to_string(path)?;
        if let Some((line, frame, previous)) = Script::backwards(&text).first() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{}: line {line}: frame {frame} is below the previous {previous}; the capture refuses it (parked 1839)",
                    path.display()
                ),
            ));
        }
        Ok(Script::parse(&text))
    }

    pub fn lines(&self) -> &[Staged] {
        &self.lines
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The last frame any line is staged on.
    pub fn last_frame(&self) -> i64 {
        self.lines.last().map_or(0, |l| l.frame)
    }

    /// [`Script::apply`] with the staged draws kept in the fold.
    ///
    /// `Sim::tick` clears `phase_marks` at its head, so a draw a cheat
    /// spends before the call would move the stream and leave no mark —
    /// and `mark_sites` would then attribute it to nothing and drop it.
    /// This marks into a fresh list and hands it to
    /// [`sim::Sim::staged_marks`], which the next `tick` puts at the head
    /// of the frame's own. Item 364 measured the difference: chapter one's
    /// `add hoplite` spends three `Guy::init_real+0x52` draws and without
    /// this they were the frame's first three and invisible.
    pub fn stage(&mut self, frame: i64, built: &mut Built, loaded: &Loaded) -> Applied {
        let mut done = self.pump(frame, built);
        built.sim.trace.phase_marks.clear();
        done.merge(&self.apply(frame, built, loaded));
        built.sim.trace.staged_marks = std::mem::take(&mut built.sim.trace.phase_marks);
        done
    }

    /// **The turn pump**: the issuer lines written on `frame − 1`, run
    /// before the tick of `frame` ([`Script::apply`] says why), with their
    /// draws put at the **tail of `frame − 1`'s record** — the trace's
    /// frame runs from one `do_frame` entry to the next, and the pump
    /// walks the package between them (item 1167: run430's all-clear
    /// spends `cast_civilian`'s `set_type` draw, `Guy::init_real+0x52`,
    /// last on trace frame 900, after the frame's farms). No command
    /// before chapter forty's drew inside the pump. [`Script::stage`]
    /// calls it first; a walk that records each frame's opening word
    /// calls it before reading the word, which is the word the trace
    /// holds at `do_frame`'s entry.
    pub fn pump(&mut self, frame: i64, built: &mut Built) -> Applied {
        let mut done = Applied::default();
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|(f, _)| *f <= frame);
        self.pending = later;
        if due.is_empty() {
            return done;
        }
        built.sim.trace.phase_marks.clear();
        for (f, line) in due {
            if f < frame {
                done.skip(&command_word(&line.text), "the frame was stepped past");
            } else if issued_who(&line.text).is_some_and(|w| w != self.seat) {
                // `CommandManager::process_turn@0093ef10:154` stamps the
                // package with `console->play` as the pump walks it, and
                // `CommandPackage::process_group@0094a0c0:117` drops a
                // group whose player is not that player's: run436's
                // `be 0` on the issuing frame (item 1182).
                done.skip(
                    &command_word(&line.text),
                    "not the seat at the pump (process_group)",
                );
            } else {
                // The order stacks before and after, so the line says
                // which units it reached (Loop 2654); and a unit the line
                // killed, whose stack may not move (a disband, item 3914).
                let before: Vec<(usize, bool)> = built
                    .sim
                    .units
                    .iter()
                    .map(|u| (u.orders.len(), u.alive()))
                    .collect();
                issue(&line, self.seat, built, &mut done);
                let changed: Vec<String> = built
                    .sim
                    .units
                    .iter()
                    .enumerate()
                    .filter_map(|(i, u)| {
                        let (n, alive) = before.get(i).copied().unwrap_or((0, false));
                        if alive && !u.alive() {
                            Some(format!("{}/{} died", u.owner, u.index))
                        } else if n != u.orders.len() {
                            Some(format!(
                                "{}/{} orders {}->{}",
                                u.owner,
                                u.index,
                                n,
                                u.orders.len()
                            ))
                        } else {
                            None
                        }
                    })
                    .collect();
                done.reached
                    .push(reached_line(&command_word(&line.text), &changed));
            }
        }
        let marks = std::mem::take(&mut built.sim.trace.phase_marks);
        if built.sim.trace.trace_phases
            && let Some(sites) = crate::diff::mark_sites(&marks, built.sim.rng.seed)
            && let Some((f, v)) = built.frame_sites.last_mut()
            && *f == frame - 1
        {
            v.extend(sites);
        }
        done
    }

    /// Runs every line staged on `frame`, in file order.
    ///
    /// Call **before** the tick that is frame `frame`: `rontrace.dll` hands
    /// each line to `parse_cmd` at `Game::do_frame`'s entry, before phase 1
    /// (`docs/ORACLE.md`, "The cheat channel").
    ///
    /// SEAM: `ai` is the one member of the set that does not act where it is
    /// typed — `run_cmd` case 0xc calls
    /// `CommandManager::issue_cheat_ai_toggle`, so the flag is flipped by
    /// `CommandPackage::process_cheat_ai_toggle` when the turn pump walks
    /// the package. Here it is flipped at the line's own frame. No capture
    /// can separate the two: the control run (`docs/RUNS.md` run104) has
    /// frame 0 identical either way and parts from frame 1's draws.
    ///
    /// **An issuer line (`@`) acts one frame later than it is written.**
    /// `rontrace.dll` calls the issuer at the same point it runs a cheat,
    /// but the issuer only appends to the local `CommandPackage`; the turn
    /// pump walks the package after that frame's `do_frame` and before the
    /// next one's (`docs/GOLDEN.md` §17; the lab's live probe measured
    /// `process_group` on frame 21 for a call on 20). So a line on frame
    /// `f` is run here before the tick of `f + 1`, ahead of any cheat line
    /// staged on `f + 1`, as the pump runs ahead of `do_frame`'s entry.
    pub fn apply(&mut self, frame: i64, built: &mut Built, loaded: &Loaded) -> Applied {
        let mut done = self.pump(frame, built);
        while self.next < self.lines.len() && self.lines[self.next].frame < frame {
            let word = command_word(&self.lines[self.next].text);
            done.skip(&word, "the frame was stepped past");
            self.next += 1;
        }
        while self.next < self.lines.len() && self.lines[self.next].frame == frame {
            let line = self.lines[self.next].clone();
            self.next += 1;
            if let Some(vk) = line.text.strip_prefix("@key ") {
                self.key(frame, vk, &mut done);
                continue;
            }
            // `@rclick` is input, not an issuer: the command it makes is
            // the selection's (item 3911), so it is spelt here as the
            // issuer line it becomes, or skipped.
            let line = match self.input_line(&line, built) {
                Ok(Some(l)) => l,
                Ok(None) => line,
                Err(why) => {
                    done.skip(&command_word(&line.text), why);
                    continue;
                }
            };
            if line.text.starts_with('@') {
                // The DLL's refusal 1: the line's player is not the
                // console's (`console->play`), and nothing is issued.
                if issued_who(&line.text).is_some_and(|w| w != self.seat) {
                    done.skip(
                        &command_word(&line.text),
                        "not the console's seat (refusal 1)",
                    );
                    continue;
                }
                self.pending.push((frame + 1, line));
                continue;
            }
            if command_word(&line.text) == "be" {
                self.be(&line, built, &mut done);
                continue;
            }
            // Every other cheat reads `console->who` for its default
            // player, and this interpreter's defaults are player 0's.
            if self.seat != self.home {
                done.skip(&command_word(&line.text), "a cheat under another seat");
                continue;
            }
            run(
                &line,
                self.home,
                built,
                loaded,
                &mut done,
                &mut self.selected,
            );
        }
        done
    }
}

impl Script {
    /// **`@rclick <x> <y> <o> <who>`, spelt as the issuer it becomes**
    /// (item 3911, `docs/GOLDEN.md` §158). The DLL reads the screen point
    /// and ignores the trailing words; those are this harness's: the object
    /// under the cursor, which no harness can compute from a screen point.
    ///
    /// - A right-click on an enemy's object with a selection of units is
    ///   `Console::execute_at_cursor@007c6630:2835`'s
    ///   `GroupOut::issue_flight(ATTACK)` on the selection's aircraft
    ///   (`group_air`): run1505's `0/7` on `1/2006`.
    ///
    /// - The same click with a selection of the player's buildings is the
    ///   arm at `:3116`: `GroupData::is_in_air_range`
    ///   ([`sim::Sim::is_in_air_range`]) passes, and the selection's
    ///   `issue_flight(ATTACK)` is `@launchstrike`'s; refused, the cursor
    ///   pings and nothing is issued (run1505b's `0/2007` on `1/2006`).
    ///
    /// `Ok(None)` for any other line. SEAM: a right-click on a friend or on
    /// the ground — refused here, by name.
    fn input_line(&self, line: &Staged, built: &Built) -> Result<Option<Staged>, &'static str> {
        let mut tok = line.text.split_whitespace();
        let verb = tok.next().unwrap_or("");
        if verb != "@rclick" {
            return Ok(None);
        }
        let rest: Vec<&str> = tok.collect();
        let units: Vec<String> = self
            .selected
            .iter()
            .filter(|&&(w, o)| w == self.seat && o < 2000)
            .map(|&(_, o)| o.to_string())
            .collect();
        let text = match (verb, rest.as_slice()) {
            ("@rclick", [_, _, o, whom]) if !units.is_empty() && whom.parse() != Ok(self.seat) => {
                format!("@strike {} {o} {whom} {}", self.seat, units.join(" "))
            }
            ("@rclick", [_, _, o, whom]) if whom.parse() != Ok(self.seat) => {
                let seat = self.seat as sim::Player;
                let bs: Vec<(i16, usize)> = self
                    .selected
                    .iter()
                    .filter(|&&(w, o)| w == self.seat && o >= 2000)
                    .filter_map(|&(_, o)| built.sim.building_by_o(seat, o).map(|b| (o, b)))
                    .collect();
                let (Ok(to), Ok(tw)) = (o.parse::<i16>(), whom.parse::<sim::Player>()) else {
                    return Err("an input line this harness does not spell (item 3911)");
                };
                let target = if to >= 2000 {
                    built
                        .sim
                        .building_by_o(tw, to)
                        .map(sim::combat::Obj::Building)
                } else {
                    built.sim.unit_by_o(tw, to).map(sim::combat::Obj::Unit)
                };
                let (Some(target), false) = (target, bs.is_empty()) else {
                    return Err("an input line this harness does not spell (item 3911)");
                };
                let list: Vec<usize> = bs.iter().map(|&(_, b)| b).collect();
                if !built.sim.is_in_air_range(&list, &[], target) {
                    return Err("out of air range: the cursor pings (is_in_air_range 0)");
                }
                let names: Vec<String> = bs.iter().map(|&(o, _)| o.to_string()).collect();
                format!("@launchstrike {} {o} {whom} {}", self.seat, names.join(" "))
            }
            _ => return Err("an input line this harness does not spell (item 3911)"),
        };
        Ok(Some(Staged {
            text,
            ..line.clone()
        }))
    }

    /// **`@key <vk>`** (`tools/trace/key.h`, item 3442): the tracer calls
    /// `SysMessageHandler::OnKey` on the line's frame, and
    /// `KeyMap::lookup` → `Console::exec_keymap` → `Options::exec` runs the
    /// bound option on the console's selection (`docs/GOLDEN.md` §146). The
    /// two this interpreter acts on are the Airbase's (item 3912, §159):
    /// `Options::recall_aircraft@0071c670` and `scramble_aircraft@0071c5d0`
    /// add a `group` of the selection and a one-byte `recall` (0x23) or
    /// `scramble` (0x24), so the pump processes it on the next frame, as an
    /// issuer line's. The line is carried to the pump as `@key <action>
    /// <who> <o>…`, the selection read on the key's own frame.
    ///
    /// SEAM: `Group::can_activate(selection, 0, −1)` and the entry's
    /// selection test in `KeyMap::lookup`, which the capture's `INFO 22`
    /// answers; a key bound to nothing is `KEYMAP_NONE`.
    fn key(&mut self, frame: i64, vk: &str, done: &mut Applied) {
        let action = vk
            .trim()
            .parse::<i32>()
            .ok()
            .and_then(|vk| self.binds.iter().find(|(k, _)| *k == vk))
            .map(|(_, a)| a.clone());
        let Some(action) = action else {
            done.skip("@key", "a key the chapter binds to nothing (KEYMAP_NONE)");
            return;
        };
        let seat = self.seat;
        let objects: Vec<String> = self
            .selected
            .iter()
            .filter(|(w, _)| *w == seat)
            .map(|(_, o)| o.to_string())
            .collect();
        if objects.is_empty() {
            done.skip("@key", "no selection of the seat's");
            return;
        }
        let text = format!("@key {action} {seat} {}", objects.join(" "));
        self.pending.push((
            frame + 1,
            Staged {
                frame,
                console: false,
                text,
            },
        ));
    }

    /// **`be [who]`**, chat table case 43 (`ConsoleWin::run_cmd@007d6a70`,
    /// the arm that writes `console->who` and `console->play`): the
    /// argument is `parse_who(·, console->who)`, so a bare number is a
    /// player; a live leader other than the seat takes it, and `play` is
    /// `LeaderData::get_player`, that leader's slot. The rest of the arm is
    /// the interface's — the selection cleared, the camera, the fog's
    /// redraw bit — and reaches no field a walk compares. A bare `be`
    /// prints the leaders and changes nothing.
    fn be(&mut self, line: &Staged, built: &Built, done: &mut Applied) {
        if line.console {
            done.skip("be", "the wrong half of run_cmd's two switches");
            return;
        }
        let who = line
            .text
            .split_whitespace()
            .nth(1)
            .and_then(|t| parse_who(t, true));
        match who {
            Some(w) if (w as usize) < built.sim.territory.players.len() => {
                self.seat = w;
                done.ran += 1;
            }
            _ => done.skip("be", "no live leader named"),
        }
    }
}

/// The player an issuer line names, its first argument (`tracer.c`'s
/// `issue_int(&t, &who)`).
fn issued_who(text: &str) -> Option<i32> {
    text.split_whitespace().nth(1)?.parse().ok()
}

/// An issuer line, parsed the way `tools/trace/tracer.c`'s `issue_line`
/// reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Issued {
    /// `@move <who> <x> <y> <o> [<o> …]`: internal coordinates, object ids,
    /// at most 32 of them.
    Move {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@patrol <who> <x> <y> <o> [<o> …]`: the same fields, through
    /// `CommandManager::issue_patrol@00941800` (item 693).
    Patrol {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@guard <who> <ox> <whom> <o> [<o> …]`: the charge's object id and
    /// owner in place of the point, through
    /// `CommandManager::issue_guard@00941ed0` (item 696).
    Guard {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@moveadd <who> <x> <y> <o> [<o> …]`: `@move` at `QUEUE_LAST`, the
    /// shift+right-click on the ground (`WorldMap::on_right_up@008c7050:88`),
    /// item 2131, `docs/GOLDEN.md` §78.
    MoveAdd {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@follow <who> <ox> <whom> <o> [<o> …]`: the leader's object id and
    /// owner, through `CommandManager::issue_follow@00941e70` (item 714).
    Follow {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@garrison <who> <ox> <whom> <o> [<o> …]`: the building's object id
    /// and owner, through `CommandManager::issue_garrison@00941a70` (item
    /// 718).
    Garrison {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@eject <who> <b> [<b> …]`: the player's own buildings, through
    /// `CommandManager::issue_eject_all@00941ca0` with the Eject button's
    /// `back_to_work 0, who −1, eject_o −1, eject_who −1` (item 718).
    Eject { who: i32, buildings: Vec<i16> },
    /// `@form <who> <form> <rotate> <o> [<o> …]`: a formation index and a
    /// rotation, through `CommandManager::issue_form@00941580` with
    /// `QUEUE_NEW`, a formation button's bytes (item 723).
    Form {
        who: i32,
        form: i32,
        rotate: i32,
        objects: Vec<i16>,
    },
    /// `@attack <who> <ox> <whom> <o> [<o> …]`: the target's object id and
    /// owner, through `CommandManager::issue_attack@009415e0` with `ignore
    /// 0` and `QUEUE_NEW`, a right-click on an enemy (item 731).
    Attack {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@attackadd <who> <ox> <whom> <o> [<o> …]`: `@attack` at
    /// `QUEUE_LAST`, the shift-click on an enemy (`tracer.c`'s verb 7 with
    /// `queue_add`, item 3448; item 3936, `docs/GOLDEN.md` §170).
    AttackAdd {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@amove <who> <x> <y> <o> [<o> …]`: `@move`'s fields through the
    /// same `issue_move_to@00941720`, with `ATTACK_TO` for `MOVE_TO` — a
    /// ctrl+right-click on the ground, the attack-move (item 731).
    AttackMove {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@explore <who> <x> <y> <o> [<o> …]`: `@move`'s fields through the
    /// same `issue_move_to@00941720`, with `EXPLORE_TO` (3) for `MOVE_TO` —
    /// the Explore button's pick on the ground
    /// (`Options::picked_spot@00721c40:905`), item 738.
    Explore {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@flee <who> <x> <y> <o> [<o> …]`: `@move`'s fields with `FLEE_TO`
    /// (4). The Flee button's pick (`Options::picked_spot@00721c40:946`)
    /// issues the same move to a friendly building's point and then a
    /// `QUEUE_LAST` garrison; the DLL issues the move alone, on the ground
    /// (item 738, `docs/GOLDEN.md` §24).
    Flee {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@flight <who> <ox> <whom> <o> [<o> …]`: an aircraft's flight to its
    /// side's own base or carrier, through
    /// `CommandManager::issue_flight@00941d40` with `MOVE_TO` — a
    /// right-click on one's own Airbase (`Console::execute_at_cursor@
    /// 007c6630:2849`), item 746, `docs/GOLDEN.md` §25.
    Flight {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@strike <who> <ox> <whom> <o> [<o> …]`: the same issuer with
    /// `ATTACK`, a right-click on an enemy (`:2835`), item 746.
    Strike {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@build <who> <x> <y> <type> <o> [<o> …]`: a building's
    /// `TypeIndex` dropped at the point, through
    /// `CommandManager::issue_build@00941c30` with the point twice and
    /// `QUEUE_NEW` — an unmodified drop with no drag
    /// (`Options::picked_spot@00721c40:531`), item 779, `docs/GOLDEN.md`
    /// §26.
    Build {
        who: i32,
        to: Pos,
        build: i32,
        objects: Vec<i16>,
    },
    /// `@spell <who> <type> <ox> <whom> <x> <y> <o>…` — `issue_spell@
    /// 00941b80(group, type, ox, whom, x, y)`: a craft's `TypeIndex`, the
    /// object picked and the pick's point (item 790, `docs/GOLDEN.md` §27).
    Spell {
        who: i32,
        spell: i32,
        ox: i32,
        whom: i32,
        at: Pos,
        objects: Vec<i16>,
    },
    /// `@settransport <who> <flag> <o>…` — `issue_set_transport@00941910(
    /// group, flag)`: the transport button's toggle (`Options::
    /// do_transport@0071c500`), item 803, `docs/GOLDEN.md` §28.
    SetTransport {
        who: i32,
        flag: i32,
        objects: Vec<i16>,
    },
    /// `@repair <who> <ox> <whom> <o>…` — `issue_swarm_around@009416b0(
    /// group, ox, whom, QUEUE_NEW, REPAIR)`: an unmodified right-click on
    /// a damaged friendly building (`Console::execute_at_cursor@007c6630`),
    /// item 813, `docs/GOLDEN.md` §29.
    Repair {
        who: i32,
        ox: i32,
        whom: i32,
        objects: Vec<i16>,
    },
    /// `@alarm <who> <b>…` — `issue_alarm@00941d00(group)` on a group of
    /// the player's own buildings: the City's alarm button, a one-byte
    /// `alarm` (0x1b). `Group::action_alarm@0070ec30` rings or sounds the
    /// all-clear off the city's `0x40` bit (item 1167, `docs/GOLDEN.md`
    /// §49).
    Alarm { who: i32, buildings: Vec<i16> },
    /// `@gather <who> <ox> <o>…` — `issue_gather@00941a20(group, ox,
    /// QUEUE_NEW)`: a right-click on a building of one's own that takes
    /// gatherers, a 9-byte `gather` (0x13, `[ox][queued]`), item 1167,
    /// `docs/GOLDEN.md` §49. The building is the player's own: the
    /// command carries no `whom`.
    Gather {
        who: i32,
        ox: i32,
        objects: Vec<i16>,
    },
    /// `@stance <who> <s> <o>…` — `issue_stance@00941530(group, s)`: a
    /// stance button on the panel, a 5-byte `stance` (0x02, `[stance]`),
    /// item 2165, `docs/GOLDEN.md` §79. `s` is an option, or −1/−2 to cycle.
    Stance {
        who: i32,
        stance: i32,
        objects: Vec<i16>,
    },
    /// `@attackground <who> <x> <y> <o>…` — `issue_attack_ground@009417a0(
    /// group, x, y, QUEUE_NEW)`: a 10-byte `attack_ground` (0x09,
    /// `[to_x][to_y][queued i8]`) that nothing in the image issues — the
    /// button's `GroupOut::issue_attack_ground@0070ae60` builds the same
    /// bytes inline (item 3425, `docs/GOLDEN.md` §145).
    AttackGround {
        who: i32,
        to: Pos,
        objects: Vec<i16>,
    },
    /// `@comeout <who> <o>…` — `issue_come_out@00942c90(unit)` once per
    /// unit, an 11-byte `come_out` (0x31, `[who][o][uid i16]`) and no
    /// `group`: the unit panel's button, whose `UnitOut::issue_come_out@
    /// 00607be0` is the manager's twin (item 3425, `docs/GOLDEN.md` §145).
    ComeOut { who: i32, objects: Vec<i16> },
    /// `@unqueueunit <who> <o>…` — `issue_unqueue@00942ce0(unit, 0)` once
    /// per unit, the `UnitOut` overload a carrier's cancel button calls: a
    /// 15-byte `unqueue` (0x30) with `p` 0 and no `group`, which
    /// `process_unqueue@009466f0`'s unit arm hands to `Unit::action_unqueue
    /// @005e1f20(1)` (item 3446, `docs/GOLDEN.md` §147; item 3981).
    UnqueueUnit { who: i32, objects: Vec<i16> },
    /// **Not a DLL verb**: the harness's own spelling of an `@key` bound to
    /// `OPTION_RETURN` on the console's selection (item 3911,
    /// `docs/GOLDEN.md` §158) — `Options::recall_aircraft@0071c670`'s
    /// `group` and byte-0x23 `recall`, `@comeout`'s shape.
    Recall { who: i32, objects: Vec<i16> },
    /// `@buildmask <who> <mask> <b>…` — `issue_buildmask@00941f80(group,
    /// mask, 1)` on a group of the player's own buildings: the repeat
    /// button's 0x80 (`Options::set_air_repeat@0071c740`), item 867,
    /// `docs/GOLDEN.md` §32. The wire's `set` is always 1 and
    /// `Group::action_buildmask@006fc9a0` reads neither: it toggles.
    Buildmask {
        who: i32,
        mask: i32,
        buildings: Vec<i16>,
    },
    /// `@queueup <who> <type> <num> <b>…` — `issue_queue_up@00941be0(group,
    /// type, num)` on a group of the player's own buildings: a unit's
    /// button (`GroupOut::issue_queue_up@00708c90`), item 877,
    /// `docs/GOLDEN.md` §33. `type` is the original's `TypeIndex`.
    QueueUp {
        who: i32,
        ty: i32,
        num: i32,
        buildings: Vec<i16>,
    },
    /// `@unqueue <who> <p> <b>…` — `CommandManager::issue_unqueue@
    /// 00942c40(b, p)` once per building, as `Options::exec@007188c0`'s
    /// option 0xa6 loops a selection: the cancel (item 884,
    /// `docs/GOLDEN.md` §34). `p` is a slot, or −1 the last, −5 five, −10
    /// all. The command carries no `group`.
    Unqueue {
        who: i32,
        p: i32,
        buildings: Vec<i16>,
    },
    /// `@gatherpoint <who> <x> <y> <action> <b>…` —
    /// `CommandManager::issue_gather_point@00941b20(group, x, y, action,
    /// add_to_end 0)` on a group of the player's own buildings: the rally
    /// point (item 928, `docs/GOLDEN.md` §39). `action` is 0 for the ground,
    /// 1 a friendly object's point, 2 an enemy's; `−1, −1, 0` is the Clear
    /// button's (`Options::do_clear_gather@0071ce70`). `@gatherpointadd` is
    /// the same verb with `add_to_end` 1, the shift-click that appends a
    /// point (item 955, `docs/GOLDEN.md` §40).
    GatherPoint {
        who: i32,
        at: Pos,
        action: i32,
        add: bool,
        buildings: Vec<i16>,
    },
    /// `@launchpatrol <who> <x> <y> <b>…` — `CommandManager::
    /// issue_launch_patrol@00941860(group, x, y, QUEUE_NEW, 0, 0, 0)` on a
    /// group of the player's own buildings: a right-click on the ground
    /// with an Airbase selected (`WorldMap::on_right_up@008c7050:240`).
    /// `@launchpatrolall` is the shift-click's `QUEUE_LAST` and shift 1
    /// (item 976, `docs/GOLDEN.md` §42); `@launchpatrolctrl` and
    /// `@launchpatrolalt` the plain click with ctrl or alt held (item 1009,
    /// §43).
    LaunchPatrol {
        who: i32,
        at: Pos,
        all: bool,
        keys: Keys,
        buildings: Vec<i16>,
    },
    /// `@launchstrike <who> <ox> <whom> <b>…` — `CommandManager::
    /// issue_flight@00941d40(group, ox, whom, ATTACK, 0, 0, 0)` on a group
    /// of the player's own buildings: an Airbase's right-click on an enemy
    /// (`Console::execute_at_cursor@007c6630`), item 976;
    /// `@launchstrikectrl` and `@launchstrikealt` with ctrl or alt held, and
    /// `@launchmove` the right-click on another base of one's own, `MOVE_TO`
    /// (item 1009, §43).
    LaunchStrike {
        who: i32,
        ox: i32,
        whom: i32,
        orders: i32,
        keys: Keys,
        buildings: Vec<i16>,
    },
}

impl Issued {
    /// Whether the command the line issues is preceded by a `group`:
    /// every manager issuer the DLL's verbs reach calls
    /// `CommandPackage::add_group@0094bb60` ahead of its command but
    /// `issue_come_out@00942c90` and the two `issue_unqueue` overloads
    /// (`@00942c40`, `@00942ce0`), which carry their object in the
    /// command itself (item 4900).
    fn carries_group(&self) -> bool {
        !matches!(
            self,
            Issued::ComeOut { .. } | Issued::UnqueueUnit { .. } | Issued::Unqueue { .. }
        )
    }

    /// The objects a line names, and whether they are buildings: the list
    /// `tracer.c`'s `issue_line` checks one by one before it issues
    /// anything. `@eject`, `@alarm`, `@buildmask`, `@queueup`, `@unqueue`,
    /// `@gatherpoint` and the `@launch` verbs name buildings; every other
    /// verb names units.
    fn named(&self) -> (i32, &[i16], bool) {
        match self {
            Issued::Move { who, objects, .. }
            | Issued::MoveAdd { who, objects, .. }
            | Issued::Patrol { who, objects, .. }
            | Issued::Guard { who, objects, .. }
            | Issued::Follow { who, objects, .. }
            | Issued::Garrison { who, objects, .. }
            | Issued::Form { who, objects, .. }
            | Issued::Attack { who, objects, .. }
            | Issued::AttackAdd { who, objects, .. }
            | Issued::AttackMove { who, objects, .. }
            | Issued::Explore { who, objects, .. }
            | Issued::Flee { who, objects, .. }
            | Issued::Flight { who, objects, .. }
            | Issued::Strike { who, objects, .. }
            | Issued::Build { who, objects, .. }
            | Issued::Spell { who, objects, .. }
            | Issued::SetTransport { who, objects, .. }
            | Issued::Repair { who, objects, .. }
            | Issued::Gather { who, objects, .. }
            | Issued::Stance { who, objects, .. }
            | Issued::AttackGround { who, objects, .. }
            | Issued::ComeOut { who, objects }
            | Issued::UnqueueUnit { who, objects }
            | Issued::Recall { who, objects } => (*who, objects, false),
            Issued::Eject { who, buildings }
            | Issued::Alarm { who, buildings }
            | Issued::Buildmask { who, buildings, .. }
            | Issued::QueueUp { who, buildings, .. }
            | Issued::Unqueue { who, buildings, .. }
            | Issued::GatherPoint { who, buildings, .. }
            | Issued::LaunchPatrol { who, buildings, .. }
            | Issued::LaunchStrike { who, buildings, .. } => (*who, buildings, true),
        }
    }
}

/// **The `group` command's `UnitData::play` write** (item 4900,
/// `docs/ORDERS.md` §8.1): `CommandPackage::process_group@0094a0c0` stores
/// the package's player on every listed unit that is alive and `who`'s,
/// and down its `o_down` chain ([`sim::command::Command::process_group_play`]),
/// before the command behind it acts. `add_group` lists what the line
/// names (the DLL's refusal 3 has already turned away any name that is not
/// a live captain), so the list is the line's, each name resolved as the
/// `group_*` entries resolve it. A building is recorded and takes no write.
/// The pump has already dropped a line whose `who` is not the seat's, so
/// the write is always on the seat's own units.
///
/// The packet the DLL sends may be `add_group`'s short form, `num = 0`,
/// when the list repeats the last one: its `process_group` arm re-adds
/// each object still alive with the `uid` it had and writes `play` again,
/// the same units here, since every name is live at the line.
fn group_play(built: &mut Built, who: i32, play: i32, named: &[i16]) {
    let (Ok(player), Ok(play)) = (sim::Player::try_from(who), i8::try_from(play)) else {
        return;
    };
    let ours: Vec<i16> = named
        .iter()
        .filter_map(|&o| {
            if o >= sim::units::unit::BUILD_BASE {
                return Some(o);
            }
            built
                .units
                .iter()
                .find(|l| l.who == i64::from(who) && l.o == i64::from(o))
                .map(|l| l.unit)
                .filter(|&u| built.sim.units[u].alive())
                .or_else(|| built.sim.unit_by_o(player, o))
                .map(|u| built.sim.units[u].index)
        })
        .collect();
    built.sim.command().process_group_play(player, play, &ours);
}

/// **The DLL's refusal 3** (`tracer.c`'s `issue_line`): an object the line
/// names that is not live, not `who`'s or — for a unit verb — not a
/// captain refuses the **whole line**, and nothing is issued. The check
/// runs over every name before the group is built, so a line naming one
/// live captain beside a missing number moves nobody.
///
/// run466 measures it: chapter forty-three's `1900 @move 0 15360 31200 10
/// 11` names the barge `0/10` and an `0/11` the original never made, and
/// its trace's `I_ISSUE` on 1900 carries refusal 3 with object 11 — the
/// barge stays at (14572, 31200) to the capture's end. This crate moved
/// `0/10` alone and put the squad ashore on 1901 (item 1248,
/// `docs/GOLDEN.md` §52).
fn refused_object(built: &Built, issued: &Issued) -> Option<i16> {
    let (who, named, on_buildings) = issued.named();
    let player = who as sim::Player;
    named.iter().copied().find(|&o| {
        if on_buildings {
            return built.sim.building_by_o(player, o).is_none();
        }
        let unit = built
            .units
            .iter()
            .find(|l| l.who == i64::from(who) && l.o == i64::from(o))
            .map(|l| l.unit)
            .filter(|&u| built.sim.units[u].alive())
            .or_else(|| built.sim.unit_by_o(player, o));
        unit.is_none_or(|u| !built.sim.units[u].captain)
    })
}

/// The ctrl and alt bytes a launch line carries (item 1009): `ctrl` keeps
/// the Bomber line, `alt` the Biplane line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    pub ctrl: bool,
    pub alt: bool,
}

impl From<Keys> for sim::air::airbase::Keys {
    fn from(k: Keys) -> Self {
        sim::air::airbase::Keys {
            shift: false,
            ctrl: k.ctrl,
            alt: k.alt,
        }
    }
}

/// `None` for a line the DLL refuses as unparsed (its refusal 5): not `@`,
/// not `move`, `patrol`, `guard`, `follow`, `garrison`, `eject`, `form`,
/// `attack`, `amove`, `explore`, `flee`, `flight`, `strike`, `build`,
/// `spell`, `settransport`, `repair`, `buildmask`, `queueup`, `unqueue` or
/// `gatherpoint`, a `who` outside `0..8`, fewer than three numbers (one for
/// `eject`, two for `settransport`, `buildmask` and `unqueue`, four for
/// `build`, `queueup` and `gatherpoint`, six for `spell`), or no object.
pub fn parse_issuer(text: &str) -> Option<Issued> {
    let mut tok = text.strip_prefix('@')?.split_whitespace();
    let verb = tok.next()?;
    if !matches!(
        verb,
        "move"
            | "moveadd"
            | "patrol"
            | "guard"
            | "follow"
            | "garrison"
            | "eject"
            | "form"
            | "attack"
            | "attackadd"
            | "amove"
            | "explore"
            | "flee"
            | "flight"
            | "strike"
            | "build"
            | "spell"
            | "settransport"
            | "repair"
            | "buildmask"
            | "queueup"
            | "unqueue"
            | "gatherpoint"
            | "gatherpointadd"
            | "launchpatrol"
            | "launchpatrolall"
            | "launchpatrolctrl"
            | "launchpatrolalt"
            | "launchstrike"
            | "launchstrikectrl"
            | "launchstrikealt"
            | "launchmove"
            | "alarm"
            | "gather"
            | "stance"
            | "attackground"
            | "comeout"
            | "unqueueunit"
            | "recall"
    ) {
        return None;
    }
    let nums: Vec<i32> = tok.map_while(|t| t.parse::<i32>().ok()).collect();
    if verb == "eject" {
        let [who, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Eject { who, buildings });
    }
    // `@alarm` has no number but `who`, as `@eject`, and its objects are
    // buildings.
    if verb == "alarm" {
        let [who, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Alarm { who, buildings });
    }
    // `@gather`'s one number is the building's id.
    if verb == "gather" {
        let [who, ox, ref objects @ ..] = nums[..] else {
            return None;
        };
        let objects: Vec<i16> = objects
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if objects.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Gather { who, ox, objects });
    }
    // `@comeout` has no number but `who`, and its objects are units, each
    // its own command.
    if verb == "comeout" || verb == "recall" || verb == "unqueueunit" {
        let [who, ref objects @ ..] = nums[..] else {
            return None;
        };
        let objects: Vec<i16> = objects
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if objects.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(if verb == "recall" {
            Issued::Recall { who, objects }
        } else if verb == "unqueueunit" {
            Issued::UnqueueUnit { who, objects }
        } else {
            Issued::ComeOut { who, objects }
        });
    }
    // `@stance`'s one number is the option.
    if verb == "stance" {
        let [who, stance, ref objects @ ..] = nums[..] else {
            return None;
        };
        let objects: Vec<i16> = objects
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if objects.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Stance {
            who,
            stance,
            objects,
        });
    }
    // `@buildmask`'s one number is the mask, and its objects are buildings.
    if verb == "buildmask" {
        let [who, mask, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Buildmask {
            who,
            mask,
            buildings,
        });
    }
    // `@unqueue`'s one number is the selector, and its objects are
    // buildings, each its own command.
    if verb == "unqueue" {
        let [who, p, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Unqueue { who, p, buildings });
    }
    // `@gatherpoint`'s three numbers are the point and the action, and its
    // objects are buildings.
    if verb == "gatherpoint" || verb == "gatherpointadd" {
        let [who, x, y, action, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::GatherPoint {
            who,
            at: Pos::new(x, y),
            action,
            add: verb == "gatherpointadd",
            buildings,
        });
    }
    // `@launchpatrol`'s two numbers are the point, `@launchstrike`'s and
    // `@launchmove`'s the target, and their objects are buildings (items
    // 976 and 1009).
    if let Some(rest) = verb.strip_prefix("launch") {
        let [who, x, y, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        let keys = Keys {
            ctrl: rest.ends_with("ctrl"),
            alt: rest.ends_with("alt"),
        };
        return Some(match rest {
            "strike" | "strikectrl" | "strikealt" | "move" => Issued::LaunchStrike {
                who,
                ox: x,
                whom: y,
                orders: if rest == "move" { 1 } else { 10 },
                keys,
                buildings,
            },
            _ => Issued::LaunchPatrol {
                who,
                at: Pos::new(x, y),
                all: rest == "patrolall",
                keys,
                buildings,
            },
        });
    }
    // `@queueup`'s two numbers are the type and the count, and its objects
    // are buildings.
    if verb == "queueup" {
        let [who, ty, num, ref buildings @ ..] = nums[..] else {
            return None;
        };
        let buildings: Vec<i16> = buildings
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if buildings.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::QueueUp {
            who,
            ty,
            num,
            buildings,
        });
    }
    // `@settransport`'s one number is the flag.
    if verb == "settransport" {
        let [who, flag, ref objects @ ..] = nums[..] else {
            return None;
        };
        let objects: Vec<i16> = objects
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if objects.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::SetTransport { who, flag, objects });
    }
    // `@spell`'s craft and target come before its point.
    if verb == "spell" {
        let [who, spell, ox, whom, x, y, ref objects @ ..] = nums[..] else {
            return None;
        };
        let objects: Vec<i16> = objects
            .iter()
            .take(32)
            .map(|&o| i16::try_from(o).ok())
            .collect::<Option<_>>()?;
        if objects.is_empty() || !(0..8).contains(&who) {
            return None;
        }
        return Some(Issued::Spell {
            who,
            spell,
            ox,
            whom,
            at: Pos::new(x, y),
            objects,
        });
    }
    let (build, nums) = if verb == "build" {
        let [who, x, y, build, ref objects @ ..] = nums[..] else {
            return None;
        };
        (build, [&[who, x, y][..], objects].concat())
    } else {
        (0, nums)
    };
    let [who, x, y, ref objects @ ..] = nums[..] else {
        return None;
    };
    let objects: Vec<i16> = objects
        .iter()
        .take(32)
        .map(|&o| i16::try_from(o).ok())
        .collect::<Option<_>>()?;
    if objects.is_empty() || !(0..8).contains(&who) {
        return None;
    }
    let to = Pos::new(x, y);
    Some(match verb {
        "patrol" => Issued::Patrol { who, to, objects },
        "guard" => Issued::Guard {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "follow" => Issued::Follow {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "garrison" => Issued::Garrison {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "form" => Issued::Form {
            who,
            form: x,
            rotate: y,
            objects,
        },
        "attack" => Issued::Attack {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "attackadd" => Issued::AttackAdd {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "amove" => Issued::AttackMove { who, to, objects },
        "attackground" => Issued::AttackGround { who, to, objects },
        "moveadd" => Issued::MoveAdd { who, to, objects },
        "explore" => Issued::Explore { who, to, objects },
        "flee" => Issued::Flee { who, to, objects },
        "flight" => Issued::Flight {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "strike" => Issued::Strike {
            who,
            ox: x,
            whom: y,
            objects,
        },
        "build" => Issued::Build {
            who,
            to,
            build,
            objects,
        },
        "repair" => Issued::Repair {
            who,
            ox: x,
            whom: y,
            objects,
        },
        _ => Issued::Move { who, to, objects },
    })
}

/// An issuer line, `@move <who> <x> <y> <o> [<o> …]`, as the turn pump
/// processes the command `rontrace.dll` issued for it (`docs/GOLDEN.md`
/// §17).
///
/// The DLL calls `CommandManager::issue_move_to@00941720` with a plain
/// right-click's arguments — `QUEUE_NEW`, no angle, `MOVE_TO`, form and
/// width −1, no disembark (`WorldMap::on_right_up@008c7050:203`) — on a
/// `GroupOut` listing the objects, and refuses by an INFO record, issuing
/// nothing, when an object is not a live captain of `who`. So the command
/// that reaches the pump is a `group` of exactly those captains and a
/// `move_to`, and [`crate::input::group_move_to`] is its entry.
///
/// `play` is the seat's (`console->play`, which `be` moves with `->who`):
/// the player `CommandManager::process_turn@0093ef10` stamps on the
/// package, and the `group` command's `play` write ([`group_play`]).
fn issue(line: &Staged, play: i32, built: &mut Built, done: &mut Applied) {
    let word = command_word(&line.text);
    if let Some(rest) = line.text.strip_prefix("@key ") {
        let mut tok = rest.split_whitespace();
        let action = tok.next().unwrap_or("");
        let who: i32 = tok
            .next()
            .and_then(|t| t.parse().ok())
            .unwrap_or(CONSOLE_WHO);
        let objects: Vec<i16> = tok.filter_map(|t| t.parse().ok()).collect();
        // Every bound option here sends a `group` of the selection ahead of
        // its command, as each `input::group_*` entry below reads it: a
        // building group is recorded and takes no write. Diff-backed for
        // `OPTION_PEASANT_ALARM` (chapter one hundred and thirteen, item
        // 4909). SEAM: the other options' `Options::*` bodies are not
        // re-read for the list they hand `add_group`, and no widening
        // parts without their write (item 4900, parked 4900a).
        if matches!(
            action,
            "OPTION_AIRBASE_RECALL"
                | "OPTION_AIRBASE_SCRAMBLE"
                | "OPTION_QUEUE"
                | "OPTION_PEASANT_ALARM"
                | "OPTION_RETURN"
                | "OPTION_DISBAND"
                | "OPTION_VILLAGE_GATHER_ALL"
        ) {
            group_play(built, who, play, &objects);
        }
        let n = match action {
            "OPTION_AIRBASE_RECALL" => crate::input::group_recall(built, who, &objects),
            "OPTION_AIRBASE_SCRAMBLE" => crate::input::group_scramble(built, who, &objects),
            "OPTION_QUEUE" => crate::input::group_stop_spell(built, who, &objects),
            // `Options::do_alarm@0071c3f0` on a selection of Citizens (item
            // 3916, `docs/GOLDEN.md` §163).
            "OPTION_PEASANT_ALARM" => crate::input::group_alarm_peasant(built, who, &objects),
            // `Options::recall_aircraft@0071c670`'s `recall` (byte 0x23) on
            // a selection of units (item 3911, `docs/GOLDEN.md` §158).
            "OPTION_RETURN" => crate::input::group_recall_units(built, who, &objects),
            "OPTION_DISBAND" => crate::input::group_disband(built, who, &objects, false),
            "OPTION_VILLAGE_GATHER_ALL" => {
                crate::input::group_city_gather(built, who, &objects, -1)
            }
            _ => {
                done.skip(&word, "a bound option this interpreter does not act on");
                return;
            }
        };
        if n == 0 {
            done.skip(&word, "no selected object of who's is live");
            return;
        }
        done.ran += 1;
        return;
    }
    if parse_issuer(&line.text).is_some_and(|i| refused_object(built, &i).is_some()) {
        done.skip(
            &word,
            "a named object is not a live captain of who's: the DLL's refusal 3",
        );
        return;
    }
    if let Some(issued) = parse_issuer(&line.text)
        && issued.carries_group()
    {
        let (who, named, _) = issued.named();
        let named = named.to_vec();
        group_play(built, who, play, &named);
    }
    // `@patrol` is `issue_patrol@00941800` with `QUEUE_NEW`, a `group` and
    // a `patrol`, whose entry is [`crate::input::group_patrol`] (item 693).
    let n = match parse_issuer(&line.text) {
        Some(Issued::Move { who, to, objects }) => {
            crate::input::group_move_to(built, who, &objects, to, 2, false, 0, 1, -1, -1, false)
        }
        // `@moveadd` is the same issuer at `QUEUE_LAST` (item 2131).
        Some(Issued::MoveAdd { who, to, objects }) => {
            crate::input::group_move_to(built, who, &objects, to, 1, false, 0, 1, -1, -1, false)
        }
        Some(Issued::Patrol { who, to, objects }) => {
            crate::input::group_patrol(built, who, &objects, to, 2)
        }
        // `@guard` is `issue_guard@00941ed0` with `QUEUE_NEW`, a `group`
        // and a `guard`, whose entry is [`crate::input::group_guard`]
        // (item 696).
        Some(Issued::Guard {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_guard(built, who, &objects, ox, whom, 2),
        // `@follow` is `issue_follow@00941e70` with `QUEUE_NEW`, a `group`
        // and a `follow`, whose entry is [`crate::input::group_follow`]
        // (item 714).
        Some(Issued::Follow {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_follow(built, who, &objects, ox, whom, 2),
        // `@garrison` is `issue_garrison@00941a70` with `QUEUE_NEW`, a
        // `group` and a `garrison`, whose entry is
        // [`crate::input::group_garrison`]; `@eject` is
        // `issue_eject_all@00941ca0` on a group of buildings,
        // [`crate::input::group_eject_all`] (item 718).
        Some(Issued::Garrison {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_garrison(built, who, &objects, ox, whom, 2),
        Some(Issued::Eject { who, buildings }) => {
            crate::input::group_eject_all(built, who, &buildings, 0)
        }
        // `@form` is `issue_form@00941580` with `QUEUE_NEW`, a `group`
        // and a `form`, whose entry is [`crate::input::group_form`] (item
        // 723, `docs/GOLDEN.md` §22).
        Some(Issued::Form {
            who,
            form,
            rotate,
            objects,
        }) => crate::input::group_form(built, who, &objects, form, rotate, 2),
        // `@amove` is `issue_move_to@00941720` with `ATTACK_TO`, whose
        // entry is [`crate::input::group_move_to`] with `orders` 2 (item
        // 731, `docs/GOLDEN.md` §23).
        Some(Issued::AttackMove { who, to, objects }) => {
            crate::input::group_move_to(built, who, &objects, to, 2, false, 0, 2, -1, -1, false)
        }
        // `@explore` and `@flee` are `issue_move_to@00941720` with
        // `EXPLORE_TO` (3) and `FLEE_TO` (4), whose entry is
        // [`crate::input::group_move_to`] with that `orders` byte (item
        // 738, `docs/GOLDEN.md` §24).
        Some(Issued::Explore { who, to, objects }) => {
            crate::input::group_move_to(built, who, &objects, to, 2, false, 0, 3, -1, -1, false)
        }
        Some(Issued::Flee { who, to, objects }) => {
            crate::input::group_move_to(built, who, &objects, to, 2, false, 0, 4, -1, -1, false)
        }
        // `@attack` is `issue_attack@009415e0` with `ignore` 0 and
        // `QUEUE_NEW`, a `group` and an `attack`, whose entry is
        // [`crate::input::group_attack`] (item 731, `docs/GOLDEN.md` §23).
        Some(Issued::Attack {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_attack(built, who, &objects, ox, whom, 0, 2),
        // `@attackadd` is the same call at `QUEUE_LAST` (1), the
        // shift-click (item 3936, `docs/GOLDEN.md` §170).
        Some(Issued::AttackAdd {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_attack(built, who, &objects, ox, whom, 0, 1),
        // `@flight` and `@strike` are `issue_flight@00941d40` with
        // `MOVE_TO` (1) and `ATTACK` (10), a `group` and a `flight`, whose
        // entry is [`crate::input::group_flight`] (item 746,
        // `docs/GOLDEN.md` §25).
        Some(Issued::Flight {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_flight(built, who, &objects, ox, whom, 1),
        Some(Issued::Strike {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_flight(built, who, &objects, ox, whom, 10),
        // `@build` is `issue_build@00941c30` with the point twice and
        // `QUEUE_NEW`, a `group` and a `build`, whose entry is
        // [`crate::input::group_build`] (item 779, `docs/GOLDEN.md` §26).
        Some(Issued::Build {
            who,
            to,
            build,
            objects,
        }) => crate::input::group_build(built, who, &objects, to, build, 2),
        // `@spell` is `issue_spell@00941b80`, a `group` and a `spell`,
        // whose entry is [`crate::input::group_spell`] (item 790,
        // `docs/GOLDEN.md` §27).
        Some(Issued::Spell {
            who,
            spell,
            ox,
            whom,
            at,
            objects,
        }) => crate::input::group_spell(built, who, &objects, spell, ox, whom, at),
        // `@settransport` is `issue_set_transport@00941910`, a `group` and a
        // `set_transport`, whose entry is
        // [`crate::input::group_set_transport`] (item 803, `docs/GOLDEN.md`
        // §28).
        Some(Issued::SetTransport { who, flag, objects }) => {
            crate::input::group_set_transport(built, who, &objects, flag)
        }
        // `@repair` is `issue_swarm_around@009416b0` with `QUEUE_NEW` and
        // `REPAIR`, a `group` and a `swarm_around`, whose entry is
        // [`crate::input::group_swarm_around`] (item 813, `docs/GOLDEN.md`
        // §29).
        Some(Issued::Repair {
            who,
            ox,
            whom,
            objects,
        }) => crate::input::group_swarm_around(built, who, &objects, ox, whom, 2, 13),
        // `@alarm` is `issue_alarm@00941d00` on a group of buildings, a
        // `group` and an `alarm`, whose entry is [`crate::input::group_alarm`];
        // `@gather` is `issue_gather@00941a20` with `QUEUE_NEW`, a `group` and
        // a `gather`, [`crate::input::group_gather`] (item 1167,
        // `docs/GOLDEN.md` §49).
        Some(Issued::Alarm { who, buildings }) => crate::input::group_alarm(built, who, &buildings),
        Some(Issued::Gather { who, ox, objects }) => {
            crate::input::group_gather(built, who, &objects, ox, 2)
        }
        // `@stance` is `issue_stance@00941530`, a `group` and a `stance`,
        // whose entry is [`crate::input::group_stance`] (item 2165,
        // `docs/GOLDEN.md` §79).
        Some(Issued::Stance {
            who,
            stance,
            objects,
        }) => crate::input::group_stance(built, who, &objects, stance),
        // `@comeout` (item 3425, `docs/GOLDEN.md` §145) is staged for the
        // original's coverage and has no entry here (parked 3425a).
        // `@unqueueunit` is `issue_unqueue@00942ce0` once per unit, an
        // `unqueue` with no `group`, whose entry is
        // [`crate::input::unqueue_unit`] (item 3981).
        Some(Issued::UnqueueUnit { who, objects }) => objects
            .iter()
            .map(|&o| crate::input::unqueue_unit(built, who, o))
            .sum(),
        // `recall` is the harness's spelling of `OPTION_RETURN`'s key (item
        // 3911): `process_recall@00947bd0` → `Group::action_recall`.
        Some(Issued::Recall { who, objects }) => {
            crate::input::group_recall_units(built, who, &objects)
        }
        // `@attackground`: a plane leader's is the air arm (item 3911), any
        // other's the ground arm (item 5499, run1029).
        Some(Issued::AttackGround { who, to, objects }) => {
            crate::input::group_attack_ground(built, who, &objects, to, 2)
        }
        Some(Issued::ComeOut { .. }) => {
            done.skip(&word, "an issuer this crate does not act on (parked 3425a)");
            return;
        }
        // `@buildmask` is `issue_buildmask@00941f80` on a group of
        // buildings, a `group` and a `buildmask`, whose entry is
        // [`crate::input::group_buildmask`] (item 867, `docs/GOLDEN.md`
        // §32).
        Some(Issued::Buildmask {
            who,
            mask,
            buildings,
        }) => crate::input::group_buildmask(built, who, &buildings, mask),
        // `@queueup` is `issue_queue_up@00941be0` on a group of buildings,
        // a `group` and a `queue_up`, whose entry is
        // [`crate::input::group_queue_up`] (item 877, `docs/GOLDEN.md`
        // §33) — a technology's too, `action_queue_up`'s research arm
        // (item 883, §35).
        Some(Issued::QueueUp {
            who,
            ty,
            num,
            buildings,
        }) => crate::input::group_queue_up(built, who, &buildings, ty, num),
        // `@unqueue` is `issue_unqueue@00942c40` once per building, an
        // `unqueue` with no `group`, whose entry is [`crate::input::unqueue`]
        // (item 884, `docs/GOLDEN.md` §34).
        Some(Issued::Unqueue { who, p, buildings }) => buildings
            .iter()
            .map(|&b| crate::input::unqueue(built, who, i32::from(b), p))
            .sum(),
        // `@gatherpoint` is `issue_gather_point@00941b20` on a group of
        // buildings, a `group` and a `gather_point`, whose entry is
        // [`crate::input::group_gather_point`] (item 928, `docs/GOLDEN.md`
        // §39).
        Some(Issued::GatherPoint {
            who,
            at,
            action,
            add,
            buildings,
        }) => crate::input::group_gather_point(built, who, &buildings, at, action, add),
        // `@launchpatrol` is `issue_launch_patrol@00941860` on a group of
        // buildings, a `group` and a `launch_patrol`, whose entry is
        // [`crate::input::group_launch_patrol`]; `@launchstrike` is
        // `issue_flight@00941d40` on one, [`crate::input::group_launch_flight`]
        // (item 976, `docs/GOLDEN.md` §42).
        Some(Issued::LaunchPatrol {
            who,
            at,
            all,
            keys,
            buildings,
        }) => crate::input::group_launch_patrol(built, who, &buildings, at, all, keys.into()),
        Some(Issued::LaunchStrike {
            who,
            ox,
            whom,
            orders,
            keys,
            buildings,
        }) => {
            crate::input::group_launch_flight(built, who, &buildings, ox, whom, orders, keys.into())
        }
        None => {
            done.skip(&word, "not an issuer line the DLL runs");
            return;
        }
    };
    if n == 0 {
        done.skip(&word, "no named object is a live unit in the simulation");
        return;
    }
    done.ran += 1;
}

/// One line per issuer line at the pump (Loop 2654): the units whose order
/// stack changed under it, or `reached no unit` — the sight refusal a
/// staged `@attack` meets sits inside the per-member issue and returns
/// nothing, so this is read off the stacks rather than the issuer.
fn reached_line(word: &str, changed: &[String]) -> String {
    if changed.is_empty() {
        format!("{word}: reached no unit")
    } else {
        format!(
            "{word}: reached {} unit(s): {}",
            changed.len(),
            changed.join(", ")
        )
    }
}

/// `create_unit(who, x, y, "type", num)`, the one `eval` body this
/// interpreter acts on: five arguments, the fourth a quoted name.
fn parse_create_unit(body: &str) -> Option<Cheat> {
    let args = body
        .trim()
        .strip_prefix("create_unit")?
        .trim()
        .strip_prefix('(')?
        .strip_suffix(')')?;
    let parts: Vec<&str> = args.split(',').map(str::trim).collect();
    let [who, x, y, name, num] = parts[..] else {
        return None;
    };
    Some(Cheat::CreateUnit {
        who: who.parse().ok()?,
        at: (x.parse().ok()?, y.parse().ok()?),
        name: name.strip_prefix('"')?.strip_suffix('"')?.to_string(),
        num: num.parse().ok()?,
    })
}

fn command_word(text: &str) -> String {
    text.split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// `ConsoleWin::parse_who@007e3ad0(arg, default)`, as far as a script uses
/// it — and the **bare-number rule is the whole of why this is a function
/// rather than a `parse`**.
///
/// The head computes `param_2 = (default < 0) ? 0 : 1`, a `who=` prefix
/// sets it to 1 and is stripped, and the digit arm at the tail is reached
/// only when it is 1: `if (param_2 == 0) goto <return the default>`
/// stands immediately above it. So a bare number is a player number only
/// where the caller passed a real default, and the caller that passes
/// `-1` — `age`'s first token, `add`'s `who=` slot — reads it as
/// something else. `age 3` is player 0's third age, not player 3's; `age
/// 3 1` is player 1's.
///
/// SEAM: the original also matches the eight player names, the eight
/// colour names and `gaia`. A script here says the number.
fn parse_who(tok: &str, allow_bare: bool) -> Option<i32> {
    let (t, tagged) = match tok.strip_prefix("who=") {
        Some(t) => (t, true),
        None => (tok, false),
    };
    if !(allow_bare || tagged) {
        return None;
    }
    match t.parse::<i32>() {
        Ok(n) if (0..8).contains(&n) => Some(n),
        _ => None,
    }
}

/// `ConsoleWin::parse_coord@007e5390` in the mode this install runs in.
///
/// The function has three arms: a leading `c` (or a bare number under
/// `coord_mode == 3`) is a raw internal coordinate, a leading `t` (or a
/// bare number under `coord_mode == 2`) is **`n × 0xc0 + 0x60`** — a tile,
/// centred — and anything else is `n × 0x300 + 0x180`, a world cell.
///
/// **This install reads a bare number as a tile**, and it is measured
/// rather than read: `docs/RUNS.md` run101–run105 staged `add hoplite
/// who=0 4,40` and the dump puts the squad's head at `(888, 7800)`, which
/// is `(4 × 192 + 96, 40 × 192 + 96)` plus `find_nearby_spot`'s offset.
/// The world arm would have asked for `(3456, 31104)`, eighteen tiles
/// away. That corrects `docs/ORACLE.md`'s stored `arg × 768 + half a
/// footprint` for the staged channel (`docs/INPUT.md` §11).
fn parse_coord(tok: &str) -> Option<i32> {
    let t = tok.trim();
    if let Some(n) = t.strip_prefix(['c', 'C']) {
        return n.parse::<i32>().ok();
    }
    let n = t
        .strip_prefix(['t', 'T'])
        .unwrap_or(t)
        .parse::<i32>()
        .ok()?;
    Some(n * 0xc0 + 0x60)
}

fn parse_pos(tok: &str) -> Option<Pos> {
    let (x, y) = tok.split_once(',')?;
    Some(Pos::new(parse_coord(x)?, parse_coord(y)?))
}

/// The console's own player — `MiscAccess::console->who`, the seat the
/// staged game is played from. Every capture so far is player 0's.
const CONSOLE_WHO: i32 = 0;

#[cfg(test)]
fn parse(text: &str) -> Cheat {
    parse_as(text, CONSOLE_WHO)
}

/// [`parse`] from `console`'s seat: every default player is
/// `console->who` (item 4313).
fn parse_as(text: &str, console: i32) -> Cheat {
    let mut tok = text.split_whitespace();
    let word = tok.next().unwrap_or("").to_ascii_lowercase();
    let rest: Vec<&str> = tok.collect();
    // **The age family's token walk**, which is `run_cmd`'s own: the first
    // token is `parse_who(·, −1)` — so only a `who=` form is a player
    // there — then the level, then one more `parse_who(·, console->who)`,
    // where a bare number *is* a player. `age 8 who=1` and `age who=1 8`
    // both read; `age 3` is player 0's.
    let level_and_who = |rest: &[&str]| -> Option<(i32, i32)> {
        let mut it = rest.iter();
        let mut who = console;
        let mut head = it.next()?;
        if let Some(w) = parse_who(head, false) {
            who = w;
            head = it.next()?;
        }
        let level = head.parse::<i32>().ok()?;
        if let Some(w) = it.next().and_then(|t| parse_who(t, true)) {
            who = w;
        }
        Some((level, who))
    };
    let who_of = |rest: &[&str]| -> i32 {
        rest.iter()
            .find_map(|t| parse_who(t, false))
            .unwrap_or(console)
    };
    match word.as_str() {
        "ai" => Cheat::Ai(
            match rest.first().map(|s| s.to_ascii_lowercase()).as_deref() {
                Some("on") => Some(true),
                Some("off") => Some(false),
                None => None,
                _ => return Cheat::Unmapped(word),
            },
        ),
        "age" => match level_and_who(&rest) {
            Some((level, who)) => Cheat::Age { who, level },
            None => Cheat::Unmapped(word),
        },
        "library" => match level_and_who(&rest) {
            Some((level, who)) => Cheat::Library { who, level },
            None => Cheat::Unmapped(word),
        },
        "military" | "civic" | "commerce" | "science" => {
            let cat = match word.as_str() {
                "military" => 0,
                "civic" => 1,
                "commerce" => 2,
                _ => 3,
            };
            match level_and_who(&rest) {
                Some((level, who)) => Cheat::Epoch { who, cat, level },
                None => Cheat::Unmapped(word),
            }
        }
        "ally" | "peace" | "war" => {
            let level = match word.as_str() {
                "ally" => 2,
                "peace" => 1,
                _ => 0,
            };
            let target = match rest.first() {
                None => None,
                Some(t) if t.eq_ignore_ascii_case("all") => Some(Target::All),
                Some(t) => match parse_who(t, true) {
                    Some(w) => Some(Target::Who(w)),
                    None => return Cheat::Unmapped(word),
                },
            };
            Cheat::Diplo { level, target }
        }
        "meet" => Cheat::Meet {
            target: match rest.first() {
                None => None,
                Some(t) if t.eq_ignore_ascii_case("all") => Some(Target::All),
                Some(t) => match parse_who(t, true) {
                    Some(w) => Some(Target::Who(w)),
                    None => return Cheat::Unmapped(word),
                },
            },
        },
        "human" | "computer" => Cheat::Control {
            who: rest
                .first()
                .and_then(|t| parse_who(t, true))
                .unwrap_or(console),
            human: word == "human",
        },
        "eval" => match parse_create_unit(&rest.join(" ")) {
            Some(c) => c,
            None => Cheat::Unmapped(word),
        },
        "add" | "insert" => {
            // `[#] typename [who=RED] [x,y]` — the leading count is a count
            // only when it parses as one (`run_cmd` case 0x4e reads
            // `String::number` and falls back to 1), and it is capped at
            // 300.
            let mut it = rest.iter().peekable();
            let num = match it.peek().and_then(|t| t.parse::<i32>().ok()) {
                Some(n) => {
                    it.next();
                    n.min(300)
                }
                None => 1,
            };
            let Some(name) = it.next() else {
                return Cheat::Unmapped(word);
            };
            let tail: Vec<&str> = it.copied().collect();
            Cheat::Add {
                num,
                name: (*name).to_string(),
                who: who_of(&tail),
                at: tail.iter().find_map(|t| parse_pos(t)),
            }
        }
        "tech" => {
            let who = rest
                .first()
                .and_then(|t| parse_who(t, true))
                .unwrap_or(console);
            let named = rest.iter().find(|t| {
                !t.starts_with("who=")
                    && !t.eq_ignore_ascii_case("on")
                    && !t.eq_ignore_ascii_case("off")
                    && t.parse::<i32>().is_err()
            });
            match named {
                // The token after the name is `parse_binary`'s: `on` gains,
                // anything else loses, and **no token only reports** the
                // state (`tell_tech`) — run422's first take wrote `tech
                // who=0 militia` and nothing changed (item 1111).
                Some(name) => match rest.iter().skip_while(|t| *t != name).nth(1) {
                    None => Cheat::Unmapped(word),
                    Some(flag) => Cheat::Tech {
                        who,
                        name: (*name).to_string(),
                        on: flag.eq_ignore_ascii_case("on"),
                    },
                },
                None => Cheat::Unmapped(word),
            }
        }
        "bird" => Cheat::Bird,
        "finish" if rest.is_empty() => Cheat::FinishAll,
        "hurry" if rest.len() <= 1 => Cheat::Finish,
        "select" => match rest.first().and_then(|t| t.parse::<i16>().ok()) {
            Some(o) => Cheat::Select {
                who: rest
                    .get(1)
                    .and_then(|t| parse_who(t, true))
                    .unwrap_or(console),
                o,
            },
            None => Cheat::Unmapped(word),
        },
        "be" => Cheat::Be(rest.first().and_then(|t| parse_who(t, true))),
        "die" => match rest.first() {
            None | Some(&"select") => Cheat::Die(None),
            Some(t) => {
                let (o, who) = t.split_once(',').unwrap_or((t, ""));
                let who = match who {
                    "" => Some(console),
                    w => parse_who(w, true),
                };
                match (o.parse::<i16>().ok(), who) {
                    (Some(o), Some(who)) => Cheat::Die(Some((who, o))),
                    _ => Cheat::Unmapped(word),
                }
            }
        },
        "resource" => {
            // The token walk is `run_cmd`'s (`7dd73f`..`7dd7e8`): an optional
            // `parse_who(·, −1)`, so only `who=`; then the good by
            // `parse_type(·, "c", 1)`, a prefix of its name, or `all`, either
            // of which advances; then `parse_amount` on the token it stands
            // on. A token that is neither leaves the type at −1 and is read
            // as the amount, and −1 takes the `all` arm.
            let mut it = rest.iter().peekable();
            let who = match it.peek().and_then(|t| parse_who(t, false)) {
                Some(w) => {
                    it.next();
                    w
                }
                None => console,
            };
            let Some(head) = it.next() else {
                return Cheat::Unmapped(word);
            };
            let (good, amount) = if head.eq_ignore_ascii_case("all") {
                (None, it.next())
            } else if let Some(g) = basic_good(head) {
                (Some(g), it.next())
            } else {
                (None, Some(head))
            };
            match amount.and_then(|t| parse_amount(t)) {
                Some(amount) => Cheat::Resource { who, good, amount },
                None => Cheat::Unmapped(word),
            }
        }
        _ => Cheat::Unmapped(word),
    }
}

/// `parse_type(·, "c", 1)` over the six basic goods, in `resourcerules.xml`'s
/// order — the bucket index. A prefix, case-insensitively, as
/// [`type_named`] reads a unit. SEAM: the rares and the other goods of the
/// table, whose buckets this simulation does not carry.
fn basic_good(tok: &str) -> Option<usize> {
    const GOODS: [&str; 6] = ["food", "timber", "wealth", "knowledge", "metal", "oil"];
    let t = tok.to_ascii_lowercase();
    GOODS
        .iter()
        .position(|g| !t.is_empty() && g.starts_with(&t))
}

/// `ConsoleWin::parse_amount@007e51a0`: the characters before the first
/// digit or `-` are skipped (so a leading `+` reads), and the rest is
/// `String::convert_int`'s. `None` where nothing numeric is left.
fn parse_amount(tok: &str) -> Option<i32> {
    let at = tok.find(|c: char| c == '-' || c.is_ascii_digit())?;
    let t = &tok[at..];
    let end = t
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && c == '-')))
        .map_or(t.len(), |(i, _)| i);
    t[..end].parse::<i32>().ok()
}

/// The age family's effect: `Leader::set_age`, `Leader::set_epoch`, and
/// `library`, which is the four epochs and then the age. False on any other.
fn set_levels(cheat: &Cheat, built: &mut Built) -> bool {
    let mut sim = built.sim.setup();
    match *cheat {
        Cheat::Age { who, level } => {
            sim.set_leader_age(who as sim::Player, level);
        }
        Cheat::Library { who, level } => {
            for cat in 0..4 {
                sim.set_leader_epoch(who as sim::Player, cat, level);
            }
            sim.set_leader_age(who as sim::Player, level);
        }
        Cheat::Epoch { who, cat, level } => {
            sim.set_leader_epoch(who as sim::Player, cat, level);
        }
        _ => return false,
    }
    true
}

/// The six words [`type_level_cheat`] obeys.
const LEVEL_WORDS: [&str; 6] = ["age", "military", "civic", "commerce", "science", "library"];

/// **The cheat in a typed line, prefix off** (item 5707, `docs/RECGAME.md`
/// §282): `CommandPackage::process_chat@009454f0` hands the console a line
/// that opens with `get_cheat_string`'s `CHEAT `, no case asked, when it is
/// sent to leaders by their bits. A line to everyone (`bits` −1) is a line.
/// SEAM: `semaphore[0] & 4`, a networked game, takes no cheat.
pub(crate) fn typed_cheat(bits: i32, text: &str) -> Option<&str> {
    const PREFIX: &str = "CHEAT ";
    let head = text.get(..PREFIX.len())?;
    (bits & 0xff != 0 && bits != -1 && head.eq_ignore_ascii_case(PREFIX))
        .then(|| &text[PREFIX.len()..])
}

/// **A typed level cheat's effect** ([`typed_cheat`]'s line): `<age|military|
/// civic|commerce|science|library> <level> <who>`, the console's seat, slot
/// 0 in a playback, with no who. The error names why any other line was
/// not obeyed.
pub(crate) fn type_level_cheat(line: &str, built: &mut Built) -> Result<(), &'static str> {
    let word = command_word(line);
    if set_levels(&parse_as(line, 0), built) {
        Ok(())
    } else if LEVEL_WORDS.contains(&word.as_str()) {
        Err("a level cheat that names no level")
    } else {
        Err("a typed cheat that is no level's")
    }
}

/// **What a typed line leaves its seat holding**, `sim` itself not moved
/// (item 5750): the seat, and its technologies behind [`type_level_cheat`]'s
/// act. `None` for a line playback does not obey, so a watcher that asks this
/// reads a line as the stream does.
#[cfg(test)]
pub(crate) fn levels_behind(
    bits: i32,
    text: &str,
    sim: &sim::Sim,
) -> Option<(usize, sim::tech::PlayerTech)> {
    let cheat = parse_as(typed_cheat(bits, text)?, 0);
    let (who, age, epochs) = match cheat {
        Cheat::Age { who, level } => (who, Some(level), 0..0),
        Cheat::Library { who, level } => (who, Some(level), 0..4),
        Cheat::Epoch { who, cat, .. } => (who, None, cat..cat + 1),
        _ => return None,
    };
    let to = match cheat {
        Cheat::Epoch { level, .. } => level,
        _ => age?,
    };
    let who = usize::try_from(who).ok()?;
    let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
    let mut p = sim.tech.get(who)?.clone();
    for line in epochs.filter_map(sim::tech::Line::of) {
        tree.set_epoch(setup, &mut p, line, to, sim.frame);
    }
    if let Some(age) = age {
        tree.set_age(setup, &mut p, age, sim.frame);
    }
    Some((who, p))
}

/// **The console's cursor on the staged channel**, `console_win +0x518/
/// +0x51c` (`mouse_coord_x/y`) — the point `bird` reads.
///
/// Nothing on the channel writes it. Its two writers are `parse_cmd` with
/// `no_mouse` 0 and `CommandPackage::process_console_cmd`, and the tracer
/// reaches neither; `ConsoleWin::ConsoleWin@007e6370` and
/// `ConsoleWin::init@007e6550` leave the field alone, and the object is a
/// `malloc(0x558)` in `System::init@00599700`. So the value is what the heap
/// left there, and it is **measured, not read**. run169's packet at logger
/// frame 701 holds `(0, 6)` in the field, and the same point as the
/// one fresh `AirPatrolOrder`'s waypoint (`docs/RUNS.md` run169). With it,
/// chapter six walks run168 to its end. At `(0, 0)` the walk parts on 894,
/// the bird's third edge coin, two frames early, because `Unit::init`
/// snaps both points onto the same seat and only the patrol point differs
/// (`docs/GOLDEN.md` §10). Whether every launch leaves the same value is
/// parked 653; run168 and run169 are two that did.
pub const STAGED_CURSOR: Pos = Pos { x: 0, y: 6 };

fn run(
    line: &Staged,
    console: i32,
    built: &mut Built,
    loaded: &Loaded,
    done: &mut Applied,
    selected: &mut Vec<(i32, i16)>,
) {
    let word = command_word(&line.text);
    // `run_cmd`'s two switches are disjoint: 56 console-only commands and
    // 45 chat-reachable ones (`docs/ORACLE.md`). A script that puts a chat
    // command behind `!`, or the reverse, reaches a case that is not there.
    let console_only = matches!(
        word.as_str(),
        "ai" | "quit" | "go" | "break" | "restart" | "eval"
    );
    if line.console != console_only {
        done.skip(&word, "the wrong half of run_cmd's two switches");
        return;
    }
    match parse_as(&line.text, console) {
        Cheat::Ai(state) => {
            built.sim.ai.ai_off = state.map_or(!built.sim.ai.ai_off, |on| !on);
            done.ran += 1;
        }
        cheat @ (Cheat::Age { .. } | Cheat::Library { .. } | Cheat::Epoch { .. }) => {
            set_levels(&cheat, built);
            done.ran += 1;
        }
        Cheat::Diplo { level, target } => {
            // The **bare** form prints the diplomacy table and changes
            // nothing: `run_cmd` case 0x2c–0x2e bails to the printer when
            // the line has no further token. Chapter one's `604 war` is
            // that form, and the two players are already at war from the
            // lobby (`docs/ARMY.md` §16.3).
            let Some(target) = target else {
                done.skip(&word, "the bare form prints the table and changes nothing");
                return;
            };
            let me = console as sim::Player;
            let live: Vec<sim::Player> = (0..built.sim.territory.players.len() as sim::Player)
                .filter(|&w| w != me)
                .collect();
            let whom: Vec<sim::Player> = match target {
                Target::All => live,
                Target::Who(w) => vec![w as sim::Player],
            };
            for w in whom {
                built.sim.setup().set_diplo(me, w, level);
            }
            done.ran += 1;
        }
        Cheat::Meet { target } => {
            let Some(target) = target else {
                done.skip(&word, "the bare form prints the table and changes nothing");
                return;
            };
            let me = console as sim::Player;
            let n = built.sim.territory.players.len() as sim::Player;
            let whom: Vec<sim::Player> = match target {
                Target::All => (0..n).filter(|&w| w != me).collect(),
                Target::Who(w) if (w as sim::Player) < n && w as sim::Player != me => {
                    vec![w as sim::Player]
                }
                Target::Who(_) => {
                    done.skip(&word, "the console's own seat, or no such leader");
                    return;
                }
            };
            for w in whom {
                built.sim.treaty_on(me, w, 1);
            }
            done.ran += 1;
        }
        Cheat::Control { who, human } => {
            if let Some(n) = built.sim.cities.nation.get_mut(who as usize) {
                n.human = human;
                done.ran += 1;
            } else {
                done.skip(&word, "no such leader");
            }
        }
        Cheat::Tech { who, name, on } => {
            if !on {
                done.skip(&word, "`tech … off` is not modelled");
                return;
            }
            // `run_cmd`'s `tech` case names its argument through
            // `parse_type(·, "tubs", 2)` (`007dd966`..`007dd9b4`), the same
            // underscore-to-space, exact-then-prefix rule as `add`'s
            // (item 1078: `missile_shield` is Missile Shield). The category
            // string, read off run424's packet, is `tubs`, and `parse_type`
            // walks the unit types ahead of the technologies: `militia` is
            // the Militia's own bit, which `has_tech` reads for a unit
            // (item 1111, `docs/GOLDEN.md` §48). Its `b` block walks the
            // building types (`0x19e..0x21f`) after the units and ahead of
            // the technologies (`parse_type@007e4050`), so `keep` is the
            // Keep, and `gain_tech` on a building type runs step 8's
            // conversion (item 1310, `docs/GOLDEN.md` §56). SEAM: the
            // crafts of the same string, and the shorter prefixes
            // `parse_type` tries before it gives up.
            let exact = |names: &[String]| {
                let want = name.replace('_', " ").to_ascii_lowercase();
                names.iter().position(|n| n.to_ascii_lowercase() == want)
            };
            let tree = exact(&loaded.unit_type_names)
                .map(|u| loaded.unit_tree[u])
                .or_else(|| exact(&loaded.build_type_names).map(|b| loaded.build_tree[b]))
                .or_else(|| exact(&loaded.tech_names).map(|t| loaded.tech_tree[t]))
                .or_else(|| type_named(&loaded.tech_names, &name).map(|t| loaded.tech_tree[t]))
                .or_else(|| named_unit(loaded, &name).map(|u| loaded.unit_tree[u]));
            match tree {
                Some(t) => {
                    built.sim.setup().gain_tech(who as sim::Player, t);
                    done.ran += 1;
                }
                None => done.skip(&word, "no technology of that name"),
            }
        }
        Cheat::Add { num, name, who, at } => add(&word, num, &name, who, at, built, loaded, done),
        Cheat::CreateUnit { who, at, name, num } => {
            // `ScenarioFuncSet::get_type_index@00a03480`: the type's name
            // string, compared whole — the record's `NAME`, then its
            // `TYPENAME` — and `add_unit`'s own gates: a 1-based player
            // that is alive and playing (`leaders[who-1] & 3`).
            let ty = loaded
                .unit_names
                .iter()
                .position(|n| *n == name)
                .or_else(|| loaded.unit_type_names.iter().position(|n| *n == name));
            let Some(ty) = ty else {
                done.skip(&word, "create_unit: no unit type of that name (-1)");
                return;
            };
            match built
                .sim
                .setup()
                .scenario_add_unit((who - 1) as sim::Player, ty, at, num)
            {
                Some(made) => {
                    for &u in &made {
                        let unit = &built.sim.units[u];
                        done.landed.push(format!(
                            "create_unit {name} who={}: {}/{} at ({},{})",
                            who - 1,
                            unit.owner,
                            unit.index,
                            unit.pos.x,
                            unit.pos.y
                        ));
                    }
                    done.units += made.len();
                    done.ran += 1;
                }
                None => done.skip(&word, "create_unit returned -1"),
            }
        }
        // `Script::apply` takes `be` before `run` is reached: the seat is
        // the script's, not the simulation's.
        Cheat::Be(_) => done.skip(&word, "the seat is the script's (Script::apply)"),
        Cheat::Select { who, o } => {
            *selected = vec![(who, o)];
            done.ran += 1;
        }
        finish @ (Cheat::Finish | Cheat::FinishAll) => {
            // `finish` is case `0x4f` (500000), `hurry` case `0x51`
            // (`hurry_action`): `hurry_action`'s building arm: not a unit (vslot `0xc`), so
            // `BuildData::is_active` clear → `Build::activate(0, 1, 1)`,
            // then the queue arm (`Sim::cheat_finish`: the head, or the
            // first non-unit behind a done head, takes its train time),
            // then `job_counter += 10000` and `do_queue(0)`. SEAM: the
            // unit arm (`+0x64 += 10000` on a `0x15f` type, an Aircraft
            // Carrier: no counter here).
            let mut any = false;
            for &(who, o) in selected.iter() {
                if let Some(b) = built.sim.building_by_o(who as sim::Player, o) {
                    if matches!(finish, Cheat::FinishAll) {
                        built.sim.setup().cheat_finish_all(b);
                    } else {
                        built.sim.setup().cheat_finish(b);
                    }
                    any = true;
                }
            }
            if any {
                done.ran += 1;
            } else {
                done.skip(&word, "no selected building (the unit arm is not modelled)");
            }
        }
        Cheat::Bird => {
            // `run_cmd` case `0x52`: `Objects::init_unit(objects, 9,
            // BASE_GAIATYPES, x, y, −1, −1, −1)` on the raw cursor — no
            // `find_nearby_spot` and no `WorldData::restrict`, where `nuke`
            // beside it has one — and `Unit::add_air_patrol_order` on the
            // same point when the unit was made. The guard in front,
            // `(semaphore & 4) == 0 || no_mouse != 0`, always passes on the
            // channel, which calls with `no_mouse` 1. It is the sampling's
            // own pair, so it is the sampling's entry point.
            if built.sim.setup().spawn_bird_at(STAGED_CURSOR).is_some() {
                done.units += 1;
                done.ran += 1;
            } else {
                done.skip(&word, "no bird type loaded");
            }
        }
        Cheat::Resource { who, good, amount } => {
            // `7dd7e8`: an amount of 0 prints the totals and writes nothing.
            // `7dd7f4`: `Game::is_solo`, or the command's own flag — a staged
            // game is solo.
            if amount == 0 {
                done.skip(
                    &word,
                    "an amount of 0 prints the totals and changes nothing",
                );
                return;
            }
            if !(0..built.sim.territory.players.len() as i32).contains(&who) {
                done.skip(&word, "no such leader");
                return;
            }
            built
                .sim
                .setup()
                .cheat_resource(who as sim::Player, good, amount);
            done.ran += 1;
        }
        Cheat::Die(target) => {
            let targets = match target {
                Some(t) => vec![t],
                None => selected.clone(),
            };
            // `(*(byte *)(obj + 8) & 1) != 0`: only a live object dies.
            let mut any = false;
            for (who, o) in targets {
                if let Some(b) = built.sim.building_by_o(who as sim::Player, o) {
                    built.sim.setup().die_building(b);
                    any = true;
                } else if let Some(u) = built.sim.unit_by_o(who as sim::Player, o) {
                    // The unit arm (item 3989): `Unit::die@0060eda0` with
                    // `dtype` 0 — `close`, no death draw, and the hold.
                    built.sim.setup().cheat_die_unit(u);
                    any = true;
                }
            }
            if any {
                done.ran += 1;
            } else {
                done.skip(&word, "no live object");
            }
        }
        Cheat::Unmapped(w) => done.skip(&w, "not in the interpreter's cheat set"),
    }
}

/// `run_cmd` case 0x4d/0x4e's loop, and the two entry points under it.
///
/// A **unit** type takes `UnitType::find_nearby_spot(x, y, 0, 0xc00, 0,
/// 0x55555555, FILTER_NOT_ME, −1, −1, …)` and then
/// `Objects::init_unit(who, type, spot, −1, −1, −1)` — which is itself a
/// squad loop, `uber_size` units threaded `o_up`/`o_down`
/// ([`sim::Sim::init_unit`]). A **building** type takes
/// `Objects::init_build` once, then `Build::activate`, and **breaks out of
/// the count loop**, so a leading count places one finished building and
/// not `num` of them.
#[expect(
    clippy::too_many_arguments,
    reason = "the original's own argument list"
)]
fn add(
    word: &str,
    num: i32,
    name: &str,
    who: i32,
    at: Option<Pos>,
    built: &mut Built,
    loaded: &Loaded,
    done: &mut Applied,
) {
    let Some(at) = at else {
        // `no_mouse = 1`, so `parse_cmd` never refreshes `mouse_coord_x/y`
        // and an omitted coordinate silently reuses a stale cursor
        // (`docs/ORACLE.md`). There is no cursor here and guessing one
        // would be worse than refusing.
        done.skip(word, "no x,y and the channel has no cursor");
        return;
    };
    if !(0..built.sim.territory.players.len() as i32).contains(&who) {
        done.skip(word, "no such leader");
        return;
    }
    let target = add_named(loaded, name);
    if let Some(AddTarget::Unit(ty)) = target {
        for _ in 0..num.max(0) {
            let Some(spot) =
                built
                    .sim
                    .find_nearby_spot_type(ty, at, 0, 0xc00, 0, sim::movement::Angle::INITIAL)
            else {
                done.skip(word, "find_nearby_spot found no room");
                return;
            };
            let head = built.sim.setup().init_unit(who as sim::Player, ty, spot);
            let u = &built.sim.units[head];
            done.landed.push(format!(
                "add {name} who={who}: {}/{} at ({},{}) for ({},{})",
                u.owner, u.index, u.pos.x, u.pos.y, at.x, at.y
            ));
            // The squad's members, as `Sim::init_unit` threads them.
            let mut n = 1;
            let mut at_unit = head;
            while let Some(next) = built.sim.units[at_unit].o_down {
                n += 1;
                at_unit = next;
            }
            done.units += n;
        }
        done.ran += 1;
        return;
    }
    if let Some(AddTarget::Build(ty)) = target {
        // One, whatever the count says: `init_build`'s arm breaks.
        //
        // **Placed and finished, not ordered** (item 552). The arm is
        // `Objects::init_build(who, type, x, y, 0, −1)` — no price, no site
        // test, no city limit — and then, for a line without `NEW`, the
        // building's vslot `0x1a8`, `Build::activate`, with `(captured 0,
        // announce 1, counted 0)` pushed at `0x7e055b`–`0x7e0563`. This arm
        // took [`sim::Sim::place_building`] until chapter four staged the
        // first building: that is `Group::action_build`, which charges the
        // price and leaves an unstarted site, so run132's Temple never set
        // its city's temple bit and the border never moved. `NEW`, the
        // unfinished form, is not parsed; no chapter uses it.
        // `init_build`'s own `snap_center`, with its dock arm (item 803):
        // an `add dock` on a shore tile lands on the water beside it.
        let at = built
            .sim
            .snap_center_placed(ty, at, Some(who as sim::Player));
        let b = built
            .sim
            .setup()
            .init_build(who as sim::Player, ty, at, false);
        built.sim.setup().activate(b, false, false);
        done.buildings += 1;
        done.ran += 1;
        return;
    }
    done.skip(word, "no unit or building of that name");
}

/// `ConsoleWin::parse_type`'s matching, as far as a script needs it.
///
/// The function underscores-to-spaces the typed token
/// (`String::replace(L'_', L' ')`) and then walks each category's name
/// table — the 402 unit types first, then the 543 building types — asking
/// `String::ignore(typed, name, len)` and, on a miss, the same against the
/// name with its spaces purged. That is `parse_who`'s shape exactly, and it
/// is a **prefix** match rather than an equality: `docs/RUNS.md`
/// run101–run105 staged `add hoplite` and got the type whose name is
/// `Hoplites`.
///
/// So: exact first, then prefix, each case-insensitively and each also
/// against the space-purged name. Units before buildings, because the
/// original asks in that order and a name that matches both is the unit.
fn type_named(names: &[String], name: &str) -> Option<usize> {
    let want = name.replace('_', " ").to_ascii_lowercase();
    let purged = want.replace(' ', "");
    let hit = |f: &dyn Fn(&str, &str) -> bool| {
        names.iter().position(|n| {
            let lower = n.to_ascii_lowercase();
            f(&lower, &want) || f(&lower.replace(' ', ""), &purged)
        })
    };
    hit(&|n: &str, w: &str| n == w).or_else(|| hit(&|n: &str, w: &str| n.starts_with(w)))
}

/// What an `add` token names: a unit record or a building record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AddTarget {
    Unit(usize),
    Build(usize),
}

/// **`add`'s own walk** — `run_cmd`'s call `parse_type(·, ·, 3)`
/// (`ConsoleWin::run_cmd@007d6a70`, the decompile's line 8368) and `ConsoleWin::parse_type@007e4050`'s
/// length loop (item 3797, `docs/GOLDEN.md` §152). The compare length
/// starts at 32 and steps down to the call's minimum, 3 (`iVar2 + -1`); at
/// each length the unit types are walked from `0x32` in `TypeIndex` order,
/// then the building types, and each `TypeData::name` (`+0x60`, the `NAME`
/// column — never `type_name` at `+0xb0`) is asked `String::ignore(typed,
/// name, len)` and again with the name's spaces purged. So the **longest
/// prefix** of the token that some name starts with wins, the lowest index
/// at that length: `elite_special_forces_spanish` is the generic Elite
/// Special Forces (77) on its first twenty characters, as run1468's `0/22`
/// reads, and `mirage` and `hind` — `TYPENAME`s whose `NAME`s an earlier
/// generic type holds — name nothing (no `1/29`, no `2/29` on its block
/// 701). `ignore` reads as a compare over `min(len, typed)` characters,
/// which is what lets `hoplite` name `Hoplites` (run101–run105).
///
/// SEAM: the `tech` arm's `parse_type(·, "tubs", 2)` still takes
/// [`type_named`]'s exact-then-prefix rule.
fn add_named(loaded: &Loaded, name: &str) -> Option<AddTarget> {
    const LONGEST: usize = 32;
    const SHORTEST: usize = 3;
    let typed: Vec<char> = name.replace('_', " ").to_lowercase().chars().collect();
    let agrees = |n: &str, len: usize| {
        let k = len.min(typed.len());
        let hit = |c: &str| {
            let c: Vec<char> = c.to_lowercase().chars().collect();
            c.len() >= k && c[..k] == typed[..k]
        };
        hit(n) || hit(&n.replace(' ', ""))
    };
    (SHORTEST..=LONGEST).rev().find_map(|len| {
        loaded
            .unit_names
            .iter()
            .position(|n| agrees(n, len))
            .map(AddTarget::Unit)
            .or_else(|| {
                loaded
                    .build_names
                    .iter()
                    .position(|n| agrees(n, len))
                    .map(AddTarget::Build)
            })
    })
}

fn named_unit(loaded: &Loaded, name: &str) -> Option<usize> {
    type_named(&loaded.unit_type_names, name).or_else(|| type_named(&loaded.unit_names, name))
}

#[cfg(test)]
mod tests {
    /// Loops 2654 and 2970 (the thirty-ninth pass): an issuer line says
    /// what it reached, an `add` says where it landed, and both survive
    /// the fold into the walk's `Applied`.
    #[test]
    fn an_issuer_line_names_what_it_reached_and_an_add_where_it_landed() {
        assert_eq!(
            super::reached_line("@attack", &[]),
            "@attack: reached no unit"
        );
        assert_eq!(
            super::reached_line(
                "@attack",
                &[
                    "1/27 orders 0->1".to_string(),
                    "1/28 orders 1->2".to_string()
                ]
            ),
            "@attack: reached 2 unit(s): 1/27 orders 0->1, 1/28 orders 1->2"
        );
        let mut a = super::Applied::default();
        let mut b = super::Applied::default();
        b.landed
            .push("add hoplite who=1: 1/27 at (6552,18840) for (6540,18800)".to_string());
        b.reached.push("@attack: reached no unit".to_string());
        a.merge(&b);
        a.merge(&b);
        assert_eq!(a.landed.len(), 2);
        assert_eq!(a.reached.len(), 2);
    }

    use super::*;

    /// **What each chapter of the golden record asks for and the interpreter
    /// will not do**, one row per file under `tools/gamelog/golden/`
    /// (`docs/GOLDEN.md`). A word lands here when [`parse`] refuses it outright
    /// or when it parses into the bare diplomacy form, which prints the table
    /// and changes nothing (`docs/INPUT.md` §11.6) — the two ways a staged line
    /// can be carried and not acted on.
    ///
    /// The point of pinning it is that a new chapter cannot quietly spend a
    /// capture on a verb the harness drops: adding one either leaves this table
    /// alone or states the debt in the same commit.
    const CHAPTER_DEBT: &[(&str, &[&str])] = &[
        // The bare `war`: chapter one's squads engage because a Quick Battle
        // already starts at war, not because of the line (item 364).
        ("chapter1.cmd", &["war"]),
        // Chapter ten (sorted as the directory is): two `@patrol` issuer lines, the patrol line (item
        // 693, `docs/GOLDEN.md` §18).
        ("chapter10.cmd", &[]),
        ("chapter100.cmd", &[]),
        ("chapter101.cmd", &[]),
        ("chapter102.cmd", &[]),
        ("chapter103.cmd", &[]),
        ("chapter104.cmd", &[]),
        ("chapter105.cmd", &[]),
        ("chapter106.cmd", &[]),
        // Chapter one hundred and seven: a Fort added and killed by the
        // console's `die`, which the interpreter acts on (item 3901,
        // `docs/GOLDEN.md` §157).
        ("chapter107.cmd", &[]),
        // Chapter one hundred and nine: chapter thirty-three's lobby, the
        // Airbase selected by `select` and two bound keys, `@key`, which the
        // interpreter acts on (item 3912, `docs/GOLDEN.md` §159).
        ("chapter109.cmd", &[]),
        // Chapter eleven: two `@guard` issuer lines and a `@move`, the guard
        // line (item 696, `docs/GOLDEN.md` §19).
        ("chapter11.cmd", &[]),
        // Chapter one hundred and ten: chapter nineteen's cast, the Spy
        // selected by `select` mid-hold and the key bound to `OPTION_QUEUE`,
        // `@key` (item 3913, `docs/GOLDEN.md` §160).
        ("chapter110.cmd", &[]),
        // Chapter one hundred and eleven: chapter nine's Chariot selected by
        // `select` and the key bound to `OPTION_DISBAND`, `@key` (item 3914,
        // `docs/GOLDEN.md` §161).
        ("chapter111.cmd", &[]),
        // Chapter one hundred and twelve: the golden City selected and the
        // key bound to `OPTION_VILLAGE_GATHER_ALL`, `@key`, then two Citizens
        // (item 3915, `docs/GOLDEN.md` §162).
        ("chapter112.cmd", &[]),
        // Chapter one hundred and thirteen: chapter thirty-nine's lobby, three
        // Citizens selected by `select` and the key bound to
        // `OPTION_PEASANT_ALARM`, `@key` (item 3916, `docs/GOLDEN.md` §163).
        ("chapter113.cmd", &[]),
        ("chapter114.cmd", &[]),
        // Chapter one hundred and fifteen: chapter thirteen's cast, a second
        // Barracks, and three `@queueup` presses of `DISBAND` (666) (item
        // 3918, `docs/GOLDEN.md` §165).
        ("chapter115.cmd", &[]),
        // Chapter one hundred and sixteen: a General and a Hoplite squad, and
        // the General's Entrench, `@spell` (item 3919, `docs/GOLDEN.md` §166).
        ("chapter116.cmd", &[]),
        // Chapter one hundred and seventeen: chapter ninety-one's lobby, a
        // Scout's Counterintelligence on an enemy Spy (item 3920,
        // `docs/GOLDEN.md` §167).
        ("chapter117.cmd", &[]),
        // Chapter one hundred and eighteen: chapter one hundred and
        // fifteen's staging and a fourth `@queueup` of `DISBAND` at the
        // Barracks in city 0 (item 3930, `docs/GOLDEN.md` §168).
        ("chapter118.cmd", &[]),
        // Chapter one hundred and nineteen: chapter one hundred and
        // eighteen's staging with a Temple in city 0 in place of the second
        // Barracks (item 3934, `docs/GOLDEN.md` §169).
        ("chapter119.cmd", &[]),
        // Chapter twelve: two `@follow` issuer lines and four `@move`s, the
        // follow line (item 714, `docs/GOLDEN.md` §20).
        ("chapter12.cmd", &[]),
        // Chapter one hundred and twenty: a standing Envelop and an
        // `@attackadd` behind it on an enemy Barracks (item 3936,
        // `docs/GOLDEN.md` §170).
        ("chapter120.cmd", &[]),
        // Chapter one hundred and twenty-one: chapter one hundred and
        // twenty's Envelop with the `@attackadd` on a who=1 Citizen walked
        // north by `be 1` (item 3939, `docs/GOLDEN.md` §171).
        ("chapter121.cmd", &[]),
        // Chapter one hundred and twenty-two: two `@queueup` presses on a
        // Barracks and a Stable together (item 3966, `docs/GOLDEN.md` §172).
        ("chapter122.cmd", &[]),
        // Chapter one hundred and twenty-three: two `@patrol` presses, a
        // Helicopter with a Hoplite squad and a Helicopter alone (item 3967,
        // `docs/GOLDEN.md` §173).
        ("chapter123.cmd", &[]),
        // Chapter one hundred and twenty-four: chapter twenty-two's game
        // and an `@strike` from inside the base on a Barracks who=0 has not
        // seen (item 3968, `docs/GOLDEN.md` §174).
        ("chapter124.cmd", &[]),
        // Chapter one hundred and twenty-five: a first Library closed with a
        // technology queued, the last closed, and a new one ordered (item
        // 3969, `docs/GOLDEN.md` §175).
        ("chapter125.cmd", &[]),
        // Chapter one hundred and twenty-six: a Mayan City with a Temple, a
        // Tower on the Militia bit with a General inside, and two Chariots
        // at them (item 3970, `docs/GOLDEN.md` §176).
        ("chapter126.cmd", &[]),
        // Chapter one hundred and twenty-seven: a Spy's Bribe and Informer
        // from range with every spy upgrade held, and a Bribe on a Catapult
        // (item 3985, `docs/GOLDEN.md` §178).
        ("chapter127.cmd", &[]),
        // Chapter one hundred and twenty-eight: the patriots' armour beside
        // a fight — a Comrade's Hoplites, a Monarch's Heavy Knight and a
        // Senator's Barracks struck (item 3986, `docs/GOLDEN.md` §179).
        ("chapter128.cmd", &[]),
        // Chapter one hundred and twenty-nine: the patriot repair beside a
        // Senator and a President, and the garrison heal under Herbal Lore
        // (item 3987, `docs/GOLDEN.md` §180).
        ("chapter129.cmd", &[]),
        // Chapter thirteen's lobby and an `@comeout`, a coverage staging
        // (item 3425, `docs/GOLDEN.md` §145).
        ("chapter13-comeout.cmd", &[]),
        // Chapter thirteen: two `@garrison` issuer lines and an `@eject`, the
        // garrison line (item 718, `docs/GOLDEN.md` §21).
        ("chapter13.cmd", &[]),
        // Chapter one hundred and thirty: a lone Spy patrolled mid-Bribe
        // (`UnitData::is_busy`'s spell half), and a mandatory attack with a
        // queued move whose target another squad kills (`Unit::fight`'s
        // kill-only tail; item 3988, `docs/GOLDEN.md` §181).
        ("chapter130.cmd", &[]),
        // Chapter one hundred and thirty-one: a gather point on a Citizen
        // that dies (`Build::replace_gather`), and a Disband queued at a
        // second Library then cancelled where it stands (item 3989,
        // `docs/GOLDEN.md` §182).
        ("chapter131.cmd", &[]),
        // Chapter one hundred and thirty-two: land-based air — a blow on an
        // Airbase scrambles its Fighter, its homes razed under its planes,
        // and a Helicopter ordered into its own Airbase (item 3990,
        // `docs/GOLDEN.md` §183).
        ("chapter132.cmd", &[]),
        // Chapter one hundred and thirty-three: a dock astride a border
        // (`check_enemy_adjacent`'s ring), and a Fort's upgraded reach with a
        // General inside (item 3992, `docs/GOLDEN.md` §185).
        ("chapter133.cmd", &[]),
        // Chapter one hundred and thirty-four: land-based air, the second
        // three — a mixed strike's split, a Fighter's strike on an enemy
        // plane, and a flight home refused by ten homed planes (item 3991,
        // `docs/GOLDEN.md` §184).
        ("chapter134.cmd", &[]),
        // Chapter one hundred and thirty-five: run1498's lines with a
        // Helicopter in the selection, and `OPTION_DISBAND` on a finished
        // Barracks and on an unfinished one, `select` and `@key` (item
        // 3994, `docs/GOLDEN.md` §187).
        ("chapter135.cmd", &[]),
        // Chapter one hundred and thirty-six: the boats -- an empty
        // Transport Freighter's walk to a coastal Dock city, and a soldier
        // barge whose group has no army (item 3995, `docs/GOLDEN.md` §188).
        ("chapter136.cmd", &[]),
        // Chapter fourteen: two `@form` issuer lines and a `@move`, the
        // formation line (item 723, `docs/GOLDEN.md` §22).
        ("chapter14.cmd", &[]),
        // Chapter fifteen: a `@move`, an `@attack` and an `@amove`, the
        // group attack line (item 731, `docs/GOLDEN.md` §23).
        ("chapter15.cmd", &[]),
        // Chapter sixteen: two `@explore` and two `@flee` issuer lines, the
        // move issuer's trailing selector (item 738, `docs/GOLDEN.md` §24).
        ("chapter16.cmd", &[]),
        // Chapter seventeen's lobby and three air group actions, and its
        // lobby and an air attack-ground with a launch from the Airbase
        // (item 3911, `docs/GOLDEN.md` §158): the console's `camera` only
        // places the view the `@rclick` lands in.
        ("chapter17-air.cmd", &["camera"]),
        ("chapter17-airground.cmd", &["camera"]),
        // Chapter seventeen: two `@flight` and two `@strike` issuer lines,
        // the flight line (item 746, `docs/GOLDEN.md` §25).
        ("chapter17.cmd", &[]),
        // Chapter eighteen: two `@build` issuer lines, the build line
        // (item 779, `docs/GOLDEN.md` §26).
        ("chapter18.cmd", &[]),
        ("chapter19.cmd", &[]),
        ("chapter2.cmd", &[]),
        // Chapter twenty: two `@settransport` lines, three `@move`s and a
        // Dock, the board line (item 803, `docs/GOLDEN.md` §28).
        ("chapter20.cmd", &[]),
        ("chapter21.cmd", &[]),
        // Chapter twenty-two: chapter seventeen and one more `@strike`, on
        // the Fighter inside its base, the launch line (item 836,
        // `docs/GOLDEN.md` §31).
        ("chapter22.cmd", &[]),
        // Chapter twenty-three: chapter twenty-two and one `@buildmask`, the
        // Airbase's repeat toggled off between the landings (item 867,
        // `docs/GOLDEN.md` §32).
        ("chapter23.cmd", &[]),
        // Chapter twenty-four: two `@queueup` lines and two `@buildmask`
        // lines with the infinite-queue mask 0x40 on a Barracks, the queue
        // line (item 877, `docs/GOLDEN.md` §33).
        ("chapter24.cmd", &[]),
        // Chapter twenty-five: three `@queueup` lines, four `@unqueue`
        // lines and a `@buildmask` 0x40 on a Barracks, the cancel line
        // (item 884, `docs/GOLDEN.md` §34).
        ("chapter25.cmd", &[]),
        // Chapter twenty-six: seven `@queueup` lines, five of them a
        // technology at who=0's Library, and an `@unqueue` of one, the
        // research line (item 883, `docs/GOLDEN.md` §35).
        ("chapter26.cmd", &[]),
        // Chapter twenty-seven: a unit upgrade through the same `@queueup`,
        // the Classical age and The Art of War staged by `age` and
        // `military` (item 901, `docs/GOLDEN.md` §36).
        ("chapter27.cmd", &[]),
        // Chapter twenty-eight: a second Barracks, three `@queueup` lines
        // and two `@buildmask` lines on one or both, two buildings under one
        // command (item 888, `docs/GOLDEN.md` §37).
        ("chapter28.cmd", &[]),
        // Chapter twenty-nine: chapter twenty-two with no toggle and one
        // `@queueup` of a Biplane at the Airbase, the repeat launch (item
        // 915, `docs/GOLDEN.md` §38).
        ("chapter29.cmd", &[]),
        // Chapter three's lobby and an `@attackground`, a coverage staging
        // (item 3425, `docs/GOLDEN.md` §145).
        ("chapter3-attackground.cmd", &[]),
        ("chapter3.cmd", &[]),
        // Chapter thirty: chapter twenty-eight's cast and five
        // `@gatherpoint` lines (the DLL's verb 20) on two Barracks and the
        // City, three `@queueup` lines behind them: the gather point (item
        // 928, `docs/GOLDEN.md` §39).
        ("chapter30.cmd", &[]),
        // Chapter thirty-one: chapter thirty's cast, a second Chariot, six
        // `@gatherpoint` lines and one `@gatherpointadd` (verb 20 with
        // `add_to_end` 1), three `@queueup` and one `@build`: the gather
        // point's other arms (item 955, `docs/GOLDEN.md` §40).
        ("chapter31.cmd", &[]),
        // Chapter thirty-two: chapter twenty-nine and three `@gatherpoint`
        // lines on the Airbase, one an append and one the Clear: an
        // Airbase's gather point (item 947, `docs/GOLDEN.md` §41).
        ("chapter32.cmd", &[]),
        // Chapter thirty-three: chapter thirty-two, an enemy Barracks by
        // the Airbase, `@launchstrike`, `@launchpatrol` and
        // `@launchpatrolall` (verbs 21–23) and a `@gatherpoint` of action 3
        // and a `@gatherpointadd` behind it: an Airbase's launch issuers
        // (item 976, `docs/GOLDEN.md` §42).
        ("chapter33.cmd", &[]),
        // Chapter thirty-four: chapter thirty-three to its Barracks, a
        // second Airbase, ctrl and alt on both launch commands, `@launchmove`,
        // a list of `[P1, A3, P2]`, the Clear, and alt at the second base:
        // the launch commands' other arms (item 1009, `docs/GOLDEN.md` §43).
        ("chapter34.cmd", &[]),
        // Chapter thirty-five: chapter thirty-four to its second Airbase,
        // `resource` (applied since this chapter), a Missile Silo, two V2
        // Rockets and two Helicopters trained with and without a gather
        // point, and both launch commands at each base (item 1019,
        // `docs/GOLDEN.md` §44).
        ("chapter35.cmd", &[]),
        // Chapter thirty-six: chapter thirty-five whole, two more silos and
        // a V2 each, two who=1 Barracks and a spotter, a strike pressed
        // twice on one silo, `tech who=1 missile_shield on` with the round
        // in flight, and a strike from the other silo after it: the
        // missile's other arms (item 1078, `docs/GOLDEN.md` §45).
        ("chapter36.cmd", &[]),
        // Chapter thirty-seven: a cast of its own on the golden start — a
        // Missile Silo, the nuke researched there and trained, two who=1
        // Barracks and four of who=0's probes at chosen distances, the
        // strike, and `tech who=1 missile_shield on` in its countdown: the
        // nuke (item 1091, `docs/GOLDEN.md` §46).
        ("chapter37.cmd", &[]),
        // Chapter thirty-eight: a cast of its own on the golden start — an
        // Airbase and two Bombers flown at a who=1 Barracks past a Radar Air
        // Defense, an Anti-Aircraft Battery and an Infantry squad: the air
        // line under fire (item 1102, `docs/GOLDEN.md` §47).
        ("chapter38.cmd", &[]),
        // Chapter thirty-nine: a Citizen's To Arms and a Militia's Civilian
        // both ways, and a General's Create Decoys beside two squads, behind
        // `tech who=0 militia on` — the spell issuer's untargeted crafts
        // (item 1111, `docs/GOLDEN.md` §48).
        ("chapter39.cmd", &[]),
        // Chapter three restaged in two arenas (item 587, run146).
        ("chapter3b.cmd", &[]),
        ("chapter4.cmd", &[]),
        // Chapter forty: To Arms refused off the Militia line and on
        // who=1's land, both conversions wounded, three Militia's `@repair`,
        // `@build` and `@gather`, and `@alarm` twice over a garrisoned
        // Militia — the casts' other arms (item 1167, `docs/GOLDEN.md` §49).
        ("chapter40.cmd", &[]),
        // Chapter forty-one: a computer's Airbase and Biplane flown home
        // through `be 1` and the pump, its sortie over its City under
        // attack, and a trireme's hits on a Barracks spilling onto the
        // Citizen repairing it — CENSUS row 7's last seven (item 1182,
        // `docs/GOLDEN.md` §50).
        ("chapter41.cmd", &[]),
        ("chapter42.cmd", &[]),
        // Chapter forty-three: a barge put ashore standing on its figure's
        // sixty-fourth frame, and two Hoplite barges whose passengers are a
        // squad's — the landing's arms no walk held (item 1223,
        // `docs/GOLDEN.md` §52).
        ("chapter43.cmd", &[]),
        // Chapter forty-four: a computer's Bomb Vessel takes a human's
        // Barracks across the regions and out of its range, and a human's
        // refuses a computer's — `check_target`'s head (item 1254,
        // `docs/GOLDEN.md` §53).
        ("chapter44.cmd", &[]),
        // Chapter forty-five: a military epoch under Despotism, a civic
        // epoch with Dye held by a human's Merchant, and a commerce epoch
        // with both — `get_cost`'s library-line tail (item 1268,
        // `docs/GOLDEN.md` §54).
        ("chapter45.cmd", &[]),
        // Chapter forty-six: chapter forty-three's cast with its 1900 line
        // naming the barge alone, and who=1's City training a Citizen under
        // a two-point gather list onto its Woodcutter's Camp — the squad's
        // landing and `all_gathering`'s prune (item 1278, `docs/GOLDEN.md`
        // §55).
        ("chapter46.cmd", &[]),
        // Chapter forty-seven: a Tower site standing when its leader gains
        // the Keep, a squad put ashore facing away from its barge, and an
        // age's snap on a unit mid-move (item 1310, `docs/GOLDEN.md` §56).
        ("chapter47.cmd", &[]),
        // Chapter forty-eight: a who=1 Tower site on who=0's land, struck
        // by a squad and bombed while its builders work — the carry in a
        // site's lost progress, an aircraft's blow and building attrition
        // (item 1358, `docs/GOLDEN.md` §57).
        ("chapter48.cmd", &[]),
        // Chapter forty-nine: a Tower at its owner's third age and a
        // Catapult trained under a queued Bombard (item 1393,
        // `docs/GOLDEN.md` §58).
        ("chapter49.cmd", &[]),
        ("chapter5.cmd", &[]),
        // Chapter fifty: two Stockades at the first age shooting a Scout led
        // through their range by a group attack-move (item 1404,
        // `docs/GOLDEN.md` §59).
        ("chapter50.cmd", &[]),
        ("chapter51.cmd", &[]),
        // Chapter fifty-three: a Scout walked through a Stockade's reach past
        // an idle group, and a Dragoon past a Scout and two Hoplite squads
        // (item 1707, `docs/GOLDEN.md` §63).
        ("chapter53.cmd", &[]),
        // Chapter fifty-five: a second Dragoon's stationary rounds at a Stockade,
        // and the first one past a Citizen (item 1798, `docs/GOLDEN.md` §67).
        ("chapter55.cmd", &[]),
        // Chapter fifty-six: chapter fifty-five's staging and a Hoplite squad
        // added on 763, M6's first re-search (item 1829, `docs/GOLDEN.md` §68).
        ("chapter56.cmd", &[]),
        // Chapter fifty-seven: chapter fifty-six's staging with the death list
        // printed at the end detail (item 1863, `docs/GOLDEN.md` §69).
        ("chapter57.cmd", &[]),
        // Chapter fifty-nine: a Hoplite squad guarding a Citizen between two
        // Stockades; its members' guard search through the squad head (item
        // 1960, `docs/GOLDEN.md` §71).
        ("chapter59.cmd", &[]),
        // `bird`, the one console command that issues an order, is staged
        // at the channel's cursor since item 652 (`docs/GOLDEN.md` §10).
        ("chapter6.cmd", &[]),
        // Chapter sixty-one: two guarding squads, a follower's refused
        // chase on a Stockade and a follower's refused target (item 2032,
        // `docs/GOLDEN.md` §74).
        ("chapter61.cmd", &[]),
        // Chapter sixty-two: two guarding squads, who=1's squads walked past
        // them and a third added inside the leash; a follower's guard refusal
        // under its squad head (item 2066, `docs/GOLDEN.md` §75).
        ("chapter62.cmd", &[]),
        // Chapter sixty-three: two squads follow a Chariot and are
        // shift-moved, `@moveadd` (item 2131, `docs/GOLDEN.md` §78).
        ("chapter63.cmd", &[]),
        // Chapter sixty-four: two human Barks, a computer's, and two
        // `@stance` lines, the stance button (item 2165, `docs/GOLDEN.md`
        // §79).
        ("chapter64.cmd", &[]),
        // Chapter sixty-five: a non-capital Small City, a Tower and a
        // Barracks in it, struck by Hoplites and a Catapult: the city
        // alarm's heavy arms (item 2235, `docs/GOLDEN.md` §81).
        ("chapter65.cmd", &[]),
        // Chapter sixty-seven: a Stable and a Barracks at the Classical Age,
        // a Light Horse each side of Monarchy (item 2331, `docs/GOLDEN.md`
        // §84).
        ("chapter67.cmd", &[]),
        // Chapter sixty-eight: a Stable and a Siege Factory under a live
        // military discount, Monarchy and then Socialism (item 2357,
        // `docs/GOLDEN.md` §85).
        ("chapter68.cmd", &[]),
        // Chapter six-b: chapter six with an Airbase a side (item 651).
        ("chapter6b.cmd", &[]),
        ("chapter7.cmd", &[]),
        // Chapter seventy-one: the Senate's patriot (item 2436, `docs/GOLDEN.md` §88).
        ("chapter71.cmd", &[]),
        // Chapter seventy-two: the Senate's second government (item 2448, `docs/GOLDEN.md` §89).
        ("chapter72.cmd", &[]),
        // Chapter seventy-three: a wonder finished on a human (item 2474, `docs/GOLDEN.md` §90).
        ("chapter73.cmd", &[]),
        // Chapter seventy-four: `finish` on a Library queue (item 2500).
        ("chapter74.cmd", &[]),
        // Chapter seventy-five: `finish` behind a capped unit head (item 2519).
        ("chapter75.cmd", &[]),
        // Chapter seventy-six: the President's train arm on a human (item 2572).
        ("chapter76.cmd", &[]),
        // Chapter seventy-seven: the Porcelain Tower's ship arm on a human (item 2598).
        ("chapter77.cmd", &[]),
        ("chapter78.cmd", &[]),
        ("chapter79.cmd", &[]),
        // Chapter seven's control, the same file less `0 !ai off` (item 578).
        ("chapter7_control.cmd", &[]),
        // Chapter seven-b: the same five for who=1, and its control (item 628).
        ("chapter7b.cmd", &[]),
        ("chapter7b_control.cmd", &[]),
        ("chapter8.cmd", &[]),
        ("chapter80.cmd", &[]),
        ("chapter80w.cmd", &[]),
        ("chapter85.cmd", &[]),
        ("chapter86.cmd", &[]),
        ("chapter87.cmd", &[]),
        ("chapter88.cmd", &[]),
        ("chapter89.cmd", &[]),
        // Chapter nine: two `@move` issuer lines, the first player orders
        // in the record (item 676, `docs/GOLDEN.md` §17).
        ("chapter9.cmd", &[]),
        ("chapter90.cmd", &[]),
        ("chapter91.cmd", &[]),
        ("chapter92.cmd", &[]),
        ("chapter93.cmd", &[]),
        ("chapter94.cmd", &[]),
        ("chapter95.cmd", &[]),
        ("chapter96.cmd", &[]),
        ("chapter97.cmd", &[]),
        ("chapter98.cmd", &[]),
        ("chapter99.cmd", &[]),
        // Items 3733, 3774, 3797, 3847, 3868 and 3971: `resource` and `add`
        // only (GOLDEN §149, §150, §152, §153, §156, §177).
        ("melee-airbase.cmd", &[]),
        ("melee-classical.cmd", &[]),
        ("melee-corpses.cmd", &[]),
        ("melee-gunpowder.cmd", &[]),
        ("melee-information.cmd", &[]),
        ("melee-sea.cmd", &[]),
    ];

    /// The chapter directory as the tree has it, sorted.
    fn chapters() -> Vec<(String, Script)> {
        let dir = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tools/gamelog/golden"
        ))
        .to_path_buf();
        let mut out: Vec<(String, Script)> = std::fs::read_dir(&dir)
            .expect("tools/gamelog/golden/")
            .map(|e| e.expect("entry").path())
            .filter(|p| p.extension().is_some_and(|e| e == "cmd"))
            .map(|p| {
                let name = p.file_name().unwrap().to_str().unwrap().to_string();
                (name, Script::read(&p).expect("a readable chapter"))
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    /// **Every chapter is stageable, and what it asks for and does not get
    /// is written down.** `docs/GOLDEN.md` §3: a chapter names its cheat
    /// lines, the records the capture must dump, and what would falsify it
    /// — and this is the half of that a test can hold. A line on the wrong
    /// half of `run_cmd`'s two disjoint switches reaches a case that is not
    /// there, so the halves are checked too.
    #[test]
    fn every_chapter_stages_what_it_says_it_stages() {
        let chapters = chapters();
        assert_eq!(
            chapters.len(),
            CHAPTER_DEBT.len(),
            "tools/gamelog/golden/ holds {} chapter(s) and CHAPTER_DEBT names {}; \
             a new chapter states its debt in the same commit",
            chapters.len(),
            CHAPTER_DEBT.len()
        );
        for ((name, script), (pinned_name, pinned)) in chapters.iter().zip(CHAPTER_DEBT) {
            assert_eq!(name, pinned_name, "CHAPTER_DEBT is out of order");
            assert!(!script.is_empty(), "{name} stages nothing");
            let mut debt: Vec<String> = Vec::new();
            for line in script.lines() {
                // An issuer line never reaches `parse_cmd`: it only has to
                // be one the DLL runs (item 676).
                // `@dumpall` is the DLL's logger directive, not an issuer: it
                // sets the logger's dump-all flag for one block and issues no
                // command (`tools/trace/tracer.c`, `I_DUMPALL`; item 3901).
                if line.text.trim() == "@dumpall" {
                    assert!(!line.console, "{name}: `@dumpall` is a DLL line");
                    continue;
                }
                // And the DLL's input lines, which press a key or click the
                // mouse rather than issue (`issue_line`'s head in
                // `tools/trace/tracer.c`; item 3911's `@rclick` and `@key`).
                let input = [
                    "@click ", "@rclick ", "@cursor ", "@key ", "@char ", "@hold ",
                ];
                if input.iter().any(|v| line.text.starts_with(v)) {
                    assert!(!line.console, "{name}: `{}` is a DLL line", line.text);
                    continue;
                }
                if line.text.starts_with('@') {
                    assert!(
                        !line.console && parse_issuer(&line.text).is_some(),
                        "{name}: `{}` is not an issuer line rontrace.dll runs",
                        line.text
                    );
                    continue;
                }
                let word = command_word(&line.text);
                let console_only = matches!(
                    word.as_str(),
                    "ai" | "quit" | "go" | "break" | "restart" | "eval"
                );
                assert_eq!(
                    line.console, console_only,
                    "{name}: `{}` is on the wrong half of run_cmd's two switches",
                    line.text
                );
                match parse(&line.text) {
                    Cheat::Unmapped(w) => debt.push(w),
                    Cheat::Diplo { target: None, .. } | Cheat::Meet { target: None } => {
                        debt.push(word)
                    }
                    _ => {}
                }
            }
            debt.sort();
            debt.dedup();
            assert_eq!(
                debt,
                pinned.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                "{name}: the verbs the interpreter will not act on moved; \
                 re-pin CHAPTER_DEBT and say so in docs/GOLDEN.md"
            );
        }
    }

    /// **`@build` parses as the DLL reads it** (item 779): `who`, the
    /// point, the `TypeIndex`, then the objects; three numbers and no
    /// type, or a type and no object, is the DLL's refusal 5.
    #[test]
    fn a_build_line_is_the_dll_s_build() {
        assert_eq!(
            parse_issuer("@build 0 7296 36864 430 7 8 9"),
            Some(Issued::Build {
                who: 0,
                to: Pos::new(7296, 36864),
                build: 430,
                objects: vec![7, 8, 9],
            })
        );
        assert_eq!(parse_issuer("@build 0 7296 36864 430"), None);
        assert_eq!(parse_issuer("@build 0 7296 36864"), None);
    }

    /// **A spell line is the DLL's spell** (item 790): `who`, the craft's
    /// `TypeIndex`, the target's `ox` and `whom`, the pick's point, then the
    /// objects; a line one number short of its point, or with no object, is
    /// the DLL's refusal 5.
    #[test]
    fn a_spell_line_is_the_dll_s_spell() {
        assert_eq!(
            parse_issuer("@spell 0 639 2006 1 15360 15360 6"),
            Some(Issued::Spell {
                who: 0,
                spell: 639,
                ox: 2006,
                whom: 1,
                at: Pos::new(15360, 15360),
                objects: vec![6],
            })
        );
        assert_eq!(parse_issuer("@spell 0 639 2006 1 15360 15360"), None);
        assert_eq!(parse_issuer("@spell 0 639 2006 1 15360"), None);
    }

    /// **A set-transport line is the DLL's toggle** (item 803): `who`, the
    /// flag and the objects; the DLL refuses a line with no object by its
    /// refusal 5.
    #[test]
    fn a_set_transport_line_is_the_dll_s_toggle() {
        assert_eq!(
            parse_issuer("@settransport 0 0 7"),
            Some(Issued::SetTransport {
                who: 0,
                flag: 0,
                objects: vec![7],
            })
        );
        assert_eq!(
            parse_issuer("@settransport 0 1 6 7"),
            Some(Issued::SetTransport {
                who: 0,
                flag: 1,
                objects: vec![6, 7],
            })
        );
        assert_eq!(parse_issuer("@settransport 0 1"), None);
        assert_eq!(parse_issuer("@settransport 9 1 6"), None);
    }

    /// **A buildmask line is the DLL's repeat button** (item 867): `who`,
    /// the mask and the buildings; a line with no building is the DLL's
    /// refusal 5.
    #[test]
    fn a_buildmask_line_is_the_dll_s_repeat_button() {
        assert_eq!(
            parse_issuer("@buildmask 0 128 2007"),
            Some(Issued::Buildmask {
                who: 0,
                mask: 128,
                buildings: vec![2007],
            })
        );
        assert_eq!(parse_issuer("@buildmask 0 128"), None);
        assert_eq!(parse_issuer("@buildmask 9 128 2007"), None);
    }

    /// **A queueup line is the DLL's unit button** (item 877): `who`, the
    /// type, the count and the buildings; a line with no building is the
    /// DLL's refusal 5.
    #[test]
    fn a_queueup_line_is_the_dll_s_unit_button() {
        assert_eq!(
            parse_issuer("@queueup 0 132 1 2007"),
            Some(Issued::QueueUp {
                who: 0,
                ty: 132,
                num: 1,
                buildings: vec![2007],
            })
        );
        assert_eq!(parse_issuer("@queueup 0 132 1"), None);
        assert_eq!(parse_issuer("@queueup 9 132 1 2007"), None);
    }

    /// **A gatherpoint line is the DLL's rally point** (item 928): `who`,
    /// the point, the action and the buildings; the Clear button's −1, −1
    /// parse as given; a line with no building is the DLL's refusal 5.
    #[test]
    fn a_gatherpoint_line_is_the_dll_s_rally_point() {
        assert_eq!(
            parse_issuer("@gatherpoint 0 5000 6000 1 2007 2008"),
            Some(Issued::GatherPoint {
                who: 0,
                at: Pos { x: 5000, y: 6000 },
                action: 1,
                add: false,
                buildings: vec![2007, 2008],
            })
        );
        assert_eq!(
            parse_issuer("@gatherpoint 0 -1 -1 0 2007"),
            Some(Issued::GatherPoint {
                who: 0,
                at: Pos { x: -1, y: -1 },
                action: 0,
                add: false,
                buildings: vec![2007],
            })
        );
        assert_eq!(
            parse_issuer("@gatherpointadd 0 5000 6000 0 2008"),
            Some(Issued::GatherPoint {
                who: 0,
                at: Pos { x: 5000, y: 6000 },
                action: 0,
                add: true,
                buildings: vec![2008],
            })
        );
        assert_eq!(parse_issuer("@gatherpoint 0 5000 6000 0"), None);
        assert_eq!(parse_issuer("@gatherpoint 9 5000 6000 0 2007"), None);
    }

    /// **The launch lines are an Airbase's right-click** (item 976):
    /// `@launchpatrol` and `@launchpatrolall` take the point and the
    /// buildings, `@launchstrike` the target and the buildings; a line
    /// with no building is the DLL's refusal 5.
    #[test]
    fn the_launch_lines_are_an_airbase_s_right_click() {
        assert_eq!(
            parse_issuer("@launchpatrol 0 13440 9600 2007"),
            Some(Issued::LaunchPatrol {
                who: 0,
                at: Pos { x: 13440, y: 9600 },
                all: false,
                keys: Keys::default(),
                buildings: vec![2007],
            })
        );
        assert_eq!(
            parse_issuer("@launchpatrolall 0 7680 11520 2007"),
            Some(Issued::LaunchPatrol {
                who: 0,
                at: Pos { x: 7680, y: 11520 },
                all: true,
                keys: Keys::default(),
                buildings: vec![2007],
            })
        );
        assert_eq!(
            parse_issuer("@launchstrike 0 2006 1 2007"),
            Some(Issued::LaunchStrike {
                who: 0,
                ox: 2006,
                whom: 1,
                orders: 10,
                keys: Keys::default(),
                buildings: vec![2007],
            })
        );
        // Item 1009: ctrl and alt, and the right-click on a base of one's
        // own.
        assert_eq!(
            parse_issuer("@launchpatrolctrl 0 13440 9600 2007"),
            Some(Issued::LaunchPatrol {
                who: 0,
                at: Pos { x: 13440, y: 9600 },
                all: false,
                keys: Keys {
                    ctrl: true,
                    alt: false
                },
                buildings: vec![2007],
            })
        );
        assert_eq!(
            parse_issuer("@launchstrikealt 0 2006 1 2007"),
            Some(Issued::LaunchStrike {
                who: 0,
                ox: 2006,
                whom: 1,
                orders: 10,
                keys: Keys {
                    ctrl: false,
                    alt: true
                },
                buildings: vec![2007],
            })
        );
        assert_eq!(
            parse_issuer("@launchmove 0 2008 0 2007"),
            Some(Issued::LaunchStrike {
                who: 0,
                ox: 2008,
                whom: 0,
                orders: 1,
                keys: Keys::default(),
                buildings: vec![2007],
            })
        );
        assert_eq!(parse_issuer("@launchpatrolshift 0 1 2 2007"), None);
        assert_eq!(parse_issuer("@launchpatrol 0 13440 9600"), None);
        assert_eq!(parse_issuer("@launchstrike 9 2006 1 2007"), None);
    }

    /// **An unqueue line is the DLL's cancel** (item 884): `who`, the
    /// selector (a slot, or a negative) and the buildings; a line with no
    /// building is the DLL's refusal 5.
    #[test]
    fn an_unqueue_line_is_the_dll_s_cancel() {
        assert_eq!(
            parse_issuer("@unqueue 0 -1 2007"),
            Some(Issued::Unqueue {
                who: 0,
                p: -1,
                buildings: vec![2007],
            })
        );
        assert_eq!(parse_issuer("@unqueue 0 0"), None);
        assert_eq!(parse_issuer("@unqueue 9 0 2007"), None);
    }

    /// **A repair line is the DLL's swarm** (item 813): `who`, the
    /// building's `ox` and `whom`, then the objects; a line with no object
    /// is the DLL's refusal 5.
    #[test]
    fn a_repair_line_is_the_dll_s_swarm() {
        assert_eq!(
            parse_issuer("@repair 0 2006 0 6 7"),
            Some(Issued::Repair {
                who: 0,
                ox: 2006,
                whom: 0,
                objects: vec![6, 7],
            })
        );
        assert_eq!(parse_issuer("@repair 0 2006 0"), None);
    }

    /// **An alarm line names buildings and a gather line one building**
    /// (item 1167): `@alarm`'s numbers are `who` and the buildings, as
    /// `@eject`'s; `@gather`'s are `who`, the building's id and the
    /// objects. A line with no object is the DLL's refusal 5.
    #[test]
    fn an_alarm_line_and_a_gather_line_are_the_dll_s() {
        assert_eq!(
            parse_issuer("@alarm 0 2000"),
            Some(Issued::Alarm {
                who: 0,
                buildings: vec![2000],
            })
        );
        assert_eq!(parse_issuer("@alarm 0"), None);
        assert_eq!(
            parse_issuer("@gather 0 2001 10"),
            Some(Issued::Gather {
                who: 0,
                ox: 2001,
                objects: vec![10],
            })
        );
        assert_eq!(parse_issuer("@gather 0 2001"), None);
        assert_eq!(
            parse_issuer("@stance 0 -1 10"),
            Some(Issued::Stance {
                who: 0,
                stance: -1,
                objects: vec![10],
            })
        );
        assert_eq!(parse_issuer("@stance 0 2"), None);
        // `@attackground` is `@move`'s fields, `@comeout` `@eject`'s shape
        // on units (item 3425).
        assert_eq!(
            parse_issuer("@attackground 0 2328 9480 9"),
            Some(Issued::AttackGround {
                who: 0,
                to: Pos::new(2328, 9480),
                objects: vec![9],
            })
        );
        assert_eq!(parse_issuer("@attackground 0 2328 9480"), None);
        assert_eq!(
            parse_issuer("@comeout 0 7"),
            Some(Issued::ComeOut {
                who: 0,
                objects: vec![7],
            })
        );
        assert_eq!(parse_issuer("@comeout 0"), None);
        // `@unqueueunit` is `@comeout`'s shape (item 3981).
        assert_eq!(
            parse_issuer("@unqueueunit 0 14"),
            Some(Issued::UnqueueUnit {
                who: 0,
                objects: vec![14],
            })
        );
        assert_eq!(parse_issuer("@unqueueunit 0"), None);
    }

    /// **An issuer line parses as the DLL reads it** (item 676): the verb,
    /// `who`, the point in internal units, and the objects. The DLL
    /// refuses each of the malformed forms below by its refusal 5, so
    /// neither side may act on one.
    #[test]
    fn an_issuer_line_is_the_dll_s_move() {
        assert_eq!(
            parse_issuer("@move 0 12672 7296 6"),
            Some(Issued::Move {
                who: 0,
                to: Pos::new(12672, 7296),
                objects: vec![6],
            })
        );
        assert_eq!(
            parse_issuer("@move 0 14208 11904 7 8"),
            Some(Issued::Move {
                who: 0,
                to: Pos::new(14208, 11904),
                objects: vec![7, 8],
            })
        );
        assert_eq!(
            parse_issuer("@moveadd 0 14208 11904 8"),
            Some(Issued::MoveAdd {
                who: 0,
                to: Pos::new(14208, 11904),
                objects: vec![8],
            })
        );
        assert_eq!(
            parse_issuer("@patrol 0 3456 11136 6"),
            Some(Issued::Patrol {
                who: 0,
                to: Pos::new(3456, 11136),
                objects: vec![6],
            })
        );
        assert_eq!(
            parse_issuer("@guard 0 7 0 6"),
            Some(Issued::Guard {
                who: 0,
                ox: 7,
                whom: 0,
                objects: vec![6],
            })
        );
        assert_eq!(
            parse_issuer("@follow 0 7 0 6"),
            Some(Issued::Follow {
                who: 0,
                ox: 7,
                whom: 0,
                objects: vec![6],
            })
        );
        assert_eq!(
            parse_issuer("@garrison 0 2007 0 6"),
            Some(Issued::Garrison {
                who: 0,
                ox: 2007,
                whom: 0,
                objects: vec![6],
            })
        );
        assert_eq!(
            parse_issuer("@eject 0 2007"),
            Some(Issued::Eject {
                who: 0,
                buildings: vec![2007],
            })
        );
        assert_eq!(
            parse_issuer("@form 0 2 0 6 9 12"),
            Some(Issued::Form {
                who: 0,
                form: 2,
                rotate: 0,
                objects: vec![6, 9, 12],
            })
        );
        assert_eq!(
            parse_issuer("@attack 0 6 1 6 9"),
            Some(Issued::Attack {
                who: 0,
                ox: 6,
                whom: 1,
                objects: vec![6, 9],
            })
        );
        // `@attackadd` (item 3936): `@attack` at `QUEUE_LAST`.
        assert_eq!(
            parse_issuer("@attackadd 0 2006 1 6 7"),
            Some(Issued::AttackAdd {
                who: 0,
                ox: 2006,
                whom: 1,
                objects: vec![6, 7],
            })
        );
        assert_eq!(
            parse_issuer("@amove 0 3192 7680 6 9"),
            Some(Issued::AttackMove {
                who: 0,
                to: Pos::new(3192, 7680),
                objects: vec![6, 9],
            })
        );
        assert_eq!(
            parse_issuer("@explore 0 2400 17280 6"),
            Some(Issued::Explore {
                who: 0,
                to: Pos::new(2400, 17280),
                objects: vec![6],
            })
        );
        assert_eq!(
            parse_issuer("@flee 0 3168 7008 7"),
            Some(Issued::Flee {
                who: 0,
                to: Pos::new(3168, 7008),
                objects: vec![7],
            })
        );
        assert_eq!(
            parse_issuer("@flight 0 2007 0 7 8"),
            Some(Issued::Flight {
                who: 0,
                ox: 2007,
                whom: 0,
                objects: vec![7, 8],
            })
        );
        assert_eq!(
            parse_issuer("@strike 0 2006 1 6"),
            Some(Issued::Strike {
                who: 0,
                ox: 2006,
                whom: 1,
                objects: vec![6],
            })
        );
        for bad in [
            "@explore 0 2400 17280",
            "@flee 0 3168",
            "move 0 1 2 3",
            "@formation 0 1 2 3",
            "@attack 0 6 1",
            "@amove 0 3192 7680",
            "@form 0 2 0",
            "@eject 0",
            "@eject 9 2007",
            "@garrison 0 2007 0",
            "@follow 0 7 0",
            "@guard 0 7 0",
            "@patrol 0 1 2",
            "@move 0 1 2",
            "@move 9 1 2 3",
            "@move 0 1",
        ] {
            assert_eq!(parse_issuer(bad), None, "{bad}");
        }
        let s = Script::parse("620 @move 0 12672 7296 6\n");
        assert_eq!(s.lines().len(), 1);
        assert!(!s.lines()[0].console);
        assert_eq!(s.lines()[0].text, "@move 0 12672 7296 6");
    }

    /// `bird` takes no argument and is the chat half's (`run_cmd` case
    /// `0x52`), so a staged `700 bird` parses to [`Cheat::Bird`] and is not
    /// debt (item 652).
    /// **`meet` is `treaty_on(console, target, 1)`** (item 4206, `run_cmd`
    /// case 0x2f): `who=N` or a bare number names the target, `all` every
    /// other leader, and the bare form prints the table.
    #[test]
    fn meet_is_the_met_bit_by_target() {
        assert_eq!(
            parse("meet who=1"),
            Cheat::Meet {
                target: Some(Target::Who(1))
            }
        );
        assert_eq!(
            parse("meet 2"),
            Cheat::Meet {
                target: Some(Target::Who(2))
            }
        );
        assert_eq!(
            parse("meet all"),
            Cheat::Meet {
                target: Some(Target::All)
            }
        );
        assert_eq!(parse("meet"), Cheat::Meet { target: None });
        // Item 4313: from a reseated console (who 1) a bare player is still
        // a `who`, and a default player is the console's.
        assert_eq!(
            parse_as("ally 0", 1),
            Cheat::Diplo {
                level: 2,
                target: Some(Target::Who(0))
            }
        );
        assert_eq!(
            parse_as("resource all 5", 1),
            Cheat::Resource {
                who: 1,
                good: None,
                amount: 5
            }
        );
        assert_eq!(parse("meet x"), Cheat::Unmapped("meet".into()));
    }

    #[test]
    fn bird_is_the_chat_half_s_argumentless_spawn() {
        assert_eq!(parse("bird"), Cheat::Bird);
        let s = Script::parse("700 bird\n");
        assert_eq!(s.lines().len(), 1);
        assert!(!s.lines()[0].console);
    }

    /// **`resource` is `bucket_set`, with `run_cmd`'s token walk**
    /// (`docs/GOLDEN.md` §44): `who=` alone names a player, a good's prefix
    /// or `all` advances, and a token that is neither is the amount under
    /// the `all` arm. `parse_amount` skips a leading `+`.
    #[test]
    fn a_resource_line_is_bucket_set() {
        let r = |who, good, amount| Cheat::Resource { who, good, amount };
        assert_eq!(parse("resource who=0 all +2000"), r(0, None, 2000));
        assert_eq!(parse("resource oil 50"), r(0, Some(5), 50));
        assert_eq!(parse("resource who=1 w -30"), r(1, Some(2), -30));
        assert_eq!(parse("resource +12345"), r(0, None, 12345));
        assert_eq!(parse("resource who=0 know +7"), r(0, Some(3), 7));
        assert_eq!(parse("resource"), Cheat::Unmapped("resource".into()));
        assert_eq!(parse("resource all"), Cheat::Unmapped("resource".into()));
        assert_eq!(parse_amount("+2000"), Some(2000));
        assert_eq!(parse_amount("-50"), Some(-50));
        assert_eq!(parse_amount("x"), None);
    }

    /// **No chapter's script writes a frame below its predecessor's**
    /// (parked 1094, the nineteenth pass). The interpreter clamps such a
    /// line up, as the tracer does, so a chapter built by appending to its
    /// predecessor runs the appended lines on the last frame and says
    /// nothing. Made to fail first on a line appended to chapter
    /// thirty-eight.
    /// **The staging reader refuses what the capture refuses** (parked
    /// 1839, the thirtieth pass): `live_session.parse_commands` refuses a
    /// frame below its predecessor, and `Script::parse` clamped it, so a
    /// staging walked clean and the capture then died on the same script
    /// (run783's first launch, 640 below 712). `Script::read` — the
    /// staging walk's and every chapter's path — refuses the line now with
    /// the capture's own words; `parse` keeps the tracer's clamp for a
    /// text already on disk. Made to fail first on a file with 599 after 600.
    #[test]
    fn the_staging_reader_refuses_a_frame_below_its_predecessor() {
        let dir = std::env::temp_dir().join(format!("attrition-script-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("backwards.cmd");
        std::fs::write(&path, "0 !ai off\n600 age who=0 8\n599 war\n").unwrap();
        let err = Script::read(&path).expect_err("a descending frame is refused");
        let msg = err.to_string();
        assert!(
            msg.contains("599") && msg.contains("600") && msg.contains("line 3"),
            "{msg}"
        );
        std::fs::write(&path, "0 !ai off\n600 age who=0 8\n605 war\n").unwrap();
        assert_eq!(Script::read(&path).unwrap().lines().len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn no_chapter_script_writes_a_frame_below_its_predecessor() {
        assert_eq!(
            Script::backwards("0 !ai off\n600 age who=0 8 # c\n599 war\n610 add\n605 die\n"),
            vec![(3, 599, 600), (5, 605, 610)]
        );
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/gamelog/golden");
        let mut wrong = Vec::new();
        let mut read = 0;
        for entry in std::fs::read_dir(dir).expect("tools/gamelog/golden") {
            let path = entry.expect("entry").path();
            if path.extension().is_none_or(|e| e != "cmd") {
                continue;
            }
            read += 1;
            let text = std::fs::read_to_string(&path).expect("read");
            for (n, frame, clamped) in Script::backwards(&text) {
                wrong.push(format!(
                    "{}:{n}: frame {frame} is below {clamped} and runs on it",
                    path.file_name().unwrap().to_string_lossy()
                ));
            }
        }
        assert!(read >= 38, "{read} chapter scripts were read");
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The script format, including the two rules a reader gets wrong:
    /// `#` is a comment *anywhere* on the line, and a frame below its
    /// predecessor's is clamped up rather than reordered
    /// (`docs/ORACLE.md`, "The cheat channel").
    #[test]
    fn the_script_format_is_frame_then_line_with_clamped_frames() {
        let s = Script::parse(
            "# a header\n\
             \n\
             0 !ai off\n\
             600 age who=0 8   # a trailing comment\n\
             599 war\n\
             610 add hoplite who=0 4,40\n\
             nonsense\n\
             700\n\
             800 !\n",
        );
        assert_eq!(
            s.lines(),
            &[
                Staged {
                    frame: 0,
                    console: true,
                    text: "ai off".into()
                },
                Staged {
                    frame: 600,
                    console: false,
                    text: "age who=0 8".into()
                },
                Staged {
                    frame: 600,
                    console: false,
                    text: "war".into()
                },
                Staged {
                    frame: 610,
                    console: false,
                    text: "add hoplite who=0 4,40".into()
                },
            ]
        );
        assert_eq!(s.last_frame(), 610);
    }

    /// Chapter one's own lines, parsed into the cheat set.
    #[test]
    fn chapter_one_parses_into_the_cheat_set() {
        assert_eq!(parse("ai off"), Cheat::Ai(Some(false)));
        assert_eq!(parse("ai on"), Cheat::Ai(Some(true)));
        assert_eq!(parse("ai"), Cheat::Ai(None));
        assert_eq!(parse("age who=0 8"), Cheat::Age { who: 0, level: 8 });
        // The original tries `parse_who` on the token before the number
        // and again on the one after it, so either order reads.
        assert_eq!(parse("age 8 who=1"), Cheat::Age { who: 1, level: 8 });
        // The second slot passes a real default, so a bare number reads
        // as a player there and only there.
        assert_eq!(parse("age 8 1"), Cheat::Age { who: 1, level: 8 });
        assert_eq!(
            parse("age 3"),
            Cheat::Age { who: 0, level: 3 },
            "a bare first token is the level: `parse_who`'s default is -1 here"
        );
        assert_eq!(
            parse("war"),
            Cheat::Diplo {
                level: 0,
                target: None
            },
            "the bare form prints the table"
        );
        assert_eq!(
            parse("war who=1"),
            Cheat::Diplo {
                level: 0,
                target: Some(Target::Who(1))
            }
        );
        assert_eq!(
            parse("peace all"),
            Cheat::Diplo {
                level: 1,
                target: Some(Target::All)
            }
        );
        assert_eq!(
            parse("ally 1"),
            Cheat::Diplo {
                level: 2,
                target: Some(Target::Who(1))
            },
            "`ally`'s default is console->who, so a bare number is a player"
        );
        assert_eq!(
            parse("add hoplite who=0 4,40"),
            Cheat::Add {
                num: 1,
                name: "hoplite".into(),
                who: 0,
                // `parse_coord`'s tile arm: `n × 0xc0 + 0x60`.
                at: Some(Pos::new(4 * 0xc0 + 0x60, 40 * 0xc0 + 0x60)),
            }
        );
        // The leading count, and its cap at 300.
        assert_eq!(
            parse("add 7 hoplite who=1 5,40"),
            Cheat::Add {
                num: 7,
                name: "hoplite".into(),
                who: 1,
                at: Some(Pos::new(5 * 0xc0 + 0x60, 40 * 0xc0 + 0x60)),
            }
        );
        let Cheat::Add { num, .. } = parse("add 5000 hoplite 1,1") else {
            panic!("not an add")
        };
        assert_eq!(num, 300);
        assert_eq!(
            parse("library 4 who=1"),
            Cheat::Library { who: 1, level: 4 }
        );
        assert_eq!(
            parse("science 6"),
            Cheat::Epoch {
                who: 0,
                cat: 3,
                level: 6
            }
        );
        assert_eq!(parse("finish"), Cheat::FinishAll);
        // Item 2500: `hurry` is the same case `0x51`, with or without a
        // number (`this` is the console's token either way, never null).
        assert_eq!(parse("hurry"), Cheat::Finish);
        assert_eq!(parse("hurry 5"), Cheat::Finish);
        assert_eq!(
            parse("select 2006 who=1"),
            Cheat::Select { who: 1, o: 2006 }
        );
        assert_eq!(parse("select 2006"), Cheat::Select { who: 0, o: 2006 });
        assert_eq!(parse("select hoplite"), Cheat::Unmapped("select".into()));
        // Item 3901: `die o,who`, the bare `o`, and the selection.
        assert_eq!(parse("die 2006,1"), Cheat::Die(Some((1, 2006))));
        assert_eq!(parse("die 2006"), Cheat::Die(Some((0, 2006))));
        assert_eq!(parse("die select"), Cheat::Die(None));
        assert_eq!(parse("die x,1"), Cheat::Unmapped("die".into()));
    }

    /// `parse_coord`'s three arms. The bare number is a **tile** on this
    /// install, which is measured rather than read (`docs/RUNS.md`
    /// run101–run105, `docs/INPUT.md` §11) — the world arm would put
    /// `4,40` eighteen tiles away.
    #[test]
    fn a_bare_coordinate_is_a_tile_centre() {
        assert_eq!(parse_coord("4"), Some(864));
        assert_eq!(parse_coord("t4"), Some(864));
        assert_eq!(parse_coord("c864"), Some(864));
        assert_eq!(parse_coord("x"), None);
        assert_eq!(parse_pos("4,40"), Some(Pos::new(864, 7776)));
        assert_eq!(parse_pos("4"), None);
    }

    /// **A line naming one object that is not a live captain moves
    /// nobody** — the DLL's refusal 3 (`tracer.c`'s `issue_line` checks
    /// every name before it builds the group). run466's `1900 @move 0
    /// 15360 31200 10 11` names the barge `0/10` and an `0/11` that was
    /// never made, and its trace's `I_ISSUE` on 1900 carries refusal 3 with
    /// object 11 (item 1248, `docs/GOLDEN.md` §52). The same line without
    /// the 11 issues, and a squad member that is not its captain refuses
    /// it again. Made to fail by taking the check out of `issue`: the
    /// barge takes the move.
    #[test]
    fn an_issuer_line_naming_a_missing_object_is_refused_whole() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
        let mut barge = sim::Unit::new(0, 10, sim::Pos::new(14572, 31200), 50);
        barge.on_map = true;
        let barge = sim.setup().add_unit(barge);
        let mut member = sim::Unit::new(0, 12, sim::Pos::new(14000, 31200), 50);
        member.on_map = true;
        member.captain = false;
        sim.setup().add_unit(member);
        let mut built = Built {
            gaia_reseat_skip: None,
            correction_audit: None,
            sim,
            units: vec![],
            builds: vec![],
            region_map: vec![],
            notes: vec![],
            frame_seeds: vec![],
            rng_frames: vec![],
            frame_guys: vec![],
            frame_sites: vec![],
            type_index: vec![],
            unit_type_names: Vec::new(),
            unit_tree: vec![],
            staged: None,
        };
        let refused = |built: &Built, text: &str| {
            refused_object(built, &parse_issuer(text).expect("an issuer line"))
        };
        assert_eq!(refused(&built, "@move 0 15360 31200 10 11"), Some(11));
        assert_eq!(refused(&built, "@move 0 15360 31200 10"), None);
        assert_eq!(
            refused(&built, "@move 0 15360 31200 10 12"),
            Some(12),
            "not a captain"
        );
        let script = Script::parse("1900 @move 0 15360 31200 10 11\n");
        let mut done = Applied::default();
        issue(&script.lines()[0], 0, &mut built, &mut done);
        assert_eq!(done.ran, 0);
        assert!(
            built.sim.units[barge].orders.is_empty(),
            "the barge takes nothing"
        );
    }

    /// A line on the wrong side of `run_cmd`'s two disjoint switches
    /// reaches a case that is not there (`docs/ORACLE.md`, "The channel's
    /// vocabulary"), and the interpreter refuses it rather than running
    /// it anyway.
    #[test]
    fn a_line_on_the_wrong_half_of_the_switch_is_refused() {
        let s = Script::parse("0 ai off\n1 !age who=0 8\n");
        assert_eq!(s.lines().len(), 2);
        assert!(!s.lines()[0].console, "a chat line");
        assert!(s.lines()[1].console, "a console line");
    }
}
