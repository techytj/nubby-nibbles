//! Speed test for TV boxes, only in builds made with NUBBY_TOUR=1: goes through the
//! heaviest scenes in each look by itself and writes the frame times to the log
//! (adb logcat -s GameFps), then closes. The player can't die and nothing is saved.

use crate::game::{Dir, Mode, Phase};
use crate::{gfx, perf, tables, App, Screen};

pub const ON: bool = option_env!("NUBBY_TOUR").is_some();
const SECS: f32 = 5.0;
const LOOKS: [(&str, Option<gfx::Quality>); 1] = [("tv", Some(gfx::Quality::Tv))];
const SCENES: [&str; 23] = [
    "title", "settings", "map", "bosses", "neon", "jade", "frost", "thunder", "ember", "power", "gifts", "sunny", "violet", "icy", "shadow", "blaze", "act1", "act2", "act3", "act4", "act5",
    "finale", "random",
];

pub struct Tour {
    at: usize,
    t: f32,
    ready: bool,
    dt: Vec<f32>,
    settle: f32,
}

impl Tour {
    pub fn new() -> Self {
        crate::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        Tour { at: 0, t: 0.0, ready: false, dt: vec![], settle: 0.0 }
    }

    /// Once a frame, before the update; true when finished.
    pub fn step(&mut self, app: &mut App, dt: f32) -> bool {
        app.audio.muted = true;
        if self.ready {
            self.t += dt;
            // the first second builds the level: reported apart
            if self.t - dt < 1.0 {
                self.settle = self.settle.max(dt);
            } else {
                self.dt.push(dt * 1000.0);
            }
            if self.t >= SECS {
                self.report();
                self.at += 1;
                self.ready = false;
            }
        }
        if self.at >= LOOKS.len() * SCENES.len() {
            perf::log("tour finished");
            return true;
        }
        let (look, scene) = (self.at / SCENES.len(), SCENES[self.at % SCENES.len()]);
        if !self.ready {
            if self.at % SCENES.len() == 0 {
                match LOOKS[look].1 {
                    Some(q) => {
                        gfx::set_classic(false);
                        if !gfx::start(q) {
                            perf::log("3D did not start");
                        }
                    }
                    None => gfx::set_classic(true),
                }
            }
            self.enter(app, scene);
            (self.t, self.ready, self.settle) = (0.0, true, 0.0);
            self.dt.clear();
            return false;
        }
        if app.screen == Screen::Play {
            let g = &mut app.game;
            g.shield_t = 4.0;
            g.player.want = [Dir::Left, Dir::Up, Dir::Right, Dir::Down][(self.t * 2.3) as usize % 4];
            if self.at % SCENES.len() == 10 {
                g.gift_t = [3.0, 3.0, 0.0, 3.0];
            }
            // the bosses are kept busy
            if g.boss_stage() && g.boss_act <= 0.0 && g.boss_warn <= 0.0 {
                g.boss_t = g.boss_t.min(0.3);
            }
            if scene == "power" {
                g.fright_t = 5.0;
                g.ghosts.iter_mut().for_each(|x| x.fright = true);
            }
        }
        false
    }

    fn enter(&self, app: &mut App, scene: &str) {
        app.screen = match scene {
            "title" => Screen::Title,
            "settings" => Screen::Settings,
            "map" => Screen::Worlds,
            "bosses" => Screen::Help,
            _ => Screen::Play,
        };
        app.reached = 4;
        app.help_tab = 4;
        if app.screen != Screen::Play {
            return;
        }
        app.start_game(if scene == "random" { Mode::Random } else { Mode::Classic });
        app.screen = Screen::Play;
        let level = match scene {
            "neon" => 4,
            "jade" => 9,
            "frost" | "power" => 14,
            "thunder" | "gifts" => 19,
            "ember" => 24,
            "sunny" => 5,
            "violet" => 10,
            "icy" => 15,
            "shadow" => 20,
            "blaze" => tables::BOSS_LEVEL,
            _ => 1,
        };
        app.game.start_at(level);
        if let Some(a) = scene.strip_prefix("act") {
            app.game.phase = Phase::Intermission(a.parse::<u8>().unwrap() - 1);
            app.game.phase_t = 2.0;
        }
        if scene == "finale" {
            app.ending_t = 4.0;
            app.screen = Screen::Ending;
        }
    }

    fn report(&mut self) {
        let v = &mut self.dt;
        if v.is_empty() {
            return;
        }
        let n = v.len();
        let avg = v.iter().sum::<f32>() / n as f32;
        let late = v.iter().filter(|x| **x > 20.0).count();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        perf::log(&format!(
            "TOUR {:<8}{:<9} {:>5.1} FPS  p99 {:>5.1} ms  worst {:>5.1} ms  late {late}/{n}  start {:>5.1} ms",
            LOOKS[self.at / SCENES.len()].0,
            SCENES[self.at % SCENES.len()],
            1000.0 / avg,
            v[(n - 1) * 99 / 100],
            v[n - 1],
            self.settle * 1000.0
        ));
        println!("{} {} {:.1}", LOOKS[self.at / SCENES.len()].0, SCENES[self.at % SCENES.len()], 1000.0 / avg);
    }
}
