//! **The chat box's keys, driven through the window** (item 5496,
//! `docs/CLIENT_INPUT.md` §109.7, F41): the sequences `tools/recomp/
//! chat_release.py` ran on run1164's packet, typed into ours' window step by
//! step: `ChatBox::result` over two games and under the `~` console, and the
//! edit box's caret, selection and clipboard.

use super::console::press;
use super::*;

/// What the run printed (`~/ron-data/chat-release/run1164-5496.tsv`): `name ;
/// steps ; sent ; result ; text ; caret ; selected ; the box ; clip`. A step
/// `=ab_cd` types the characters (`_` a space, `=ab*3` three times over).
/// The empty text is `-`; `abcdefgh*15|abcdefab` is that word fifteen times
/// and the rest.
const ORIGINAL_CHAT_KEYS: &str = "\
two_games_enter ; enter =a enter END enter =hi END ; chat('a',0) chat('hi',0) ; 0 ; - ; 0 ; 0 ; shut ; -
two_games_escape ; enter =a escape END enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
two_games_f10 ; enter =a f10 END enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
three_games ; enter =a escape END enter =hi END enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
escape_then_sent ; enter =a escape END enter =hi enter enter =hi END ; chat('hi',0) chat('hi',0) ; 0 ; - ; 0 ; 0 ; shut ; -
shut_bare ; enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
shut_bare_sent ; enter =hi enter ; chat('hi',0) ; 0 ; - ; 0 ; 0 ; shut ; -
open_bare ; enter =hi enter ; chat('hi',0) ; 0 ; - ; 0 ; 0 ; shut ; -
shut_shift ; shift+enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
shut_shift_sent ; shift+enter =hi enter ; chat('hi',1) ; 0 ; - ; 0 ; 0 ; shut ; -
open_shift ; enter =hi shift+enter ; - ; 0 ; hi ; 2 ; 2 ; open ; -
under_shift_opens ; CONSOLE shift+enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
under_shift ; enter =hi CONSOLE shift+enter HIDE enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
under_shift_twice ; CONSOLE shift+enter shift+enter HIDE enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
shut_ctrl ; ctrl+enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
shut_ctrl_sent ; ctrl+enter =hi enter ; chat('hi',2) ; 0 ; - ; 0 ; 0 ; shut ; -
open_ctrl ; enter =hi ctrl+enter ; - ; 0 ; hi ; 2 ; 2 ; open ; -
under_ctrl_opens ; CONSOLE ctrl+enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
under_ctrl ; enter =hi CONSOLE ctrl+enter HIDE enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
under_ctrl_twice ; CONSOLE ctrl+enter ctrl+enter HIDE enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
shut_alt ; alt+enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
shut_alt_sent ; alt+enter =hi enter ; chat('hi',3) ; 0 ; - ; 0 ; 0 ; shut ; -
open_alt ; enter =hi alt+enter ; - ; 0 ; hi ; 2 ; 2 ; open ; -
under_alt_opens ; CONSOLE alt+enter ; - ; 0 ; - ; 0 ; 0 ; open ; -
under_alt ; enter =hi CONSOLE alt+enter HIDE enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
under_alt_twice ; CONSOLE alt+enter alt+enter HIDE enter =hi END ; - ; -1 ; - ; 0 ; 0 ; shut ; -
shut_shift_ctrl ; shift+ctrl+enter ; - ; 0 ; - ; 0 ; 0 ; shut ; -
shut_shift_cheat ; shift+enter =cheat_hi enter ; cheat('cheat hi') ; 0 ; - ; 0 ; 0 ; shut ; -
open_shift_escape ; enter =hi shift+escape ; - ; 0 ; hi ; 2 ; 2 ; open ; -
open_ctrl_escape ; enter =hi ctrl+escape ; - ; 0 ; hi ; 2 ; 2 ; open ; -
open_alt_escape ; enter =hi alt+escape ; - ; 0 ; hi ; 2 ; 2 ; open ; -
open_shift_f10 ; enter =hi shift+f10 ; - ; 0 ; hi ; 2 ; 2 ; open ; -
open_ctrl_f10 ; enter =hi ctrl+f10 ; - ; 0 ; hi ; 2 ; 2 ; open ; -
open_alt_f10 ; enter =hi alt+f10 ; - ; 0 ; hi ; 2 ; 2 ; open ; -
edit_type ; enter =ab_cd ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_left ; enter =ab_cd left ; - ; 0 ; ab_cd ; 4 ; 4 ; open ; -
edit_left_type ; enter =ab_cd left =x ; - ; 0 ; ab_cxd ; 5 ; 5 ; open ; -
edit_left_back ; enter =ab_cd left back ; - ; 0 ; ab_d ; 3 ; 3 ; open ; -
edit_left_delete ; enter =ab_cd left delete ; - ; 0 ; ab_c ; 4 ; 4 ; open ; -
edit_home ; enter =ab_cd home ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_home_type ; enter =ab_cd home =x ; - ; 0 ; xab_cd ; 1 ; 1 ; open ; -
edit_home_left ; enter =ab_cd home left ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_home_back ; enter =ab_cd home back ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_home_delete ; enter =ab_cd home delete ; - ; 0 ; b_cd ; 0 ; 0 ; open ; -
edit_home_end ; enter =ab_cd home end ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_right_at_end ; enter =ab_cd right ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_home_right ; enter =ab_cd home right ; - ; 0 ; ab_cd ; 1 ; 1 ; open ; -
edit_delete_at_end ; enter =ab_cd delete ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_back ; enter =ab_cd back ; - ; 0 ; ab_c ; 4 ; 4 ; open ; -
edit_shift_back ; enter =ab_cd shift+back ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_ctrl_back ; enter =ab_cd ctrl+back ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_alt_back ; enter =ab_cd alt+back ; - ; 0 ; ab_c ; 4 ; 4 ; open ; -
edit_ctrl_left ; enter =ab_cd ctrl+left ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_ctrl_left_2 ; enter =ab_cd ctrl+left ctrl+left ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_ctrl_left_3 ; enter =ab_cd ctrl+left ctrl+left ctrl+left ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_ctrl_right ; enter =ab_cd home ctrl+right ; - ; 0 ; ab_cd ; 3 ; 3 ; open ; -
edit_ctrl_right_2 ; enter =ab_cd home ctrl+right ctrl+right ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_ctrl_right_space ; enter =ab_cd home right right ctrl+right ; - ; 0 ; ab_cd ; 3 ; 3 ; open ; -
edit_ctrl_home ; enter =ab_cd ctrl+home ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_ctrl_end ; enter =ab_cd home ctrl+end ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_shift_left ; enter =ab_cd shift+left shift+left ; - ; 0 ; ab_cd ; 3 ; 5 ; open ; -
edit_shift_left_type ; enter =ab_cd shift+left shift+left =x ; - ; 0 ; ab_x ; 4 ; 4 ; open ; -
edit_shift_left_back ; enter =ab_cd shift+left shift+left back ; - ; 0 ; ab_ ; 3 ; 3 ; open ; -
edit_shift_left_delete ; enter =ab_cd shift+left shift+left delete ; - ; 0 ; ab_ ; 3 ; 3 ; open ; -
edit_shift_left_s_back ; enter =ab_cd shift+left shift+left shift+back ; - ; 0 ; ab_cd ; 3 ; 5 ; open ; -
edit_shift_left_c_back ; enter =ab_cd shift+left shift+left ctrl+back ; - ; 0 ; ab_cd ; 3 ; 5 ; open ; -
edit_shift_left_left ; enter =ab_cd shift+left shift+left left ; - ; 0 ; ab_cd ; 2 ; 2 ; open ; -
edit_shift_left_right ; enter =ab_cd shift+left shift+left right ; - ; 0 ; ab_cd ; 4 ; 4 ; open ; -
edit_shift_right_type ; enter =ab_cd home shift+right shift+right =x ; - ; 0 ; x_cd ; 1 ; 1 ; open ; -
edit_shift_right_back ; enter =ab_cd home shift+right shift+right back ; - ; 0 ; _cd ; 0 ; 0 ; open ; -
edit_shift_right_delete ; enter =ab_cd home shift+right shift+right delete ; - ; 0 ; _cd ; 0 ; 0 ; open ; -
edit_shift_right_end_right ; enter =ab_cd home shift+right shift+right right ; - ; 0 ; ab_cd ; 3 ; 3 ; open ; -
edit_shift_home ; enter =ab_cd left shift+home ; - ; 0 ; ab_cd ; 0 ; 4 ; open ; -
edit_shift_home_type ; enter =ab_cd left shift+home =x ; - ; 0 ; x ; 1 ; 1 ; open ; -
edit_shift_home_left ; enter =ab_cd left shift+home left ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_shift_end ; enter =ab_cd home right shift+end ; - ; 0 ; ab_cd ; 5 ; 1 ; open ; -
edit_ctrl_shift_left ; enter =ab_cd shift+ctrl+left ; - ; 0 ; ab_cd ; 0 ; 5 ; open ; -
edit_ctrl_a ; enter =ab_cd ctrl+a ; - ; 0 ; ab_cd ; 5 ; 0 ; open ; -
edit_ctrl_a_type ; enter =ab_cd ctrl+a =x ; - ; 0 ; x ; 1 ; 1 ; open ; -
edit_ctrl_a_delete ; enter =ab_cd ctrl+a delete ; - ; 0 ; - ; 0 ; 0 ; open ; -
edit_ctrl_c ; enter =ab_cd ctrl+c ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_ctrl_a_c ; enter =ab_cd ctrl+a ctrl+c ; - ; 0 ; ab_cd ; 5 ; 0 ; open ; ab cd
edit_ctrl_a_x ; enter =ab_cd ctrl+a ctrl+x ; - ; 0 ; - ; 0 ; 0 ; open ; ab cd
edit_ctrl_x ; enter =ab_cd ctrl+x ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_select_x_v ; enter =ab_cd shift+left shift+left ctrl+x home ctrl+v ; - ; 0 ; cdab_ ; 2 ; 2 ; open ; cd
edit_select_v ; enter =ab_cd shift+left shift+left ctrl+c home shift+right ctrl+v ; - ; 0 ; cdb_cd ; 2 ; 2 ; open ; cd
edit_ctrl_v_none ; enter =ab_cd ctrl+v ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_up ; enter =ab_cd up ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_down ; enter =ab_cd down ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_tab ; enter =ab_cd tab ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_ctrl_z ; enter =ab_cd ctrl+z ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_f1 ; enter =ab_cd f1 ; - ; 0 ; ab_cd ; 5 ; 5 ; open ; -
edit_alt_letter ; enter =ab_cd alt+x ; - ; 0 ; ab_cdx ; 6 ; 6 ; open ; -
edit_shift_letter ; enter =ab_cd shift+x ; - ; 0 ; ab_cdX ; 6 ; 6 ; open ; -
edit_delete_shift ; enter =ab_cd home shift+delete ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_delete_ctrl ; enter =ab_cd home ctrl+delete ; - ; 0 ; ab_cd ; 0 ; 0 ; open ; -
edit_limit ; enter =abcdefgh*16 =x left =y ; - ; 0 ; abcdefgh*16| ; 127 ; 127 ; open ; -
edit_limit_select ; enter =abcdefgh*16 shift+left =y ; - ; 0 ; abcdefgh*15|abcdefgy ; 128 ; 128 ; open ; -
edit_limit_paste ; enter =abcd ctrl+a ctrl+c =abcdefgh*15 =abcdef ctrl+v ; - ; 0 ; abcdefgh*15|abcdefab ; 128 ; 128 ; open ; abcd
words_0_ctrl_left ; enter =a_bc_d_ef home ctrl+left ; - ; 0 ; a_bc_d_ef ; 0 ; 0 ; open ; -
words_0_ctrl_right ; enter =a_bc_d_ef home ctrl+right ; - ; 0 ; a_bc_d_ef ; 2 ; 2 ; open ; -
words_1_ctrl_left ; enter =a_bc_d_ef home right ctrl+left ; - ; 0 ; a_bc_d_ef ; 6 ; 6 ; open ; -
words_1_ctrl_right ; enter =a_bc_d_ef home right ctrl+right ; - ; 0 ; a_bc_d_ef ; 2 ; 2 ; open ; -
words_2_ctrl_left ; enter =a_bc_d_ef home right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 1 ; 1 ; open ; -
words_2_ctrl_right ; enter =a_bc_d_ef home right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 5 ; 5 ; open ; -
words_3_ctrl_left ; enter =a_bc_d_ef home right right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 6 ; 6 ; open ; -
words_3_ctrl_right ; enter =a_bc_d_ef home right right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 5 ; 5 ; open ; -
words_4_ctrl_left ; enter =a_bc_d_ef home right right right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 4 ; 4 ; open ; -
words_4_ctrl_right ; enter =a_bc_d_ef home right right right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 5 ; 5 ; open ; -
words_5_ctrl_left ; enter =a_bc_d_ef home right right right right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 4 ; 4 ; open ; -
words_5_ctrl_right ; enter =a_bc_d_ef home right right right right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 7 ; 7 ; open ; -
words_6_ctrl_left ; enter =a_bc_d_ef home right right right right right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 1 ; 1 ; open ; -
words_6_ctrl_right ; enter =a_bc_d_ef home right right right right right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 7 ; 7 ; open ; -
words_7_ctrl_left ; enter =a_bc_d_ef home right right right right right right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 6 ; 6 ; open ; -
words_7_ctrl_right ; enter =a_bc_d_ef home right right right right right right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 9 ; 9 ; open ; -
words_8_ctrl_left ; enter =a_bc_d_ef home right right right right right right right right ctrl+left ; - ; 0 ; a_bc_d_ef ; 1 ; 1 ; open ; -
words_8_ctrl_right ; enter =a_bc_d_ef home right right right right right right right right ctrl+right ; - ; 0 ; a_bc_d_ef ; 9 ; 9 ; open ; -
edit_right_held ; enter =ab_cd home shift+end right ; - ; 0 ; ab_cd ; 5 ; 0 ; open ; -
edit_pad ; enter =ab_cd pad4 pad4 pad6 pad5 ; - ; 0 ; ab_cd4465 ; 9 ; 9 ; open ; -
edit_empty ; enter left right home end back delete ; - ; 0 ; - ; 0 ; 0 ; open ; -
edit_space ; enter =_ ; - ; 0 ; _ ; 1 ; 1 ; open ; -";

/// The columns after the steps.
const COLUMNS: [&str; 7] = ["sent", "result", "text", "caret", "selected", "box", "clip"];

/// The cells ours parts on, `row.column`: none since the targeted boxes put
/// the install's words ahead (item 5497, §117.1).
const PARTING: &[&str] = &[];

/// Ours' caret and selection's other end; a shut box's are 0, as `EditBox::
/// set_text("")` leaves them.
fn caret(d: &Driver) -> (usize, usize) {
    let len = d.app.input.line.as_ref().map_or(0, |l| l.chars().count());
    let c = d.app.input.caret.within(len);
    (c.at, c.from)
}

/// A text cell written out.
fn spell(cell: &str) -> String {
    let (word, rest) = cell.split_once('|').unwrap_or((cell, ""));
    let word = match word.split_once('*') {
        Some((w, n)) => w.repeat(n.parse().unwrap()),
        None => word.to_string(),
    };
    (word + rest).replace('_', " ")
}

#[test]
fn the_chat_box_s_keys_row_by_row() {
    use rondata::commands::Command;
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    // The word a flag puts ahead, back to the flag the run wrote.
    let words = d.app.input.chat_words.clone();
    assert_eq!(words.len(), 5, "the install's chat words");
    let (mut rows, mut parted, mut shown) = (0, Vec::new(), Vec::new());
    for row in ORIGINAL_CHAT_KEYS.lines() {
        let cells: Vec<&str> = row.split(" ; ").collect();
        let [name, steps, theirs @ ..] = cells.as_slice() else {
            panic!("a row of no steps: {row}");
        };
        assert_eq!(theirs.len(), COLUMNS.len(), "{row}");
        rows += 1;
        let input = &mut d.app.input;
        (input.line, input.under, input.renaming) = (None, None, None);
        (input.console, input.menu, input.chat_result) = (false, false, 0);
        input.selection.clear();
        d.app.issued.clear();
        d.app.minted.clear();
        d.app.console_win = crate::console::ConsoleWin::new(
            crate::console::Clipboard::Own(String::new()),
            Vec::new(),
        );
        for step in steps.split_whitespace() {
            match step {
                // The end window opens, and the next game is played from
                // the page (`the_next_game_s_line` takes the whole way).
                "END" => {
                    d.app.end_opened();
                    d.app.forget_the_last_game();
                }
                "CONSOLE" => {
                    let input = &mut d.app.input;
                    input.under = input.line.take().map(|line| (line, None));
                    input.line = Some(String::new());
                    input.console = true;
                }
                "HIDE" => d.app.input.hide_console(),
                _ => match step.strip_prefix('=') {
                    Some(word) => {
                        for c in spell(word).chars() {
                            let name = if c == ' ' {
                                "space".into()
                            } else {
                                c.to_string()
                            };
                            press(&mut d, &name);
                        }
                    }
                    None => press(&mut d, step),
                },
            }
        }
        let sent: Vec<String> = d
            .app
            .minted
            .iter()
            .chain(&d.app.issued)
            .flat_map(|(_, _, cmds)| cmds)
            .filter_map(|c| match c {
                Command::Chat { text, taunt: 0, .. } => Some(format!("cheat('{text}')")),
                Command::Chat { text, .. } => {
                    let of = |f: &usize| text.strip_prefix(&words[f - 1]).map(|t| (*f, t));
                    let (flag, said) = (1..=3).find_map(|f| of(&f)).unwrap_or((0, text));
                    Some(format!("chat('{said}',{flag})"))
                }
                _ => None,
            })
            .collect();
        let dash = |s: String| if s.is_empty() { "-".to_string() } else { s };
        let clip = match &d.app.console_win.clipboard {
            crate::console::Clipboard::Own(s) => s.clone(),
            crate::console::Clipboard::System => panic!("a test on the system's clipboard"),
        };
        let boxed = d.app.input.line.is_some() && !d.app.input.console;
        let (at, from) = caret(&d);
        let ours = [
            dash(sent.join(" ")),
            d.app.input.chat_result.to_string(),
            dash(d.app.input.line.clone().unwrap_or_default()),
            at.to_string(),
            from.to_string(),
            if boxed || d.app.input.under.is_some() {
                "open"
            } else {
                "shut"
            }
            .to_string(),
            dash(clip),
        ];
        for ((column, theirs), ours) in COLUMNS.iter().zip(theirs).zip(ours) {
            let theirs = if *column == "text" {
                spell(theirs)
            } else {
                theirs.to_string()
            };
            if ours != theirs {
                parted.push(format!("{name}.{column}"));
                shown.push(format!("{name}.{column}: {theirs} against {ours}"));
            }
        }
    }
    println!(
        "{rows} rows, {} cells part\n{}",
        shown.len(),
        shown.join("\n")
    );
    assert_eq!(parted, PARTING, "{}", shown.join("\n"));
}

/// **The next game's line** (A-16's row): a game played and its last line
/// closed with Escape, the end window's Quit, another game started from the
/// page, and its first line released by its end window: nothing is sent, as
/// the packet's `two_games_escape`; after an Enter it is sent.
#[test]
fn the_next_game_s_line_is_held_after_an_escape() {
    for (close, sends) in [("escape", 0), ("enter", 1)] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        for game in 0..2 {
            d.tick(1000 * game);
            d.tick(1000 * game + 100);
            press(&mut d, "enter");
            press(&mut d, "a");
            if game == 0 {
                press(&mut d, close);
            }
            d.app.issued.clear();
            d.app.world.runner.sim_mut_for_a_test().resign(0);
            d.tick(1000 * game + 200);
            assert!(d.app.end.open && d.app.input.line.is_none());
            if game == 0 {
                assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
                d.app.end_act(crate::endwin::Act::Leave);
                assert!(d.app.page.is_some(), "Quit left the game standing");
                d.start();
            }
        }
        assert_eq!(d.app.issued.len(), sends, "{close}: {:?}", d.app.issued);
    }
}
