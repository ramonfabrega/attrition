# The night row `night-look`: the client, looked at

*2026-12-18, Fable 5.2, one session, no subagents, no capture, no build. Spawned by the pass of 2026-12-18,
second, with three other night rows. The report is
`~/Library/Caches/attrition/night-1223/night-look.md`, its pictures `night-1223/look/`. This file is the
story; the findings are the report's, numbered there (A, B, C for Act 1; G for Act 2).*

## What was asked

Look at the client the way a person would and say what is wrong with it: the pass's stills against the
original's photographs, then a game as far as one can be driven, then one ranked list. No code and no
tracked document changed; no counter moved. This journal is the only file the branch adds.

## What was done

- **Act 1.** The pass's seven stills (`pass-1223/look/`) turned out to be of the harness lobby's idle game at
  the opening camera, where three of the four photographs named are the Aztec Modern pair and the fourth
  lobby photograph (run1814b) is at another `loc`. So the like-for-like stills were drawn with the
  integration tree's binary at each photograph's camera (run1814b, run1559b, run1564, run1570, run1715) and
  cut into pairs, theirs left and ours right.
- **Act 2.** The binary draws a still of an idle game at any frame, camera, size and selection, and the
  lobby page; the tests' driver draws nothing and is test-only; a window needs a hand, and synthetic input
  would have landed on the survey row's Wine windows. So no order was given. About 120 stills: the lobby's
  game from frame 1 to 40,000, a raid on a Farm every 50 frames, the pair from the enemy's side to 24,000,
  the fall of the person's capital, five other lobbies, three window sizes, two zooms, a pause, the fog,
  and every object of the person's selected in turn.
- **Act 3.** The ranked list of twenty and the counters against the pictures.

## What it found, in one paragraph

On a quiet game at 1920 × 1080 the still is close to the photograph and the HUD is the original's to the
pixel. Three things would stop a person in the first minute and no row of `docs/PLAY.md` or
`docs/CLIENT_FIDELITY.md` holds any of them: the lobby page tells the person to click Start and draws no
Start until the cursor is moved to it; a window of any size but 1920 × 1080 draws the buildings at the
wrong scale and the name plates and hit bars at their 1920 × 1080 pixels; and every construction site is
wrapped in flat red where run1715's photograph shows planks on thin poles and a yellow crane. Beyond that
the screen never says what is happening: the photographs' message log, tip line, Armageddon clock, wonder
icons and garrison row are not drawn, and a razed Farm and a lost capital pass in silence.

## What was not reached

Anything under a hand: an order of any kind, a placement, the box, the menu, save and load, diplomacy, the
end banner, hovers, cursors, the camera's feel, motion between ticks, the keys, every sound. The report's
§2.8 sets each beside its play row. The one instrument that would reach them with nobody at the machine is
a flag on the binary that reads a list of events and writes a still at each, the tests' driver under the
still's draw. Nothing was built.

## One correction made on the way

Act 1 first read run1559b's minimap as "ours does not ping the attack". Act 2's raid showed ours pinging in
red, so what the photograph has and ours lacks is a second kind, the white rings. The report says so (B7).

## Gate

No code changed and no test was written. The reflex, `RON_LANE=1 zsh tools/guard.sh`, was run on `f85f1a2cd`,
the tree with this file added: exit 0, the paperwork guards green (32, 7, 1 and 10 tests passed, none
failed), 119 s, sampled peak 3,623 MiB. No release gate was run: the branch holds one journal file.
