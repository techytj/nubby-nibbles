// No console window behind the game on Windows release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! NUBBY NIBBLES — an original maze-chase arcade game starring Nubby.
//! Modes: STORY (fixed mazes over 20 levels, story acts, a final boss and an
//! ending; Mode::Classic in code) and RANDOM (a
//! brand-new maze is generated for every level).

mod achievements;

mod audio;
mod awake;
mod font;
mod font_classic;
mod game;
mod gfx;
mod hud;
mod jukebox;
mod levels;
mod maze;
mod menus;
mod nav;
mod pace;
mod pad;
mod perf;
mod ui;
mod update;
#[cfg(target_os = "android")]
mod android;
mod render;
mod scenery;
mod scores;
mod story;
mod tables;
mod tour;
mod tricks_flat;
mod worlds;
#[cfg(windows)]
mod winstart;

use audio::{Audio, Fx, Scene, Song};
use game::{Dir, Event, GState, Game, Mode, Phase};
use macroquad::prelude::*;
use render::View;
use ui::{draw_rectangle, draw_rectangle_lines};

/// What the graphics driver calls itself.
fn gpu_name() -> String {
    const GL_RENDERER: u32 = 0x1F01;
    unsafe {
        let p = macroquad::miniquad::gl::glGetString(GL_RENDERER);
        if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p as *const _).to_string_lossy().into_owned() }
    }
}

/// Running on a software renderer (the Windows download's bundled Mesa, or Mesa
/// asked for by hand)? Smoothing edges with 4x MSAA costs those far too much.
fn software_gl() -> bool {
    ["NUBBY_SOFTWARE_GL", "LIBGL_ALWAYS_SOFTWARE", "GALLIUM_DRIVER"].iter().any(|k| std::env::var_os(k).is_some())
}

/// `--size 1920x1080`: open at this size (screenshots and tests).
fn window_size() -> (i32, i32) {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == "--size")
        .and_then(|i| a.get(i + 1))
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
        .unwrap_or((1280, 760))
}

fn conf() -> Conf {
    Conf {
        window_title: "Nubby Nibbles".to_string(),
        window_width: window_size().0,
        window_height: window_size().1,
        high_dpi: true,
        window_resizable: true,
        // (MSAA is not offered on Android TV boxes)
        sample_count: if cfg!(target_os = "android") || software_gl() { 1 } else { 4 },
        fullscreen: cfg!(target_os = "android"),
        // --bench: no vsync, so frame times show the real headroom
        platform: macroquad::miniquad::conf::Platform { swap_interval: perf::bench_secs().map(|_| 0), ..Default::default() },
        icon: Some(macroquad::miniquad::conf::Icon {
            small: *include_bytes!("../assets/icon_16.rgba"),
            medium: *include_bytes!("../assets/icon_32.rgba"),
            big: *include_bytes!("../assets/icon_64.rgba"),
        }),
        ..Default::default()
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Restyle {
    No,
    Waiting,
    Now,
}

#[derive(PartialEq, Clone, Copy)]
enum Screen {
    /// the short animated intro shown once when the game opens
    Intro,
    /// how to play: controls, characters and power-ups
    Help,
    /// the achievements list
    Awards,
    Title,
    Play,
    /// typing initials for a new leaderboard place
    Entry,
    /// the two top-10 leaderboards
    Scores,
    /// sound test: hear every sound in the game
    Sounds,
    /// settings: starting lives, sound on/off, sound test
    Settings,
    /// the story finale and YOU BEAT THE GAME card after the final boss
    Ending,
    /// Story Mode: pick a world to start from
    Worlds,
}

/// Starting column for the title menu grid (the left-hand buttons).
const MENU_X0: f32 = 8.0;

/// Initials being entered for a new leaderboard place.
struct NameEntry {
    /// leaderboard index (mode x starting lives), see scores::board
    mode: usize,
    score: u32,
    level: u32,
    letters: [u8; 3],
    cursor: usize,
}

impl NameEntry {
    fn name(&self) -> String {
        self.letters.iter().map(|&b| b as char).collect()
    }
}

#[derive(Default, Clone, Copy)]
struct Input {
    dir: Option<Dir>,
    start: bool,
    menu_up: bool,
    menu_down: bool,
    pause: bool,
    mute: bool,
    deploy: bool,
    /// switch on a carried shield
    shield: bool,
    tap: Option<Vec2>,
    /// arrow keys only (up, down, left, right), for the initials screen
    arrows: [bool; 4],
    /// a letter typed on the keyboard
    letter: Option<char>,
    backspace: bool,
    new_maze: bool,
}

struct SelfTest {
    path: String,
    frame: u32,
    started: bool,
    play_t: f32,
    start_dots: u32,
    hud_frames: u32,
    script_done: bool,
    pause_log: Vec<String>,
    pause_ok: bool,
    title_quit: (bool, String),
    extra: Vec<(&'static str, bool, String)>,
}

struct App {
    screen: Screen,
    /// the furthest story world reached, the one picked on the map, and the map itself
    reached: usize,
    world_sel: usize,
    world_btns: Vec<(Rect, usize)>,
    world_t: f32,
    /// where this run began, for RESTART
    from_world: usize,
    game: Game,
    demo: Game,
    menu: usize,
    paused: bool,
    quit: bool,
    pause_sel: usize,
    pause_buttons: Vec<(Rect, usize)>,
    audio: Audio,
    /// the look picked in Settings: Some(true) is Classic; None if never picked
    look_picked: Option<bool>,
    /// 1 is shut, 0 is open: covers the change from one screen or level to the next
    curtain: f32,
    curtain_for: (Screen, u32),
    /// steps down on TV boxes that can't keep up
    pace: pace::Pace,
    /// the graphics chip `pace` is about
    gpu: String,
    /// graphics waiting to be changed, at the next join between screens
    restyle: Restyle,
    /// best score for each leaderboard (mode x starting lives)
    hi: [u32; scores::COUNT],
    swipe_start: Option<Vec2>,
    buttons: Vec<(Rect, usize)>,
    pause_btn: Rect,
    mute_btn: Rect,
    trap_btn: Rect,
    shield_btn: Rect,
    new_maze_btn: Rect,
    boards: scores::Boards,
    entry: Option<NameEntry>,
    entry_buttons: Vec<(Rect, usize)>,
    back_btn: Rect,
    /// the newest leaderboard place, highlighted on the scores screen
    scores_hl: Option<(usize, usize)>,
    scores_t: f32,
    /// sound test: highlighted cue, the cue playing and how long it has played
    sound_sel: usize,
    sound_now: Option<usize>,
    sound_t: f32,
    sound_buttons: Vec<(Rect, usize)>,
    /// settings: highlighted row and the tap targets
    set_sel: usize,
    /// starting lives choice (index into LIVES_CHOICES; 3 lives on every launch)
    lives_opt: usize,
    /// remembered column (tile x) for up / down on the title menu grid
    menu_x: f32,
    /// lives choice the current game started with (its leaderboard)
    play_lives: usize,
    /// seconds into the finale
    ending_t: f32,
    /// end card choice: 0 CONTINUE, 1 END GAME
    ending_sel: usize,
    ending_btns: Vec<(Rect, usize)>,
    /// lives choice shown on the HIGH SCORES screen
    scores_tab: usize,
    scores_tabs: Vec<(Rect, usize)>,
    settings_buttons: Vec<(Rect, usize)>,
    test: Option<SelfTest>,
    seed: u64,
    demo_t: f32,
    title_t: f32,
    /// time into the opening intro
    intro_t: f32,
    /// achievements, and unlock pop-ups waiting to show (which, time shown)
    ach: achievements::Achievements,
    toasts: Vec<(usize, f32)>,
    awards_buttons: Vec<(Rect, usize)>,
    awards_tab: usize,
    /// HOW TO PLAY page shown
    help_tab: usize,
    help_buttons: Vec<(Rect, usize)>,
    hud_drawn: bool,
    /// attached Xbox / PlayStation controllers
    pad: pad::Pads,
    /// Settings > Updates: checks GitHub only when the player asks
    updater: update::Updater,
    /// the update card is open over Settings
    upd_open: bool,
    /// highlighted button on the update card, and how many it had
    upd_sel: usize,
    upd_btns: usize,
    /// the FPS counter (Settings or Ctrl+Shift+F)
    show_fps: bool,
}

fn hiscore_path() -> Option<std::path::PathBuf> {
    Some(scores::data_dir()?.join("hiscore.txt"))
}

/// The FPS counter's on/off, kept between runs (settings.txt: show_fps=1).
fn load_show_fps() -> bool {
    hiscore_path().and_then(|p| std::fs::read_to_string(p.with_file_name("settings.txt")).ok()).is_some_and(|t| t.lines().any(|l| l.trim() == "show_fps=1"))
}

/// The look picked in Settings (settings.txt: look=new or look=classic); None if never picked.
fn load_classic() -> Option<bool> {
    let t = hiscore_path().and_then(|p| std::fs::read_to_string(p.with_file_name("settings.txt")).ok())?;
    t.lines().find_map(|l| l.trim().strip_prefix("look=").map(|v| v == "classic"))
}

/// A small number from settings.txt (music=3), if it's there and no more than `most`.
fn load_num(key: &str, most: u8, usual: u8) -> u8 {
    let t = hiscore_path().and_then(|p| std::fs::read_to_string(p.with_file_name("settings.txt")).ok()).unwrap_or_default();
    t.lines().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix('=')?.parse().ok()).filter(|n| *n <= most).unwrap_or(usual)
}

fn ach_path() -> Option<std::path::PathBuf> {
    hiscore_path().map(|p| p.with_file_name("achievements.txt"))
}

fn load_ach() -> achievements::Achievements {
    ach_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| achievements::Achievements::from_text(&s))
        .unwrap_or_else(achievements::Achievements::new)
}

/// Set for screenshots, previews and the self-test: nothing is written to the
/// player's saved scores, achievements or settings.
static NO_SAVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn saving() -> bool {
    !NO_SAVE.load(std::sync::atomic::Ordering::Relaxed)
}

fn save_ach(a: &achievements::Achievements) {
    if !saving() {
        return;
    }
    if let Some(p) = ach_path() {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, a.to_text());
    }
}

/// Best scores, one per leaderboard. An old two-number file (Classic, Random)
/// belongs to the 3-lives boards.
fn load_hi() -> [u32; scores::COUNT] {
    let mut hi = [0; scores::COUNT];
    if let Some(p) = hiscore_path() {
        if let Ok(s) = std::fs::read_to_string(p) {
            let v: Vec<u32> = s.split_whitespace().map(|v| v.parse().unwrap_or(0)).collect();
            if v.len() == scores::COUNT {
                hi.copy_from_slice(&v);
            } else {
                for (m, x) in v.iter().take(2).enumerate() {
                    hi[scores::board(m, 0)] = *x;
                }
            }
        }
    }
    hi
}

/// Fold controller buttons into the frame's input (OR-ed with keyboard and touch).
/// A / Cross confirms (and drops a trap in play), B / Circle goes back,
/// Start / Menu / Options pauses, X Y / Square Triangle also drop a trap,
/// View / Share asks for a new maze in Random mode.
fn apply_pad(inp: &mut Input, screen: Screen, paused: bool, now: &pad::PadState, prev: &pad::PadState) {
    let p = pad::pressed(now, prev);
    let playing = screen == Screen::Play && !paused;
    // steering: a fresh press wins, otherwise whatever is held
    if inp.dir.is_none() {
        let fresh = [(p.up, Dir::Up), (p.down, Dir::Down), (p.left, Dir::Left), (p.right, Dir::Right)];
        let held = [(now.up, Dir::Up), (now.down, Dir::Down), (now.left, Dir::Left), (now.right, Dir::Right)];
        inp.dir = fresh.iter().chain(held.iter()).find(|(b, _)| *b).map(|(_, d)| *d);
    }
    inp.menu_up |= p.up;
    inp.menu_down |= p.down;
    inp.arrows[0] |= p.up;
    inp.arrows[1] |= p.down;
    inp.arrows[2] |= p.left;
    inp.arrows[3] |= p.right;
    inp.start |= p.south || (screen != Screen::Play && p.start);
    if screen == Screen::Entry {
        inp.backspace |= p.east;
    } else {
        inp.pause |= (p.east && !playing) || (screen == Screen::Play && p.start);
    }
    if playing {
        inp.deploy |= p.south || p.face_other;
        inp.shield |= p.bumper;
        inp.new_maze |= p.select;
    }
}

fn save_hi(hi: [u32; scores::COUNT]) {
    if !saving() {
        return;
    }
    if let Some(p) = hiscore_path() {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let text: Vec<String> = hi.iter().map(|v| v.to_string()).collect();
        let _ = std::fs::write(p, text.join(" "));
    }
}

fn mode_idx(m: Mode) -> usize {
    match m {
        Mode::Classic => 0,
        Mode::Random => 1,
    }
}

impl App {
    fn read_input(&mut self) -> Input {
        let mut inp = Input::default();
        let keys = [
            (KeyCode::Up, Dir::Up),
            (KeyCode::W, Dir::Up),
            (KeyCode::Down, Dir::Down),
            (KeyCode::S, Dir::Down),
            (KeyCode::Left, Dir::Left),
            (KeyCode::A, Dir::Left),
            (KeyCode::Right, Dir::Right),
            (KeyCode::D, Dir::Right),
        ];
        for (k, d) in keys {
            if is_key_pressed(k) {
                inp.dir = Some(d);
            }
        }
        if inp.dir.is_none() {
            for (k, d) in keys {
                if is_key_down(k) {
                    inp.dir = Some(d);
                }
            }
        }
        inp.menu_up = is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W);
        inp.menu_down = is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S);
        inp.start = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::KpEnter);
        inp.pause = is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape);
        // M and N are letters while typing initials
        inp.mute = is_key_pressed(KeyCode::M) && self.screen != Screen::Entry;
        inp.deploy = is_key_pressed(KeyCode::Space);
        inp.shield = self.screen == Screen::Play
            && (is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift));
        inp.arrows = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right].map(is_key_pressed);
        inp.backspace = is_key_pressed(KeyCode::Backspace);
        inp.new_maze = is_key_pressed(KeyCode::N) && self.screen == Screen::Play;
        while let Some(c) = get_char_pressed() {
            if c.is_ascii_alphabetic() {
                inp.letter = Some(c.to_ascii_uppercase());
            }
        }

        // touch / mouse: swipe to steer, tap for buttons (touches arrive as mouse events)
        let mp: Vec2 = mouse_position().into();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.swipe_start = Some(mp);
            inp.tap = Some(mp);
        }
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(s) = self.swipe_start {
                let d = mp - s;
                let th = (screen_width().min(screen_height()) * 0.035).max(14.0);
                if d.length() > th {
                    inp.dir = Some(if d.x.abs() > d.y.abs() {
                        if d.x > 0.0 {
                            Dir::Right
                        } else {
                            Dir::Left
                        }
                    } else if d.y > 0.0 {
                        Dir::Down
                    } else {
                        Dir::Up
                    });
                    self.swipe_start = Some(mp);
                }
            }
        } else {
            self.swipe_start = None;
        }

        // game controllers
        self.pad.poll();
        apply_pad(&mut inp, self.screen, self.paused, &self.pad.now, &self.pad.prev);
        // Android TV: the remote's Back key works like Esc
        #[cfg(target_os = "android")]
        if pad::take_back() {
            inp.pause = true;
        }
        inp
    }

    /// A game is over (lost, or won after the finale): keep the best score,
    /// then initials for the leaderboard if it made the board, else the title.
    fn finish_game(&mut self) {
        if self.test.is_none() {
            save_hi(self.hi);
        }
        let mode = self.board();
        // a won game is listed one past the boss stage, shown as WIN
        let level = if self.game.won { self.game.level.max(tables::BOSS_LEVEL + 1) } else { self.game.level };
        if self.boards.qualifies(mode, self.game.score) {
            self.audio.hush();
            self.audio.fx(Fx::HighScore);
            self.entry = Some(NameEntry { mode, score: self.game.score, level, letters: *b"AAA", cursor: 0 });
            self.screen = Screen::Entry;
        } else {
            self.screen = Screen::Title;
            self.title_t = 0.0;
        }
    }

    /// Title menu grid: rows of (item, centre x in tiles), matching draw_title.
    const TITLE_GRID: [&'static [(usize, f32)]; 4] = [
        &[(0, 14.0)],
        &[(1, 14.0)],
        &[(2, 8.375), (3, 19.625)],
        &[(4, 6.5), (5, 14.0), (6, 21.5)],
    ];

    /// The title item reached by moving one step (dx, dy) from the current one.
    /// Left / right move along a row; up / down go to the nearest button in the
    /// next row, remembering the column across the full-width rows. At an edge the
    /// highlight stays put (no wrapping round, so a press always goes where it points).
    fn title_move(&mut self, dx: i32, dy: i32) -> usize {
        let grid = Self::TITLE_GRID;
        let (mut row, mut col) = (0usize, 0usize);
        for (r, items) in grid.iter().enumerate() {
            if let Some(c) = items.iter().position(|&(i, _)| i == self.menu) {
                row = r;
                col = c;
            }
        }
        if dx != 0 {
            let n = grid[row].len() as i32;
            col = (col as i32 + dx).clamp(0, n - 1) as usize;
            self.menu_x = grid[row][col].1;
            return grid[row][col].0;
        }
        if grid[row].len() > 1 {
            self.menu_x = grid[row][col].1;
        }
        let next = (row as i32 + dy).clamp(0, grid.len() as i32 - 1) as usize;
        if next == row {
            return self.menu;
        }
        let row = next;
        let x = self.menu_x;
        grid[row]
            .iter()
            .min_by(|a, b| (a.1 - x).abs().partial_cmp(&(b.1 - x).abs()).unwrap())
            .map(|&(i, _)| i)
            .unwrap_or(0)
    }

    /// The leaderboard the current game counts for (its mode and starting lives).
    fn board(&self) -> usize {
        scores::board(mode_idx(self.game.mode), self.play_lives)
    }

    fn start_game(&mut self, mode: Mode) {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.game = Game::new(mode, self.seed, false);
        self.game.lives = tables::LIVES_CHOICES[self.lives_opt];
        self.play_lives = self.lives_opt;
        self.ach.start_game(self.game.lives);
        self.toasts.clear();
        self.from_world = 0;
        // (a new game always opens with the curtain, even from the same level)
        self.curtain_for = (Screen::Intro, u32::MAX);
        self.screen = Screen::Play;
        self.paused = false;
        self.audio.hush();

        self.handle_events();
    }

    fn handle_events(&mut self) {
        let evs: Vec<Event> = self.game.events.drain(..).collect();
        let mut save = false;
        for &e in &evs {
            self.ach.on_event(e, &self.game);
            save |= matches!(e, Event::LevelClear | Event::Death);
        }
        if self.screen == Screen::Play && self.game.mode == Mode::Classic {
            let w = if self.game.won { levels::WORLDS - 1 } else { self.game.world() };
            if w > self.reached {
                self.reached = w;
                if self.test.is_none() && !NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
                    worlds::save(w);
                }
            }
        }
        self.ach.check(&self.game);
        if !self.ach.fresh.is_empty() {
            for i in self.ach.fresh.drain(..) {
                self.toasts.push((i, 0.0));
            }
            self.audio.fx(Fx::Award);
            save = true;
        }
        if save && self.test.is_none() {
            save_ach(&self.ach);
        }
        for e in evs {
            use levels::Boss;
            let f = match e {
                Event::Chomp => {
                    self.audio.chomp();
                    continue;
                }
                Event::GhostEaten => {
                    self.audio.catch(self.game.combo);
                    continue;
                }
                Event::Story => {
                    self.audio.hush();
                    continue;
                }
                Event::Intro if self.game.boss_stage() => Fx::BossIn,
                // the first level of each world after the first gets a grander start
                Event::Intro if self.game.mode == Mode::Classic && self.game.level > 1 && self.game.level % levels::PER_WORLD == 1 => Fx::World,
                Event::Intro => Fx::Ready,
                Event::Power => Fx::Power,
                Event::Fruit => Fx::Belt,
                Event::Death if self.game.lives <= 1 => Fx::Over,
                Event::Death => Fx::Death,
                Event::ExtraLife => Fx::ExtraLife,
                Event::LevelClear if self.game.boss_stage() => Fx::BossWin,
                Event::LevelClear => Fx::Clear,
                Event::Victory => Fx::BossWin,
                Event::TrapEarned => Fx::TrapReady,
                Event::TrapDeployed => Fx::TrapSet,
                Event::TrapKill => Fx::TrapHit,
                Event::ShieldEarned => Fx::ShieldGot,
                Event::ShieldUp => Fx::ShieldUp,
                Event::ShieldBlock => Fx::ShieldBlock,
                Event::BossHit => Fx::BossHit,
                Event::GiftShown => Fx::Gift,
                Event::GiftTaken(levels::Gift::Magnet) => Fx::Magnet,
                Event::GiftTaken(levels::Gift::Turbo) => Fx::Turbo,
                Event::GiftTaken(levels::Gift::Freeze) => Fx::Freeze,
                Event::GiftTaken(levels::Gift::Double) => Fx::Double,
                Event::GiftOver => Fx::GiftOver,
                Event::Boost => Fx::Boost,
                Event::Slide => Fx::Slide,
                Event::Hidden => Fx::Hide,
                Event::PillOut => Fx::VentFire,
                Event::GateSoon => Fx::GateWarn,
                Event::GateShut => Fx::GateShut,
                Event::VentSoon => Fx::VentWarn,
                Event::VentFire => Fx::VentFire,
                Event::BossWarn(Boss::Sunny) => Fx::SunnyWarn,
                Event::BossWarn(Boss::Violet) => Fx::VioletWarn,
                Event::BossWarn(Boss::Frost) => Fx::FrostWarn,
                Event::BossWarn(Boss::Shadow) => Fx::ShadowWarn,
                Event::BossWarn(Boss::Blaze) => Fx::BlazeWarn,
                Event::BossTrick(Boss::Sunny) | Event::BossEscape(Boss::Sunny) => Fx::SunnyGo,
                Event::BossTrick(Boss::Violet) | Event::BossEscape(Boss::Violet) => Fx::VioletGo,
                Event::BossTrick(Boss::Frost) | Event::BossEscape(Boss::Frost) => Fx::FrostGo,
                Event::BossTrick(Boss::Shadow) | Event::BossEscape(Boss::Shadow) => Fx::ShadowGo,
                Event::BossTrick(Boss::Blaze) | Event::BossEscape(Boss::Blaze) => Fx::BlazeGo,
                Event::Frozen => Fx::Frozen,
            };
            self.audio.fx(f);
        }
        self.demo.events.clear();
    }

    /// What should be heard right now.
    fn scene(&self) -> Scene {
        let g = &self.game;
        match self.screen {
            Screen::Sounds => match self.sound_now.map(|i| jukebox::CUES[i].kind) {
                Some(jukebox::Kind::Song(s)) => Scene::song(s, 1.0),
                Some(jukebox::Kind::Eyes) => Scene { eyes: true, ..Scene::QUIET },
                _ => Scene::QUIET,
            },
            // the story ballad, then the victory song on the end card
            Screen::Ending => Scene::song(if self.ending_t < story::FINALE_CARD { Song::Story } else { Song::Ending }, 1.0),
            Screen::Scores | Screen::Entry | Screen::Awards => Scene::song(Song::Scores, 0.9),
            Screen::Intro | Screen::Title => Scene::song(Song::Title, 1.0),
            Screen::Help | Screen::Settings | Screen::Worlds => Scene::song(Song::Title, 0.7),
            Screen::Play => {
                if let Phase::Intermission(_) = g.phase {
                    return Scene::song(Song::Story, if self.paused { 0.3 } else { 1.0 });
                }
                let song = if g.mode != Mode::Classic {
                    Song::Random
                } else if g.last_stage() {
                    Song::LastBoss
                } else if g.boss_stage() {
                    Song::Boss
                } else {
                    Song::World(g.world())
                };
                // the power music keeps going through the pause after each catch and while
                // eyes fly home, so it never starts over in the middle of a run
                let away = g.ghosts.iter().any(|gh| matches!(gh.state, GState::Eyes | GState::Entering));
                let on = matches!(g.phase, Phase::Playing | Phase::EatPause);
                let power = on && !self.paused && g.fright_t > 0.0 && (away || g.ghosts.iter().any(|gh| gh.fright));
                Scene { song: Some(song), level: if !on { 0.0 } else if self.paused { 0.3 } else { 1.0 }, power, eyes: on && !self.paused && away }
            }
        }
    }

    fn update(&mut self, inp: Input, dt: f32) {
        let was_playing = self.screen == Screen::Play;
        self.update_inner(inp, dt);
        // keep this game's dot and catch counts when leaving play (quit to title, game over)
        if was_playing && self.screen != Screen::Play && self.test.is_none() {
            save_ach(&self.ach);
        }
    }

    fn update_inner(&mut self, inp: Input, dt: f32) {
        if inp.mute {
            self.audio.toggle_mute();
        }
        if let Some(t) = inp.tap {
            if self.mute_btn.contains(t) {
                self.audio.toggle_mute();
            }
        }
        let hold = self.screen == Screen::Ending && self.ending_t < story::FINALE_CARD;
        if let Some(first) = self.toasts.first_mut().filter(|_| !hold) {
            first.1 += dt;
            if first.1 >= achievements::TOAST_TIME {
                self.toasts.remove(0);
            }
        }
        match self.screen {
            Screen::Awards => {
                self.title_t += dt;
                let n = achievements::TABS.len();
                if inp.arrows[2] || inp.arrows[3] {
                    self.awards_tab = (self.awards_tab + 1) % n;
                    self.audio.fx(Fx::Move);
                }
                let tapped = inp.tap.and_then(|t| self.awards_buttons.iter().find(|(r, _)| r.contains(t)).map(|(_, i)| *i));
                if let Some(i) = tapped.filter(|&i| i >= 10) {
                    self.awards_tab = (i - 10).min(n - 1);
                    self.audio.fx(Fx::Move);
                }
                if inp.pause || inp.start || tapped == Some(1) {
                    self.audio.fx(Fx::Back);
                    self.screen = Screen::Title;
                    self.title_t = 0.0;
                }
            }
            Screen::Intro => {
                self.intro_t += dt;
                self.step_demo(dt);
                let any = inp.start || inp.pause || inp.tap.is_some() || inp.menu_up || inp.menu_down || inp.arrows.iter().any(|&a| a) || (self.test.is_none() && get_last_key_pressed().is_some());
                if (any && self.intro_t > 0.15) || self.intro_t >= menus::INTRO_LEN {
                    self.screen = Screen::Title;
                    self.title_t = 0.0;
                }
            }
            Screen::Help => {
                self.title_t += dt;
                let n = menus::HELP_TABS.len();
                if inp.arrows[2] {
                    self.help_tab = (self.help_tab + n - 1) % n;
                    self.audio.fx(Fx::Move);
                }
                if inp.arrows[3] || inp.start {
                    self.help_tab = (self.help_tab + 1) % n;
                    self.audio.fx(Fx::Move);
                }
                let tapped = inp.tap.and_then(|t| self.help_buttons.iter().find(|(r, _)| r.contains(t)).map(|(_, i)| *i));
                match tapped {
                    Some(i) if i >= 10 => {
                        self.help_tab = (i - 10).min(n - 1);
                        self.audio.fx(Fx::Move);
                    }
                    Some(1) => {
                        self.audio.fx(Fx::Back);
                        self.screen = Screen::Title;
                        self.title_t = 0.0;
                    }
                    _ => {}
                }
                if inp.pause {
                    self.audio.fx(Fx::Back);
                    self.screen = Screen::Title;
                    self.title_t = 0.0;
                }
            }
            Screen::Title => {
                self.title_t += dt;
                // the menu is a grid: up / down / left / right go to the nearest button that way
                let (dx, dy) = (
                    inp.arrows[3] as i32 - inp.arrows[2] as i32,
                    inp.menu_down as i32 - inp.menu_up as i32,
                );
                if dx != 0 || dy != 0 {
                    self.menu = self.title_move(dx, dy);
                    self.audio.fx(Fx::Move);
                }
                let mut chosen = None;
                if inp.start {
                    chosen = Some(self.menu);
                }
                if let Some(t) = inp.tap {
                    for (r, i) in &self.buttons {
                        if r.contains(t) {
                            chosen = Some(*i);
                        }
                    }
                }
                self.step_demo(dt);
                match chosen {
                    Some(2) => {
                        self.menu = 2;
                        self.audio.fx(Fx::Ok);
                        self.help_tab = 0;
                        self.screen = Screen::Help;
                    }
                    Some(3) => {
                        self.menu = 3;
                        self.audio.fx(Fx::Ok);
                        self.awards_tab = 0;
                        self.screen = Screen::Awards;
                    }
                    Some(4) => {
                        self.menu = 4;
                        self.audio.fx(Fx::Ok);
                        self.scores_hl = None;
                        self.scores_t = 0.0;
                        self.scores_tab = self.lives_opt;
                        self.screen = Screen::Scores;
                    }
                    Some(5) => {
                        self.menu = 5;
                        self.audio.fx(Fx::Ok);
                        self.set_sel = 0;
                        self.screen = Screen::Settings;
                    }
                    Some(6) => {
                        self.menu = 6;
                        if self.test.is_none() {
                            save_hi(self.hi);
                        }
                        self.audio.hush();
                        self.quit = true;
                    }
                    Some(0) if self.reached > 0 => {
                        self.menu = 0;
                        self.audio.fx(Fx::Ok);
                        self.world_sel = self.reached;
                        self.world_btns.clear();
                        self.world_t = 0.0;
                        self.screen = Screen::Worlds;
                    }
                    Some(i) => {
                        self.menu = i;
                        self.start_game(if i == 0 { Mode::Classic } else { Mode::Random });
                    }
                    None => {}
                }
            }
            Screen::Play => {
                let tapped_pause = inp.tap.map_or(false, |t| self.pause_btn.contains(t));
                if self.paused {

                    if inp.pause || tapped_pause {
                        self.paused = false;
                        self.audio.fx(Fx::Ok);
                        return;
                    }
                    if inp.menu_up {
                        self.pause_sel = (self.pause_sel + 2) % 3;
                        self.audio.fx(Fx::Move);
                    }
                    if inp.menu_down {
                        self.pause_sel = (self.pause_sel + 1) % 3;
                        self.audio.fx(Fx::Move);
                    }
                    let mut chosen = if inp.start { Some(self.pause_sel) } else { None };
                    if let Some(t) = inp.tap {
                        for (r, i) in &self.pause_buttons {
                            if r.contains(t) {
                                chosen = Some(*i);
                            }
                        }
                    }
                    match chosen {
                        Some(0) => {
                            self.paused = false;
                            self.audio.fx(Fx::Ok);
                        }
                        Some(1) => {
                            if self.test.is_none() {
                                save_hi(self.hi);
                            }
                            match self.game.mode {
                                Mode::Classic => self.start_story(self.from_world),
                                m => self.start_game(m),
                            }
                        }
                        Some(2) => {
                            if self.test.is_none() {
                                save_hi(self.hi);
                            }
                            self.paused = false;
                            self.audio.hush();
                            self.audio.fx(Fx::Back);
                            self.screen = Screen::Title;
                            self.title_t = 0.0;
                        }
                        _ => {}
                    }
                    return;
                }
                if inp.pause || tapped_pause {
                    self.paused = true;
                    self.pause_sel = 0;
                    self.audio.hush();
                    self.audio.fx(Fx::Back);
                    return;
                }
                if let Phase::Intermission(act) = self.game.phase {
                    // skip the story act with Enter / Space / a tap on the scene
                    let tapped = inp.tap.map_or(false, |t| !self.mute_btn.contains(t) && !self.pause_btn.contains(t));
                    if inp.start || tapped {
                        self.game.phase_t = story::duration(act);
                    } else {
                        let before = self.game.phase_t;
                        for &(ct, kind) in story::cues(act) {
                            if before < ct && before + dt >= ct {
                                match kind {
                                    0 => self.audio.fx(Fx::BossHit),
                                    1 => self.audio.fx(Fx::Gift),
                                    _ => self.audio.fx(Fx::Award),
                                }
                            }
                        }
                    }
                }
                if let Some(d) = inp.dir {
                    self.game.player.want = d;
                }
                let tapped_new = inp.tap.map_or(false, |t| self.new_maze_btn.contains(t));
                if (inp.new_maze || tapped_new) && self.game.new_maze() {
                    self.audio.hush();
                    self.audio.fx(Fx::Ok);
                }
                let tapped_trap = inp.tap.map_or(false, |t| self.trap_btn.contains(t));
                if (inp.deploy || tapped_trap) && self.game.phase == Phase::Playing {
                    self.game.deploy_trap();
                }
                let tapped_shield = inp.tap.map_or(false, |t| self.shield_btn.contains(t));
                if (inp.shield || tapped_shield) && self.game.phase == Phase::Playing {
                    self.game.activate_shield();
                }
                let power_was = self.game.fright_t;
                let mut left = dt;
                while left > 0.0 {
                    let step = left.min(1.0 / 120.0);
                    self.game.update(step);
                    left -= step;
                }
                // the last two seconds of a power pill are counted down
                let f = self.game.fright_t;
                if f > 0.0 && f < 2.0 && f < power_was && (f / 0.25) as i32 != (power_was / 0.25) as i32 {
                    self.audio.fx(Fx::Tick);
                }
                if hud::on() && gfx::boss_landed() {
                    self.audio.fx(Fx::BossLand);
                }
                let mi = self.board();
                if self.game.score > self.hi[mi] {
                    self.hi[mi] = self.game.score;
                }
                self.handle_events();
                if self.game.phase == Phase::GameOver && self.game.phase_t >= tables::GAME_OVER_TIME {
                    self.finish_game();
                } else if self.game.phase == Phase::Victory {
                    // the final boss is beaten: on to the finale
                    self.audio.hush();
                    self.ending_t = 0.0;
                    self.ending_sel = 0;
                    self.ending_btns.clear();
                    self.screen = Screen::Ending;
                }
            }
            Screen::Ending => {
                let before = self.ending_t;
                self.ending_t += dt;
                for &(ct, kind) in story::FINALE_CUES.iter() {
                    if before < ct && self.ending_t >= ct {
                        match kind {
                            0 => self.audio.fx(Fx::BossHit),
                            1 => self.audio.fx(Fx::Gift),
                            _ => self.audio.fx(Fx::Award),
                        }
                    }
                }
                // a moment of grace first, so a button held from the last catch can't skip it
                let tapped = inp.tap.map_or(false, |t| !self.mute_btn.contains(t));
                let choosing = self.ending_t > story::FINALE_CARD + story::CHOICE_DELAY;
                if !choosing {
                    if self.ending_t > 1.5 && self.ending_t < story::FINALE_CARD && (inp.start || inp.pause || tapped) {
                        self.ending_t = story::FINALE_CARD;
                    }
                } else {
                    // CONTINUE (keep playing from level 22 until the lives run out) or END GAME
                    // the two buttons sit side by side: left is CONTINUE, right is END GAME
                    let want = if inp.arrows[2] { Some(0) } else if inp.arrows[3] { Some(1) } else { None };
                    if let Some(k) = want.filter(|&k| k != self.ending_sel) {
                        self.ending_sel = k;
                        self.audio.fx(Fx::Move);
                    }
                    let tapped_btn = inp.tap.and_then(|t| self.ending_btns.iter().find(|(r, _)| r.contains(t)).map(|(_, k)| *k));
                    let pick = if let Some(k) = tapped_btn {
                        Some(k)
                    } else if inp.start {
                        Some(self.ending_sel)
                    } else if inp.pause {
                        Some(1)
                    } else {
                        None
                    };
                    match pick {
                        Some(0) => {
                            self.audio.hush();
                            self.audio.fx(Fx::Ok);
                            self.game.next_level();
                            self.screen = Screen::Play;
                        }
                        Some(_) => {
                            self.audio.hush();
                            self.finish_game();
                        }
                        None => {}
                    }
                }
            }
            Screen::Entry => self.update_entry(&inp),
            Screen::Sounds => self.update_sounds(&inp, dt),
            Screen::Settings => self.update_settings(&inp),
            Screen::Worlds => self.update_worlds(&inp, dt),
            Screen::Scores => {
                self.scores_t += dt;
                let tapped_back = inp.tap.map_or(false, |t| self.back_btn.contains(t));
                // left / right (or a tap on a tab) switches between the 3, 5 and 7 lives boards
                let n = scores::PER_MODE as i32;
                let step = if inp.arrows[2] { -1 } else if inp.arrows[3] { 1 } else { 0 };
                let tapped_tab = inp.tap.and_then(|t| self.scores_tabs.iter().find(|(r, _)| r.contains(t)).map(|(_, k)| *k));
                if step != 0 || tapped_tab.is_some() {
                    self.scores_tab = tapped_tab.unwrap_or(((self.scores_tab as i32 + step).rem_euclid(n)) as usize);
                    self.scores_t = 0.0;
                    self.audio.fx(Fx::Move);
                } else if inp.start || inp.pause || tapped_back {
                    self.audio.fx(Fx::Back);
                    self.screen = Screen::Title;
                    self.title_t = 0.0;
                }
            }
        }
        
        
    }

    fn step_demo(&mut self, dt: f32) {
        self.demo_t += dt;
        if self.demo_t > 45.0 {
            self.demo_t = 0.0;
            self.seed = self.seed.wrapping_add(0x9E37);
            self.demo = Game::new(Mode::Random, self.seed, true);
        }
        let mut left = dt;
        while left > 0.0 {
            let step = left.min(1.0 / 120.0);
            self.demo.update(step);
            left -= step;
        }
        self.demo.events.clear();
    }

    fn draw(&mut self) {
        clear_background(BLACK);
        if let Some(e) = gfx::engine() {
            e.begin_frame();
        }
        let mut v = View::fit();
        match gfx::engine() {
            None => render::background(get_time() as f32),
            // the menus sit in front of the title's stage, out of focus
            Some(e) if self.screen != Screen::Play && self.screen != Screen::Ending => {
                let front = matches!(self.screen, Screen::Title | Screen::Intro);
                let sweep = if self.screen == Screen::Intro { 1.0 - gfx::world::ease(self.intro_t / menus::INTRO_LEN) } else { 0.0 };
                gfx::show::title(e, self.title_t + self.intro_t, if front { 0.0 } else { 1.0 }, front, sweep);
                if front && gfx::show::title_wide() {
                    // the menu stands on the left, under the name, Nubby on the right
                    v.ox = screen_width() * 0.035;
                } else if self.screen == Screen::Title {
                    // tall screens: the name on top, Nubby, then the menu within thumb reach
                    v.oy = gfx::show::tall_menu(v.ts);
                }
            }
            _ => {}
        }
        // menus settle into place as they open
        let settle = if hud::on() && !matches!(self.screen, Screen::Play | Screen::Ending | Screen::Intro) { self.curtain.powi(2) * 0.09 } else { 0.0 };
        if settle > 0.0 {
            let c = vec3(screen_width() / 2.0, screen_height() / 2.0, 0.0);
            let m = Mat4::from_translation(c) * Mat4::from_scale(vec3(1.0 - settle, 1.0 - settle, 1.0)) * Mat4::from_translation(-c);
            unsafe { get_internal_gl() }.quad_gl.push_model_matrix(m);
        }
        match self.screen {
            Screen::Intro => menus::draw_intro(&v, self.intro_t),
            Screen::Help => {
                let t = self.title_t;
                self.help_buttons = menus::draw_help(&v, self.help_tab, t, self.pad.brand());
            }
            Screen::Awards => {
                self.awards_buttons = achievements::draw_screen(&v, &self.ach, self.awards_tab, self.title_t);
            }
            Screen::Title => {
                if !hud::on() {
                    render::draw_game(&v, &self.demo, 0, false);
                }
                self.draw_title(&v);
            }
            Screen::Entry => self.draw_entry(&v),
            Screen::Scores => self.draw_scores(&v),
            Screen::Sounds => self.draw_sounds(&v),
            Screen::Settings => self.draw_settings(&v),
            Screen::Worlds => self.world_btns = worlds::draw(&v, self.reached, self.world_sel, self.world_t),
            Screen::Ending => {
                let (m, opt) = scores::split(self.board());
                let label = format!("{} MODE - {} LIVES", if m == 0 { "STORY" } else { "RANDOM" }, tables::LIVES_CHOICES[opt]);
                story::finale(&v, self.ending_t, self.game.score, &label);
                if self.ending_t >= story::FINALE_CARD {
                    if let Some(&(i, t)) = self.toasts.first() {
                        achievements::draw_toast(&v, i, t);
                    }
                }
                self.ending_btns.clear();
                if self.ending_t > story::FINALE_CARD + story::CHOICE_DELAY {
                    let px = v.ts / 7.5;
                    for (k, (label, edge)) in [("CONTINUE", Color::new(0.45, 1.0, 0.82, 1.0)), ("END GAME", Color::new(1.0, 0.82, 0.22, 1.0))].iter().enumerate() {
                        let tl = v.row(2.5 + k as f32 * 12.0, 31.0);
                        let r = Rect::new(tl.x, tl.y, v.ts * 11.0, v.ts * 2.4);
                        self.panel_button(r, label, *edge, self.ending_sel == k, px);
                        self.ending_btns.push((r, k));
                    }
                }
            }
            Screen::Play => {
                let mi = self.board();
                if let Phase::Intermission(act) = self.game.phase {
                    story::draw(&v, act, self.game.phase_t);
                } else {
                    render::draw_game(&v, &self.game, self.hi[mi], true);
                }
                if let Some(&(i, t)) = self.toasts.first() {
                    achievements::draw_toast(&v, i, t);
                }
                self.hud_drawn = true;
                if self.paused {
                    self.draw_pause_menu(&v);
                }
            }
        }
        // the in-play button group: 4 buttons, 5 with Random mode's new-maze button
        let bar_n = if self.game.mode == Mode::Random { 5 } else { 4 };
        let (p, m) = render::draw_buttons(&v, self.screen != Screen::Play, self.paused, self.audio.muted || !self.audio.enabled, bar_n);
        self.pause_btn = p;
        self.mute_btn = m;
        self.trap_btn = if self.screen == Screen::Play && !matches!(self.game.phase, Phase::Intermission(_)) {
            render::draw_trap_button(&v, self.game.traps_held, get_time() as f32, bar_n)
        } else {
            Rect::new(-10.0, -10.0, 0.0, 0.0)
        };
        self.shield_btn = if self.screen == Screen::Play && !matches!(self.game.phase, Phase::Intermission(_)) {
            render::draw_shield_button(&v, self.game.shields_held, self.game.shield_t, get_time() as f32, bar_n)
        } else {
            Rect::new(-10.0, -10.0, 0.0, 0.0)
        };
        self.new_maze_btn = if self.screen == Screen::Play && self.game.mode == Mode::Random && !matches!(self.game.phase, Phase::Intermission(_)) {
            let ready = matches!(self.game.phase, Phase::Ready | Phase::Playing) && !self.paused;
            render::draw_new_maze_button(&v, ready, get_time() as f32)
        } else {
            Rect::new(-10.0, -10.0, 0.0, 0.0)
        };
        if settle > 0.0 {
            unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
        }
        if hud::on() {
            self.draw_curtain();
        }
    }

    /// Put on the graphics this box can run (see pace.rs).
    fn set_graphics(&self) {
        match self.pace.step {
            2 => gfx::set_classic(true),
            n => {
                gfx::start(if n == 0 { gfx::auto_quality() } else { gfx::Quality::Lite });
            }
        }
    }

    /// The join between one screen (or level) and the next: dark for a moment, then a band
    /// of light sweeps across and opens it up.
    fn draw_curtain(&mut self) {
        let g = &self.game;
        let part = match (self.screen, g.phase) {
            (Screen::Play, Phase::Intermission(a)) => 1000 + a as u32,
            (Screen::Play, _) => g.level,
            _ => 0,
        };
        let whole = matches!(self.screen, Screen::Play | Screen::Ending) || matches!(self.curtain_for.0, Screen::Play | Screen::Ending);
        if self.curtain_for != (self.screen, part) {
            self.curtain_for = (self.screen, part);
            self.curtain = 1.0;
            if self.restyle == Restyle::Waiting {
                self.restyle = Restyle::Now;
            }
        }
        self.curtain = (self.curtain - get_frame_time().min(0.05) / if whole { 0.55 } else { 0.24 }).max(0.0);
        // a level or a story scene closes just before it's over
        let shut = match g.phase {
            _ if self.screen != Screen::Play || self.paused => 0.0,
            Phase::LevelDone => 1.0 - (tables::LEVEL_DONE_TIME - g.phase_t) / 0.32,
            Phase::Intermission(a) => 1.0 - (story::duration(a) - g.phase_t) / 0.4,
            _ => 0.0,
        }
        .clamp(0.0, 1.0);
        let (w, h) = (screen_width(), screen_height());
        if shut > 0.0 {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.004, 0.004, 0.016, shut * shut * (3.0 - 2.0 * shut)));
        }
        let k = self.curtain;
        if k <= 0.0 {
            return;
        }
        if !whole {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.004, 0.004, 0.02, 0.55 * k * k));
            return;
        }
        // slanted, moving left to right; everything ahead of it is still dark
        let lean = h * 0.35;
        let o = 1.0 - k;
        let x = -lean + (w + lean * 2.0) * (o * o * (3.0 - 2.0 * o));
        let dark = Color::new(0.004, 0.004, 0.016, 1.0);
        let slab = |a: f32, b: f32, ca: Color, cb: Color| {
            let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
            draw_mesh(&Mesh { vertices: vec![v(a + lean, 0.0, ca), v(b + lean, 0.0, cb), v(b - lean, h, cb), v(a - lean, h, ca)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        };
        let soft = w * 0.16;
        slab(x, x + soft, Color::new(0.004, 0.004, 0.016, 0.0), dark);
        slab(x + soft, w + lean * 3.0 + soft, dark, dark);
        // the light runs along the edge
        let c = [Color::new(0.25, 0.85, 1.0, 0.0), Color::new(0.55, 0.93, 1.0, 0.55 * k.min(0.5) * 2.0)];
        slab(x - soft * 0.55, x + soft * 0.10, c[0], c[1]);
        slab(x + soft * 0.10, x + soft * 0.35, c[1], c[0]);
    }

    fn draw_pause_menu(&mut self, v: &View) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.05, 0.72));
        let ts = v.ts;
        let px = ts / 7.5;
        let t = get_time() as f32;
        // panel
        let p = v.row(4.0, 9.0);
        let panel = Rect::new(p.x, p.y, ts * 20.0, ts * 18.5);
        draw_rectangle(panel.x, panel.y, panel.w, panel.h, Color::new(0.04, 0.04, 0.12, 0.92));
        draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, ts * 0.08, Color::new(0.4, 0.9, 1.0, 0.5));
        let c = v.row(14.0, 10.6);
        font::centered("PAUSED", c.x, c.y, px * 2.2, Color::new(1.0, 0.85, 0.3, 1.0), 1.2);
        self.pause_buttons.clear();
        let items = [
            ("RESUME", Color::new(0.3, 1.0, 0.75, 1.0)),
            ("NEW GAME", Color::new(0.4, 0.8, 1.0, 1.0)),
            ("QUIT TO TITLE", Color::new(1.0, 0.45, 0.55, 1.0)),
        ];
        let pulse = 0.5 + 0.5 * (t * 4.0).sin();
        for (i, (label, edge)) in items.iter().enumerate() {
            let top = v.row(6.0, 14.4 + i as f32 * 3.9);
            let r = Rect::new(top.x, top.y, ts * 16.0, ts * 3.0);
            let sel = self.pause_sel == i;
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(edge.r * 0.15, edge.g * 0.15, edge.b * 0.2, if sel { 0.9 } else { 0.6 }));
            if sel {
                for k in 0..3 {
                    let g = k as f32 * ts * 0.12;
                    draw_rectangle_lines(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, ts * 0.1, Color::new(edge.r, edge.g, edge.b, (0.5 - k as f32 * 0.15) * (0.6 + 0.4 * pulse)));
                }
                render::draw_hero(vec2(r.x + ts * 1.4, r.y + r.h / 2.0), ts * 0.62, Dir::Right, (t * 8.0).sin() * 0.5 + 0.5, 1.0, 0.0);
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(edge.r, edge.g, edge.b, if sel { 1.0 } else { 0.45 }));
            font::centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 - px * 1.3 * 3.5, px * 1.3, if sel { WHITE } else { Color::new(0.8, 0.8, 0.9, 1.0) }, if sel { 1.0 } else { 0.0 });
            self.pause_buttons.push((r, i));
        }
        let c = v.row(14.0, 25.8);
        font::centered("UP/DOWN + ENTER, OR TAP", c.x, c.y, px * 0.8, Color::new(0.7, 0.75, 0.9, 0.85), 0.0);
    }

    fn update_entry(&mut self, inp: &Input) {
        let mut tapped = None;
        if let Some(t) = inp.tap {
            for (r, id) in &self.entry_buttons {
                if r.contains(t) {
                    tapped = Some(*id);
                }
            }
        }
        let Some(e) = self.entry.as_mut() else {
            self.screen = Screen::Title;
            return;
        };
        let step = |b: u8, d: i32| -> u8 { ((b.saturating_sub(b'A') as i32 + d).rem_euclid(26) as u8) + b'A' };
        let mut changed = false;
        let mut done = inp.start;
        if let Some(c) = inp.letter {
            e.letters[e.cursor] = c as u8;
            if e.cursor < 2 {
                e.cursor += 1;
            }
            changed = true;
        }
        if inp.arrows[0] {
            e.letters[e.cursor] = step(e.letters[e.cursor], 1);
            changed = true;
        }
        if inp.arrows[1] {
            e.letters[e.cursor] = step(e.letters[e.cursor], -1);
            changed = true;
        }
        if (inp.arrows[2] || inp.backspace) && e.cursor > 0 {
            e.cursor -= 1;
            changed = true;
        }
        if inp.arrows[3] && e.cursor < 2 {
            e.cursor += 1;
            changed = true;
        }
        match tapped {
            Some(i @ 0..=2) => {
                e.cursor = i;
                e.letters[i] = step(e.letters[i], 1);
                changed = true;
            }
            Some(i @ 10..=12) => {
                e.cursor = i - 10;
                e.letters[i - 10] = step(e.letters[i - 10], -1);
                changed = true;
            }
            Some(i @ 20..=22) => {
                e.cursor = i - 20;
                changed = true;
            }
            Some(30) => done = true,
            _ => {}
        }
        if changed && !done {
            self.audio.fx(Fx::Move);
        }
        if done {
            let e = self.entry.take().unwrap();
            let rank = self.boards.insert(e.mode, scores::Entry { name: e.name(), score: e.score, level: e.level });
            self.boards.save();
            self.hi[e.mode] = self.hi[e.mode].max(e.score);
            self.scores_hl = rank.map(|r| (e.mode, r));
            self.scores_tab = scores::split(e.mode).1;
            self.scores_t = 0.0;
            self.audio.fx(Fx::HighScore);
            self.screen = Screen::Scores;
        }
    }

    fn panel_button(&self, r: Rect, label: &str, edge: Color, sel: bool, px: f32) {
        let ts = px * 7.5;
        let pulse = 0.5 + 0.5 * (get_time() as f32 * 4.0).sin();
        ui::glass(r, ts, edge, if sel { 0.75 + 0.25 * pulse } else { 0.0 });
        let p = (px * 1.2).min(r.w * 0.88 / font::text_w(label, 1.0).max(0.1));
        font::centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 - p * 3.5, p, WHITE, if sel { 1.0 } else { 0.3 });
    }

    fn draw_entry(&mut self, v: &View) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.01, 0.01, 0.04, 0.6));
        let ts = v.ts;
        let px = ts / 7.5;
        let t = get_time() as f32;
        self.entry_buttons.clear();
        let Some(e) = &self.entry else { return };
        let gold = Color::new(1.0, 0.82, 0.22, 1.0);
        let c = v.row(14.0, 2.5);
        font::centered("NEW HIGH SCORE!", c.x, c.y, px * 2.2, gold, 1.4);
        let (m, opt) = scores::split(e.mode);
        let mode = if m == 0 { "STORY" } else { "RANDOM MAZE" };
        let rank = self.boards.rank_of(e.mode, e.score) + 1;
        let c = v.row(14.0, 6.6);
        font::centered(&format!("{} - {} LIVES - RANK {}", mode, tables::LIVES_CHOICES[opt], rank), c.x, c.y, px, Color::new(0.5, 0.9, 1.0, 1.0), 0.6);
        let c = v.row(14.0, 8.6);
        font::centered(&format!("{}", e.score), c.x, c.y, px * 2.4, WHITE, 1.0);
        let c = v.row(14.0, 12.4);
        font::centered("ENTER YOUR INITIALS", c.x, c.y, px, Color::new(0.8, 0.82, 0.95, 0.95), 0.2);
        let mint = Color::new(0.45, 1.0, 0.82, 1.0);
        for i in 0..3 {
            let cx = 14.0 + (i as f32 - 1.0) * 5.2;
            let sel = e.cursor == i;
            let col = if sel { mint } else { Color::new(0.55, 0.6, 0.8, 1.0) };
            // up arrow
            let up = v.row(cx - 2.0, 14.2);
            let ur = Rect::new(up.x, up.y, ts * 4.0, ts * 2.2);
            let a = vec2(ur.x + ur.w / 2.0, ur.y + ts * 0.45);
            draw_triangle(a, a + vec2(-ts * 0.9, ts * 1.2), a + vec2(ts * 0.9, ts * 1.2), Color::new(col.r, col.g, col.b, if sel { 0.95 } else { 0.5 }));
            self.entry_buttons.push((ur, i));
            // letter box
            let bx = v.row(cx - 2.0, 16.8);
            let br = Rect::new(bx.x, bx.y, ts * 4.0, ts * 4.6);
            draw_rectangle(br.x, br.y, br.w, br.h, Color::new(0.05, 0.08, 0.16, 0.9));
            if sel {
                let pulse = 0.5 + 0.5 * (t * 5.0).sin();
                for q in 0..3 {
                    let g = q as f32 * ts * 0.12;
                    draw_rectangle_lines(br.x - g, br.y - g, br.w + 2.0 * g, br.h + 2.0 * g, ts * 0.1, Color::new(mint.r, mint.g, mint.b, (0.5 - q as f32 * 0.15) * (0.6 + 0.4 * pulse)));
                }
            }
            draw_rectangle_lines(br.x, br.y, br.w, br.h, ts * 0.08, Color::new(col.r, col.g, col.b, if sel { 1.0 } else { 0.5 }));
            let ch = (e.letters[i] as char).to_string();
            font::centered(&ch, br.x + br.w / 2.0, br.y + br.h / 2.0 - px * 3.0 * 3.5, px * 3.0, if sel { WHITE } else { Color::new(0.85, 0.87, 0.95, 1.0) }, if sel { 1.2 } else { 0.3 });
            self.entry_buttons.push((br, 20 + i));
            // down arrow
            let dn = v.row(cx - 2.0, 21.7);
            let dr = Rect::new(dn.x, dn.y, ts * 4.0, ts * 2.2);
            let b = vec2(dr.x + dr.w / 2.0, dr.y + ts * 1.75);
            draw_triangle(b, b + vec2(-ts * 0.9, -ts * 1.2), b + vec2(ts * 0.9, -ts * 1.2), Color::new(col.r, col.g, col.b, if sel { 0.95 } else { 0.5 }));
            self.entry_buttons.push((dr, 10 + i));
        }
        let d = v.row(9.0, 25.2);
        let dr = Rect::new(d.x, d.y, ts * 10.0, ts * 2.8);
        self.panel_button(dr, "SAVE", gold, true, px);
        self.entry_buttons.push((dr, 30));
        let c = v.row(14.0, 29.4);
        font::centered("TYPE LETTERS OR USE THE ARROWS", c.x, c.y, px * 0.8, Color::new(0.7, 0.75, 0.9, 0.85), 0.0);
        let c = v.row(14.0, 30.8);
        font::centered("TAP THE ARROWS ON A TOUCH SCREEN", c.x, c.y, px * 0.8, Color::new(0.7, 0.75, 0.9, 0.85), 0.0);
        let c = v.row(14.0, 32.2);
        font::centered("ENTER TO SAVE", c.x, c.y, px * 0.8, Color::new(0.7, 0.75, 0.9, 0.85), 0.0);
        let hp = v.row(14.0, 34.6);
        render::draw_hero(vec2(hp.x + (t * 1.3).sin() * ts * 6.0, hp.y), ts * 0.7, if (t * 1.3).cos() > 0.0 { Dir::Right } else { Dir::Left }, (t * 9.0).sin() * 0.5 + 0.5, 1.0, 0.0);
    }

    fn save_settings(&self) {
        if NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        if let Some(p) = hiscore_path().map(|p| p.with_file_name("settings.txt")) {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let look = match self.look_picked {
                Some(c) => format!("look={}\n", if c { "classic" } else { "new" }),
                None => String::new(),
            };
            // (only once it's decided; a PC with a good chip is never asked)
            let newlook = if self.gpu.is_empty() || !(self.pace.step == 2 || cfg!(target_os = "android") && self.pace.settled()) { String::new() } else { format!("newlook={} {}\n", if self.pace.step == 2 { "no" } else { "yes" }, self.gpu) };
            let _ = std::fs::write(p, format!("show_fps={}\nmusic={}\neffects={}\npace={}\n{newlook}{look}", self.show_fps as u8, self.audio.music, self.audio.effects, self.pace.step));
        }
    }

    /// Step the starting-lives choice (3, 5 or 7) by `step`.
    fn step_lives(&mut self, step: i32) {
        let n = tables::LIVES_CHOICES.len() as i32;
        self.lives_opt = (self.lives_opt as i32 + step).rem_euclid(n) as usize;
        self.audio.fx(Fx::Move);
    }

    fn update_worlds(&mut self, inp: &Input, dt: f32) {
        self.world_t += dt;
        let step = (inp.arrows[3] as i32 - inp.arrows[2] as i32, inp.menu_up as i32 - inp.menu_down as i32);
        if step != (0, 0) {
            let rects: Vec<Rect> = self.world_btns.iter().map(|b| b.0).collect();
            if let Some(at) = self.world_btns.iter().position(|b| b.1 == self.world_sel) {
                if let Some(k) = nav::pick(&rects, at, step) {
                    self.world_sel = self.world_btns[k].1;
                    self.audio.fx(Fx::Move);
                }
            }
        }
        let tapped = inp.tap.and_then(|t| self.world_btns.iter().find(|(r, _)| r.contains(t)).map(|b| b.1));
        if let Some(i) = tapped {
            self.world_sel = i;
        }
        if inp.pause || ((inp.start || tapped.is_some()) && self.world_sel == worlds::BACK) {
            self.audio.fx(Fx::Back);
            self.screen = Screen::Title;
            self.title_t = 0.0;
        } else if inp.start || tapped.is_some() {
            if self.world_sel <= self.reached {
                self.start_story(self.world_sel);
            } else {
                self.audio.fx(Fx::Deny);
            }
        }
    }

    /// Start Story Mode at the first level of a world.
    fn start_story(&mut self, world: usize) {
        self.start_game(Mode::Classic);
        self.from_world = world;
        if world > 0 {
            self.game.start_at(worlds::first_level(world));
            self.game.first_ready = true;
            self.audio.hush();
            self.handle_events();
        }
    }

    fn update_settings(&mut self, inp: &Input) {
        if self.upd_open {
            self.update_card_input(inp);
            return;
        }
        // the highlight moves to the button that lies that way on screen (FPS and
        // UPDATES share a row); the three lives chips count as one row, where
        // left / right pick 3, 5 or 7 instead
        let step = (
            if self.set_sel == 0 { 0 } else { inp.arrows[3] as i32 - inp.arrows[2] as i32 },
            inp.menu_up as i32 - inp.menu_down as i32,
        );
        if step != (0, 0) {
            let mut ids = Vec::new();
            let mut rects: Vec<Rect> = Vec::new();
            let mut lives: Option<Rect> = None;
            for &(r, id) in &self.settings_buttons {
                if id >= 10 && id < 30 {
                    lives = Some(lives.map_or(r, |l| l.combine_with(r)));
                } else if id < 10 {
                    ids.push(id);
                    rects.push(r);
                }
            }
            if let Some(l) = lives {
                ids.push(0);
                rects.push(l);
            }
            if let Some(at) = ids.iter().position(|&i| i == self.set_sel) {
                if let Some(k) = nav::pick(&rects, at, step) {
                    self.set_sel = ids[k];
                    self.audio.fx(Fx::Move);
                }
            }
        }
        if self.set_sel == 0 && inp.arrows[2] {
            self.step_lives(-1);
        }
        if self.set_sel == 0 && inp.arrows[3] {
            self.step_lives(1);
        }
        let mut act = if inp.start { Some(self.set_sel) } else { None };
        if inp.pause {
            act = Some(3);
        }
        let tapped = inp.tap.and_then(|t| self.settings_buttons.iter().find(|(r, _)| r.contains(t)).map(|(_, i)| *i));
        if let Some(i) = tapped {
            act = Some(i);
        }
        match act {
            // tap a lives chip (10 + choice), or Enter on the lives row to step through them
            Some(i) if i >= 10 => {
                self.set_sel = 0;
                self.lives_opt = (i - 10).min(tables::LIVES_CHOICES.len() - 1);
                self.audio.fx(Fx::Move);
            }
            Some(0) => self.step_lives(1),
            Some(1) => {
                self.set_sel = 1;
                self.audio.toggle_mute();
                self.audio.fx(Fx::Ok);
            }
            Some(2) => {
                self.set_sel = 2;
                self.open_sounds();
            }
            // 100, 75, 50, 25%, off, and round again
            Some(i @ (7 | 8)) => {
                self.set_sel = i;
                let v = if i == 7 { &mut self.audio.music } else { &mut self.audio.effects };
                *v = (*v + 4) % 5;
                self.audio.muted = false;
                self.audio.fx(Fx::Ok);
                self.save_settings();
            }
            Some(3) => {
                self.audio.hush();
                self.audio.fx(Fx::Back);
                self.screen = Screen::Title;
                self.title_t = 0.0;
            }
            Some(4) => {
                self.set_sel = 4;
                self.show_fps = !self.show_fps;
                self.save_settings();
                self.audio.fx(Fx::Ok);
            }
            Some(6) => {
                self.set_sel = 6;
                gfx::set_classic(hud::on());
                self.look_picked = Some(!hud::on());
                self.save_settings();
                self.audio.fx(Fx::Ok);
            }
            Some(5) => {
                self.set_sel = 5;
                self.upd_open = true;
                self.upd_sel = usize::MAX;
                self.audio.fx(Fx::Ok);
                // opening the card checks straight away (unless something is already running)
                if !self.updater.busy() {
                    self.updater.check();
                }
            }
            _ => {}
        }
    }

    /// The update card's buttons for the phase it's in: (id, label, the main choice).
    fn update_buttons(&self) -> Vec<(usize, &'static str, bool)> {
        use update::Phase;
        match self.updater.phase() {
            Phase::Idle | Phase::Checking | Phase::Latest => vec![(30, "CLOSE", true)],
            Phase::Found { size, .. } => {
                if self.updater.kind.can_install() && size.is_some() {
                    vec![(30, "LATER", false), (31, "UPDATE NOW", true)]
                } else {
                    vec![(30, "LATER", false), (32, "DOWNLOAD PAGE", true)]
                }
            }
            Phase::Downloading { .. } => vec![(33, "CANCEL", true)],
            Phase::Installing { .. } | Phase::Restarting => vec![],
            Phase::Failed { .. } => {
                if cfg!(target_os = "android") {
                    vec![(30, "CLOSE", false), (34, "TRY AGAIN", true)]
                } else {
                    vec![(30, "CLOSE", false), (32, "WEB PAGE", false), (34, "TRY AGAIN", true)]
                }
            }
        }
    }

    fn update_card_input(&mut self, inp: &Input) {
        let btns = self.update_buttons();
        if btns.is_empty() {
            return;
        }
        // the highlight starts on the main choice each time the buttons change
        if self.upd_sel >= btns.len() || self.upd_btns != btns.len() {
            self.upd_sel = btns.iter().position(|b| b.2).unwrap_or(0);
            self.upd_btns = btns.len();
        }
        // the buttons sit in one row along the foot: left / right move, stopping at the ends
        if inp.arrows[2] && self.upd_sel > 0 {
            self.upd_sel -= 1;
            self.audio.fx(Fx::Move);
        } else if inp.arrows[3] && self.upd_sel + 1 < btns.len() {
            self.upd_sel += 1;
            self.audio.fx(Fx::Move);
        }
        let mut act = if inp.start { Some(btns[self.upd_sel].0) } else { None };
        if inp.pause {
            act = Some(if btns.iter().any(|b| b.0 == 33) { 33 } else { 30 });
        }
        if let Some(t) = inp.tap {
            if let Some((_, i)) = self.settings_buttons.iter().find(|(r, i)| *i >= 30 && r.contains(t)) {
                act = Some(*i);
            }
        }
        match act {
            Some(30) => {
                self.updater.cancel();
                self.updater.dismiss();
                self.upd_open = false;
                self.audio.fx(Fx::Back);
            }
            Some(31) => self.updater.install(),
            Some(32) => update::open_page(&update::release_page()),
            Some(33) => self.updater.cancel(),
            Some(34) => self.updater.check(),
            _ => {}
        }
    }

    fn draw_update_card(&mut self, v: &View) {
        use update::Phase;
        let ts = v.ts;
        let px = ts / 7.5;
        let gold = Color::new(1.0, 0.82, 0.22, 1.0);
        let mint = Color::new(0.45, 1.0, 0.82, 1.0);
        let dim = Color::new(0.75, 0.8, 1.0, 0.9);
        let edge = Color::new(0.55, 0.7, 1.0, 1.0);
        let tl = v.row(1.5, 5.5);
        let card = Rect::new(tl.x, tl.y, ts * 25.0, ts * 19.0);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.02, 0.55));
        draw_rectangle(card.x, card.y, card.w, card.h, Color::new(0.03, 0.03, 0.09, 0.97));
        for q in 0..3 {
            let g = q as f32 * ts * 0.12;
            draw_rectangle_lines(card.x - g, card.y - g, card.w + 2.0 * g, card.h + 2.0 * g, ts * 0.1, Color::new(edge.r, edge.g, edge.b, 0.55 - q as f32 * 0.17));
        }
        let cx = card.x + card.w / 2.0;
        let line = |row: f32| card.y + row * ts;
        font::centered("UPDATES", cx, line(1.0), px * 1.8, gold, 1.2);
        font::centered(&format!("YOU HAVE VERSION {}", update::CURRENT), cx, line(3.3), px * 0.9, WHITE, 0.0);
        let wrap = |t: &str, size: f32| -> Vec<String> {
            let mut out: Vec<String> = vec![];
            let mut cur = String::new();
            for w in t.split_whitespace() {
                let next = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
                if font::text_w(&next, size) > card.w - ts * 2.0 && !cur.is_empty() {
                    out.push(std::mem::replace(&mut cur, w.to_string()));
                } else {
                    cur = next;
                }
            }
            if !cur.is_empty() {
                out.push(cur);
            }
            out
        };
        let mut y = line(5.0);
        for l in wrap(&self.updater.kind.how().to_uppercase(), px * 0.62) {
            font::centered(&l, cx, y, px * 0.62, dim, 0.0);
            y += ts * 0.8;
        }
        let blink = (get_time() * 4.0).sin() > -0.2;
        let mb = |b: u64| format!("{:.1} MB", b as f64 / 1_048_576.0);
        let body = line(8.0);
        match self.updater.phase() {
            Phase::Idle | Phase::Checking => {
                if blink {
                    font::centered("CHECKING FOR UPDATES...", cx, body + ts * 1.5, px * 1.1, gold, 0.8);
                }
            }
            Phase::Latest => font::centered("YOU HAVE THE NEWEST VERSION", cx, body + ts * 1.5, px * 1.0, mint, 0.8),
            Phase::Found { version, notes, size } => {
                font::centered(&format!("VERSION {version} IS READY"), cx, body, px * 1.3, mint, 1.0);
                let mut ny = body + ts * 1.9;
                for n in notes.iter().take(4) {
                    for l in wrap(&n.to_uppercase(), px * 0.7).into_iter().take(1) {
                        font::centered(&format!("+ {l}"), cx, ny, px * 0.7, WHITE, 0.0);
                    }
                    ny += ts * 1.05;
                }
                if let Some(sz) = size.filter(|_| self.updater.kind.can_install()) {
                    font::centered(&format!("DOWNLOAD {}", mb(sz)), cx, line(14.0), px * 0.65, dim, 0.0);
                }
            }
            Phase::Downloading { version, got, total } => {
                font::centered(&format!("DOWNLOADING {version}"), cx, body, px * 1.1, gold, 0.8);
                let f = if total > 0 { got as f32 / total as f32 } else { 0.0 };
                let bar = Rect::new(card.x + ts * 2.0, body + ts * 2.2, card.w - ts * 4.0, ts * 1.2);
                draw_rectangle(bar.x, bar.y, bar.w, bar.h, Color::new(0.1, 0.1, 0.2, 1.0));
                draw_rectangle(bar.x, bar.y, bar.w * f, bar.h, mint);
                draw_rectangle_lines(bar.x, bar.y, bar.w, bar.h, ts * 0.08, edge);
                let t = if total > 0 { format!("{:.0}%  {} OF {}", f * 100.0, mb(got), mb(total)) } else { mb(got) };
                font::centered(&t, cx, bar.y + ts * 2.2, px * 0.8, WHITE, 0.0);
            }
            Phase::Installing { version, note } => {
                font::centered(&format!("INSTALLING {version}"), cx, body, px * 1.1, gold, 0.8);
                if blink {
                    font::centered(&note.to_uppercase().replace('…', "..."), cx, body + ts * 2.2, px * 0.8, WHITE, 0.0);
                }
            }
            Phase::Restarting => font::centered("RESTARTING...", cx, body + ts * 1.5, px * 1.3, mint, 1.0),
            Phase::Failed { msg } => {
                font::centered("UPDATE FAILED", cx, body, px * 1.3, Color::new(1.0, 0.45, 0.45, 1.0), 1.0);
                let mut ny = body + ts * 2.0;
                for l in wrap(&msg.to_uppercase(), px * 0.72) {
                    font::centered(&l, cx, ny, px * 0.72, WHITE, 0.0);
                    ny += ts * 0.95;
                }
            }
        }
        // the buttons along the foot
        let btns = self.update_buttons();
        if self.upd_sel >= btns.len() || self.upd_btns != btns.len() {
            self.upd_sel = btns.iter().position(|b| b.2).unwrap_or(0);
            self.upd_btns = btns.len();
        }
        let n = btns.len() as f32;
        let gap = ts * 0.6;
        let bw = ((card.w - ts * 2.0 - (n - 1.0) * gap) / n.max(1.0)).min(ts * 10.0);
        let mut x = cx - (n * bw + (n - 1.0) * gap) / 2.0;
        let by = card.y + card.h - ts * 3.4;
        for (k, (id, label, main)) in btns.iter().enumerate() {
            let r = Rect::new(x, by, bw, ts * 2.4);
            // (labels shrink to fit their button)
            let fit = (r.w * 0.82 / font::text_w(label, px * 1.2).max(1.0)).min(1.0);
            self.panel_button(r, label, if *main { mint } else { dim }, k == self.upd_sel, px * fit);
            self.settings_buttons.push((r, *id));
            x += bw + gap;
        }
    }

    fn draw_settings(&mut self, v: &View) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.01, 0.01, 0.04, 0.6));
        let ts = v.ts;
        let px = ts / 7.5;
        let t = get_time() as f32;
        let pulse = 0.5 + 0.5 * (t * 4.0).sin();
        let gold = Color::new(1.0, 0.82, 0.22, 1.0);
        let mint = Color::new(0.45, 1.0, 0.82, 1.0);
        self.settings_buttons.clear();
        let c = v.row(14.0, 1.0);
        font::centered("SETTINGS", c.x, c.y, px * 2.2, gold, 1.4);

        let dim = Color::new(0.75, 0.8, 1.0, 0.9);
        // starting lives: three chips, the chosen one lit
        let c = v.row(14.0, 4.4);
        font::centered("STARTING LIVES", c.x, c.y, px * 1.05, if self.set_sel == 0 { WHITE } else { dim }, 0.6);
        let coral = Color::new(1.0, 0.5, 0.45, 1.0);
        for (k, n) in tables::LIVES_CHOICES.iter().enumerate() {
            let top = v.row(3.0 + k as f32 * 7.6, 6.2);
            let r = Rect::new(top.x, top.y, ts * 6.8, ts * 3.6);
            let chosen = self.lives_opt == k;
            let focus = chosen && self.set_sel == 0;
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(coral.r * 0.14, coral.g * 0.1, coral.b * 0.14, if chosen { 0.92 } else { 0.5 }));
            if chosen {
                for q in 0..3 {
                    let g = q as f32 * ts * 0.12;
                    let a = (0.5 - q as f32 * 0.15) * if focus { 0.6 + 0.4 * pulse } else { 0.55 };
                    draw_rectangle_lines(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, ts * 0.1, Color::new(coral.r, coral.g, coral.b, a));
                }
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(coral.r, coral.g, coral.b, if chosen { 1.0 } else { 0.4 }));
            let label = n.to_string();
            font::centered(&label, r.x + r.w / 2.0, r.y + ts * 0.75, px * 1.5, if chosen { WHITE } else { Color::new(0.8, 0.82, 0.92, 1.0) }, if chosen { 1.0 } else { 0.0 });
            // a row of little Nubbys, one per life
            let hr = ts * 0.26;
            let gap = (r.w - ts * 0.8) / *n as f32;
            for j in 0..*n {
                let hx = r.x + ts * 0.4 + gap * (j as f32 + 0.5);
                render::draw_hero(vec2(hx, r.y + ts * 2.75), hr.min(gap * 0.42), Dir::Right, 0.6, 1.0, 0.0);
            }
            self.settings_buttons.push((r, 10 + k));
        }
        let c = v.row(14.0, 10.5);
        font::centered("3 IS THE DEFAULT EVERY TIME THE GAME OPENS", c.x, c.y, px * 0.62, Color::new(0.7, 0.75, 0.9, 0.8), 0.0);

        // how loud the band and the effects are, sound on/off, sound test, back
        let snd = if self.audio.muted { "SOUND: OFF" } else { "SOUND: ON" };
        let fps = if self.show_fps { "FPS: ON" } else { "FPS: OFF" };
        let upd = match &self.updater.newer {
            Some(_) => "UPDATE READY",
            None => "UPDATES",
        };
        let blue = Color::new(0.55, 0.7, 1.0, 1.0);
        let pct = |n: u8| if n == 0 { "OFF".to_string() } else { format!("{}%", n as u32 * 25) };
        let (music, effects) = (format!("MUSIC: {}", pct(self.audio.music)), format!("EFFECTS: {}", pct(self.audio.effects)));
        // (label, id, edge colour, x and width in tiles, row)
        let rows = [
            (music.as_str(), 7usize, gold, 3.0, 10.6, 12.4),
            (effects.as_str(), 8, gold, 14.4, 10.6, 12.4),
            (snd, 1, mint, 3.0, 10.6, 15.4),
            ("SOUND TEST", 2, mint, 14.4, 10.6, 15.4),
            (fps, 4, blue, 3.0, 10.6, 19.2),
            (upd, 5, if self.updater.newer.is_some() { mint } else { blue }, 14.4, 10.6, 19.2),
            (if hud::on() { "LOOK: NEW" } else { "LOOK: CLASSIC" }, 6, Color::new(1.0, 0.5, 0.75, 1.0), 3.0, 22.0, 22.2),
            ("BACK", 3, Color::new(0.75, 0.8, 1.0, 1.0), 9.0, 10.0, 25.4),
        ];
        for (label, id, edge, x, w, row) in rows {
            // (a box that can't run the new look isn't offered it)
            if id == 6 && self.pace.step == 2 {
                continue;
            }
            let top = v.row(x, row);
            let r = Rect::new(top.x, top.y, ts * w, ts * 2.5);
            self.panel_button(r, label, edge, self.set_sel == id && !self.upd_open, px);
            self.settings_buttons.push((r, id));
        }
        let c = v.row(14.0, 18.2);
        font::centered(&format!("HEAR EVERY SOUND IN THE GAME  -  VERSION {}", update::CURRENT), c.x, c.y, px * 0.6, dim, 0.0);
        let hp = v.row(14.0, 29.8);
        render::draw_hero(vec2(hp.x + (t * 1.3).sin() * ts * 6.0, hp.y), ts * 0.7, if (t * 1.3).cos() > 0.0 { Dir::Right } else { Dir::Left }, (t * 9.0).sin() * 0.5 + 0.5, 1.0, 0.0);
        if self.upd_open {
            self.draw_update_card(v);
        }
    }

    fn open_sounds(&mut self) {
        self.audio.hush();
        self.audio.fx(Fx::Ok);
        self.sound_now = None;
        self.sound_t = 0.0;
        self.screen = Screen::Sounds;
    }

    /// Play cue `i`; choosing the loop that is already playing stops it.
    fn play_cue(&mut self, i: usize) {
        let kind = jukebox::CUES[i].kind;
        self.sound_sel = i;
        if self.sound_now == Some(i) && kind.looped() {
            self.stop_cue();
            return;
        }
        self.audio.hush();
        self.sound_now = Some(i);
        self.sound_t = 0.0;
        jukebox::play(&mut self.audio, kind);
    }

    fn stop_cue(&mut self) {
        self.audio.hush();
        self.sound_now = None;
    }

    fn update_sounds(&mut self, inp: &Input, dt: f32) {
        // the highlight moves to the sound (or STOP / SOUND / BACK along the foot)
        // that lies that way on screen
        let step = (inp.arrows[3] as i32 - inp.arrows[2] as i32, inp.menu_up as i32 - inp.menu_down as i32);
        if step != (0, 0) {
            let rects: Vec<Rect> = self.sound_buttons.iter().map(|b| b.0).collect();
            if let Some(at) = self.sound_buttons.iter().position(|b| b.1 == self.sound_sel) {
                if let Some(k) = nav::pick(&rects, at, step) {
                    self.sound_sel = self.sound_buttons[k].1;
                    self.audio.fx(Fx::Move);
                }
            }
        }
        let mut pick = None;
        let mut back = inp.pause;
        let mut tapped = inp.tap.and_then(|t| self.sound_buttons.iter().find(|(r, _)| r.contains(t)).map(|(_, i)| *i));
        if inp.start {
            if self.sound_sel >= 100 {
                tapped = Some(self.sound_sel);
            } else {
                pick = Some(self.sound_sel);
            }
        }
        match tapped {
            Some(100) => back = true,
            Some(101) => self.stop_cue(),
            Some(102) => {
                self.stop_cue();
                self.audio.toggle_mute();
                self.audio.fx(Fx::Ok);
            }
            Some(i) => pick = Some(i),
            None => {}
        }
        if back {
            self.stop_cue();
            self.audio.fx(Fx::Back);
            self.screen = Screen::Settings;
            self.set_sel = 2;
            return;
        }
        if let Some(i) = pick {
            self.play_cue(i);
        }
        if let Some(i) = self.sound_now {
            let kind = jukebox::CUES[i].kind;
            let before = self.sound_t;
            self.sound_t += dt;
            if kind == jukebox::Kind::Chomp {
                // a run of alternating chomps, like eating a row of dots
                let step = jukebox::CHOMP_STEP;
                let (k0, k1) = ((before / step) as usize, (self.sound_t / step) as usize);
                if k1 > k0 && k1 < jukebox::CHOMP_COUNT {
                    self.audio.chomp();
                }
            }
            if self.sound_t > kind.secs(&self.audio) + 0.2 {
                self.sound_now = None;
            }
        }
    }

    fn draw_sounds(&mut self, v: &View) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.01, 0.01, 0.04, 0.6));
        let ts = v.ts;
        let px = ts / 7.5;
        let t = get_time() as f32;
        let pulse = 0.5 + 0.5 * (t * 4.0).sin();
        let gold = Color::new(1.0, 0.82, 0.22, 1.0);
        let mint = Color::new(0.45, 1.0, 0.82, 1.0);
        let sky = Color::new(0.4, 0.75, 1.0, 1.0);
        self.sound_buttons.clear();
        let c = v.row(14.0, 0.7);
        font::centered("SOUND TEST", c.x, c.y, px * 2.2, gold, 1.4);

        // a small speaker-style icon: a play triangle, or dancing level bars while playing
        let icon = |cx: f32, cy: f32, s: f32, playing: bool, looped: bool, col: Color| {
            draw_circle(cx, cy, s, Color::new(col.r * 0.25, col.g * 0.25, col.b * 0.25, 0.9));
            draw_circle_lines(cx, cy, s, s * 0.12, Color::new(col.r, col.g, col.b, 0.9));
            if playing {
                for b in 0..3 {
                    let h = s * (0.35 + 0.5 * (0.5 + 0.5 * (t * (9.0 + b as f32 * 3.1) + b as f32 * 1.7).sin()));
                    let x = cx - s * 0.45 + b as f32 * s * 0.32;
                    draw_rectangle(x, cy + s * 0.45 - h, s * 0.22, h, col);
                }
            } else {
                let _ = looped;
                draw_triangle(vec2(cx - s * 0.3, cy - s * 0.45), vec2(cx - s * 0.3, cy + s * 0.45), vec2(cx + s * 0.5, cy), col);
            }
        };
        let row_box = |r: Rect, edge: Color, sel: bool, playing: bool| {
            let a = if playing { 0.95 } else if sel { 0.8 } else { 0.5 };
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(edge.r * 0.14, edge.g * 0.13, edge.b * 0.18, a));
            if sel || playing {
                for q in 0..3 {
                    let g = q as f32 * ts * 0.1;
                    draw_rectangle_lines(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, ts * 0.08, Color::new(edge.r, edge.g, edge.b, (0.45 - q as f32 * 0.14) * (0.6 + 0.4 * pulse)));
                }
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.07, Color::new(edge.r, edge.g, edge.b, if sel || playing { 1.0 } else { 0.4 }));
        };

        // the songs in two columns, then the effects in three
        let cell = |k: usize| -> (f32, f32, f32, f32, usize) {
            if k < jukebox::SONGS {
                let half = jukebox::SONGS / 2;
                (3.0 + (k / half) as f32 * 11.25, 4.4 + (k % half) as f32 * 1.62, 10.75, 1.42, half)
            } else {
                let k = k - jukebox::SONGS;
                let rows = (jukebox::CUES.len() - jukebox::SONGS + 2) / 3;
                (3.0 + (k / rows) as f32 * 7.5, 17.15 + (k % rows) as f32 * 1.24, 7.0, 1.10, rows)
            }
        };
        let c = v.row(14.0, 3.2);
        font::centered("MUSIC", c.x, c.y + ts * 0.12, px * 0.9, gold, 0.8);
        let c = v.row(14.0, 15.95);
        font::centered("SOUND EFFECTS", c.x, c.y, px * 1.05, sky, 0.8);
        let orange = Color::new(1.0, 0.6, 0.3, 1.0);
        for (i, cue) in jukebox::CUES.iter().enumerate() {
            let music = i < jukebox::SONGS;
            let (x, y, w, h, _) = cell(i);
            let top = v.row(x, y);
            let r = Rect::new(top.x, top.y, ts * w, ts * h);
            let sel = self.sound_sel == i;
            let playing = self.sound_now == Some(i);
            let edge = if music { orange } else { sky };
            row_box(r, edge, sel, playing);
            let ir = ts * if music { 0.50 } else { 0.38 };
            icon(r.x + ir * 1.5, r.y + r.h / 2.0, ir, playing, cue.kind.looped(), edge);
            let np = (px * if music { 0.78 } else { 0.62 }).min((r.w - ir * 3.4) / font::text_w(cue.name, 1.0).max(1.0));
            font::glow_text(cue.name, r.x + ir * 2.9, r.y + (r.h - np * 7.0) / 2.0, np, if sel || playing { WHITE } else { Color::new(0.88, 0.9, 1.0, 1.0) }, if playing { 1.0 } else { 0.0 });
            if playing {
                let f = if cue.kind.looped() { 0.5 + 0.5 * (t * 2.3).sin() } else { (self.sound_t / cue.kind.secs(&self.audio)).min(1.0) };
                draw_rectangle(r.x + ts * 0.05, r.y + r.h - ts * 0.10, (r.w - ts * 0.1) * f, ts * 0.07, edge);
            }
            self.sound_buttons.push((r, i));
        }

        // status line
        let c = v.row(14.0, 28.55);
        if self.audio.muted {
            let blink = (t * 2.0).floor() as i32 % 2 == 0;
            if blink {
                font::centered("SOUND IS OFF - PRESS M OR USE SETTINGS", c.x, c.y, px * 0.85, Color::new(1.0, 0.45, 0.45, 1.0), 0.6);
            }
        } else if let Some(i) = self.sound_now {
            let msg = format!("NOW PLAYING  {}", jukebox::CUES[i].name);
            font::centered(&msg, c.x, c.y, px * 0.95, mint, 0.9);
        } else {
            font::centered("TAP A SOUND OR USE ARROWS AND ENTER", c.x, c.y, px * 0.85, Color::new(0.75, 0.8, 1.0, 0.85), 0.0);
        }

        // stop, sound on/off and back
        let sound_label = if self.audio.muted { "SOUND OFF" } else { "SOUND ON" };
        for (k, (label, id, edge)) in [("STOP", 101usize, Color::new(1.0, 0.42, 0.42, 1.0)), (sound_label, 102, gold), ("BACK", 100, mint)].into_iter().enumerate() {
            let top = v.row(3.0 + k as f32 * 7.5, 30.0);
            let r = Rect::new(top.x, top.y, ts * 7.0, ts * 2.3);
            let lp = px.min(r.w * 0.8 / font::text_w(label, 1.0).max(1.0)) / 1.2;
            self.panel_button(r, label, edge, id == self.sound_sel, lp);
            self.sound_buttons.push((r, id));
        }
    }

    fn draw_scores(&mut self, v: &View) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.01, 0.01, 0.04, 0.6));
        let ts = v.ts;
        let px = ts / 7.5;
        let t = self.scores_t;
        let gold = Color::new(1.0, 0.82, 0.22, 1.0);
        let c = v.row(14.0, 0.8);
        font::centered("HIGH SCORES", c.x, c.y, px * 2.2, gold, 1.4);
        // one tab per starting-lives choice
        self.scores_tabs.clear();
        let mint = Color::new(0.45, 1.0, 0.82, 1.0);
        for (k, n) in tables::LIVES_CHOICES.iter().enumerate() {
            let tl = v.row(3.0 + k as f32 * 7.5, 3.7);
            let r = Rect::new(tl.x, tl.y, ts * 7.0, ts * 2.0);
            let on = k == self.scores_tab;
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(mint.r * 0.14, mint.g * 0.14, mint.b * 0.16, if on { 0.85 } else { 0.4 }));
            if on {
                render::glow(r.x + r.w / 2.0, r.y + r.h / 2.0, ts * 3.2, Color::new(mint.r, mint.g, mint.b, 0.12));
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(mint.r, mint.g, mint.b, if on { 1.0 } else { 0.35 }));
            let label = format!("{} LIVES", n);
            let lp = px * 0.9;
            font::centered(&label, r.x + r.w / 2.0, r.y + r.h / 2.0 - lp * 3.5, lp, if on { WHITE } else { Color::new(0.6, 0.66, 0.78, 1.0) }, if on { 0.8 } else { 0.0 });
            self.scores_tabs.push((r, k));
        }
        let heads = [("STORY MODE", Color::new(0.3, 0.75, 1.0, 1.0)), ("RANDOM MAZE MODE", Color::new(1.0, 0.45, 0.8, 1.0))];
        for (mi, (head, hc)) in heads.iter().enumerate() {
            let m = scores::board(mi, self.scores_tab);
            let top = 6.6 + mi as f32 * 13.1;
            let c = v.row(14.0, top);
            font::centered(head, c.x, c.y, px * 1.1, *hc, 0.8);
            let line_a = v.row(3.0, top + 1.35);
            let line_b = v.row(25.0, top + 1.35);
            draw_line(line_a.x, line_a.y, line_b.x, line_b.y, ts * 0.06, Color::new(hc.r, hc.g, hc.b, 0.45));
            for i in 0..scores::SIZE {
                let y = top + 1.9 + i as f32 * 1.05;
                let hl = self.scores_hl == Some((m, i));
                let blink = hl && ((t * 4.0) as i32) % 2 == 0;
                let e = self.boards.lists[m].get(i);
                let col = if hl {
                    if blink { WHITE } else { gold }
                } else if e.is_some() {
                    Color::new(0.88, 0.9, 1.0, 1.0)
                } else {
                    Color::new(0.45, 0.48, 0.6, 0.7)
                };
                let glow = if hl { 1.0 } else { 0.0 };
                let p = px * 0.9;
                let rank = format!("{}.", i + 1);
                let rp = v.row(6.2, y);
                font::glow_text(&rank, rp.x - font::text_w(&rank, p), rp.y, p, col, glow);
                let (name, score, lv) = match e {
                    Some(e) => {
                        // Classic: one past the boss stage means the game was won
                        let lv = if mi == 0 && e.level > tables::BOSS_LEVEL {
                            "WIN".to_string()
                        } else if mi == 0 {
                            levels::name(e.level)
                        } else {
                            format!("LV {}", e.level)
                        };
                        (e.name.clone(), format!("{}", e.score), lv)
                    }
                    None => ("---".to_string(), "-".to_string(), String::new()),
                };
                let np = v.row(7.6, y);
                font::glow_text(&name, np.x, np.y, p, col, glow);
                let sp = v.row(19.6, y);
                font::glow_text(&score, sp.x - font::text_w(&score, p), sp.y, p, col, glow);
                let lp = v.row(20.8, y);
                font::glow_text(&lv, lp.x, lp.y, p * 0.85, Color::new(col.r, col.g, col.b, col.a * 0.75), 0.0);
            }
        }
        let b = v.row(9.0, 33.0);
        let br = Rect::new(b.x, b.y, ts * 10.0, ts * 2.4);
        self.panel_button(br, "BACK", Color::new(0.45, 1.0, 0.82, 1.0), true, px);
        self.back_btn = br;
    }

    fn draw_title(&mut self, v: &View) {
        let sw = screen_width();
        let sh = screen_height();
        let ts = v.ts;
        let px = ts / 7.5;
        let t = self.title_t;
        let pulse = 0.5 + 0.5 * (t * 4.0).sin();
        let deep = hud::on();
        if !deep {
            draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.01, 0.01, 0.04, 0.86));
        }

        // logo
        if !deep {
            let big = px * 3.2;
            let cx = v.row(14.0, 0.0).x;
            render::glow(cx, v.row(0.0, 5.4).y, ts * 8.0, Color::new(0.2, 0.9, 0.7, 0.06));
            let hue = (t * 0.8).sin() * 0.5 + 0.5;
            let neon = Color::new(0.45 + 0.2 * hue, 0.98, 0.80, 1.0);
            font::centered("NUBBY", cx, v.row(0.0, 2.4).y, big, neon, 1.6);
            font::centered("NIBBLES", cx, v.row(0.0, 5.8).y, big, Color::new(1.0, 0.82, 0.22, 1.0), 1.6);
            font::centered("A NEON MAZE CHASE", cx, v.row(0.0, 9.6).y, px * 0.9, Color::new(0.75, 0.8, 1.0, 0.8), 0.3);
        }

        self.buttons.clear();
        let card = |r: Rect, edge: Color, sel: bool| {
            if deep {
                return ui::glass(r, ts, edge, if sel { 0.75 + 0.25 * pulse } else { 0.0 });
            }
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(edge.r * 0.15, edge.g * 0.14, edge.b * 0.2, if sel { 0.88 } else { 0.5 }));
            if sel {
                for k in 0..3 {
                    let g = k as f32 * ts * 0.12;
                    draw_rectangle_lines(r.x - g, r.y - g, r.w + 2.0 * g, r.h + 2.0 * g, ts * 0.1, Color::new(edge.r, edge.g, edge.b, (0.5 - k as f32 * 0.15) * (0.6 + 0.4 * pulse)));
                }
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, ts * 0.08, Color::new(edge.r, edge.g, edge.b, if sel { 1.0 } else { 0.4 }));
        };

        // the two ways to play
        let labels = [("STORY MODE", "THE WAY OF NUBBY"), ("RANDOM MAZE MODE", "A NEW MAZE EVERY LEVEL")];
        for (i, (title, sub)) in labels.iter().enumerate() {
            let top = v.row(3.0, 12.6 + i as f32 * 3.8);
            let r = Rect::new(top.x, top.y, ts * 22.0, ts * 3.0);
            let sel = self.menu == i;
            let edge = if i == 0 { Color::new(0.3, 0.75, 1.0, 1.0) } else { Color::new(1.0, 0.45, 0.8, 1.0) };
            card(r, edge, sel);
            let cx = r.x + r.w / 2.0;
            font::centered(title, cx, r.y + ts * 0.5, px * 1.3, if sel { WHITE } else { Color::new(0.8, 0.8, 0.9, 1.0) }, if sel { 1.0 } else { 0.0 });
            font::centered(sub, cx, r.y + ts * 1.85, px * 0.75, Color::new(edge.r, edge.g, edge.b, 0.9), 0.0);
            if sel {
                render::draw_hero(vec2(r.x + ts * 1.3, r.y + r.h / 2.0), ts * 0.6, Dir::Right, ((t * 8.0).sin() * 0.5 + 0.5) * 0.5, 1.0, 0.0);
            }
            self.buttons.push((r, i));
        }

        // how to play and achievements, side by side
        let got = format!("{}/{}", self.ach.count(), achievements::LIST.len());
        for (k, (label, idx, edge)) in [("HOW TO PLAY", 2usize, Color::new(0.7, 0.55, 1.0, 1.0)), ("ACHIEVEMENTS", 3usize, Color::new(1.0, 0.7, 0.3, 1.0))].into_iter().enumerate() {
            let top = v.row(3.0 + k as f32 * 11.25, 20.6);
            let r = Rect::new(top.x, top.y, ts * 10.75, ts * 2.3);
            let sel = self.menu == idx;
            card(r, edge, sel);
            let lp = (px * 0.9).min(r.w * 0.8 / font::text_w(label, 1.0).max(1.0));
            let ty = if idx == 3 { r.y + ts * 0.35 } else { r.y + (r.h - lp * 7.0) / 2.0 };
            font::centered(label, r.x + r.w / 2.0, ty, lp, if sel { WHITE } else { Color::new(0.88, 0.84, 0.95, 1.0) }, if sel { 1.0 } else { 0.0 });
            if idx == 3 {
                let gp = px * 0.55;
                let gw = font::text_w(&got, gp);
                let gx = r.x + r.w / 2.0 - gw / 2.0 + ts * 0.35;
                achievements::trophy(vec2(gx - ts * 0.5, r.y + ts * 1.62), ts * 0.32, Color::new(1.0, 0.82, 0.22, 1.0));
                font::glow_text(&got, gx, r.y + ts * 1.42, gp, Color::new(1.0, 0.82, 0.22, 0.95), 0.0);
            }
            self.buttons.push((r, idx));
        }

        // high scores, settings and quit, side by side
        for (k, (label, idx, edge)) in [
            ("HIGH SCORES", 4usize, Color::new(1.0, 0.82, 0.25, 1.0)),
            ("SETTINGS", 5usize, Color::new(0.45, 1.0, 0.82, 1.0)),
            ("QUIT", 6usize, Color::new(1.0, 0.42, 0.42, 1.0)),
        ]
        .into_iter()
        .enumerate()
        {
            let top = v.row(3.0 + k as f32 * 7.5, 23.7);
            let r = Rect::new(top.x, top.y, ts * 7.0, ts * 2.2);
            let px = (px * 0.85).min(r.w * 0.84 / font::text_w(label, 1.0).max(1.0));
            let sel = self.menu == idx;
            card(r, edge, sel);
            font::centered(label, r.x + r.w / 2.0, r.y + r.h / 2.0 - px * 3.5, px, if sel { WHITE } else { Color::new(0.85, 0.8, 0.82, 1.0) }, if sel { 1.0 } else { 0.0 });
            self.buttons.push((r, idx));
        }

        // best scores, kept quiet at the bottom
        if deep && !gfx::show::title_wide() {
            // (the floor's far edge is in the dark)
            let h = screen_height();
            ui::rounded(Rect::new(0.0, h * 0.90, screen_width(), h * 0.10), 0.0, Color::new(0.004, 0.004, 0.02, 0.0), Color::new(0.004, 0.004, 0.02, 1.0));
        }
        let c = v.row(14.0, if deep && !gfx::show::title_wide() { 27.3 } else { 33.2 });
        let hs = format!(
            "BEST WITH {} LIVES  STORY {}  RANDOM {}",
            tables::LIVES_CHOICES[self.lives_opt],
            self.hi[scores::board(0, self.lives_opt)],
            self.hi[scores::board(1, self.lives_opt)]
        );
        font::centered(&hs, c.x, c.y, px * 0.7, Color::new(1.0, 0.82, 0.22, 0.75), 0.3);
    }
}

// ---------------------------------------------------------------------------
// --self-test: drive the game like a player and report on the core loop.
// ---------------------------------------------------------------------------

fn scripted_dir(t: f32) -> Option<Dir> {
    let seq = [(1.6, Dir::Left), (1.2, Dir::Up), (1.6, Dir::Right), (1.2, Dir::Down), (1.6, Dir::Left), (1.2, Dir::Up), (1.6, Dir::Right)];
    let mut acc = 0.0;
    for (d, dir) in seq {
        acc += d;
        if t < acc {
            return Some(dir);
        }
    }
    None
}

const W_TOP: i32 = 1;

fn maze_report() -> (bool, String) {
    let mut ok = 0;
    let n = 300;
    let mut min_d = usize::MAX;
    let mut max_d = 0;
    let mut tidy = 0;
    let mut fallback = 0;
    let (mut worst_cross, mut worst_side, mut worst_run) = (usize::MAX, usize::MAX, 0);
    for s in 0..n {
        let m = maze::generate(0xC0FFEE + s * 7919);
        let (c, sd, r) = maze::quality(&m);
        worst_cross = worst_cross.min(c);
        worst_side = worst_side.min(sd);
        worst_run = worst_run.max(r);
        if !m.carved {
            fallback += 1;
        }
        if maze::edges_tidy(&m) {
            tidy += 1;
        }
        if maze::validate(&m) {
            ok += 1;
        }
        min_d = min_d.min(m.total_dots);
        max_d = max_d.max(m.total_dots);
    }
    let classic_ok = levels::SEEDS.iter().all(|&s| {
        let m = maze::generate(s);
        maze::validate(&m) && maze::edges_tidy(&m) && m.carved
    });
    (
        ok == n && tidy == n && classic_ok && fallback == 0,
        format!("{}/{} random mazes valid (connected, no dead-end tiles, every corridor on a loop so there is always a second way out, 1-tile corridors, path home from every corridor, at least {} routes between top and bottom across every line, no corridor over {} tiles without a turning), {}-{} dots; worst case: {} top-bottom routes, {} side links, longest run {} tiles; plain-lattice fallbacks {}; {}/{} with clean rounded border and tunnel joints; 4 classic mazes valid: {}", ok, n, maze::MIN_CROSSINGS, maze::MAX_RUN, min_d, max_d, worst_cross, worst_side, worst_run, fallback, tidy, n, classic_ok),
    )
}

/// Leaderboards: sorting and the top-10 cut, then the whole flow a player
/// sees (game over with a good score, typing initials, the scores screen).
/// Uses in-memory boards only; nothing is written to disk.
fn leaderboard_check(app: &mut App) -> (&'static str, bool, String) {
    let mut b = scores::Boards::empty();
    for k in 0..12u32 {
        b.insert(0, scores::Entry { name: "TST".into(), score: (k * 37 % 12 + 1) * 100, level: 1 });
    }
    let sorted = b.lists[0].windows(2).all(|w| w[0].score >= w[1].score);
    let capped = b.lists[0].len() == scores::SIZE;
    let cut = !b.qualifies(0, 150) && b.qualifies(0, 5000) && b.qualifies(1, 10);
    // the screens
    app.boards = scores::Boards::empty();
    app.screen = Screen::Play;
    app.game = Game::new(Mode::Random, 4, false);
    app.game.score = 4321;
    app.game.level = 3;
    app.game.phase = Phase::GameOver;
    app.game.phase_t = tables::GAME_OVER_TIME;
    app.update(Input::default(), 1.0 / 60.0);
    let to_entry = app.screen == Screen::Entry;
    for c in ['N', 'U', 'B'] {
        app.update(Input { letter: Some(c), ..Input::default() }, 1.0 / 60.0);
    }
    app.update(Input { arrows: [true, false, false, false], ..Input::default() }, 1.0 / 60.0); // B -> C
    app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
    let rb = scores::board(1, 0);
    let saved = app.boards.lists[rb].first().map_or(false, |e| e.name == "NUC" && e.score == 4321 && e.level == 3);
    let shown = app.screen == Screen::Scores && app.scores_hl == Some((rb, 0)) && app.scores_tab == 0;
    app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
    let back = app.screen == Screen::Title;
    // title -> HIGH SCORES
    // down three times: STORY -> RANDOM -> HOW TO PLAY -> HIGH SCORES (the grid's left column)
    app.menu = 0;
    app.menu_x = MENU_X0;
    app.update(Input { menu_down: true, ..Input::default() }, 1.0 / 60.0);
    app.update(Input { menu_down: true, ..Input::default() }, 1.0 / 60.0);
    app.update(Input { menu_down: true, ..Input::default() }, 1.0 / 60.0);
    app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
    let from_title = app.screen == Screen::Scores;
    // right arrow turns to the 5-lives boards
    app.update(Input { arrows: [false, false, false, true], ..Input::default() }, 1.0 / 60.0);
    let tab5 = app.scores_tab == 1;
    app.update(Input { pause: true, ..Input::default() }, 1.0 / 60.0);
    let back2 = app.screen == Screen::Title;
    // a 5-lives game goes on the 5-lives board only, with its own best score
    app.lives_opt = 1;
    let hi3_before = app.hi[scores::board(0, 0)];
    app.hi[scores::board(0, 1)] = 0;
    app.start_game(Mode::Classic);
    app.game.score = 9000;
    app.game.level = 4;
    app.game.phase = Phase::GameOver;
    app.game.phase_t = tables::GAME_OVER_TIME;
    app.update(Input::default(), 1.0 / 60.0);
    let entry5 = app.screen == Screen::Entry && app.entry.as_ref().map_or(false, |e| e.mode == scores::board(0, 1));
    app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
    let b5 = scores::board(0, 1);
    let own_board = app.boards.lists[b5].len() == 1 && app.boards.lists[scores::board(0, 0)].is_empty() && app.boards.lists[scores::board(0, 2)].is_empty();
    let own_best = app.hi[b5] == 9000 && app.hi[scores::board(0, 0)] == hi3_before;
    let shows5 = app.screen == Screen::Scores && app.scores_tab == 1;
    app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
    app.lives_opt = 0;
    let ok = sorted && capped && cut && to_entry && saved && shown && back && from_title && tab5 && back2 && entry5 && own_board && own_best && shows5 && app.screen == Screen::Title;
    (
        "leaderboard",
        ok,
        format!(
            "top-10 per mode kept sorted {} and capped at 10 {}; qualifying cut-off right {}; game over with 4321 opens initials entry {}; typed N-U-B, arrow up -> NUC saved as Random 3-lives #1 with level 3 {}; scores screen highlights it on the 3 LIVES tab {}; back to title {}; title HIGH SCORES opens the boards {}; right arrow turns to 5 LIVES {}; back {}; a 5-lives game over asks for initials for the 5-lives board {}; saved only there {}; with its own best score {}; scores screen opens on 5 LIVES {}",
            sorted, capped, cut, to_entry, saved, shown, back, from_title, tab5, back2, entry5, own_board, own_best, shows5
        ),
    )
}

/// Random mode's NEW MAZE button (and N key): a fresh maze for the same level,
/// score and lives; does nothing in Classic mode.
fn new_maze_check(app: &mut App) -> (&'static str, bool, String) {
    app.screen = Screen::Play;
    app.paused = false;
    app.game = Game::new(Mode::Random, 77, false);
    app.game.phase = Phase::Playing;
    app.game.score = 990;
    let (s1, lives, level) = (app.game.maze.seed, app.game.lives, app.game.level);
    app.update(Input { new_maze: true, ..Input::default() }, 1.0 / 60.0);
    let changed = app.game.maze.seed != s1 && app.game.score == 990 && app.game.lives == lives && app.game.level == level;
    let fresh = app.game.maze.dots_left() == app.game.maze.total_dots && app.game.phase == Phase::Ready;
    // the on-screen button does the same
    app.draw();
    let s2 = app.game.maze.seed;
    let tap = vec2(app.new_maze_btn.x + app.new_maze_btn.w / 2.0, app.new_maze_btn.y + app.new_maze_btn.h / 2.0);
    app.update(Input { tap: Some(tap), ..Input::default() }, 1.0 / 60.0);
    let tapped = app.game.maze.seed != s2;
    let mut cg = Game::new(Mode::Classic, 5, false);
    cg.phase = Phase::Playing;
    let classic_ignored = !cg.new_maze();
    let ok = changed && fresh && tapped && classic_ignored;
    (
        "new-maze",
        ok,
        format!(
            "Random mode N key gives a different maze with score, lives and level kept {}; all dots back and READY shown {}; tapping the button does the same {}; Classic mode ignores it {}",
            changed, fresh, tapped, classic_ignored
        ),
    )
}

/// Extra lives come every 10,000 points, and achievements unlock from game
/// events, pop up during play and open from the title.
/// Final boss and ending: level 5-4 leads to Blaze's stage,
/// power pills frighten there, each catch is a hit, running out of pills or
/// dots never ends or stalls the stage, the third hit wins, and the finale
/// leads to initials on the right board (listed as WIN) and back to the title.
/// Random mode and the title demo never get a boss.
fn boss_check(app: &mut App) -> (&'static str, bool, String) {
    // the measured run is put back afterwards
    let kept = std::mem::replace(&mut app.game, Game::new(Mode::Classic, 1, false));
    let kept_screen = app.screen;
    let kept_boards = std::mem::replace(&mut app.boards, scores::Boards::empty());
    let kept_hi = app.hi;
    let r = boss_steps(app);
    app.game = kept;
    app.screen = kept_screen;
    app.boards = kept_boards;
    app.hi = kept_hi;
    app.entry = None;
    app.toasts.clear();
    r
}

fn boss_steps(app: &mut App) -> (&'static str, bool, String) {
    let one = 1.0 / 60.0;
    // no boss in Random mode or the demo
    let mut rg = Game::new(Mode::Random, 5, false);
    rg.level = tables::FINAL_LEVEL;
    rg.next_level();
    let mut dg = Game::new(Mode::Classic, 5, true);
    dg.level = tables::FINAL_LEVEL;
    dg.next_level();
    let no_boss = !rg.boss_stage() && rg.boss_hp == 0 && !dg.boss_stage() && dg.boss_hp == 0;

    // 5-4 cleared -> the last boss
    app.lives_opt = 0;
    app.start_game(Mode::Classic);
    app.game.level = tables::FINAL_LEVEL;
    app.game.phase = Phase::LevelDone;
    app.game.phase_t = tables::LEVEL_DONE_TIME;
    app.game.update(one);
    let g = &mut app.game;
    let reached = g.level == tables::BOSS_LEVEL && g.boss_stage() && g.boss_hp == tables::BOSS_HITS && g.phase == Phase::Ready;
    let fright = g.spec().fright_time > 0.0;
    g.phase = Phase::Playing;
    // keep the other three in the pen so only Blaze is near
    let hit = |g: &mut Game| {
        for i in 1..4 {
            g.ghosts[i].state = GState::Pen;
        }
        g.fright_t = 3.0;
        g.ghosts[0].state = GState::Active;
        g.ghosts[0].fright = true;
        g.ghosts[0].pos = g.player.pos;
        g.phase = Phase::Playing;
        g.update(one);
    };
    hit(g);
    let hit1 = g.boss_hp == tables::BOSS_HITS - 1 && g.phase == Phase::EatPause;
    // pills all gone: they come back, the stage carries on
    g.phase = Phase::Playing;
    for d in g.maze.dots.iter_mut() {
        if *d == 2 {
            *d = 0;
        }
    }
    let mut frames = 0;
    while !g.maze.dots.iter().any(|&d| d == 2) && frames < 60 * 10 {
        for i in 0..4 {
            g.ghosts[i].state = GState::Pen;
        }
        g.update(one);
        frames += 1;
    }
    let pills_back = g.maze.dots.iter().filter(|&&d| d == 2).count() == g.boss_dots.iter().filter(|&&d| d == 2).count() && g.phase == Phase::Playing;
    let pill_secs = frames as f32 / 60.0;
    // dots all gone: they come back instead of ending the stage
    let pt = game::tile_of(g.player.pos);
    for d in g.maze.dots.iter_mut() {
        *d = 0;
    }
    let idx = (pt.1 * maze::W + pt.0) as usize;
    g.maze.dots[idx] = 1;
    g.update(one);
    let dots_back = g.maze.dots_left() > 100 && g.phase == Phase::Playing;
    hit(g);
    let hit2 = g.boss_hp == tables::BOSS_HITS - 2;
    while g.boss_hp > 1 {
        hit(g);
    }
    hit(g);
    let beaten = g.boss_hp == 0 && g.phase == Phase::LevelDone && g.events.contains(&Event::LevelClear);
    // through the app: the finale, then initials on the 3-lives Classic board
    app.boards = scores::Boards::empty();
    app.screen = Screen::Play;
    app.update(Input::default(), tables::LEVEL_DONE_TIME + 0.1);
    app.update(Input::default(), one);
    let ending = app.screen == Screen::Ending && app.game.won;
    app.update(Input { start: true, ..Input::default() }, one);
    let grace = app.screen == Screen::Ending && app.ending_t < 1.0;
    app.update(Input::default(), 1.6);
    app.update(Input { start: true, ..Input::default() }, one);
    let skipped = (app.ending_t - story::FINALE_CARD).abs() < 0.01;
    // the card offers CONTINUE (first) and END GAME; Enter on CONTINUE plays on
    app.update(Input::default(), 1.2);
    let (score, lives) = (app.game.score, app.game.lives);
    app.update(Input { start: true, ..Input::default() }, one);
    let continued = app.screen == Screen::Play && app.game.level == tables::BOSS_LEVEL + 1 && app.game.won && !app.game.boss_stage() && app.game.score == score && app.game.lives == lives && app.game.phase == Phase::Ready;
    // ... until the lives run out: initials, listed as WIN
    app.game.phase = Phase::GameOver;
    app.game.phase_t = tables::GAME_OVER_TIME;
    app.update(Input::default(), one);
    let to_entry = app.screen == Screen::Entry && app.entry.as_ref().map_or(false, |e| e.mode == scores::board(0, 0) && e.level > tables::BOSS_LEVEL);
    app.update(Input { start: true, ..Input::default() }, one);
    let listed = app.boards.lists[scores::board(0, 0)].first().map_or(false, |e| e.level > tables::BOSS_LEVEL);
    app.update(Input { start: true, ..Input::default() }, one);
    let home = app.screen == Screen::Title;
    // END GAME: right arrow, Enter -> initials (or the title), the run is over
    app.screen = Screen::Ending;
    app.ending_t = story::FINALE_CARD + 2.0;
    app.ending_sel = 0;
    app.game.score += 10;
    app.update(Input { arrows: [false, false, false, true], ..Input::default() }, one);
    let sel_end = app.ending_sel == 1;
    app.update(Input { start: true, ..Input::default() }, one);
    let ended = app.screen == Screen::Entry || app.screen == Screen::Title;
    if app.screen == Screen::Entry {
        app.update(Input { start: true, ..Input::default() }, one);
        app.update(Input { start: true, ..Input::default() }, one);
    }
    let home2 = app.screen == Screen::Title;
    let ok = no_boss && reached && fright && hit1 && pills_back && dots_back && hit2 && beaten && ending && grace && skipped && continued && to_entry && listed && home && sel_end && ended && home2;
    (
        "boss",
        ok,
        format!(
            "no boss in Random or the demo {}; clearing 5-4 opens the last boss, Blaze, with 4 hits {}; power pills frighten there {}; 1st catch of Blaze is a hit {}; pills come back {:.1} s after the last {}; eating every dot refills them instead of ending {}; 2nd hit {}; the last hit beats him and clears {}; the finale plays {}; it ignores Enter for the first moment {}; Enter skips to the end card {}; CONTINUE plays on after the story with score and lives kept {}; when the lives run out, initials for the Story 3-lives board {}; listed as WIN {}; back to the title {}; END GAME is picked with the arrows {}; it ends the run {}; back to the title {}",
            no_boss, reached, fright, hit1, pill_secs, pills_back, dots_back, hit2, beaten, ending, grace, skipped, continued, to_entry, listed, home, sel_end, ended, home2
        ),
    )
}

fn achievements_check(app: &mut App) -> (&'static str, bool, String) {
    // free lives at 10k, 20k, 30k ...
    let mut g = Game::new(Mode::Classic, 3, false);
    let l0 = g.lives;
    g.add_score(9_990);
    let none_yet = g.lives == l0;
    g.add_score(15_010);
    let two = g.lives == l0 + 2;
    g.add_score(5_000);
    let three = g.lives == l0 + 3 && g.extras_given == 3;
    let lives_ok = none_yet && two && three;

    // achievements
    let saved = std::mem::replace(&mut app.ach, achievements::Achievements::new());
    let saved_game = std::mem::replace(&mut app.game, Game::new(Mode::Random, 9, false));
    let saved_screen = (app.screen, app.menu);
    app.ach.start_game(3);
    app.toasts.clear();
    let clear = |app: &mut App, n: usize| {
        for _ in 0..n {
            app.game.events.push(Event::LevelClear);
        }
        app.handle_events();
    };
    clear(app, 1);
    let toast = app.toasts.first().map_or(false, |t| t.0 == 0);
    let one = app.ach.unlocked[0] && !app.ach.unlocked[3] && !app.ach.unlocked[4];
    clear(app, 2);
    let three = app.ach.unlocked[3] && app.ach.unlocked[4] && !app.ach.unlocked[1];
    clear(app, 2);
    let first = one && three && app.ach.unlocked[1];
    app.game.combo = 4;
    app.game.events.push(Event::GhostEaten);
    app.handle_events();
    let sweep_one = app.ach.unlocked[6] && !app.ach.unlocked[5];
    for _ in 0..(achievements::BUSTER_CATCHES - 1) {
        app.game.events.push(Event::GhostEaten);
    }
    app.handle_events();
    let sweep = sweep_one && app.ach.unlocked[5];
    app.game.score = 52_000;
    app.handle_events();
    let roller = app.ach.unlocked[12] && !app.ach.unlocked[13];
    // story ending: beat the boss quickly, without dying, starting with 3 lives
    app.game.mode = Mode::Classic;
    app.game.level = tables::BOSS_LEVEL;
    app.handle_events();
    app.game.time += 30.0;
    app.game.won = true;
    app.game.events.push(Event::Victory);
    app.handle_events();
    let ending = app.ach.unlocked[16] && app.ach.unlocked[17] && app.ach.unlocked[18] && app.ach.unlocked[19] && !app.ach.unlocked[20];
    app.game.level = 30;
    clear(app, 1);
    let story_ok = ending && app.ach.unlocked[21] && app.ach.unlocked[22];
    let round = achievements::Achievements::from_text(&app.ach.to_text());
    let saved_ok = round.unlocked == app.ach.unlocked && round.catches == app.ach.catches;
    let mut fade = 0;
    while !app.toasts.is_empty() && fade < 8000 {
        app.update(Input::default(), 1.0 / 60.0);
        fade += 1;
    }
    let toasts_clear = app.toasts.is_empty();
    // title -> ACHIEVEMENTS and back
    app.screen = Screen::Title;
    // down twice to HOW TO PLAY, right to ACHIEVEMENTS
    app.menu = 0;
    app.menu_x = MENU_X0;
    let down = Input { menu_down: true, ..Input::default() };
    for _ in 0..2 {
        app.update(down, 1.0 / 60.0);
    }
    app.update(Input { arrows: [false, false, false, true], ..Input::default() }, 1.0 / 60.0);
    app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
    let opened = app.screen == Screen::Awards && app.awards_tab == 0;
    app.update(Input { arrows: [false, false, false, true], ..Input::default() }, 1.0 / 60.0);
    let paged = app.awards_tab == 1 && app.screen == Screen::Awards;
    app.update(Input { pause: true, ..Input::default() }, 1.0 / 60.0);
    let back = app.screen == Screen::Title;
    let count = app.ach.count();
    app.ach = saved;
    app.game = saved_game;
    app.screen = saved_screen.0;
    app.menu = saved_screen.1;
    let ok = lives_ok && first && toast && sweep && roller && story_ok && saved_ok && toasts_clear && opened && paged && back;
    (
        "achievements",
        ok,
        format!(
            "extra life every 10,000: none at 9,990 {}, two by 25,000 {}, third at 30,000 {}; 1 Random clear gives only FIRST CLEAR, 3 give FLAWLESS and EXPLORER, 5 give ON A ROLL {} with a pop-up {}; a 4-catch combo gives CLEAN SWEEP and 25 catches BULLY BUSTER {}; 52,000 points unlocks HIGH ROLLER but not LEGEND {}; beating the boss in 30s unharmed on 3 lives gives GRANDMASTER, IRON WILL, NO SCRATCH, LIGHTNING KICK but not HALL OF FAME, then a clear at level 30 gives SECOND WIND and ENDLESS DOJO {}; {} of {} unlocked, saved and reloaded the same {}; pop-ups clear after showing {}; title ACHIEVEMENTS opens {}, right turns the page {} and Esc goes back {}",
            none_yet, two, three, first, toast, sweep, roller, story_ok, count, achievements::LIST.len(), saved_ok, toasts_clear, opened, paged, back
        ),
    )
}

/// The opening intro runs then gives way to the title (or is skipped by a
/// key), and HOW TO PLAY opens from the title, turns its pages and goes back.
fn intro_help_check(app: &mut App) -> (&'static str, bool, String) {
    let saved = (app.screen, app.menu);
    let step = 1.0 / 60.0;
    app.screen = Screen::Intro;
    app.intro_t = 0.0;
    app.update(Input::default(), step);
    let shown = app.screen == Screen::Intro;
    let mut frames = 0;
    while app.screen == Screen::Intro && frames < 600 {
        app.update(Input::default(), step);
        frames += 1;
    }
    let ends = app.screen == Screen::Title && (frames as f32 * step - menus::INTRO_LEN).abs() < 0.1;
    app.screen = Screen::Intro;
    app.intro_t = 0.0;
    app.update(Input::default(), step);
    for _ in 0..12 {
        app.update(Input::default(), step);
    }
    app.update(Input { start: true, ..Input::default() }, step);
    let skipped = app.screen == Screen::Title;
    // title -> HOW TO PLAY
    app.menu = 0;
    app.menu_x = MENU_X0;
    let down = Input { menu_down: true, ..Input::default() };
    app.update(down, step);
    app.update(down, step);
    app.update(Input { start: true, ..Input::default() }, step);
    let opened = app.screen == Screen::Help && app.help_tab == 0;
    let right = Input { arrows: [false, false, false, true], ..Input::default() };
    let left = Input { arrows: [false, false, true, false], ..Input::default() };
    app.update(right, step);
    let tabs = menus::HELP_TABS.len();
    let mut p2 = app.help_tab == 1;
    for k in 2..tabs {
        app.draw();
        app.update(right, step);
        p2 &= app.help_tab == k;
    }
    let p3 = p2 && app.help_tab == tabs - 1;
    app.draw();
    app.update(right, step);
    let wrap = app.help_tab == 0;
    app.update(left, step);
    let back_wrap = app.help_tab == tabs - 1;
    app.update(Input { pause: true, ..Input::default() }, step);
    let back = app.screen == Screen::Title;
    app.screen = saved.0;
    app.menu = saved.1;
    let ok = shown && ends && skipped && opened && p2 && p3 && wrap && back_wrap && back;
    (
        "intro-help",
        ok,
        format!(
            "intro shows on launch {}; runs {:.1}s then the title appears {}; a key skips it {}; title HOW TO PLAY opens on CONTROLS {}; right turns through all five pages {} to BOSSES {}, wraps {} and left wraps back {}; Esc returns to the title {}",
            shown, menus::INTRO_LEN, ends, skipped, opened, p2, p3, wrap, back_wrap, back
        ),
    )
}

/// Sound test: reachable from the title, Enter plays the highlighted cue,
/// choosing a loop starts it, choosing it again stops it, Esc goes back.
fn sound_test_check(app: &mut App) -> (&'static str, bool, String) {
    let saved = (app.screen, app.menu);
    app.screen = Screen::Title;
    // down three times to HIGH SCORES, right to SETTINGS
    app.menu = 0;
    app.menu_x = MENU_X0;
    let down = Input { menu_down: true, ..Input::default() };
    let enter = Input { start: true, ..Input::default() };
    for _ in 0..3 {
        app.update(down, 1.0 / 60.0);
    }
    app.update(Input { arrows: [false, false, false, true], ..Input::default() }, 1.0 / 60.0);
    app.update(enter, 1.0 / 60.0);
    let settings = app.screen == Screen::Settings;
    // starting lives: 3 by default, right steps to 5 then 7, a new game starts with that many
    let right = Input { arrows: [false, false, false, true], ..Input::default() };
    let default3 = app.lives_opt == 0 && tables::LIVES_CHOICES[app.lives_opt] == 3 && app.set_sel == 0;
    app.update(right, 1.0 / 60.0);
    let five = tables::LIVES_CHOICES[app.lives_opt] == 5;
    app.update(right, 1.0 / 60.0);
    let seven = tables::LIVES_CHOICES[app.lives_opt] == 7;
    let saved_game = std::mem::replace(&mut app.game, Game::new(Mode::Classic, 1, false));
    let muted = app.audio.muted;
    app.start_game(Mode::Classic);
    let game7 = app.game.lives == 7;
    app.game = saved_game;
    app.audio.muted = muted;
    app.screen = Screen::Settings;
    app.update(right, 1.0 / 60.0);
    let wrap3 = app.lives_opt == 0;
    // below the lives row the highlight goes where the arrow points: MUSIC and EFFECTS,
    // SOUND ON and SOUND TEST, FPS and UPDATES share rows, then LOOK, with BACK under them
    let up = Input { menu_up: true, ..Input::default() };
    let left = Input { arrows: [false, false, true, false], ..Input::default() };
    let mut walk = Vec::new();
    for i in [down, right, left, down, right, down, left, down, down, up, up, up, right] {
        app.draw();
        app.update(i, 1.0 / 60.0);
        walk.push(app.set_sel);
    }
    let side_down = walk == vec![7, 8, 7, 1, 2, 5, 4, 6, 3, 6, 4, 1, 2] && app.lives_opt == 0;
    if !side_down {
        eprintln!("settings walk {walk:?}");
    }
    // MUSIC steps down a quarter at a time, to off, and round again
    let mut steps = Vec::new();
    app.set_sel = 7;
    for _ in 0..5 {
        app.update(enter, 1.0 / 60.0);
        steps.push(app.audio.music);
    }
    let volume = steps == vec![3, 2, 1, 0, 4] && app.audio.effects == 4;
    app.audio.muted = muted;
    app.set_sel = 2;
    let lives_ok = default3 && five && seven && game7 && wrap3 && side_down;
    app.update(enter, 1.0 / 60.0);
    let opened = app.screen == Screen::Sounds;
    app.sound_sel = 0;
    app.update(enter, 1.0 / 60.0);
    let song = app.sound_now == Some(0) && app.scene().song == Some(Song::Title);
    app.update(enter, 1.0 / 60.0);
    let stopped = app.sound_now.is_none() && app.scene() == Scene::QUIET;
    app.draw();
    // down from the last song in the first column to the effects
    for _ in 0..jukebox::SONGS / 2 {
        app.update(down, 1.0 / 60.0);
    }
    app.update(enter, 1.0 / 60.0);
    let hit = app.sound_now == Some(jukebox::SONGS);
    app.stop_cue();
    let listed = jukebox::CUES.len();
    app.update(Input { pause: true, ..Input::default() }, 1.0 / 60.0);
    let back_settings = app.screen == Screen::Settings;
    app.update(Input { pause: true, ..Input::default() }, 1.0 / 60.0);
    let back = back_settings && app.screen == Screen::Title;
    app.screen = saved.0;
    app.menu = saved.1;
    let ok = settings && lives_ok && volume && opened && hit && song && stopped && back && listed == 41;
    (
        "sound-test",
        ok,
        format!(
            "title SETTINGS opens {}; starting lives 3 by default, right gives 5 then 7, a new game starts with 7, wraps back to 3 {}; MUSIC steps 75, 50, 25, OFF, 100% {}; SOUND TEST opens {}; {} songs and sounds listed; Enter plays the title song {} and stops it when chosen again {}; down reaches the effects and Enter plays one {}; Esc steps back to settings then the title {}",
            settings, lives_ok, volume, opened, listed, song, stopped, hit, back
        ),
    )
}

/// Controller mapping: what each button does on each screen.
fn controller_check() -> (&'static str, bool, String) {
    use pad::PadState;
    let none = PadState::default();
    let run = |screen: Screen, paused: bool, now: PadState, prev: PadState| {
        let mut i = Input::default();
        apply_pad(&mut i, screen, paused, &now, &prev);
        i
    };
    let a = PadState { south: true, ..none };
    let b = PadState { east: true, ..none };
    let st = PadState { start: true, ..none };
    let x = PadState { face_other: true, ..none };
    let sel = PadState { select: true, ..none };
    let left = PadState { left: true, ..none };
    let t_a = run(Screen::Title, false, a, none);
    let p_a = run(Screen::Play, false, a, none);
    let p_x = run(Screen::Play, false, x, none);
    let p_st = run(Screen::Play, false, st, none);
    let p_b = run(Screen::Play, false, b, none);
    let pm_b = run(Screen::Play, true, b, none);
    let set_b = run(Screen::Settings, false, b, none);
    let e_b = run(Screen::Entry, false, b, none);
    let p_sel = run(Screen::Play, false, sel, none);
    let p_lb = run(Screen::Play, false, PadState { bumper: true, ..none }, none);
    let t_lb = run(Screen::Title, false, PadState { bumper: true, ..none }, none);
    let held = run(Screen::Play, false, left, left);
    let fresh = run(Screen::Title, false, PadState { down: true, ..none }, none);
    let repeat = run(Screen::Title, false, a, a);
    let stick = pad::stick_dirs(0.9, 0.2) == (false, false, false, true) && pad::stick_dirs(0.1, -0.8) == (true, false, false, false) && pad::stick_dirs(0.3, 0.3) == (false, false, false, false);
    let brands = pad::brand_of("Microsoft X-Box One S pad") == pad::Brand::Xbox
        && pad::brand_of("Sony Interactive Entertainment DualSense Wireless Controller") == pad::Brand::PlayStation
        && pad::brand_of("Wireless Controller") == pad::Brand::PlayStation;
    let checks = [
        ("A confirms on title", t_a.start),
        ("A drops trap in play", p_a.deploy),
        ("X/Y drop trap in play", p_x.deploy && !p_x.start),
        ("LB/RB switch on shield in play only", p_lb.shield && !p_lb.deploy && !t_lb.shield),
        ("Start pauses in play", p_st.pause),
        ("B does not pause mid-play", !p_b.pause),
        ("B resumes from pause menu", pm_b.pause),
        ("B goes back in settings", set_b.pause),
        ("B deletes a letter in initials", e_b.backspace && !e_b.pause),
        ("View/Share new maze", p_sel.new_maze),
        ("held d-pad steers", held.dir == Some(Dir::Left) && !held.arrows[2]),
        ("d-pad press moves menus", fresh.menu_down && fresh.dir == Some(Dir::Down)),
        ("held A does not repeat", !repeat.start),
        ("stick deadzone and dominant axis", stick),
        ("Xbox/PlayStation names recognised", brands),
    ];
    let ok = checks.iter().all(|c| c.1);
    let failed: Vec<&str> = checks.iter().filter(|c| !c.1).map(|c| c.0).collect();
    (
        "controller",
        ok,
        if ok {
            format!("{} controller mapping checks passed: {}", checks.len(), checks.iter().map(|c| c.0).collect::<Vec<_>>().join("; "))
        } else {
            format!("failed: {}", failed.join("; "))
        },
    )
}

fn finish_self_test(app: &App) {
    let Some(t) = &app.test else { return };
    let g = &app.game;
    let moved = g.distance;
    let eaten = g.total_dots_eaten - t.start_dots;
    let chasers_out = g.ghosts.iter().filter(|gh| gh.state != GState::Pen).count();
    let (maze_ok, maze_detail) = maze_report();
    // random mode gives a new maze each level
    let mut rg = Game::new(Mode::Random, 99, false);
    let s1 = rg.maze.seed;
    rg.next_level();
    let s2 = rg.maze.seed;
    let mut cg = Game::new(Mode::Classic, 5, false);
    let c1 = cg.maze.seed;
    cg.next_level();
    let c2 = cg.maze.seed;
    // story acts: after level 2 and after each of the first four bosses
    let mut story_ok = true;
    let mut seen = Vec::new();
    for lv in 1..=24u32 {
        let mut sg = Game::new(Mode::Classic, 7, false);
        sg.level = lv;
        sg.phase = Phase::LevelDone;
        sg.phase_t = tables::LEVEL_DONE_TIME - 0.001;
        sg.update(0.01);
        if let Phase::Intermission(act) = sg.phase {
            seen.push(lv);
            for _ in 0..((story::duration(act) / 0.05) as usize + 2) {
                sg.update(0.05);
            }
            story_ok &= sg.level == lv + 1 && sg.phase == Phase::Ready;
        }
    }
    story_ok &= seen == vec![2, 5, 10, 15, 20];
    let mut rg2 = Game::new(Mode::Random, 7, false);
    rg2.level = 2;
    rg2.phase = Phase::LevelDone;
    rg2.phase_t = tables::LEVEL_DONE_TIME - 0.001;
    rg2.update(0.01);
    let random_skips = !matches!(rg2.phase, Phase::Intermission(_));
    story_ok &= random_skips;
    let story_detail = format!("classic story acts play after levels {:?} then the next level starts; random mode has no acts: {}", seen, random_skips);
    // star traps: two fruits in a level earn one (max 4); Space drops it behind
    // the hero; it destroys a chaser, and kills the hero if he runs into it
    let mut tg = Game::new(Mode::Classic, 11, false);
    tg.phase = Phase::Playing;
    tg.events.clear();
    for k in 0..2 {
        tg.bonus = Some(game::Bonus { kind: k, pos: tg.player.pos, dir: Dir::None, decided: (0, 0), target: (0, 0), leaving: false, moving: false, t: 0.0, leg: 0.0, crossed: false });
        tg.update(1.0 / 120.0);
    }
    let earned = tg.traps_held;
    tg.traps_held = 9;
    tg.fruit_level = 0;
    for k in 0..2 {
        tg.bonus = Some(game::Bonus { kind: k, pos: tg.player.pos, dir: Dir::None, decided: (0, 0), target: (0, 0), leaving: false, moving: false, t: 0.0, leg: 0.0, crossed: false });
        tg.update(1.0 / 120.0);
    }
    let capped = tg.traps_held == 9; // no extra when already above the cap
    tg.traps_held = 1;
    tg.player.face = Dir::Left;
    let pt = game::tile_of(tg.player.pos);
    let dropped = tg.deploy_trap();
    let behind_ok = tg.traps.first().map_or(false, |t| t.tile == (pt.0 + 1, pt.1));
    let trap_tile = tg.traps.first().map(|t| t.tile).unwrap_or((0, 0));
    tg.ghosts[0].state = GState::Active;
    tg.ghosts[0].pos = vec2(trap_tile.0 as f32 + 0.5, trap_tile.1 as f32 + 0.5);
    tg.update(1.0 / 120.0);
    let killed = tg.ghosts[0].state == GState::Eyes && tg.traps.is_empty() && tg.trap_kills == 1;
    // now the hero runs into a trap
    tg.traps_held = 1;
    tg.phase = Phase::Playing;
    let dropped2 = tg.deploy_trap();
    let t2 = tg.traps.first().map(|t| t.tile).unwrap_or((0, 0));
    for g in tg.ghosts.iter_mut() {
        g.state = GState::Pen;
        g.pos = vec2(14.0, 14.5);
    }
    tg.player.pos = vec2(t2.0 as f32 + 0.5, t2.1 as f32 + 0.5);
    tg.player.stall = 0.0;
    tg.update(1.0 / 120.0);
    let self_hit = tg.phase == Phase::Dying;
    let trap_ok = earned == 1 && capped && dropped && behind_ok && killed && dropped2 && self_hit && tables::MAX_TRAPS == 4;
    let trap_detail = format!(
        "2 fruits earned {} trap; cap respected {}; dropped behind hero {}; chaser destroyed {}; hero dies on own trap {}",
        earned, capped, dropped && behind_ok, killed, self_hit
    );
    // all four chasers on one power pill: four GhostEaten cues and the champion notice
    let mut ag = Game::new(Mode::Classic, 11, false);
    ag.fright_t = 6.0;
    ag.combo = 0;
    ag.events.clear();
    for i in 0..4 {
        ag.phase = Phase::Playing;
        for (j, gh) in ag.ghosts.iter_mut().enumerate() {
            if j == i {
                gh.state = GState::Active;
                gh.fright = true;
                gh.pos = ag.player.pos;
            } else if gh.state == GState::Active {
                gh.pos = vec2(1.5, 1.5);
            }
        }
        ag.update(1.0 / 120.0);
    }
    let hits = ag.events.iter().filter(|e| matches!(e, game::Event::GhostEaten)).count();
    let champ = ag.notice.as_ref().map_or(false, |n| n.0.starts_with("ALL FOUR"));
    let all_four_ok = hits == 4 && ag.combo == 4 && champ;
    // shield: earned by the all-four catch, lasts 5 s, blocks a chaser and then
    // fades 1 s after that first block; without it the same touch is fatal
    let earned_shield = ag.shields_held == 1 && ag.notice.as_ref().map_or(false, |n| n.0.contains("SHIELD"));
    let shield_check = |hit_at: Option<f32>| -> (bool, f32, bool, bool) {
        let mut sg = Game::new(Mode::Classic, 13, false);
        sg.phase = Phase::Playing;
        sg.shields_held = 1;
        let on = sg.activate_shield();
        let dt = 1.0 / 120.0;
        let mut t = 0.0;
        let mut blocked = false;
        let mut block_t = 0.0;
        while sg.shield_t > 0.0 && t < 10.0 {
            if let Some(h) = hit_at {
                if t >= h && !blocked {
                    // put the first chaser (not frightened) right on the hero
                    sg.ghosts[0].state = GState::Active;
                    sg.ghosts[0].fright = false;
                    sg.ghosts[0].pos = sg.player.pos;
                }
            }
            sg.update(dt);
            t += dt;
            if sg.events.iter().any(|e| matches!(e, game::Event::ShieldBlock)) && !blocked {
                blocked = true;
                block_t = t;
            }
            if sg.phase == Phase::Dying {
                break;
            }
            if blocked && t > block_t + 0.05 {
                // keep the chaser away after the block so the timer runs out cleanly
                sg.ghosts[0].pos = vec2(1.5, 1.5);
            }
        }
        let alive = sg.phase != Phase::Dying;
        let after = if blocked { t - block_t } else { t };
        (on, after, blocked, alive)
    };
    let (on5, full, _, alive5) = shield_check(None);
    let (on_hit, fade, blocked, alive_hit) = shield_check(Some(1.0));
    let mut ng = Game::new(Mode::Classic, 13, false);
    ng.phase = Phase::Playing;
    ng.ghosts[0].state = GState::Active;
    ng.ghosts[0].fright = false;
    ng.ghosts[0].pos = ng.player.pos;
    ng.update(1.0 / 120.0);
    let unshielded_dies = ng.phase == Phase::Dying;
    let mut cap = Game::new(Mode::Classic, 13, false);
    cap.phase = Phase::Playing;
    let none_held = !cap.activate_shield();
    let shield_ok = earned_shield && on5 && (full - tables::SHIELD_TIME).abs() < 0.05 && alive5
        && on_hit && blocked && alive_hit && (fade - tables::SHIELD_AFTER_HIT).abs() < 0.05
        && unshielded_dies && none_held;
    let shield_detail = format!(
        "all four on one pill earns a shield: {}; shield lasts {:.2}s untouched; blocks a chaser: {} (hero alive {}), then fades {:.2}s later; without a shield the same touch is fatal: {}; can't switch on with none held: {}",
        earned_shield, full, blocked, alive_hit, fade, unshielded_dies, none_held
    );
    // pill timing: arcade-style table, frozen during each catch pause, plus a catch bonus
    let mut fg = Game::new(Mode::Classic, 11, false);
    fg.fright_t = 1.0;
    fg.phase = Phase::Playing;
    for (j, gh) in fg.ghosts.iter_mut().enumerate() {
        if j == 0 {
            gh.state = GState::Active;
            gh.fright = true;
            gh.pos = fg.player.pos;
        } else {
            gh.pos = vec2(1.5, 1.5);
            gh.fright = gh.state == GState::Active;
        }
    }
    fg.update(1.0 / 120.0);
    let after_catch = fg.fright_t;
    for _ in 0..60 {
        fg.update(1.0 / 120.0);
    }
    let held = (fg.fright_t - after_catch).abs() < 1e-4 && fg.phase == Phase::EatPause;
    let bonus_ok = (after_catch - (1.0 - 1.0 / 120.0 + tables::CATCH_BONUS)).abs() < 0.02;
    let (s1t, s9t) = (tables::spec(1), tables::spec(9));
    let table_ok = s1t.fright_time == 7.0 && s1t.flashes == 5 && (4.5..5.2).contains(&s9t.fright_time) && (tables::spec(25).fright_time - 2.0).abs() < 0.01 && tables::spec(60).fright_time == 1.2;
    let (elo, eavg, ehi) = game::eyes_return_times(Mode::Classic, 1);
    let eyes_ok = ehi < 8.0 && elo > 0.0;
    let timing_ok = held && bonus_ok && table_ok && eyes_ok;
    let timing_detail = format!(
        "pill lasts 7s on level 1, a little less every level, 2s at the end of the story, never under 1.2s: {}; timer frozen during catch pause: {}; catch adds {:.1}s (1.0s pill left {:.2}s after a catch): {}; eaten chaser back in the maze after {:.1}s fastest, {:.1}s average, {:.1}s slowest",
        table_ok, held, tables::CATCH_BONUS, after_catch, bonus_ok, elo, eavg, ehi
    );
    let steps = vec![
        ("pause", t.pause_ok && t.pause_log.len() == 7, t.pause_log.join("; ")),
        ("title-quit", t.title_quit.0, t.title_quit.1.clone()),
        ("move", moved > 3.0, format!("hero travelled {:.1} tiles under scripted arrow-key input", moved)),
        ("act", eaten >= 5 && g.score > 0, format!("ate {} dots, score {}", eaten, g.score)),
        ("hud", t.hud_frames > 30, format!("score, high score, mode, level, lives and bonus row drawn on {} frames", t.hud_frames)),
        ("chasers", chasers_out >= 2, format!("{} of 4 chasers left the pen and roam the maze", chasers_out)),
        ("mazes", maze_ok, maze_detail),
        ("sound", app.audio.settled() && app.audio.loaded() == 57 && all_four_ok, format!("{} effects unpacked and in the mixer; all four chasers on one pill gave {} chaser cues, combo {}, champion notice {}; muted during the test", app.audio.loaded(), hits, ag.combo, champ)),
        ("story", story_ok, story_detail),
        ("traps", trap_ok, trap_detail),
        ("shield", shield_ok, shield_detail),
        ("timing", timing_ok, timing_detail),
        (t.extra[0].0, t.extra[0].1, t.extra[0].2.clone()),
        (t.extra[1].0, t.extra[1].1, t.extra[1].2.clone()),
        (t.extra[2].0, t.extra[2].1, t.extra[2].2.clone()),
        (t.extra[3].0, t.extra[3].1, t.extra[3].2.clone()),
        (t.extra[4].0, t.extra[4].1, t.extra[4].2.clone()),
        (t.extra[5].0, t.extra[5].1, t.extra[5].2.clone()),
        { let c = controller_check(); (c.0, c.1, c.2) },
        {
            // roaming belts: each goes through a tunnel, comes out the far side and roams on
            let (mut runs, mut wrapped, mut bounds, mut never_in_tunnel, mut min_after) = (0, 0, true, true, f32::MAX);
            for seed in 1..=20u64 {
                let mut g = Game::new(if seed % 2 == 0 { Mode::Random } else { Mode::Classic }, seed * 7919, false);
                let r = g.belt_trial();
                runs += 1;
                wrapped += (r.1 > 0) as u32;
                bounds &= r.0;
                never_in_tunnel &= !r.4;
                min_after = min_after.min(r.3);
            }
            let belt_ok = wrapped == runs && bounds && never_in_tunnel && min_after >= 1.5;
            (
                "modes",
                s1 != s2 && c1 != c2 && belt_ok,
                format!(
                    "random mode level 1->2 maze changed: {}; story levels 1 and 2 have different mazes: {}; belts through a tunnel to the far side {}/{} {}, kept in bounds {}, never removed inside a tunnel {}, shortest roam after the tunnel {:.1}s",
                    s1 != s2, c1 != c2, wrapped, runs, belt_ok, bounds, never_in_tunnel, min_after
                ),
            )
        },
    ];
    let mut json = String::from("{\"version\": 1, \"steps\": [");
    for (i, (name, pass, detail)) in steps.iter().enumerate() {
        if i > 0 {
            json.push_str(", ");
        }
        json.push_str(&format!("{{\"step\": \"{}\", \"passed\": {}, \"detail\": \"{}\"}}", name, pass, detail.replace('"', "'")));
    }
    json.push_str("]}\n");
    let _ = std::fs::write(&t.path, json);
}

/// Android: miniquad's activity calls this when the app starts.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    main();
}

fn main() {
    // --update [check|install]: the updater without a window (testing)
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--update") {
        let install = args.get(i + 1).is_some_and(|a| a == "install");
        std::process::exit(update::headless(install));
    }
    // Windows: fall back to the bundled software renderer if the PC's
    // graphics driver can't open the game window (see winstart.rs)
    #[cfg(windows)]
    winstart::prepare();
    // (more room in one draw call than macroquad's default: the dots and particles go
    // out in big batches, and a full buffer costs an extra draw call)
    let c = macroquad::conf::Conf { miniquad_conf: conf(), draw_call_vertex_capacity: 10000, draw_call_index_capacity: 15000, ..Default::default() };
    macroquad::Window::from_config(c, game_main());
}

/// The loading screen: the name, and a bar.
fn splash(k: f32) {
    clear_background(Color::new(0.006, 0.006, 0.022, 1.0));
    let (w, h) = (screen_width(), screen_height());
    let px = (w / 105.0).min(h / 60.0);
    let y = h * 0.5 - px * 9.0;
    font::centered("NUBBY NIBBLES", w / 2.0, y, px, Color::new(1.0, 0.84, 0.30, 1.0), 0.8);
    let bw = font::text_w("NUBBY NIBBLES", px);
    let (x, y, t) = (w / 2.0 - bw / 2.0, y + px * 12.5, (px * 0.45).max(2.0));
    draw_rectangle(x, y, bw, t, Color::new(0.12, 0.14, 0.26, 1.0));
    draw_rectangle(x, y, bw * k, t, Color::new(0.30, 0.88, 1.0, 1.0));
    draw_rectangle(x, y - t * 0.8, bw * k, t * 2.6, Color::new(0.30, 0.88, 1.0, 0.16));
}

async fn game_main() {
    // the window and its graphics context are up once this runs
    #[cfg(windows)]
    winstart::WINDOW_UP.store(true, std::sync::atomic::Ordering::SeqCst);
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let shot = arg("--screenshot");
    let test_path = arg("--self-test");
    let check_mode = shot.is_some() || test_path.is_some();
    if check_mode {
        NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if args.iter().any(|a| a == "--timing") {
        for lv in [1u32, 5, 9] {
            let sp = tables::spec(lv);
            let (lo, avg, hi) = game::eyes_return_times(Mode::Classic, lv);
            println!("level {lv}: pill {:.1}s, {} flashes, catch bonus {:.1}s, eaten chaser back in {:.1}s / {:.1}s / {:.1}s (fastest / average / slowest)", sp.fright_time, sp.flashes, tables::catch_bonus(lv), lo, avg, hi);
        }
        return;
    }
    if args.iter().any(|a| a == "--pad-probe") {
        // developer aid: list detected controllers and what they report
        let mut pads = pad::Pads::new();
        for _ in 0..40 {
            pads.poll();
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        println!("controller: {:?} brand {:?}", pads.name, pads.brand());
        println!("state now: {:?}", pads.now);
        return;
    }
    if args.iter().any(|a| a == "--pick-mazes") {
        println!("{:#x?}", levels::pick());
        return;
    }
    if args.iter().any(|a| a == "--maze-stats") {
        // developer aid: openness of 300 random and the 4 classic mazes
        let mut rows = Vec::new();
        for s in 0..300u64 {
            let seed = 0xC0FFEE + s * 7919;
            let m = maze::generate(seed);
            let (h, v, run) = maze::quality(&m);
            rows.push((h, v, run, m.total_dots, seed));
        }
        for &s in &levels::SEEDS {
            let m = maze::generate(s);
            let (h, v, run) = maze::quality(&m);
            println!("classic {:X}: cross {} side {} run {} dots {}", s, h, v, run, m.total_dots);
        }
        let mut hist_h = std::collections::BTreeMap::new();
        let mut hist_r = std::collections::BTreeMap::new();
        for r in &rows {
            *hist_h.entry(r.0).or_insert(0) += 1;
            *hist_r.entry(r.2 / 5 * 5).or_insert(0) += 1;
        }
        println!("cross {:?}", hist_h);
        println!("run(5s) {:?}", hist_r);
        println!("side min {:?}", rows.iter().map(|r| r.1).min());
        let corners: Vec<usize> = rows.iter().map(|r| maze::bends(&maze::generate(r.4))).collect();
        println!("inner bends avg {:.2} max {:?}", corners.iter().sum::<usize>() as f32 / corners.len() as f32, corners.iter().max());
        let junc: Vec<usize> = rows.iter().map(|r| maze::junctions(&maze::generate(r.4))).collect();
        println!("junction tiles avg {:.1} min {:?}", junc.iter().sum::<usize>() as f32 / junc.len() as f32, junc.iter().min());
        let tun2 = rows.iter().filter(|r| maze::generate(r.4).tunnel_rows.len() == 2).count();
        println!("two tunnels {}/{}", tun2, rows.len());
        println!("dots {:?}-{:?}", rows.iter().map(|r| r.3).min(), rows.iter().map(|r| r.3).max());
        let touching: Vec<String> = rows
            .iter()
            .filter(|r| {
                let m = maze::generate(r.4);
                m.tiles[(W_TOP * maze::W + 13) as usize] == maze::Tile::Wall
            })
            .take(3)
            .map(|r| format!("{:X}", r.4))
            .collect();
        println!("top centre closed: {:?}", touching);
        rows.sort_by_key(|r| (r.0, std::cmp::Reverse(r.2)));
        for r in rows.iter().take(3) {
            println!("worst {:X} cross {} run {}", r.4, r.0, r.2);
        }
        return;
    }
    if std::env::args().any(|a| a == "--belt-sim") {
        for seed in 1..=40u64 {
            let mut g = Game::new(if seed % 2 == 0 { Mode::Random } else { Mode::Classic }, seed * 7919, false);
            let tunnels = g.maze.tunnel_rows.len();
            let r = g.belt_trial();
            println!("seed {seed} tunnels {tunnels}: bounds {} wraps {} life {:.1} after-wrap {:.1} removed-outside {}", r.0, r.1, r.2, if r.3 == f32::MAX { -1.0 } else { r.3 }, r.4);
        }
        return;
    }
    if let Some(s) = arg("--dump-maze").and_then(|v| u64::from_str_radix(v.trim_start_matches("0x"), 16).ok()) {
        // developer aid: print the tile map of one maze seed
        let m = maze::generate(s);
        for y in 0..maze::H {
            let row: String = (0..maze::W)
                .map(|x| match m.tiles[(y * maze::W + x) as usize] {
                    maze::Tile::Wall => '#',
                    maze::Tile::Tunnel => '=',
                    maze::Tile::Door => '-',
                    maze::Tile::Pen => 'p',
                    maze::Tile::Path => '.',
                })
                .collect();
            println!("{:2} {}", y, row);
        }
        if let Some(pt) = arg("--fill-at") {
            let v: Vec<f32> = pt.split(',').filter_map(|t| t.parse().ok()).collect();
            for f in &m.fills {
                if let maze::FillPiece::Rect(x0, y0, x1, y1) = *f {
                    if v[0] >= x0 && v[0] <= x1 && v[1] >= y0 && v[1] <= y1 {
                        println!("{:?}", f);
                    }
                }
            }
            println!("tunnels {:?}", m.tunnel_rows);
        }
        return;
    }

    let mut audio = Audio::new();
    if check_mode {
        // sounds are unpacked and loaded exactly as in play, but kept silent
        audio.muted = true;
    } else {
        audio.music = load_num("music", 4, 4);
        audio.effects = load_num("effects", 4, 4);
    }
    let seed = if check_mode { 12345 } else { (macroquad::miniquad::date::now() * 1000.0) as u64 };
    let mut app = App {
        screen: if check_mode { Screen::Title } else { Screen::Intro },
        reached: if check_mode { 0 } else { worlds::load() },
        world_sel: 0,
        world_btns: Vec::new(),
        world_t: 0.0,
        from_world: 0,
        game: Game::new(Mode::Classic, seed, false),
        demo: Game::new(Mode::Classic, seed ^ 0x55, true),
        menu: 0,
        paused: false,
        quit: false,
        pause_sel: 0,
        pause_buttons: Vec::new(),
        audio,
        look_picked: load_classic(),
        curtain: 0.0,
        curtain_for: (Screen::Intro, 0),
        gpu: String::new(),
        pace: pace::Pace::new(if cfg!(target_os = "android") { load_num("pace", 2, 0) } else { 0 }, (cfg!(target_os = "android") && !tour::ON) || arg("--slow").is_some()),
        restyle: Restyle::No,
        hi: if check_mode { [0; scores::COUNT] } else { load_hi() },
        swipe_start: None,
        buttons: Vec::new(),
        pause_btn: Rect::new(0.0, 0.0, 0.0, 0.0),
        mute_btn: Rect::new(0.0, 0.0, 0.0, 0.0),
        trap_btn: Rect::new(-10.0, -10.0, 0.0, 0.0),
        shield_btn: Rect::new(-10.0, -10.0, 0.0, 0.0),
        new_maze_btn: Rect::new(-10.0, -10.0, 0.0, 0.0),
        boards: if check_mode { scores::Boards::empty() } else { scores::Boards::load() },
        entry: None,
        entry_buttons: Vec::new(),
        back_btn: Rect::new(-10.0, -10.0, 0.0, 0.0),
        scores_hl: None,
        scores_t: 0.0,
        sound_sel: 0,
        sound_now: None,
        sound_t: 0.0,
        sound_buttons: Vec::new(),
        set_sel: 0,
        updater: update::Updater::new(),
        upd_open: false,
        upd_sel: 0,
        upd_btns: 0,
        show_fps: load_show_fps() && !check_mode,
        lives_opt: 0,
        menu_x: MENU_X0,
        play_lives: 0,
        ending_t: 0.0,
        ending_sel: 0,
        ending_btns: Vec::new(),
        scores_tab: 0,
        scores_tabs: Vec::new(),
        settings_buttons: Vec::new(),
        test: test_path.map(|p| SelfTest { path: p, frame: 0, started: false, play_t: 0.0, start_dots: 0, hud_frames: 0, script_done: false, pause_log: Vec::new(), pause_ok: true, title_quit: (false, String::new()), extra: Vec::new() }),
        seed,
        demo_t: 0.0,
        title_t: 0.0,
        intro_t: 0.0,
        ach: if check_mode { achievements::Achievements::new() } else { load_ach() },
        toasts: Vec::new(),
        awards_buttons: Vec::new(),
        awards_tab: 0,
        help_tab: 0,
        help_buttons: Vec::new(),
        hud_drawn: false,
        pad: if check_mode { pad::Pads::none() } else { pad::Pads::new() },
    };
    app.game.events.clear();
    for i in 0..scores::COUNT {
        app.hi[i] = app.hi[i].max(app.boards.best(i));
    }
    // worlds reached before there was a map to remember them
    let best = app.boards.furthest();
    if best > 0 {
        app.reached = app.reached.max(if best > tables::BOSS_LEVEL { levels::WORLDS - 1 } else { levels::place(best).0 });
    }
    if let Some(which) = arg("--show") {
        // developer aid: preview the leaderboard screens with sample names
        for (k, n) in ["NUB", "ZOE", "MAX", "SKY", "ACE", "JAY", "KIT"].iter().enumerate() {
            app.boards.insert(0, scores::Entry { name: n.to_string(), score: 24000 - k as u32 * 2900, level: 9 - k as u32 });
            if k < 4 {
                app.boards.insert(scores::board(1, 0), scores::Entry { name: n.to_string(), score: 18000 - k as u32 * 3100, level: 7 - k as u32 });
            }
        }
        if let Some(n) = arg("--pad-name") {
            app.pad.demo_name = Some(n);
        }
        if which == "title" {
            app.screen = Screen::Title;
        } else if let Some(t) = which.strip_prefix("intro") {
            // --show intro2.5 shows the intro 2.5 seconds in
            app.screen = Screen::Intro;
            app.intro_t = t.parse().unwrap_or(2.6);
        } else if let Some(p) = which.strip_prefix("awards") {
            // --show awards1 shows the second page
            app.screen = Screen::Awards;
            app.awards_tab = p.parse::<usize>().unwrap_or(0).min(achievements::TABS.len() - 1);
            app.ach.belts = 0b1011;
            for i in [0usize, 3, 6, 11, 2, 16, 21] {
                app.ach.unlocked[i] = true;
            }
            app.ach.catches = 37;
            app.ach.dots = 4200;
        } else if let Some(t) = which.strip_prefix("finale") {
            // --show finale9 shows the ending 9 seconds in
            app.start_game(Mode::Classic);
            app.game.score = 284_650;
            app.ending_t = t.parse().unwrap_or(9.0);
            app.screen = Screen::Ending;
            app.toasts.push((16, 1.0));
        } else if which == "bossready" {
            app.start_game(Mode::Classic);
            app.game.level = tables::FINAL_LEVEL;
            app.game.next_level();
            app.game.first_ready = false;
            app.game.events.clear();
            app.ach.unlocked = vec![true; app.ach.unlocked.len()];
        } else if which == "boss" || which == "bossfright" {
            app.start_game(Mode::Classic);
            app.game.score = 241_380;
            app.game.level = tables::FINAL_LEVEL;
            app.game.next_level();
            app.game.boss_hp = 2;
            app.game.notice = None;
            app.game.events.clear();
            app.game.extras_given = app.game.score / tables::EXTRA_LIFE_AT;
            app.game.lives = 3;
            app.ach.unlocked = vec![true; app.ach.unlocked.len()];
            app.game.phase = Phase::Playing;
            for _ in 0..90 {
                app.game.update(1.0 / 60.0);
            }
            if which == "bossfright" {
                app.game.fright_t = 4.0;
                for g in &mut app.game.ghosts {
                    g.fright = true;
                }
            }
        } else if which == "toast" {
            app.start_game(Mode::Classic);
            app.game.phase = Phase::Playing;
            app.toasts.push((6, 1.2));
        } else if let Some(p) = which.strip_prefix("help") {
            app.screen = Screen::Help;
            app.help_tab = p.parse::<usize>().unwrap_or(0).min(menus::HELP_TABS.len() - 1);
        } else if which == "worlds" {
            app.screen = Screen::Worlds;
            app.reached = arg("--reached").and_then(|v| v.parse().ok()).unwrap_or(2);
            app.world_sel = app.reached;
        } else if which == "settings" {
            app.screen = Screen::Settings;
        } else if which == "sounds" {
            app.screen = Screen::Sounds;
            app.sound_sel = 1;
            app.sound_now = Some(1);
            app.sound_t = 2.0;
        } else if which == "entry" {
            app.entry = Some(NameEntry { mode: scores::board(1, 0), score: 12340, level: 5, letters: *b"NUA", cursor: 2 });
            app.screen = Screen::Entry;
        } else {
            app.scores_hl = Some((scores::board(1, 0), 1));
            app.screen = Screen::Scores;
        }
    }
    if args.iter().any(|a| a == "--play") {
        let mode = if args.iter().any(|a| a == "--random") { Mode::Random } else { Mode::Classic };
        app.start_game(mode);
        app.game.phase = Phase::Playing;
        // --at 13: straight to that level; --warm N: let the bot play N steps first;
        // --gift 0-3: hold that gift; --trick warn|act: the boss is mid-trick
        if let Some(lv) = arg("--at").and_then(|v| v.parse::<u32>().ok()) {
            app.game.start_at(lv);
            app.game.events.clear();
        }
        for _ in 0..(arg("--warm").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0)) {
            app.game.player.want = app.game.ai_dir();
            app.game.update(1.0 / 120.0);
        }
        if let Some(k) = arg("--gift").and_then(|v| v.parse::<usize>().ok()) {
            app.game.gift_t[k.min(3)] = 4.0;
            app.game.present = Some(game::Present { kind: levels::GIFTS[(k + 1) % 4], tile: (6, 5), t: 1.0 });
        }
        // --lit: every gate shut and every vent burning
        if args.iter().any(|a| a == "--lit") {
            let at = if app.game.tricks.kind == levels::Trick::Gate { levels::GATE_OPEN + levels::GATE_WARN } else { levels::VENT_REST + levels::VENT_WARN };
            app.game.tricks.spots.iter_mut().for_each(|s| s.clock = at);
            app.game.phase = Phase::Playing;
        }
        // --regrow S: every patch of bamboo S seconds from being back
        if let Some(s) = arg("--regrow").and_then(|v| v.parse::<f32>().ok()) {
            app.game.tricks.spots.iter_mut().for_each(|p| p.clock = s);
            app.game.phase = Phase::Playing;
        }
        // --hidden: just out of the bamboo; --frozen: caught in Frost's ice
        if args.iter().any(|a| a == "--hidden") {
            app.game.hide_t = 99.0;
        }
        if args.iter().any(|a| a == "--frozen") {
            app.game.frozen_t = 99.0;
        }
        // --hero-at X,Y
        if let Some((x, y)) = arg("--hero-at").and_then(|v| v.split_once(',').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?)))) {
            app.game.player.pos = vec2(x + 0.5, y + 0.5);
        }
        // --camp S: he has been S seconds beside a power pill
        if let Some(s) = arg("--camp").and_then(|v| v.parse::<f32>().ok()) {
            let k = app.game.maze.dots.iter().rposition(|&d| d == 2).unwrap_or(0) as i32;
            app.game.camp = s;
            app.game.camp_pill = (k % maze::W, k / maze::W);
            app.game.player.pos = vec2((k % maze::W) as f32 - 1.5, (k / maze::W) as f32 + 0.5);
            app.game.phase = Phase::Playing;
        }
        if let Some(k) = arg("--trick") {
            app.game.boss_warn = if k == "warn" { 0.7 } else { 0.02 };
            app.game.boss_spot = (20, 23);
        }
        if let Some(act) = arg("--story").and_then(|v| v.parse::<u8>().ok()) {
            app.game.phase = Phase::Intermission(act);
            app.game.phase_t = arg("--story-t").and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        }
        if let Some(n) = arg("--traps").and_then(|v| v.parse::<u32>().ok()) {
            app.game.traps_held = n;
            app.game.deploy_trap();
            app.game.notice = Some(("STAR TRAP EARNED!".to_string(), 30.0));
        }
        if let Some(s) = arg("--maze-seed").and_then(|v| u64::from_str_radix(v.trim_start_matches("0x"), 16).ok()) {
            // developer aid: play one particular generated maze
            app.game.maze = maze::generate(s);
        }
        if args.iter().any(|a| a == "--paused") {
            app.paused = true;
            app.pause_sel = 1;
        }
        if let Some(lv) = arg("--level").and_then(|v| v.parse::<u32>().ok()) {
            app.game.level = lv.max(2) - 1;
            app.game.next_level();
            app.game.phase = Phase::Playing;
        }
        if args.iter().any(|a| a == "--fright") {
            // developer aid: show the chasers in their edible colours
            app.game.fright_t = 4.0;
            for gh in app.game.ghosts.iter_mut() {
                gh.fright = gh.state == GState::Active;
            }
        }
        if args.iter().any(|a| a == "--shield") {
            // developer aid: show the shield switched on with one more in hand
            app.game.shields_held = 2;
            app.game.activate_shield();
        }
        if let Some(x) = arg("--hero-x").and_then(|v| v.parse::<f32>().ok()) {
            // developer aid: freeze the hero part-way through a tunnel
            let row = app.game.maze.tunnel_rows.first().copied().unwrap_or(14) as f32 + 0.5;
            app.game.player.pos = vec2(x, row);
            app.game.player.face = Dir::Left;
            app.game.phase = Phase::Ready;
        }
        app.game.events.clear();
    }
    // warm the demo so the title shows a game already in motion
    for _ in 0..240 {
        app.demo.update(1.0 / 120.0);
    }
    app.demo.events.clear();

    // screenshots: Settings, optionally with the update card in a given state
    if let Ok(w) = std::env::var("NUBBY_UPDATE_PREVIEW") {
        use update::Phase;
        app.screen = Screen::Settings;
        let v = "1.5.0".to_string();
        let p = match w.as_str() {
            "found" => Some(Phase::Found { version: v, notes: vec!["Settings > Updates".into(), "Faster frames".into(), "Android TV version".into()], size: Some(9_400_000) }),
            "downloading" => Some(Phase::Downloading { version: v, got: 5_200_000, total: 9_400_000 }),
            "failed" => Some(Phase::Failed { msg: "Couldn't reach GitHub. Check your internet connection and try again.".into() }),
            _ => None,
        };
        if let Some(p) = p {
            app.upd_open = true;
            app.updater.preview(p);
        }
    }
    let quality = arg("--quality").and_then(|q| match q.as_str() {
        "lite" => Some(gfx::Quality::Lite),
        "tv" => Some(gfx::Quality::Tv),
        "high" => Some(gfx::Quality::High),
        "ultra" => Some(gfx::Quality::Ultra),
        _ => None,
    });
    // the original look: chosen in Settings, or by default where graphics are drawn in
    // software (--flat, --quality: for tests)
    let classic = args.iter().any(|a| a == "--flat") || (quality.is_none() && if check_mode { software_gl() } else { load_classic().unwrap_or_else(software_gl) });
    // a chip that can't run the new look doesn't get as far as loading it
    let gpu = arg("--gpu").unwrap_or_else(gpu_name);
    perf::log(&format!("graphics: {gpu}"));
    if (!check_mode || arg("--gpu").is_some()) && quality.is_none() && !tour::ON {
        app.gpu = gpu.replace(['\n', '\r'], " ");
        let file = hiscore_path().and_then(|p| std::fs::read_to_string(p.with_file_name("settings.txt")).ok()).unwrap_or_default();
        match pace::saved(&file, &app.gpu) {
            // decided on an earlier run: nothing more to look at
            Some(yes) => {
                let step = if yes { app.pace.step.min(1) } else { 2 };
                app.pace = pace::Pace::new(step, false);
            }
            None if app.pace.step == 2 || pace::too_weak(&gpu) => {
                app.pace = pace::Pace::new(2, false);
                app.save_settings();
            }
            None => {}
        }
    }
    if classic || app.pace.step == 2 {
        gfx::set_classic(true);
    } else {
        // a loading screen, while the shaders are built and everything's drawn once out of
        // sight (so nothing has to be made in the middle of a game)
        for _ in 0..2 {
            splash(0.0);
            next_frame().await;
        }
        if gfx::start(quality.unwrap_or_else(|| if app.pace.step == 1 { gfx::Quality::Lite } else { gfx::auto_quality() })) {
            let mut warm = Game::new(Mode::Classic, 1, false);
            warm.start_at(3);
            const STEPS: usize = 16;
            for i in 0..STEPS {
                if let Some(e) = gfx::engine() {
                    e.begin_frame();
                    if i < 5 {
                        e.land(i);
                    }
                }
                render::draw_game(&View::fit(), &warm, 0, true);
                splash((i + 1) as f32 / STEPS as f32);
                app.audio.frame(Scene::song(Song::Title, 0.0), get_frame_time().min(0.1)).await;
                next_frame().await;
            }
            // a trial out of sight on a TV box: if it's hopeless, nobody has to watch it
            if app.pace.watching() {
                let mut took = vec![];
                let began = get_time();
                while took.len() < 20 && get_time() - began < 2.5 {
                    if let Some(e) = gfx::engine() {
                        e.begin_frame();
                    }
                    render::draw_game(&View::fit(), &warm, 0, true);
                    if arg("--slow").as_deref() == Some("awful") {
                        std::thread::sleep(std::time::Duration::from_millis(300));
                    }
                    splash(1.0);
                    next_frame().await;
                    took.push(get_frame_time());
                }
                // (the first frame or two still have work left over from loading)
                if pace::hopeless(&took[took.len().min(2)..]) {
                    perf::log("pace: far too slow for the new look, so Classic");
                    app.pace.step = 2;
                    app.set_graphics();
                    app.save_settings();
                }
            }
        }
        app.curtain = 1.0;
    }
    // --switch-look: change it once during a test, as Settings does
    let switch_look = args.iter().any(|a| a == "--switch-look");
    // --shot-frame N: how many frames in the --screenshot is taken
    let shot_frame = arg("--shot-frame").and_then(|v| v.parse().ok()).unwrap_or(120);
    let mut frame: u32 = 0;
    // keeps the screensaver away during play (a controller isn't "activity" to the desktop)
    let mut awake = awake::Awake::new("nubby-nibbles", "Nubby Nibbles");
    let mut meter = perf::FpsMeter::new();
    let slow = arg("--slow");
    let mut bench = perf::bench_secs().map(perf::Bench::new);
    let mut bench_part = usize::MAX;
    let mut tour = tour::ON.then(tour::Tour::new);
    loop {
        let real_dt = get_frame_time().clamp(0.0, 0.1);
        meter.tick(get_frame_time());
        // --slow lite|all (test): the new look, or all but its lightest, takes too long to draw
        if let Some(how) = &slow {
            let heavy = hud::on() && gfx::engine().is_some_and(|e| how == "all" || e.quality != gfx::Quality::Lite);
            std::thread::sleep(std::time::Duration::from_millis(if !heavy { 13 } else if frame % 2 == 0 { 26 } else { 5 }));
        }
        if app.restyle == Restyle::Now {
            app.restyle = Restyle::No;
            app.set_graphics();
            perf::log(&format!("pace: now {}", if hud::on() { gfx::engine().map_or("", |e| e.quality.name()) } else { "classic" }));
        }
        let steady = hud::on() && app.restyle == Restyle::No && app.curtain == 0.0 && !app.paused && matches!(app.screen, Screen::Play);
        render::LEAN.store(app.pace.step == 2, std::sync::atomic::Ordering::Relaxed);
        let watched = app.pace.watching();
        if app.pace.frame(get_frame_time(), steady) != pace::Verdict::Fine {
            perf::log(&format!("pace: step {} from here", app.pace.step));
            app.restyle = Restyle::Waiting;
            app.save_settings();
        }
        // it has proved itself: write that down, and never check again
        if watched && app.pace.settled() {
            app.save_settings();
        }
        if frame % 300 == 299 {
            perf::log(&meter.label());
        }
        if perf::toggle_pressed() {
            app.show_fps = !app.show_fps;
            app.save_settings();
        }
        // installed: close so the new version can start
        if app.updater.poll() == update::Phase::Restarting {
            break;
        }
        if let Some(b) = bench.as_mut() {
            b.begin();
            // a third of the run each: the title (demo game), Story, Random
            let part = (((b.elapsed() / b.secs) * 3.0) as usize).min(2);
            if part != bench_part || (part > 0 && app.screen != Screen::Play) {
                if part != bench_part {
                    b.scene(["title", "story", "random"][part]);
                }
                bench_part = part;
                if part > 0 {
                    app.start_game(if part == 1 { Mode::Classic } else { Mode::Random });
                    app.screen = Screen::Play;
                }
            }
        }
        if tour.as_mut().is_some_and(|t| t.step(&mut app, get_frame_time())) {
            break;
        }
        if app.test.is_some() {
            // scripted player: fixed time steps, input injected like key presses
            let dt = 1.0 / 60.0;
            let mut inp = Input::default();
            let (started, playing) = {
                let t = app.test.as_ref().unwrap();
                (t.started, app.screen == Screen::Play && app.game.phase != Phase::Ready)
            };
            let tf = app.test.as_ref().unwrap().frame;
            if !started && tf == 20 {
                inp.start = true;
            }
            let mut check: Option<(&str, bool)> = None;
            match tf {
                30 | 40 => inp.pause = true,
                31 | 41 | 42 => inp.menu_down = true,
                32 | 43 => inp.start = true,
                50 => inp.start = true,
                _ => {}
            }
            if started && playing {
                let pt = app.test.as_ref().unwrap().play_t;
                inp.dir = scripted_dir(pt);
            }
            for k in 0..3 {
                app.update(inp, dt);
                if k == 0 {
                    inp = Input { dir: inp.dir, ..Input::default() };
                }
            }
            match tf {
                30 => check = Some(("pause opens the menu", app.paused && app.screen == Screen::Play)),
                31 => check = Some(("down selects NEW GAME", app.pause_sel == 1)),
                32 => check = Some(("NEW GAME restarts at level 1 with 0 points", !app.paused && app.screen == Screen::Play && app.game.score == 0 && app.game.level == 1)),
                40 => check = Some(("pause again", app.paused)),
                42 => check = Some(("down twice selects QUIT", app.pause_sel == 2)),
                43 => check = Some(("QUIT returns to the title", app.screen == Screen::Title && !app.paused)),
                50 => check = Some(("can start again from the title", app.screen == Screen::Play)),
                _ => {}
            }
            if let Some((what, ok)) = check {
                let t = app.test.as_mut().unwrap();
                t.pause_ok &= ok;
                t.pause_log.push(format!("{} {}", what, if ok { "ok" } else { "FAILED" }));
            }
            let t = app.test.as_mut().unwrap();
            t.frame += 1;
            if app.screen == Screen::Play && !t.started {
                t.started = true;
                t.start_dots = app.game.total_dots_eaten;
            }
            if t.started && app.screen == Screen::Play && app.game.phase != Phase::Ready {
                t.play_t += dt * 3.0;
                if scripted_dir(t.play_t).is_none() {
                    t.script_done = true;
                }
            }
        } else {
            let inp = app.read_input();
            app.update(inp, real_dt);
        }
        app.hud_drawn = false;
        app.draw();
        if args.iter().any(|a| a == "--cast-preview") {
            // developer aid: the bosses, the gifts and fire, drawn large
            clear_background(Color::new(0.03, 0.03, 0.08, 1.0));
            let (w, r, t) = (screen_width(), screen_height() / 9.0, get_time() as f32);
            use levels::Boss::*;
            for (i, b) in [Sunny, Violet, Frost, Shadow, Blaze].into_iter().enumerate() {
                render::draw_boss(vec2(w * (i as f32 + 0.5) / 5.0, r * 2.4), r * 1.2, b, t);
            }
            for (i, k) in levels::GIFTS.into_iter().enumerate() {
                tricks_flat::gift(vec2(w * (i as f32 + 0.5) / 6.0, r * 6.6), r, k, t);
            }
            render::draw_star_trap(vec2(w * 4.5 / 6.0, r * 6.6), r, t);
            tricks_flat::flame(vec2(w * 5.5 / 6.0, r * 7.2), r, t, 1);
        }
        if args.iter().any(|a| a == "--ghost-preview") {
            // developer aid: the four chasers drawn large, normal / frightened / flashing / eyes
            clear_background(Color::new(0.03, 0.03, 0.08, 1.0));
            let r = (screen_height() / 11.0).min(screen_width() / 16.5);
            let tt = get_time() as f32;
            let looks = [render::GhostLook::Normal, render::GhostLook::Fright { white: false }, render::GhostLook::Fright { white: true }, render::GhostLook::Eyes];
            for i in 0..4 {
                for (j, lk) in looks.iter().enumerate() {
                    let d = [Dir::Right, Dir::Left, Dir::Up, Dir::Down][i];
                    render::draw_ghost(vec2(r * 1.8 + j as f32 * r * 3.0, r * 1.6 + i as f32 * r * 2.7), r, game::ghost_rgb(i), *lk, d, tt + i as f32);
                }
            }
            render::draw_hero(vec2(r * 13.6, r * 2.2), r, Dir::Left, 0.6, 1.0, 0.0);
            render::draw_shield(vec2(r * 13.6, r * 6.2), r, Dir::Right, 0.6, tt, 4.0, false, false);
            render::draw_hero(vec2(r * 13.6, r * 6.2), r, Dir::Right, 0.6, 1.0, 0.0);
            render::draw_shield(vec2(r * 13.6, r * 6.2), r, Dir::Right, 0.6, tt, 4.0, false, true);
        }
        if let (Some(what), Some(e)) = (arg("--art"), gfx::engine()) {
            clear_background(BLACK);
            if what == "icon" {
                gfx::show::portrait(e);
            } else {
                gfx::show::title(e, 1.9, 0.0, true, -1.0);
            }
        }
        if args.iter().any(|a| a == "--hero-preview") {
            // developer aid: the hero drawn large in every direction and mouth state
            clear_background(Color::new(0.03, 0.03, 0.08, 1.0));
            let r = screen_height() / 9.0;
            for (i, d) in [Dir::Right, Dir::Left, Dir::Up, Dir::Down].iter().enumerate() {
                for (j, m) in [0.0f32, 0.5, 1.0].iter().enumerate() {
                    render::HERO_BELT.store([1usize, 3, 4, 6][i], std::sync::atomic::Ordering::Relaxed);
                    render::draw_hero(vec2(r * 1.6 + j as f32 * r * 2.8, r * 1.4 + i as f32 * r * 2.3), r, *d, *m, 1.0, 0.0);
                }
            }
            if args.iter().any(|a| a == "--icon") {
                // developer aid: the app icon (Nubby on a rounded neon tile), cropped by the packager
                clear_background(Color::new(0.0, 0.0, 0.0, 1.0));
                let (sw, sh) = (screen_width(), screen_height());
                let side = sw.min(sh) * 0.96;
                let (x0, y0) = ((sw - side) / 2.0, (sh - side) / 2.0);
                let rad = side * 0.2;
                let tile = Color::new(0.06, 0.04, 0.16, 1.0);
                draw_rectangle(x0 + rad, y0, side - 2.0 * rad, side, tile);
                draw_rectangle(x0, y0 + rad, side, side - 2.0 * rad, tile);
                for (cx, cy) in [(x0 + rad, y0 + rad), (x0 + side - rad, y0 + rad), (x0 + rad, y0 + side - rad), (x0 + side - rad, y0 + side - rad)] {
                    draw_circle(cx, cy, rad, tile);
                }
                // neon rim
                let rim = Color::new(0.75, 0.35, 1.0, 1.0);
                let lw = side * 0.025;
                let inset = lw * 1.6;
                let (a0, a1) = (x0 + inset, x0 + side - inset);
                let (b0, b1) = (y0 + inset, y0 + side - inset);
                let rr = rad - inset;
                draw_line(a0 + rr, b0, a1 - rr, b0, lw, rim);
                draw_line(a0 + rr, b1, a1 - rr, b1, lw, rim);
                draw_line(a0, b0 + rr, a0, b1 - rr, lw, rim);
                draw_line(a1, b0 + rr, a1, b1 - rr, lw, rim);
                for (cx, cy, st) in [(a0 + rr, b0 + rr, std::f32::consts::PI), (a1 - rr, b0 + rr, std::f32::consts::PI * 1.5), (a1 - rr, b1 - rr, 0.0), (a0 + rr, b1 - rr, std::f32::consts::FRAC_PI_2)] {
                    for k in 0..12 {
                        let (t0, t1) = (st + std::f32::consts::FRAC_PI_2 * k as f32 / 12.0, st + std::f32::consts::FRAC_PI_2 * (k + 1) as f32 / 12.0);
                        draw_line(cx + t0.cos() * rr, cy + t0.sin() * rr, cx + t1.cos() * rr, cy + t1.sin() * rr, lw, rim);
                    }
                }
                // a trail of dots being eaten
                for k in 0..2 {
                    draw_circle(x0 + side * (0.80 + k as f32 * 0.1), y0 + side * 0.56, side * 0.03, Color::new(1.0, 0.85, 0.55, 1.0));
                }
                render::HERO_BELT.store(2, std::sync::atomic::Ordering::Relaxed);
                render::draw_hero(vec2(x0 + side * 0.46, y0 + side * 0.56), side * 0.3, Dir::Right, 0.75, 1.0, 0.0);
            }
            if args.iter().any(|a| a == "--belts") {
                // the seven bonus belts, large and at in-game size
                clear_background(Color::new(0.03, 0.03, 0.08, 1.0));
                for k in 0..7 {
                    let x = r * 0.9 + k as f32 * r * 1.15;
                    render::draw_bonus(vec2(x, r * 1.2), r * 0.5, k, 0.0);
                    render::draw_bonus(vec2(x, r * 2.6), screen_height() / 36.0 * 0.72, k, 0.0);
                }
            }
        }
        if let Some(t) = app.test.as_mut() {
            if app.hud_drawn {
                t.hud_frames += 1;
            }
            if t.script_done || t.frame > 2400 {
                // the extra checks use their own games; the measured run is put back after
                let kept = std::mem::replace(&mut app.game, Game::new(Mode::Classic, 1, false));
                let extra = vec![leaderboard_check(&mut app), new_maze_check(&mut app)];
                app.game = kept;
                let extra = {
                    let mut e = extra;
                    e.push(sound_test_check(&mut app));
                    e.push(intro_help_check(&mut app));
                    e.push(achievements_check(&mut app));
                    e.push(boss_check(&mut app));
                    e
                };
                // title QUIT: back to the title, move down four times, confirm
                app.screen = Screen::Title;
                // the title menu is a grid: walk it in every direction, wrapping round
                app.menu = 0;
                app.menu_x = MENU_X0;
                let up = Input { menu_up: true, ..Input::default() };
                let down = Input { menu_down: true, ..Input::default() };
                let left = Input { arrows: [false, false, true, false], ..Input::default() };
                let right = Input { arrows: [false, false, false, true], ..Input::default() };
                let mut path = Vec::new();
                for i in [down, down, right, down, left, up, up, up, up, left, down, down, down, right, right, right] {
                    app.update(i, 1.0 / 60.0);
                    path.push(app.menu);
                }
                // RANDOM, HOW TO PLAY, ACHIEVEMENTS, QUIT, SETTINGS, HOW TO PLAY, RANDOM, STORY,
                // (top: stays), (left edge: stays), RANDOM, HOW TO PLAY, HIGH SCORES, SETTINGS, QUIT, (right edge: stays)
                let walked = path == vec![1, 2, 3, 6, 5, 2, 1, 0, 0, 0, 1, 2, 4, 5, 6, 6];
                if !walked {
                    eprintln!("title walk {path:?}");
                }
                let on_quit = app.menu == 6;
                app.update(Input { start: true, ..Input::default() }, 1.0 / 60.0);
                let ok = walked && on_quit && app.quit;
                let t = app.test.as_mut().unwrap();
                t.extra = extra;
                t.title_quit = (ok, format!("title menu grid: down, down, right, down, left, up x4, left, down x3, right x3 visits {:?} (want [1, 2, 3, 6, 5, 2, 1, 0, 0, 0, 1, 2, 4, 5, 6, 6]) {}; lands on QUIT {}; Enter quits {}", path, walked, on_quit, app.quit));
                finish_self_test(&app);
                break;
            }
        }
        if app.show_fps {
            let t = meter.label().replace('·', "-");
            let px = (screen_height() / 400.0).max(1.5);
            let w = font::text_w(&t, px) + px * 8.0;
            draw_rectangle(px * 3.0, px * 3.0, w, px * 12.0, Color::new(0.02, 0.02, 0.06, 0.82));
            font::text(&t, px * 7.0, px * 5.5, px, Color::new(0.55, 1.0, 0.85, 1.0));
        }
        if let Some(b) = bench.as_mut() {
            if b.end() {
                break;
            }
        }
        if app.quit && app.test.is_none() {
            break;
        }
        frame += 1;
        if let Some(path) = &shot {
            if switch_look && frame == shot_frame / 2 {
                gfx::set_classic(hud::on());
            }
            if frame == shot_frame {
                let mut img = get_screen_data();
                for px in img.bytes.chunks_mut(4) {
                    px[3] = 255;
                }
                img.export_png(path);
                break;
            }
        }
        let heard = app.scene();
        app.audio.frame(heard, real_dt).await;
        if app.test.is_none() {
            awake.set(app.screen == Screen::Play && !app.paused);
        }
        next_frame().await;
    }
    // Android: close the activity too, back to the TV's home screen
    #[cfg(target_os = "android")]
    android::finish_app();
}
