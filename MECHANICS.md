# Nubby Nibbles — mechanics sheet

An original maze-chase game played by the classic arcade rules. The hero (Nubby, a cute pastel-mint
round buddy with big glossy eyes, rosy cheeks and an angled karate headband in the colour of the current level's belt) and the four flame-wisp chasers are original designs. No original game was studied
(clean room, no target), so **every number below is estimated** from general knowledge of the
genre. The same values are in `mechanics.json` and in `src/tables.rs`.

## Movement (tiles per second; 100% = 9.47 tiles/s)
| | Level 1 | Levels 2-4 | Levels 5-20 | 21+ |
|---|---|---|---|---|
| Hero | 80% | 90% | 100% | 90% |
| Hero, chasers frightened | 90% | 95% | 100% | – |
| Chasers | 75% | 85% | 95% | 95% |
| Chasers in tunnel | 40% | 45% | 50% | 50% |
| Frightened chasers | 50% | 55% | 60% | 60% |

- Hero pauses 1/60 s per dot and 3/60 s per power pellet (estimated).
- Returning eyes 160%, pen movement 45%, bonus belt 40% (estimated).
- Cornering: a turn is accepted up to 0.45 tile before/after a junction centre and the hero
  cuts the corner diagonally (estimated). Direction input is buffered.

## Scoring and lives
Dot 10, power pellet 50, chasers 200/400/800/1600 per pellet, karate belt 100/200/500/700/1000/2000/5000
(white, yellow, orange, green, blue, brown, black belt by level, in rank order; random from level 8). 3 lives by default
(3, 5 or 7 can be picked in Settings), and a free life every 10,000 points (10,000, 20,000,
30,000 and so on, no limit). A belt appears after 70 and 170 dots and shows its name (for example "GREEN BELT!") when eaten. It enters through a tunnel and wanders
to a random spot (up to about 9 s), then takes the shortest way into a tunnel, comes out the
other side and keeps roaming for about 5 s before popping away with a sparkle (never inside a
tunnel). (all estimated)

## Timers
- Fright time falls from 7 s on level 1 to 2 s on level 25, fastest early on (about 5.7 s on level 5,
  4.6 s on level 10, 3.7 s on level 15, 2.8 s on level 20), then to 1.2 s in endless play. Boss
  stages keep 5 s. 5 flashes (3 if ≤2 s), 14/60 s each.
- Each chaser caught adds 0.5 s to the power-pill timer on level 1, down to 0.1 s by level 25 (a Nubby Nibbles addition so a quick run of
  catches near the end of a pill isn't cut short). The timer is frozen during the 1 s pause after each
  catch. A caught chaser's eyes fly home, revive in the pen and step back out: about 0.9 s at the
  quickest, 2.2 s on average and 3.7 s at the longest on the level 1 maze (measured in-game; estimated).
- Scatter/chase: L1 7/20/7/20/5/20/5/∞; L2-4 7/20/7/20/5/1033/1/60/∞; L5+ 5/20/5/20/5/1037/1/60/∞.
- Eat-chaser pause 1 s, READY 3 s at the start of a game, 3.4 s when a world or a boss begins, 2 s otherwise, death 1 s + 1.6 s, level clear 2.8 s.

## Chasers
Blaze (flame orange) targets the hero; Violet (purple) 4 tiles ahead; Frost (silver-blue) doubles the vector from
Blaze through 2 tiles ahead; Sunny (sunflower) chases when more than 8 tiles away, else retreats
to its corner. At each junction they take the exit closest to their target, never reversing
except when the mode changes or a power pellet is eaten; frightened chasers turn at random.
Pen release by dot counters (L1 0/30/60, L2 0/0/50, then 0) or 4 s (3 s from L5) without a dot;
after a death 7/17/32 dots. Blaze speeds up when 20/10 dots remain on level 1 (thresholds
rise with level). (all estimated)

## Modes
- **Story Mode**: five worlds of five levels, 25 in all. Every level has a maze of its own (the
  same every game, so they can be learned), picked to be as unlike each other as possible, and
  each world's fifth level is its boss. The world map (Story Mode on the title) starts a game
  from the beginning of any world already reached.

  | World | Levels | What its corridors do | Boss | Hits | Reward |
  |---|---|---|---|---|---|
  | Neon City | 1-1 to 1-5 | Boost strips: Nubby runs at 145% on them and for 0.3 s after | Sunny | 2 | 5,000 |
  | Jade Garden | 2-1 to 2-5 | Bamboo: running through it hides Nubby from the gang for 4 s after he leaves it, unless a chaser is within 1.5 tiles. That cuts the patch down, and it grows back in 15 s | Violet | 3 | 7,500 |
  | Frost Temple | 3-1 to 3-5 | Ice: Nubby 122%, chasers 78%, and no turning back on it | Frost | 3 | 10,000 |
  | Thunder Peak | 4-1 to 4-5 | Lightning gates: open 5 s, buzz for 1 s, shut for 3.2 s to everybody | Shadow | 3 | 15,000 |
  | Ember Dojo | 5-1 to 5-5 | Fire vents: rest 4.2 s, glow for 1.2 s, blaze for 1.3 s | Blaze | 4 | 20,000 |

  Gates wait if somebody is standing in them. (all values estimated)
- **Random**: a brand-new maze is generated for every level: 28×31, mirrored, no dead ends,
  one-tile corridors, 1-2 wrap-around tunnels, every dot reachable, every corridor tile has at least
  two exits and every passage is part of a loop (no area with a single way in or out). Escape rules:
  at least 4 corridors join the top and bottom of the maze across every horizontal line (2 per side),
  at least 3 links join each half's outer columns to its middle, and no corridor runs more than
  14 tiles without a side turning. Flow rules (inspired by the open feel of the classic sequel's
  mazes, not copied from them): at most 4 junction-less bends away from the outer ring, carving
  prefers wide flat wall blocks and long side-to-side runs, and about 4 in 10 mazes have two tunnels.
  Wall blocks that touch the border with no corridor between join the border. Checked in self-test
  on 300 seeds; Story mazes follow the same rules. Every level also borrows the looks, song and
  trick of one of the five worlds. (estimated)
- **New maze (Random only)**: the button right of the star-trap button (or the N key) swaps in a
  fresh maze for the same level at any time during READY or play; score, lives and level stay.
- **Story (Story Mode only)**: "The Way of Nubby", an original underdog martial-arts tale told in
  five animated acts after levels 1-2, 1-5, 2-5, 3-5 and 4-5: The New Kid,
  The Old Master (Master Moss), Training, The Tournament, The Final Round. Blaze, Violet, Frost and
  Sunny are the Ember Gang. Each act is 12-14 s and can be skipped with Enter, Space or a tap.
  Act 5 now ends with Blaze refusing to bow, setting up the final battle.
- **Bosses (Story Mode only)**: the fifth level of every world. The boss is bigger, wears its own
  colours, and has its name and hit markers in the HUD. The rest of the gang play as normal.
  - Sunny glows, then sprints straight ahead. Violet leaps over the walls to a mark on the floor.
    Frost throws ice along the corridors, which freezes Nubby for 1 s. Shadow, an outsider who
    takes Blaze's place, puts out the lights, leaving only glowing eyes. Blaze throws fire and
    leaves burning ground behind him.
  - Every trick is announced 0.7 to 1.3 s before it happens, and they come quicker with each hit.
  - Catching the frightened boss, or knocking them out with a star trap, is one hit (3,000 points
    on top of the usual chaser points). The hits stay down when Nubby loses a life.
  - Power pills frighten for at least 5 s here, and all four come back 6 s after the last one is
    eaten. Eating every dot doesn't end the stage; the dots come back.
  - Waiting beside a power pill doesn't work. After 0.8 s within five steps of one the boss keeps
    its distance; from 1.8 s the pill gutters in the boss's colour, and at 3.8 s it goes out.
  - A frightened boss runs from Nubby, a little faster after each hit, and uses its trick to get
    away: Sunny sprints for 1.3 s and then tires, Violet leaps away once when nearly caught,
    Frost throws ice back, Shadow puts out the lights, Blaze leaves one burst of fire.
- **Ending**: after the boss, the finale "The Way of Nubby" plays in the Ember Dojo (about 17 s):
  Blaze's fire burns out and he kneels, the Ember Gang drop in and bow, Master Moss ties on Nubby's
  black belt, and the former bullies cheer with Nubby as friends. Then a YOU BEAT THE GAME! card
  shows THE END, the final score, the mode and lives. Enter, Esc or a tap (after the first 1.5 s)
  skips to the card. The card then offers CONTINUE or END GAME (left/right or up/down and Enter,
  or tap; Esc picks END GAME). CONTINUE plays on with the same score and lives: the five
  worlds come round again with new mazes (shown as 1-1+ and so on) until the lives run out. END GAME finishes the run. Either way the
  game goes to initials for the leaderboard (listed as WIN) or the title. The story ballad plays,
  then the anthem on the card.
  (design from the person's request; all values estimated)
- Random mode has no final boss and no end; it carries on level after level.
- Title menu: Story Mode, Random, How to Play, Achievements, High Scores, Settings, Quit. Pause menu: Resume, New Game, Quit to Title.

## Leaderboards
Six top-10 boards saved on this device: one for each mode (Story Mode and Random) and each
starting-lives choice (3, 5 or 7), so a game started with more lives never competes with a
3-lives game. HIGH SCORES has a 3 LIVES / 5 LIVES / 7 LIVES tab row (left and right or a tap
switches; it opens on the current Settings choice, or on the board just entered). The best
score in play and on the title ("BEST WITH 3 LIVES ...") is for the chosen lives. Scores saved
before this change count as 3-lives scores. A game that ends with a
score good enough for its board asks for three initials (type them, use the arrow keys, or tap the
arrows on a touch screen; Enter or SAVE to keep them), then shows the board with the new place
flashing. The boards are also on the title screen under HIGH SCORES. Each entry keeps the initials,
score and the level reached; on the Story Mode boards a game that reached the boss shows BOSS, and a
won game shows WIN.

## Gifts (power-ups that turn up in the maze)
A gift appears 5 to 14 tiles from Nubby after 40 dots and then every 90, stays 12 s, and is never
the same kind twice running. They work in both modes and can overlap.
- MAGNET (8 s): dots within 3.4 tiles fly to Nubby.
- TURBO (6 s): Nubby runs at 130%.
- TIME FREEZE (4 s): the whole gang stops dead.
- DOUBLE POINTS (12 s): everything counts twice.
(all values estimated)

## Star traps (power-up)
Eat both bonus belts in one level (2) to earn a star trap; carry at most 4. Press Space (or tap the
trap button) to drop one on the tile behind Nubby. The first chaser that touches it is destroyed
(eyes return to the pen, 500 points) and the trap is used up. Nubby loses a life on running into
their own trap (a trap dropped on Nubby's own tile, when there is a wall behind, is safe until Nubby
steps off it). Placed traps are cleared when Nubby loses a life or the level ends; carried traps are
kept.
(design values from the person's request; points estimated)

## Shield (power-up)
Catch all four chasers on one power pill to earn a shield ("ALL FOUR! SHIELD EARNED!"); carry
at most 3 ("ALL FOUR! SHIELDS FULL" when already holding 3). Press E or Shift, a bumper (LB / RB,
L1 / R1), or tap the shield button (bottom row, left of the sound button) to switch one on.
- While on, Nubby glows inside a cyan bubble with a rolling ripple and three orbiting sparks, and
  the shield button shows a ring draining with the time left.
- It lasts 5 s. Touching a chaser that isn't frightened doesn't cost a life: the shield blocks it
  (spark burst, small screen shake, "shield block" sound) and then fades out 1 s later. Further
  touches in that last second are also blocked.
- In its last second, or after blocking, the bubble flickers to warn that it is about to drop.
- Frightened chasers are still eaten as normal. A running shield is cleared when Nubby loses a life
  or the level ends; carried shields are kept.
(design values from the person's request; carry limit of 3 estimated)

## The chasers
The four chasers are shadow-ninja bullies from a rival dojo who torment Nubby: a hooded robe with a
ragged hem, a black mask with glaring eyes and scowling brows, a black belt, hood-knot ribbons that
stream behind them, and two fists that jab as they move. Their eyes are big and bright inside the mask with
large dark pupils pushed towards the way each one is heading (left, right, up or down), so you can
read where a bully is going at a glance; the eyes heading home look the same way. Every character's glow follows its own
outline (Nubby's includes the mouth) instead of a plain circle.

## Frightened chasers
While a power pill is running the chasers turn a bold electric blue with a pulsing glow, raised
brows, a wobbly mouth and their hands thrown up in fright, so they stand out across the maze. Near
the end they flash white (with a red mouth) as before. Once eaten only the mask and eyes head home.
(design from the person's request)

## Sound
Thirteen songs and 57 effects, all played by one rock band. They are made offline by the studio
in `tools/band` (`tools/render-audio.sh` plays everything again) and stored as Ogg Vorbis in
`assets/audio`. Guitars and basses are modelled strings through modelled amplifiers; drums, horns,
strings, piano and the instruments that give each world its colour come from the FluidR3 GM
sound bank.
- Songs: the title, one for each world, the bosses, the last boss, the power pill, the story, the
  ending, the high scores and Random mode.
- The music steps back for a moment when something important happens (a catch, a life lost), and
  songs fade into each other instead of cutting.
- Dots run up and down four soft plucks, so eating a corridor sounds played and not repeated.
- Chaser catches climb in pitch, and all four trigger a victory fanfare.
- The last seconds of a power pill tick, and every danger (gates, vents, each boss's trick) has a
  warning sound of its own before it happens.
- Songs are mastered to the same loudness (-14 LUFS, the story and high scores a little softer), with a soft limiter for the loudest moments.
(design values from the person's request; all timings estimated)

## Two looks
Settings > LOOK switches between NEW (3D characters and mazes, five places to play in, reflections,
soft shadows, glow) and CLASSIC (the flat neon look the game had before 2.0). The rules are the
same in both. A PC whose graphics are done in software starts in Classic.
- On Android TV the new look has to hold 60 frames per second. The game times itself: if more than
  1 frame in 10 is late over a stretch of play, it steps down to lighter graphics, and if that isn't
  enough it changes to Classic and takes LOOK out of Settings. It remembers this for next time.
  A TV that only runs at 30 Hz is left alone.

## Intro, title and how to play
- When the game opens a short intro plays (about 4.6 s, estimated): the logo lights up letter by
  letter and Nubby dashes across eating a row of dots with the four bullies behind him. Any key,
  tap, click or controller button skips it.
- The title screen keeps only the logo, STORY MODE, RANDOM MAZE MODE, HOW TO PLAY, ACHIEVEMENTS
  (with a trophy and how many are unlocked), HIGH SCORES, SETTINGS, QUIT and the best scores, over a dimmed demo maze.
- HOW TO PLAY has five pages: CONTROLS (keyboard, touch and mouse, Xbox or PlayStation
  controller; marked CONNECTED when one is plugged in), THE GANG (Nubby, the four bullies with
  what each one does, and how scared ones look) and POWER-UPS (dots, power pill, karate belt, star
  trap, shield, extra life), WORLDS (each world's trick and the four gifts) and BOSSES (what each
  one does and how to land a hit). Left and right or tapping a tab turns the page; Enter steps forward;
  Esc, B or BACK returns to the title.
- The title menu is a grid: up, down, left and right (arrow keys, W/S, d-pad or stick) go
  to the nearest button that way and stop at the edges.
(design from the person's request)

## Achievements
24 achievements, saved on this device. Unlocking one during play shows a gold "ACHIEVEMENT UNLOCKED"
banner with its name over the score band (so it never hides the maze) for about 3.2 s and plays
the bonus jingle. The ACHIEVEMENTS page
(from the title) has two pages, DOJO SKILLS and STORY AND SCORE (12 cards each, with a count on
each tab); left and right or tapping a tab turns the page. Cards are gold when unlocked and grey
when not, with a total count and bar, and a progress bar on the ones that add up over many games.
BACK, Esc or B returns to the title.
- DOJO SKILLS:
  - FIRST CLEAR: clear your first maze. ON A ROLL: clear 5 mazes in one game.
  - FLAWLESS: clear 3 mazes in a row without losing a life. EXPLORER: clear 3 Random mode mazes in one game.
  - BULLY BUSTER: catch 25 scared bullies in one game. CLEAN SWEEP: catch all four on one power pill.
  - BULLY HUNTER: catch 250 bullies (across all games). BELT COLLECTOR: earn 3 star traps in one game.
  - TRAPPER: knock out a bully with a star trap. UNTOUCHABLE: block a hit with a shield.
  - ONE MORE TRY: earn 3 extra lives in one game. CHOMP CHAMP: eat 25,000 dots in total.
- STORY AND SCORE:
  - DOJO MASTER: beat Violet, the second boss. STORY TIME: watch 3 story scenes in one game.
  - GRANDMASTER: beat the final boss and finish Story Mode. IRON WILL: finish Story Mode starting with 3 lives.
  - NO SCRATCH: beat the final boss without losing a life on the boss stage.
  - LIGHTNING KICK: beat the final boss within 60 s of the boss stage starting.
  - HALL OF FAME: finish Story Mode with 150,000 points. SECOND WIND: choose CONTINUE after the ending and clear a maze.
  - ENDLESS DOJO: reach level 30. BELT RAINBOW: eat a belt of all seven colours (across all games).
  - HIGH ROLLER: score 50,000 in one game. LEGEND: score 100,000 in one game.
- Achievements already unlocked under the older, easier goals stay unlocked.
(design from the person's request; goals estimated)

## Settings
SETTINGS has STARTING LIVES (three cards, 3, 5 or 7; 3 every time the game opens and the choice
applies to the next new game), MUSIC and EFFECTS volume (0 to 100% in quarters), SOUND ON/OFF,
FPS, UPDATES, LOOK, LOOK KEY and BACK. Everything except the lives is remembered.
LOOK KEY (L to begin with) switches between the new look and Classic during a game, paused or not;
the game carries on where it was. Choose it, then press the key to use: letters, digits, F1 to F12,
Tab or Backspace. Keys the game already uses are refused, and Esc cancels. On a controller it's a
click of the right stick; click the left one instead while choosing to change it. It isn't there on
a machine that only gets Classic.

## In-play button bar
The bottom row has three zones that never overlap: the spare lives on the left (up to three
icons, then "+N"), the buttons centred and evenly spaced in the middle (shield, sound, pause,
star trap, and new maze in Random mode) and the recent belts on the right (4, or 3 in Random).
(design from the person's request)

## Controllers
Xbox and PlayStation controllers (and other standard gamepads) work alongside the keyboard and
touch, and are picked up when plugged in.
- Move: d-pad or left stick (the stick counts past half travel, strongest axis wins).
- A / Cross: select, skip a story scene, drop a star trap in play.
- B / Circle: back in menus, resume from the pause menu, delete a letter when typing initials.
- Menu / Options: pause.
- X, Y / Square, Triangle: drop a star trap.
- LB, RB / L1, R1: switch on a shield.
- View / Share: new maze (Random mode).
When a controller is connected, the title screen shows its button names. On Linux the game reads
the kernel's standard gamepad events; on Windows it uses the gilrs library.
(design from the person's request)

## Screensaver during play
A controller isn't "activity" to the desktop, so the screensaver could start
mid-game. While a game is being played (not paused) the game holds an idle
inhibitor: on Linux through gnome-session-inhibit (GNOME, Ubuntu, Zorin) and
systemd-inhibit (logind; KDE), each a helper that also ends within 5 s if the
game dies; on Windows through SetThreadExecutionState. Menus and pause release it.
(fix for a reported issue)

## Not included yet
Two-player alternate play, the "no upward turn" zones.
