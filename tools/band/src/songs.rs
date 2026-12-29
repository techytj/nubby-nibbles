//! The songs. One tune, "The Way of Nubby", runs through the title, the last boss, the
//! story and the ending; every world has a tune of its own.

use crate::dsp::St;
use crate::inst::*;
use crate::mix::*;

type F = fn(&Desk) -> St;
pub const SONGS: [(&str, F); 13] = [
    ("title", title),
    ("world1", neon),
    ("world2", jade),
    ("world3", frost),
    ("world4", thunder),
    ("world5", ember),
    ("boss", boss),
    ("lastboss", last_boss),
    ("power", power),
    ("story", story),
    ("ending", ending),
    ("scores", scores),
    ("random", random),
];

const LOUD: f32 = -14.0;

pub const THEME: &str = "B4/.5 E5/1 G5/.5 F#5/1 E5/1 | G5/1.5 E5/.5 C5/1 D5/.5 E5/.5 | D5/1.5 B4/.5 G4/1 B4/.5 D5/.5 | F#5/1 A5/1 F#5/1 D5/1 |
    B4/.5 E5/1 G5/.5 B5/1 A5/.5 G5/.5 | G5/1 E5/1 C6/1.5 B5/.5 | A5/1 C6/.5 B5/.5 A5/1 G5/1 | F#5/1.5 G5/.5 F#5/1 D#5/1";
pub const THEME_CH: [&str; 8] = ["Em", "C", "G", "D", "Em", "C", "Am", "B"];
const BRIDGE: &str = "E5/1 G5/1 C6/1.5 B5/.5 | A5/1 F#5/1 D5/1 F#5/1 | G5/1.5 F#5/.5 E5/1 B4/1 | E5/3 r/1 |
    E5/.5 E5/.5 G5/1 C6/1 D6/1 | D6/1 C6/.5 B5/.5 A5/1 F#5/1 | B5/2 A5/1 F#5/1 | D#5/1 F#5/1 B5/2";
const BRIDGE_CH: [&str; 8] = ["C", "D", "Em", "Em", "C", "D", "B", "B"];
/// the same tune with the sun out
pub const MAJOR: &str = "D5/.5 G5/1 B5/.5 A5/1 G5/1 | A5/1.5 F#5/.5 D5/1 E5/.5 F#5/.5 | G5/1.5 E5/.5 B4/1 E5/.5 G5/.5 | E5/1 G5/1 C6/1.5 B5/.5 |
    D5/.5 G5/1 B5/.5 D6/1 C6/.5 B5/.5 | A5/1 F#5/1 D6/1.5 C6/.5 | C6/1 E6/.5 D6/.5 C6/1 B5/1 | A5/1.5 B5/.5 G5/2";
pub const MAJOR_CH: [&str; 8] = ["G", "D", "Em", "C", "G", "D", "C", "D"];

fn cat(v: Vec<Vec<Note>>) -> Vec<Note> {
    let mut o: Vec<Note> = v.into_iter().flatten().collect();
    o.sort_by(|a, b| a.t.total_cmp(&b.t));
    o
}

fn up(n: &[Note], by: f32, v: f32) -> Vec<Note> {
    n.iter().map(|k| Note { p: k.p + by, v: k.v * v, ..*k }).collect()
}

/// A second voice, a third below in the key given by its scale.
fn third(n: &[Note], scale: &[i32]) -> Vec<Note> {
    n.iter()
        .map(|k| {
            let mut p = k.p as i32;
            let mut left = 2;
            while left > 0 {
                p -= 1;
                if scale.contains(&p.rem_euclid(12)) {
                    left -= 1;
                }
            }
            Note { p: p as f32, v: k.v * 0.8, ..*k }
        })
        .collect()
}
const E_MIN: [i32; 7] = [4, 6, 7, 9, 11, 0, 2];
const D_MIN: [i32; 7] = [2, 4, 5, 7, 9, 10, 0];
const B_MIN: [i32; 7] = [11, 1, 2, 4, 6, 7, 9];
const C_MIN: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];

struct Kit {
    k: Vec<Note>,
    s: Vec<Note>,
    o: Vec<Note>,
}
impl Kit {
    fn new() -> Kit {
        Kit { k: vec![], s: vec![], o: vec![] }
    }
    /// bars, kick, snare, hats (closed), and what else: (drum, pattern)
    fn beat(&mut self, m: &mut Mix, bar: usize, bars: usize, kick: &str, snare: &str, hat: &str, more: &[(i32, &str)]) -> &mut Kit {
        self.k.extend(m.hits(bar, bars, 36, kick, 0.98));
        self.s.extend(m.hits(bar, bars, 38, snare, 0.95));
        self.o.extend(m.hits(bar, bars, 42, hat, 0.62));
        for (d, p) in more {
            self.o.extend(m.hits(bar, bars, *d, p, 0.74));
        }
        self
    }
    fn crash(&mut self, m: &mut Mix, bars: &[usize]) -> &mut Kit {
        for b in bars {
            self.o.extend(m.hits(*b, 1, 49, "X...", 0.85));
        }
        self
    }
    /// a run round the drums over the last half of a bar
    fn fill(&mut self, m: &mut Mix, bars: &[usize]) -> &mut Kit {
        for (i, b) in bars.iter().enumerate() {
            let from = m.beat(*b as f32 * 4.0 + 2.0);
            let to = m.beat(*b as f32 * 4.0 + 4.0);
            self.s.retain(|n| n.t < from - 0.01 || n.t >= to - 0.01);
            self.o.retain(|n| n.t < from - 0.01 || n.t >= to - 0.01);
            if i % 2 == 0 {
                self.s.extend(m.hits(*b, 1, 38, "........XxxX....", 0.95));
                self.o.extend(m.hits(*b, 1, 47, "............Xx..", 0.95));
                self.o.extend(m.hits(*b, 1, 43, "..............Xx", 1.0));
            } else {
                self.o.extend(m.hits(*b, 1, 50, "........Xx......", 0.95));
                self.o.extend(m.hits(*b, 1, 47, "..........Xx....", 0.95));
                self.o.extend(m.hits(*b, 1, 43, "............Xx..", 1.0));
                self.s.extend(m.hits(*b, 1, 38, "..............XX", 0.95));
            }
        }
        self
    }
}

const ROCK: i32 = 144;

fn title(d: &Desk) -> St {
    let mut m = Mix::new(d, 126.0, 32, 1);
    m.hall = 2.6;
    let (a, b) = (&THEME_CH[..], &BRIDGE_CH[..]);
    let mut k = Kit::new();
    k.beat(&mut m, 4, 8, "X.......X.......", "", "x.o.x.o.x.o.x.o.", &[]);
    k.beat(&mut m, 12, 20, "X.....x.X..x..x.", "....X.......X..o", "", &[(46, "x.x.x.x.x.x.x.x.")]);
    k.crash(&mut m, &[4, 12, 20, 28]).fill(&mut m, &[11, 19, 27, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -3.0, 0.24);
    // a wash of chords under everything
    let pad = cat(vec![m.hold(0, a, 55.0, 1.0, 4.1), m.hold(4, a, 55.0, 0.6, 4.1), m.hold(12, a, 55.0, 0.6, 4.1), m.hold(20, b, 55.0, 0.6, 4.1), m.hold(28, &a[4..], 55.0, 0.6, 4.1)]);
    let pad: Vec<Note> = pad.into_iter().filter(|n| n.t < m.beat(16.0) - 0.01 || n.t >= m.beat(16.0) - 0.01).collect();
    m.synth(&PAD, &pad, put(-17.0).room(0.4).duck(0.6));
    let ar = cat(vec![m.arp(0, &a[..4], "0123423401234234", 64.0, 1.0, 0.8), m.arp(4, a, "0123423401234234", 64.0, 0.75, 0.8), m.arp(12, a, "0123423401234234", 64.0, 0.7, 0.8), m.arp(28, &a[4..], "0123423401234234", 64.0, 0.75, 0.8)]);
    m.synth(&PLUCK, &ar, put(-13.0).room(0.25).echo(0.3).duck(0.45));
    let bs = cat(vec![m.bass(4, a, "r.rRr.rRr.rRr.rR", 28.0, 0.9), m.bass(12, a, "r.rrr.rRr.rrr.5R", 28.0, 0.95), m.bass(20, b, "r.rrr.rRr.rrr.5R", 28.0, 0.95), m.bass(28, &a[4..], "r.rrr.rRr.rrr.5R", 28.0, 0.95)]);
    m.bass_guitar(&bs, put(-6.5).room(0.02).duck(0.45));
    let g = cat(vec![m.riff(12, a, "X-------X---X---", 40.0, 0.9), m.riff(20, b, "X-----X-----X---", 40.0, 0.9), m.riff(28, &a[4..], "X-------X-X-X-X-", 40.0, 0.9)]);
    m.guitars(&g, 9.0, 0.5, put(-12.5).room(0.12));
    let ch = cat(vec![m.riff(4, a, "o.o.o.o.o.o.o.o.", 40.0, 0.8)]);
    m.guitars(&ch, 7.0, 0.0, put(-15.0));
    // the tune: bells first, then the synth, then everybody
    let hint = m.line(0.0, "B4/.5 E5/1 G5/.5 F#5/1 E5/1 | G5/1.5 E5/.5 C5/1 D5/.5 E5/.5 | D5/1.5 B4/.5 G4/1 B4/.5 D5/.5 | F#5/2 A5/2", 0.8, 12.0, 1.0);
    m.bells(&hint, 3.5, 1.4, 1.1, put(-10.5).room(0.5).echo(0.3));
    let t1 = m.line(4.0, THEME, 0.85, 0.0, 0.95);
    m.synth(&LEAD, &t1, put(-11.0).room(0.25).echo(0.22));
    let t2 = m.line(12.0, THEME, 0.95, 0.0, 0.98);
    m.lead(&t2, put(-12.0).pan(-0.15).room(0.25).echo(0.2));
    m.lead(&third(&t2, &E_MIN), put(-15.0).pan(0.25).room(0.25).echo(0.2));
    m.synth(&LEAD, &up(&t2, 12.0, 0.8), put(-19.0).room(0.3));
    let t3 = m.line(20.0, BRIDGE, 0.95, 0.0, 0.98);
    m.synth(&LEAD, &t3, put(-11.5).room(0.28).echo(0.25));
    let q = cat(vec![m.hold(20, b, 52.0, 0.8, 3.6)]);
    m.play(61, &q, put(-15.0).room(0.4));
    let end = m.line(28.0, "E5/1 B5/3 | C6/1 G5/3 | A5/1 C6/1 E6/2 | D#6/2 B5/2", 0.95, 0.0, 1.0);
    m.lead(&end, put(-12.5).room(0.3).echo(0.3));
    m.finish(LOUD, true)
}

fn neon(d: &Desk) -> St {
    let mut m = Mix::new(d, 132.0, 32, 2);
    let a = ["Em", "Em", "C", "D", "Em", "Em", "Am", "B"];
    let c = ["C", "D", "Bm", "Em", "C", "D", "B", "B"];
    let hook = "E5/.75 E5/.75 D5/.5 E5/.5 G5/1 r/.5 | E5/.75 D5/.75 B4/.5 D5/1 B4/1 | C5/.75 C5/.75 D5/.5 E5/.5 G5/1.5 | F#5/.75 E5/.75 D5/.5 A5/2 |
        B5/.75 B5/.75 A5/.5 B5/.5 D6/1 r/.5 | B5/.75 A5/.75 G5/.5 E5/2 | A5/.75 G5/.75 E5/.5 C5/1 E5/1 | D#5/.75 F#5/.75 B5/.5 B5/2";
    let mut k = Kit::new();
    k.beat(&mut m, 0, 8, "X...X...X...X...", "....x.......x...", "o.x.o.x.o.x.o.x.", &[(39, "....X.......X...")]);
    k.beat(&mut m, 8, 8, "X...X...X...X.x.", "....X.......X...", "xoxoxoxoxoxoxoxo", &[(46, "..x...x...x...x.")]);
    k.beat(&mut m, 16, 8, "X.....X...X.....", "....X.......X..o", "x.x.x.x.x.x.x.x.", &[]);
    k.beat(&mut m, 24, 8, "X...X...X...X.x.", "....X.......X...", "xoxoxoxoxoxoxoxo", &[(46, "..x...x...x...x.")]);
    k.crash(&mut m, &[0, 8, 16, 24]).fill(&mut m, &[15, 23, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -3.0, 0.18);
    let bs = cat(vec![m.bass(0, &a, "r.r.R.r.r.r.R.r.", 28.0, 0.9), m.bass(8, &a, "r.rrR.rrr.rrR.rr", 28.0, 0.9), m.bass(16, &c, "r.....r...r.....", 28.0, 0.9), m.bass(24, &a, "r.rrR.rrr.rrR.rr", 28.0, 0.9)]);
    m.synth(&BASS, &bs, put(-6.0).room(0.0).duck(0.75));
    m.bass_guitar(&bs, put(-13.0).room(0.0).duck(0.5));
    let ar = cat(vec![m.arp(0, &a, "0.2.4.2.3.2.4.5.", 64.0, 0.8, 0.9), m.arp(8, &a, "0243245402432454", 64.0, 0.75, 0.8), m.arp(16, &c, "0123456543212345", 64.0, 0.75, 0.8), m.arp(24, &a, "0243245402432454", 64.0, 0.75, 0.8)]);
    m.synth(&PLUCK, &ar, put(-12.5).pan(0.2).room(0.2).echo(0.35).duck(0.5));
    let p = cat(vec![m.hold(0, &a, 55.0, 0.6, 4.0), m.hold(16, &c, 55.0, 0.7, 4.0)]);
    m.synth(&PAD, &p, put(-18.0).room(0.4).duck(0.75));
    let st = cat(vec![m.arp(8, &a, "0..0..0...0.0...", 57.0, 0.8, 1.2), m.arp(8, &a, "1..1..1...1.1...", 57.0, 0.8, 1.2), m.arp(8, &a, "2..2..2...2.2...", 57.0, 0.8, 1.2)]);
    m.synth(&STAB, &st, put(-16.5).room(0.25).duck(0.4));
    let g = cat(vec![m.riff(8, &a, "o.oXo.oXo.oXo.X-", 40.0, 0.9), m.riff(16, &c, "X---------X-----", 40.0, 0.9), m.riff(24, &a, "X-oXo.oXo.oXo.X-", 40.0, 0.9)]);
    m.guitars(&g, 8.0, 0.5, put(-13.0).room(0.08));
    let h = m.line(0.0, hook, 0.85, 0.0, 0.9);
    m.synth(&LEAD, &h, put(-12.0).room(0.2).echo(0.3));
    let h = m.line(8.0, hook, 0.95, 0.0, 0.92);
    m.synth(&LEAD, &h, put(-11.5).pan(-0.2).room(0.2).echo(0.25));
    m.synth(&LEAD, &third(&h, &E_MIN), put(-15.0).pan(0.35).room(0.2).echo(0.2));
    let s = m.line(16.0, "G5/1.5 E5/.5 G5/1 C6/1 | A5/2 F#5/1 D5/1 | F#5/1.5 D5/.5 B4/1 D5/1 | E5/4 | G5/1 C6/1 E6/1.5 D6/.5 | D6/1 A5/1 F#5/1 A5/1 | B5/3 A5/.5 G5/.5 | F#5/1 D#5/1 F#5/1 B5/1", 0.95, 0.0, 1.0);
    m.lead(&s, put(-11.5).room(0.28).echo(0.3));
    let h = m.line(24.0, hook, 1.0, 0.0, 0.95);
    m.lead(&h, put(-12.5).pan(-0.2).room(0.2).echo(0.2));
    m.synth(&LEAD, &up(&h, 12.0, 0.8), put(-17.0).pan(0.2).room(0.3).echo(0.2));
    m.finish(LOUD, true)
}

fn jade(d: &Desk) -> St {
    let mut m = Mix::new(d, 112.0, 32, 3);
    m.hall = 2.8;
    let a = ["Dm", "Dm", "Bb", "A", "Dm", "Gm", "Bb", "A"];
    let tune = "A4/1.5 Bb4/.5 A4/1 F4/1 | E4/1 F4/.5 E4/.5 D4/2 | F4/1 A4/1 Bb4/1 D5/1 | C#5/1.5 D5/.5 E5/2 |
        F5/1.5 E5/.5 D5/1 A4/1 | Bb4/1 D5/1 G5/1 F5/1 | D5/1 F5/.5 D5/.5 Bb4/1 D5/1 | E5/1 C#5/1 A4/2";
    let koto = "D4/.5 A4/.5 Bb4/.5 A4/.5 D5/.5 A4/.5 F4/.5 E4/.5 | D4/.5 F4/.5 A4/.5 Bb4/.5 A4/.5 F4/.5 E4/.5 D4/.5 | Bb3/.5 F4/.5 Bb4/.5 A4/.5 F4/.5 D5/.5 Bb4/.5 F4/.5 | A3/.5 E4/.5 A4/.5 Bb4/.5 C#5/.5 Bb4/.5 A4/.5 E4/.5 |
        D4/.5 A4/.5 Bb4/.5 A4/.5 F5/.5 E5/.5 D5/.5 A4/.5 | G3/.5 D4/.5 G4/.5 A4/.5 Bb4/.5 D5/.5 Bb4/.5 G4/.5 | Bb3/.5 D4/.5 F4/.5 Bb4/.5 D5/.5 F5/.5 D5/.5 Bb4/.5 | A3/.5 C#4/.5 E4/.5 A4/.5 C#5/.5 E5/.5 C#5/.25 Bb4/.25 A4/.5";
    let mut k = Kit::new();
    k.beat(&mut m, 8, 8, "X.....X.x.......", "....X.......X...", "x.o.x.o.x.o.x.o.", &[]);
    k.beat(&mut m, 16, 8, "X..x..X.x..x..x.", "....X..o....X...", "xoxoxoxoxoxoxoxo", &[]);
    k.beat(&mut m, 24, 8, "X.....X.x..x..x.", "....X.......X..o", "", &[(51, "x.x.x.x.x.x.x.x.")]);
    k.crash(&mut m, &[8, 16, 24]).fill(&mut m, &[15, 23, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -4.0, 0.25);
    let tk = cat(vec![m.hits(0, 8, 45, "X.....x.X...x.x.|X.....x.X..xx.xx", 0.95), m.hits(8, 8, 45, "X.......X.......", 0.9), m.hits(16, 8, 45, "X..x..x.X..x..x.", 0.95), m.hits(24, 8, 45, "X.......X...x...", 0.9)]);
    m.play(116, &tk, put(-7.0).room(0.35));
    let ko = cat((0..4).map(|i| m.line(i as f32 * 8.0, koto, 0.9, 0.0, 1.6)).collect());
    m.play(107, &ko, put(-6.0).pan(0.25).room(0.25).echo(0.18));
    m.play(107, &up(&ko, 12.0, 0.55), put(-13.0).pan(-0.45).room(0.35).echo(0.3));
    let bs = cat(vec![m.bass(0, &a, "r---------------", 28.0, 0.8), m.bass(8, &a, "r..r..r.r.....5.", 28.0, 0.9), m.bass(16, &a, "r.rrr.rrr.rrr.5R", 28.0, 0.9), m.bass(24, &a, "r..r..r.r...r.5.", 28.0, 0.9)]);
    m.bass_guitar(&bs, put(-6.5).room(0.02).duck(0.4));
    let pd = cat((0..4).map(|i| m.hold(i * 8, &a, 50.0, 0.55, 4.1)).collect());
    m.play(48, &pd, put(-13.0).room(0.45));
    let g = cat(vec![m.riff(8, &a, "X-------X-----x.", 38.0, 0.85), m.riff(16, &a, "X-ooX-ooX-ooXoX-", 38.0, 0.9), m.riff(24, &a, "X-------X---X-X-", 38.0, 0.9)]);
    m.guitars(&g, 8.0, 0.2, put(-13.0).room(0.12));
    let f = m.line(0.0, tune, 0.85, 12.0, 1.02);
    m.play(77, &f, put(-4.0).pan(-0.1).room(0.5).echo(0.2));
    let f = m.line(8.0, tune, 0.95, 12.0, 1.02);
    m.play(77, &f, put(-4.0).pan(-0.1).room(0.45).echo(0.2));
    // the shamisen's turn, quick and dry
    let s = m.line(16.0, "D5/.5 D5/.25 E5/.25 F5/.5 A5/.5 Bb5/.5 A5/.5 F5/.5 E5/.5 | D5/.25 E5/.25 F5/.25 E5/.25 D5/.5 A4/.5 Bb4/.5 A4/.5 D5/1 | Bb4/.5 D5/.5 F5/.5 Bb5/.5 A5/.25 Bb5/.25 A5/.25 F5/.25 D5/1 | C#5/.5 E5/.5 A5/.5 Bb5/.5 A5/.5 E5/.5 C#5/1 |
        D6/.5 D6/.25 C6/.25 A5/.5 F5/.5 E5/.25 F5/.25 E5/.25 D5/.25 A4/1 | G5/.5 G5/.25 A5/.25 Bb5/.5 D6/.5 Bb5/.5 A5/.5 G5/1 | F5/.25 G5/.25 A5/.25 Bb5/.25 D6/.5 F6/.5 D6/.5 Bb5/.5 F5/1 | E5/.5 A5/.5 C#6/.5 E6/.5 C#6/.5 A5/.5 A5/1", 0.98, 0.0, 1.1);
    m.play(106, &s, put(-4.5).pan(0.1).room(0.22).echo(0.2));
    let f = m.line(24.0, tune, 1.0, 12.0, 1.02);
    m.play(77, &f, put(-5.0).pan(-0.25).room(0.4).echo(0.2));
    let l = m.line(24.0, tune, 0.95, 0.0, 1.0);
    m.lead(&l, put(-13.0).pan(0.2).room(0.3).echo(0.2));
    m.lead(&third(&l, &D_MIN), put(-16.0).pan(0.4).room(0.3).echo(0.2));
    m.finish(LOUD, true)
}

fn frost(d: &Desk) -> St {
    let mut m = Mix::new(d, 98.0, 24, 4);
    m.hall = 3.6;
    let a = ["Bm", "G", "D", "A", "Bm", "G", "Em", "F#"];
    let tune = "F#5/2 D5/1 B4/1 | B4/1 D5/1 G5/2 | F#5/1.5 E5/.5 D5/1 A4/1 | C#5/1 E5/1 A5/2 | B5/2 A5/1 F#5/1 | G5/1.5 F#5/.5 D5/1 B4/1 | E5/1 G5/1 B5/1 G5/1 | F#5/2 A#5/1 C#6/1";
    let mut k = Kit::new();
    k.beat(&mut m, 0, 8, "X.........x.....", "........x.......", "x.o.x.o.x.o.x.o.", &[]);
    k.beat(&mut m, 8, 16, "X..x......X..x..", "........X.......", "", &[(51, "x.o.x.o.x.o.x.o.")]);
    k.crash(&mut m, &[0, 8, 12, 16, 20]).fill(&mut m, &[7, 15, 23]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -4.0, 0.40);
    let ar = cat(vec![m.arp(0, &a, "0243245402432454", 71.0, 0.75, 1.0), m.arp(8, &a, "0246425302464253", 71.0, 0.75, 1.0), m.arp(16, &a, "0246425302464253", 71.0, 0.8, 1.0)]);
    m.bells(&ar, 3.01, 1.1, 0.7, put(-17.0).room(0.6).echo(0.35));
    m.play(11, &ar, put(-12.0).room(0.4).echo(0.2));
    let pd = cat((0..3).map(|i| m.hold(i * 8, &a, 54.0, 0.6, 4.1)).collect());
    m.play(48, &pd, put(-10.0).room(0.5));
    m.play(52, &pd, put(-11.0).room(0.6));
    m.synth(&PAD, &pd, put(-20.0).room(0.5).duck(0.4));
    let bs = cat(vec![m.bass(0, &a, "r---------------", 23.0, 0.85), m.bass(8, &a, "r-----r-----r-5-", 23.0, 0.95), m.bass(16, &a, "r-----r---r-r-5-", 23.0, 0.95)]);
    m.bass_guitar(&bs, put(-6.0).room(0.02).duck(0.3));
    let g = cat(vec![m.riff(8, &a, "X-------X---X---", 35.0, 0.95), m.riff(16, &a, "X-----X-X---X-X-", 35.0, 0.95)]);
    m.guitars(&g, 9.0, 0.0, put(-12.0).room(0.2));
    let t = m.line(0.0, tune, 0.85, 0.0, 1.0);
    m.play(10, &up(&t, 12.0, 0.9), put(-7.0).room(0.6).echo(0.35));
    m.play(73, &t, put(-9.0).pan(-0.15).room(0.5).echo(0.2));
    let t = m.line(8.0, tune, 0.95, 0.0, 1.0);
    m.synth(&LEAD, &t, put(-12.5).room(0.45).echo(0.3));
    m.play(48, &up(&t, 0.0, 1.0), put(-9.0).room(0.4));
    let t = m.line(16.0, "B5/2 F#5/1 D5/1 | D5/1 G5/1 B5/2 | A5/1.5 F#5/.5 D5/1 F#5/1 | E5/1 A5/1 C#6/2 | D6/2 C#6/1 B5/1 | B5/1.5 A5/.5 G5/1 D5/1 | G5/1 B5/1 E6/1 D6/1 | C#6/2 A#5/1 F#5/1", 1.0, 0.0, 1.0);
    m.lead(&t, put(-11.5).pan(-0.1).room(0.45).echo(0.3));
    m.lead(&third(&t, &B_MIN), put(-15.0).pan(0.3).room(0.45).echo(0.3));
    m.finish(LOUD - 0.5, true)
}

fn thunder(d: &Desk) -> St {
    let mut m = Mix::new(d, 158.0, 40, 5);
    m.hall = 1.8;
    let r = ["Dm", "Dm", "Bb", "C", "Dm", "Dm", "F", "A"];
    let a = ["Dm", "Bb", "C", "Dm", "Bb", "C", "A", "A"];
    let h = ["Bb", "C", "Dm", "F", "Gm", "Bb", "A", "A"];
    let tune = "D5/.5 F5/.5 A5/1 G5/.5 F5/.5 G5/.5 A5/.5 | Bb5/1.5 A5/.5 F5/1 D5/1 | E5/.5 G5/.5 C6/1 Bb5/.5 A5/.5 G5/1 | A5/3 r/1 |
        D6/1 C6/.5 Bb5/.5 F5/1 Bb5/1 | C6/1 Bb5/.5 A5/.5 G5/1 C6/1 | C#6/1.5 E6/.5 C#6/1 A5/1 | E6/2 C#6/2";
    let mut k = Kit::new();
    k.beat(&mut m, 0, 8, "X.xxX.xxX.xxX.xx", "....X.......X...", "", &[(46, "x...x...x...x...")]);
    k.beat(&mut m, 8, 8, "X.x...x.X.x...x.", "....X.......X...", "", &[(51, "x.x.x.x.x.x.x.x.")]);
    k.beat(&mut m, 16, 8, "X.....x.........", "........X.......", "", &[(49, "x.......x.......")]);
    k.beat(&mut m, 24, 8, "xxxxxxxxxxxxxxxx", "....X.......X...", "", &[(51, "x...x...x...x...")]);
    k.beat(&mut m, 32, 8, "X.xxX.xxX.xxX.xx", "....X.......X..o", "", &[(46, "x...x...x...x...")]);
    k.crash(&mut m, &[0, 4, 8, 16, 24, 28, 32, 36]).fill(&mut m, &[7, 15, 23, 31, 39]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -4.0, 0.16);
    let g = cat(vec![m.riff(0, &r, "X-ooX-ooX-ooX-X-", 38.0, 0.95), m.riff(8, &a, "X-ooooooX-oooooo", 38.0, 0.9), m.riff(16, &h, "X-------------X-", 38.0, 0.95), m.riff(24, &a, "ooooooooooooooX-", 38.0, 0.95), m.riff(32, &r, "X-ooX-ooXoXooXX-", 38.0, 0.95)]);
    m.guitars(&g, 11.0, 1.0, put(-9.0).room(0.06));
    let bs = cat(vec![m.bass(0, &r, "r-rrr-rrr-rrr-r-", 26.0, 0.95), m.bass(8, &a, "r-r-r-r-r-r-r-5-", 26.0, 0.95), m.bass(16, &h, "r-------r-----5-", 26.0, 0.95), m.bass(24, &a, "r-r-r-r-r-r-r-r-", 26.0, 0.95), m.bass(32, &r, "r-rrr-rrr-rrr-r-", 26.0, 0.95)]);
    m.bass_guitar(&bs, put(-7.0).room(0.0).duck(0.3));
    let st = cat(vec![m.arp(0, &r, "0...........0.1.", 62.0, 0.9, 1.6), m.arp(0, &r, "2...........2.3.", 62.0, 0.9, 1.6), m.arp(32, &r, "0.....1.2.....3.", 62.0, 0.9, 1.4)]);
    m.synth(&STAB, &st, put(-13.0).room(0.3).echo(0.25));
    let ch = cat(vec![m.hold(16, &h, 55.0, 0.9, 4.0), m.hold(24, &a, 55.0, 0.6, 4.0)]);
    m.play(52, &ch, put(-6.0).room(0.5));
    m.play(48, &ch, put(-10.0).room(0.4));
    let t = m.line(8.0, tune, 0.98, 0.0, 0.98);
    m.lead(&t, put(-9.5).room(0.22).echo(0.22));
    let b = m.line(16.0, "D5/2 F5/2 | G5/2 E5/2 | F5/3 E5/.5 F5/.5 | A5/4 | Bb5/2 G5/2 | F5/2 D5/2 | C#5/2 E5/2 | A5/2 C#6/2", 0.95, 0.0, 1.0);
    m.synth(&LEAD, &b, put(-11.5).room(0.4).echo(0.35));
    let t = m.line(24.0, tune, 1.0, 0.0, 0.98);
    m.lead(&t, put(-10.0).pan(-0.3).room(0.22).echo(0.2));
    m.lead(&third(&t, &D_MIN), put(-11.5).pan(0.3).room(0.22).echo(0.2));
    let run = m.arp(32, &r, "0123454321234543", 62.0, 0.9, 0.95);
    m.lead(&run, put(-13.5).room(0.2).echo(0.2));
    m.finish(LOUD, true)
}

fn ember(d: &Desk) -> St {
    let mut m = Mix::new(d, 138.0, 32, 6);
    m.hall = 2.2;
    let a = ["A5", "A5", "Bb5", "A5", "A5", "G5", "Bb5", "A5"];
    let full = ["A", "A", "Bb", "A", "A", "Gm", "Bb", "A"];
    let tune = "A4/.5 Bb4/.5 C#5/1 D5/.5 C#5/.5 Bb4/1 | A4/1 C#5/.5 E5/.5 D5/.5 C#5/.5 Bb4/1 | D5/.5 E5/.5 F5/1 E5/.5 D5/.5 C#5/1 | E5/2 C#5/1 A4/1 |
        A5/1 G5/.5 F5/.5 E5/1 C#5/1 | D5/.5 F5/.5 G5/1 F5/.5 D5/.5 Bb4/1 | D5/1 F5/1 Bb5/1.5 A5/.5 | A5/2 G5/.5 F5/.5 E5/.5 C#5/.5";
    let mut k = Kit::new();
    k.beat(&mut m, 8, 8, "X..x..X.X..x..x.", "....X.......X...", "", &[(46, "x...x...x...x...")]);
    k.beat(&mut m, 16, 8, "X.......X.x.....", "........X.......", "x.x.x.x.x.x.x.x.", &[]);
    k.beat(&mut m, 24, 8, "X..x..X.X..x..xx", "....X.......X..o", "", &[(51, "x.x.x.x.x.x.x.x.")]);
    k.crash(&mut m, &[8, 12, 16, 24, 28]).fill(&mut m, &[15, 23, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -4.0, 0.22);
    let tk = cat(vec![m.hits(0, 8, 41, "X..x..x.X..x..x.|X..x..x.X.xxX.xx", 1.0), m.hits(8, 8, 41, "X.....x.X.....x.", 0.95), m.hits(16, 8, 41, "X..x..x.X.xxX.xx", 1.0), m.hits(24, 8, 41, "X.....x.X...x.x.", 0.95)]);
    m.play(116, &tk, put(-4.0).room(0.35));
    m.play(116, &up(&tk, 7.0, 0.6), put(-9.0).pan(0.4).room(0.4));
    let g = cat(vec![m.riff(0, &a, "X...............", 33.0, 0.9), m.riff(8, &a, "X.oX.oX-X.oXoXX-", 33.0, 0.95), m.riff(16, &a, "X-------X-----X-", 33.0, 0.95), m.riff(24, &a, "X.oX.oX-X.oXoXX-", 33.0, 0.95)]);
    m.guitars(&g, 11.0, 0.8, put(-9.5).room(0.08));
    let bs = cat(vec![m.bass(0, &a, "r---------------", 33.0, 0.8), m.bass(8, &a, "r.rr.rr-r.rrrrr-", 33.0, 0.95), m.bass(16, &a, "r-------r-----r-", 33.0, 0.95), m.bass(24, &a, "r.rr.rr-r.rrrrr-", 33.0, 0.95)]);
    m.bass_guitar(&bs, put(-6.0).room(0.0).duck(0.3));
    let t = m.line(0.0, tune, 0.95, 0.0, 1.2);
    m.play(106, &t, put(-4.0).pan(-0.1).room(0.25).echo(0.25));
    let t = m.line(8.0, tune, 0.95, 0.0, 0.95);
    m.play(61, &t, put(-6.0).room(0.35));
    m.play(57, &up(&t, -12.0, 0.9), put(-8.0).room(0.35));
    let ch = cat(vec![m.hold(16, &full, 57.0, 0.9, 4.0), m.hold(24, &full, 57.0, 0.7, 4.0)]);
    m.play(52, &ch, put(-6.0).room(0.5));
    let q = cat(vec![m.arp(16, &full, "0123210101232101", 57.0, 0.8, 0.9), m.arp(24, &full, "0123210101232101", 57.0, 0.7, 0.9)]);
    m.play(48, &q, put(-7.0).room(0.3));
    let f = m.line(16.0, "E5/3 F5/.5 E5/.5 | C#5/3 r/1 | D5/2 F5/2 | E5/4 | A5/3 Bb5/.5 A5/.5 | G5/2 D5/2 | F5/2 Bb5/2 | A5/3 r/1", 0.95, 12.0, 1.0);
    m.play(77, &f, put(-6.0).pan(0.1).room(0.5).echo(0.25));
    let t = m.line(24.0, tune, 1.0, 0.0, 0.98);
    m.lead(&t, put(-10.0).pan(-0.15).room(0.22).echo(0.2));
    m.lead(&up(&t, 12.0, 0.8), put(-14.0).pan(0.25).room(0.25).echo(0.2));
    m.play(61, &t, put(-9.0).room(0.3));
    m.finish(LOUD, true)
}

fn boss(d: &Desk) -> St {
    let mut m = Mix::new(d, 166.0, 32, 7);
    m.hall = 1.8;
    let r = ["E5", "E5", "F5", "E5", "E5", "G5", "F5", "B5"];
    let a = ["Em", "C", "Am", "B", "Em", "C", "F", "B"];
    let mut k = Kit::new();
    k.beat(&mut m, 0, 8, "X..x..X..x..X.x.", "....X.......X...", "", &[(46, "x...x...x...x...")]);
    k.beat(&mut m, 8, 8, "X.x.X.x.X.x.X.x.", "..x...x...x...x.", "", &[(51, "x...x...x...x...")]);
    k.beat(&mut m, 16, 8, "xxxxxxxxxxxxxxxx", "....X.......X...", "", &[(49, "x.......x.......")]);
    k.beat(&mut m, 24, 8, "X..x..X..x..X.x.", "....X.......X..o", "", &[(46, "x...x...x...x...")]);
    k.crash(&mut m, &[0, 8, 16, 24]).fill(&mut m, &[7, 15, 23, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -4.0, 0.15);
    let g = cat(vec![m.riff(0, &r, "XooXooXooXooX-X-", 40.0, 0.95), m.riff(8, &a, "X-ooX-ooX-ooX-oo", 40.0, 0.95), m.riff(16, &a, "X-------X-------", 40.0, 0.95), m.riff(24, &r, "XooXooXooXooX-X-", 40.0, 0.95)]);
    m.guitars(&g, 11.0, 1.0, put(-9.0).room(0.05));
    let bs = cat(vec![m.bass(0, &r, "rrrrrrrrrrrrr-r-", 28.0, 0.95), m.bass(8, &a, "r-rrr-rrr-rrr-rr", 28.0, 0.95), m.bass(16, &a, "r-r-r-r-r-r-r-r-", 28.0, 0.95), m.bass(24, &r, "rrrrrrrrrrrrr-r-", 28.0, 0.95)]);
    m.bass_guitar(&bs, put(-7.0).room(0.0).duck(0.25));
    let os = cat(vec![m.line(0.0, &["E5/.5 B5/.5 E5/.5 C6/.5 E5/.5 B5/.5 E5/.5 A5/.5 |"; 8].join(" "), 0.85, 0.0, 0.9), m.arp(8, &a, "0121012101210121", 64.0, 0.85, 0.9), m.arp(16, &a, "0121012101210121", 64.0, 0.85, 0.9), m.line(24.0, &["E5/.5 B5/.5 E5/.5 C6/.5 E5/.5 B5/.5 E5/.5 A5/.5 |"; 8].join(" "), 0.85, 0.0, 0.9)]);
    m.play(48, &os, put(-6.0).room(0.25));
    m.synth(&PLUCK, &os, put(-15.0).room(0.2).duck(0.3));
    let br = cat(vec![m.line(0.0, "E4+B4+E5/.75 r/3.25 | r/3 E4+B4+E5/.5 F4+C5+F5/.5 | F4+C5+F5/.75 r/3.25 | E4+B4+E5/2 r/2 | E4+B4+E5/.75 r/3.25 | G4+D5+G5/.75 r/3.25 | F4+C5+F5/.75 r/3.25 | B4+F#5+B5/3 r/1", 1.0, 0.0, 1.0), m.hold(16, &a, 52.0, 0.9, 3.8)]);
    m.play(61, &br, put(-6.0).room(0.35));
    let t = m.line(8.0, "B5/1.5 E5/.5 G5/1 F#5/1 | G5/1.5 E5/.5 C6/2 | C6/1 B5/.5 A5/.5 E5/1 A5/1 | B5/1 D#6/1 F#5/2 | E6/1.5 B5/.5 G5/1 B5/1 | C6/1.5 G5/.5 E6/2 | F6/1 E6/.5 C6/.5 A5/1 C6/1 | B5/1 D#6/1 F#6/2", 1.0, 0.0, 0.95);
    m.synth(&LEAD, &t, put(-10.5).room(0.22).echo(0.2));
    m.lead(&up(&t, -12.0, 0.9), put(-12.5).pan(-0.2).room(0.2));
    let t = m.line(16.0, "E5/3 F#5/.5 G5/.5 | G5/2 E5/2 | A5/3 B5/.5 C6/.5 | B5/2 F#5/2 | E6/3 D6/.5 B5/.5 | C6/2 G5/2 | A5/2 C6/2 | B5/1 D#6/1 F#6/1 B5/1", 1.0, 0.0, 1.0);
    m.lead(&t, put(-10.0).room(0.28).echo(0.28));
    let q = m.hold(16, &a, 55.0, 0.9, 4.0);
    m.play(52, &q, put(-7.0).room(0.5));
    m.finish(LOUD, true)
}

fn last_boss(d: &Desk) -> St {
    let mut m = Mix::new(d, 172.0, 40, 8);
    m.hall = 2.4;
    // the theme in C minor, faster and angrier
    let a = ["Cm", "Ab", "Eb", "Bb", "Cm", "Ab", "Fm", "G"];
    let b = ["Ab", "Bb", "Cm", "Cm", "Ab", "Bb", "G", "G"];
    let mut k = Kit::new();
    k.beat(&mut m, 0, 8, "X.......X.......", "", "", &[(49, "X...............")]);
    k.beat(&mut m, 8, 16, "X.xxX.xxX.xxX.xx", "....X.......X...", "", &[(46, "x...x...x...x...")]);
    k.beat(&mut m, 24, 8, "X.x...x.X.x...x.", "........X.......", "", &[(51, "x.x.x.x.x.x.x.x.")]);
    k.beat(&mut m, 32, 8, "xxxxxxxxxxxxxxxx", "....X.......X...", "", &[(49, "x.......x.......")]);
    k.crash(&mut m, &[8, 16, 24, 32, 36]).fill(&mut m, &[7, 15, 23, 31, 39]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -4.0, 0.18);
    let tk = cat(vec![m.hits(0, 8, 41, "X..x..x.X..x..x.|X..x..x.X.xxX.xx", 1.0), m.hits(24, 8, 41, "X.......X...x.x.", 1.0)]);
    m.play(116, &tk, put(-5.0).room(0.4));
    let g = cat(vec![m.riff(4, &a[4..], "oooooooooooooooo", 36.0, 0.8), m.riff(8, &a, "X-ooX-ooX-ooX-X-", 36.0, 0.95), m.riff(16, &a, "X-ooX-ooX-ooX-X-", 36.0, 0.95), m.riff(24, &b, "X-------X-------", 36.0, 0.95), m.riff(32, &a, "X-ooooooX-ooX-X-", 36.0, 0.95)]);
    m.guitars(&g, 11.0, 0.8, put(-9.5).room(0.06));
    let bs = cat(vec![m.bass(0, &a, "r-------r-------", 24.0, 0.8), m.bass(8, &a, "r-rrr-rrr-rrr-r-", 24.0, 0.95), m.bass(16, &a, "r-rrr-rrr-rrr-r-", 24.0, 0.95), m.bass(24, &b, "r-------r-----5-", 24.0, 0.95), m.bass(32, &a, "r-r-r-r-r-r-r-r-", 24.0, 0.95)]);
    m.bass_guitar(&bs, put(-7.0).room(0.0).duck(0.25));
    let os = cat(vec![m.arp(0, &a, "0121012101210121", 60.0, 0.85, 0.9), m.arp(8, &a, "0121012101210121", 60.0, 0.85, 0.9), m.arp(16, &a, "2343234323432343", 60.0, 0.85, 0.9), m.arp(32, &a, "2343234323432343", 60.0, 0.9, 0.9)]);
    m.play(48, &os, put(-5.0).room(0.25));
    let ch = cat(vec![m.hold(0, &a, 55.0, 0.95, 4.0), m.hold(16, &a, 55.0, 0.9, 4.0), m.hold(24, &b, 55.0, 1.0, 4.0), m.hold(32, &a, 55.0, 1.0, 4.0)]);
    m.play(52, &ch, put(-4.5).room(0.5));
    let q = m.hold(24, &b, 48.0, 0.8, 4.0);
    m.play(19, &q, put(-12.0).room(0.5));
    let t = m.line(8.0, THEME, 1.0, -4.0, 0.98);
    m.play(61, &t, put(-4.0).room(0.3));
    m.lead(&up(&t, 0.0, 0.9), put(-14.0).pan(-0.2).room(0.2));
    let t = m.line(16.0, THEME, 1.0, 8.0, 0.96);
    m.lead(&up(&t, 0.0, 1.0), put(-10.5).pan(-0.3).room(0.22).echo(0.18));
    m.lead(&third(&t, &C_MIN), put(-11.5).pan(0.3).room(0.22).echo(0.18));
    let t = m.line(24.0, BRIDGE, 1.0, -4.0, 1.0);
    m.play(61, &t, put(-5.0).room(0.35));
    m.synth(&LEAD, &up(&t, 12.0, 0.8), put(-15.0).room(0.4).echo(0.3));
    let t = m.line(32.0, THEME, 1.0, 8.0, 0.98);
    m.synth(&LEAD, &t, put(-12.0).pan(0.2).room(0.25).echo(0.2));
    m.lead(&t, put(-10.5).pan(-0.2).room(0.22).echo(0.2));
    m.play(61, &up(&t, -12.0, 1.0), put(-6.0).room(0.3));
    m.finish(LOUD, true)
}

fn power(d: &Desk) -> St {
    let mut m = Mix::new(d, 150.0, 8, 9);
    let a = ["E", "D", "A", "E", "C", "D", "E", "B"];
    let mut k = Kit::new();
    k.beat(&mut m, 0, 8, "X...X.x.X...X.x.", "....X.......X...", "xoxoxoxoxoxoxoxo", &[(46, "..x...x...x...x.")]);
    k.crash(&mut m, &[0, 4]).fill(&mut m, &[7]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -3.0, 0.16);
    let g = m.riff(0, &a, "X--X--X-X--X--X-", 40.0, 0.95);
    m.guitars(&g, 9.0, 1.0, put(-10.5).room(0.08));
    let bs = m.bass(0, &a, "r-rRr-rRr-rRr-rR", 28.0, 0.95);
    m.bass_guitar(&bs, put(-7.0).room(0.0).duck(0.4));
    m.synth(&BASS, &bs, put(-13.0).room(0.0).duck(0.7));
    let ar = m.arp(0, &a, "0123454301234543", 64.0, 0.85, 0.85);
    m.synth(&PLUCK, &ar, put(-12.0).pan(0.25).room(0.15).echo(0.25).duck(0.4));
    let st = cat(vec![m.arp(0, &a, "0--0--0-0--0--0-", 57.0, 0.8, 1.0), m.arp(0, &a, "1--1--1-1--1--1-", 57.0, 0.8, 1.0), m.arp(0, &a, "2--2--2-2--2--2-", 57.0, 0.8, 1.0)]);
    m.synth(&STAB, &st, put(-15.0).room(0.2).duck(0.4));
    let t = m.line(0.0, "E5/.75 G#5/.75 B5/.5 E6/1 B5/1 | D6/.75 A5/.75 F#5/.5 A5/2 | C#6/.75 A5/.75 E5/.5 A5/1 C#6/1 | B5/.75 G#5/.75 E5/.5 B5/2 | C6/.75 G5/.75 C6/.5 E6/1 C6/1 | D6/.75 A5/.75 D6/.5 F#6/2 | E6/.75 E6/.75 D6/.5 E6/.5 B5/.5 G#5/1 | F#5/.5 A5/.5 B5/.5 D#6/.5 F#6/2", 1.0, 0.0, 0.95);
    m.synth(&LEAD, &t, put(-10.0).pan(-0.15).room(0.18).echo(0.2));
    m.lead(&up(&t, -12.0, 0.95), put(-13.0).pan(0.2).room(0.18));
    m.finish(LOUD, true)
}

fn story(d: &Desk) -> St {
    let mut m = Mix::new(d, 84.0, 16, 10);
    m.hall = 3.2;
    let c = ["Em", "C", "G", "D", "Em", "C", "Am", "B", "G", "D", "Em", "C", "G", "D", "Am", "B"];
    let pic = m.arp(0, &c, "0.2.4.2.3.2.4.2.", 52.0, 0.7, 2.6);
    m.play(25, &pic, put(-4.0).pan(-0.25).room(0.3).echo(0.12));
    let pn = cat(vec![m.arp(0, &c, "0-------2-------", 48.0, 0.65, 1.0), m.arp(8, &c[8..], "4...5...4...3...", 60.0, 0.6, 3.0)]);
    m.play(0, &pn, put(-7.0).pan(0.2).room(0.35));
    let st = m.hold(4, &c[4..], 55.0, 0.6, 4.1);
    m.play(48, &st, put(-8.0).room(0.5));
    let q = m.hold(0, &c[..4], 55.0, 0.4, 4.1);
    m.play(48, &q, put(-13.0).room(0.5));
    let bs = m.bass(4, &c[4..], "r-------r-----5-", 28.0, 0.8);
    m.bass_guitar(&bs, put(-9.0).room(0.05));
    let mut k = Kit::new();
    k.beat(&mut m, 8, 8, "X......xX.......", "........x.......", "x.o.x.o.x.o.x.o.", &[]);
    k.crash(&mut m, &[8]);
    m.drums(128, &k.k, &k.s, &k.o, -8.0, 0.4);
    let t = m.line(0.0, THEME, 0.8, 0.0, 1.0);
    m.play(73, &t, put(-5.0).room(0.45).echo(0.2));
    let t = m.line(8.0, MAJOR, 0.9, 0.0, 1.0);
    m.lead(&t, put(-13.0).room(0.45).echo(0.3));
    m.play(48, &t, put(-7.0).room(0.4));
    m.finish(LOUD - 2.0, true)
}

fn ending(d: &Desk) -> St {
    let mut m = Mix::new(d, 128.0, 32, 11);
    m.hall = 2.6;
    let a = &MAJOR_CH[..];
    let b = ["C", "D", "Bm", "Em", "C", "D", "G", "D"];
    let mut k = Kit::new();
    k.beat(&mut m, 0, 32, "X.....x.X..x..x.", "....X.......X...", "", &[(46, "x.x.x.x.x.x.x.x.")]);
    k.crash(&mut m, &[0, 8, 16, 24]).fill(&mut m, &[7, 15, 23, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -3.5, 0.25);
    let ch: Vec<(usize, &[&str])> = vec![(0, a), (8, a), (16, &b), (24, a)];
    let (mut g, mut bs, mut pd, mut ar) = (vec![], vec![], vec![], vec![]);
    for (at, c) in &ch {
        g.extend(m.riff(*at, c, "X-----X-X---X---", 40.0, 0.9));
        bs.extend(m.bass(*at, c, "r.rrr.rRr.rrr.5R", 28.0, 0.95));
        pd.extend(m.hold(*at, c, 55.0, 0.75, 4.1));
        ar.extend(m.arp(*at, c, "0123423401234234", 67.0, 0.75, 0.8));
    }
    m.guitars(&g, 8.0, 0.6, put(-12.0).room(0.12));
    m.bass_guitar(&bs, put(-7.0).room(0.02).duck(0.4));
    m.play(48, &pd, put(-9.0).room(0.45));
    m.play(61, &pd[..pd.len()].iter().filter(|n| n.t > m.beat(63.9)).copied().collect::<Vec<_>>(), put(-11.0).room(0.4));
    m.synth(&PLUCK, &ar, put(-14.0).pan(0.2).room(0.25).echo(0.3).duck(0.4));
    let t = m.line(0.0, MAJOR, 0.95, 0.0, 0.98);
    m.synth(&LEAD, &t, put(-11.0).room(0.25).echo(0.22));
    let t = m.line(8.0, MAJOR, 1.0, 0.0, 0.98);
    m.lead(&t, put(-11.0).pan(-0.25).room(0.25).echo(0.2));
    m.lead(&third(&t, &E_MIN), put(-13.0).pan(0.25).room(0.25).echo(0.2));
    let t = m.line(16.0, "E5/1 G5/1 C6/2 | D6/1.5 C6/.5 A5/2 | B5/1.5 A5/.5 F#5/1 D5/1 | E5/1 G5/1 B5/2 | C6/1 E6/1 D6/1 C6/1 | D6/1 F#6/1 E6/1 D6/1 | D6/3 B5/1 | A5/1 B5/1 C6/1 D6/1", 0.95, 0.0, 1.0);
    m.play(61, &t, put(-5.0).room(0.35));
    m.synth(&LEAD, &t, put(-14.0).room(0.3).echo(0.3));
    let t = m.line(24.0, MAJOR, 1.0, 0.0, 0.98);
    m.lead(&t, put(-11.0).room(0.25).echo(0.2));
    m.play(61, &t, put(-7.0).room(0.3));
    m.synth(&LEAD, &up(&t, 12.0, 0.8), put(-16.0).room(0.3).echo(0.2));
    let q = m.hold(24, a, 60.0, 0.8, 4.0);
    m.play(52, &q, put(-9.0).room(0.5));
    m.finish(LOUD, true)
}

/// Menus and leaderboards: laid back, a clean beat under electric piano.
fn scores(d: &Desk) -> St {
    let mut m = Mix::new(d, 104.0, 16, 12);
    m.hall = 2.4;
    let a = ["Em7", "Cmaj7", "G", "D", "Em7", "Cmaj7", "Am7", "Bsus4"];
    let mut k = Kit::new();
    k.beat(&mut m, 0, 16, "X.....x.X.......", "....X.......X..o", "x.o.x.o.x.o.x.o.", &[]);
    k.crash(&mut m, &[0]).fill(&mut m, &[15]);
    m.drums(128, &k.k, &k.s, &k.o, -4.0, 0.22);
    let bs = cat(vec![m.bass(0, &a, "r..r..r.R.....5.", 28.0, 0.85), m.bass(8, &a, "r..r..r.R...r.5.", 28.0, 0.85)]);
    m.bass_guitar(&bs, put(-6.5).room(0.02).duck(0.4));
    let mut ep = vec![];
    for at in [0, 8] {
        for t in ["0--.0-..0---..0.", "1--.1-..1---..1.", "2--.2-..2---..2.", "3--.3-..3---..3."] {
            ep.extend(m.arp(at, &a, t, 55.0, 0.62, 1.0));
        }
    }
    m.play(4, &ep, put(-6.0).pan(0.1).room(0.25).echo(0.1));
    let ar = m.arp(8, &a, "0.2.4.5.4.2.3.1.", 67.0, 0.7, 0.9);
    m.synth(&PLUCK, &ar, put(-15.0).pan(-0.3).room(0.3).echo(0.4).duck(0.4));
    let t = m.line(0.0, "r/1 B4/.5 D5/.5 E5/1 G5/1 | E5/3 D5/.5 B4/.5 | D5/1.5 B4/.5 G4/2 | A4/1 F#4/1 A4/2 | r/1 B4/.5 D5/.5 E5/1 B5/1 | G5/3 E5/1 | A5/1.5 G5/.5 E5/1 C5/1 | E5/2 F#5/2", 0.8, 0.0, 1.0);
    m.play(27, &t, put(-4.0).pan(-0.1).room(0.3).echo(0.25));
    let t = m.line(8.0, THEME, 0.8, 0.0, 1.0);
    m.play(27, &t, put(-4.0).pan(-0.1).room(0.3).echo(0.25));
    m.finish(LOUD - 2.0, true)
}

/// Random mode, whichever world it's borrowing: a straight-ahead rocker in A.
fn random(d: &Desk) -> St {
    let mut m = Mix::new(d, 142.0, 32, 13);
    let a = ["Am", "F", "C", "G", "Am", "F", "Dm", "E"];
    let c = ["F", "G", "Am", "C", "F", "G", "E", "E"];
    let hook = "A5/.5 A5/.5 G5/.5 A5/.5 C6/1 A5/1 | F5/.5 A5/.5 C6/1 A5/2 | G5/.5 G5/.5 E5/.5 G5/.5 C6/1 B5/1 | D6/1.5 B5/.5 G5/2 | E6/.5 E6/.5 D6/.5 C6/.5 A5/2 | C6/1 A5/.5 F5/.5 A5/2 | D5/.5 F5/.5 A5/1 D6/1 C6/1 | B5/1 G#5/1 E5/2";
    let mut k = Kit::new();
    k.beat(&mut m, 0, 16, "X..x..x.X..x..x.", "....X.......X...", "x.x.x.x.x.x.x.x.", &[]);
    k.beat(&mut m, 16, 8, "X.......X.......", "....X.......X...", "", &[(51, "x.x.x.x.x.x.x.x.")]);
    k.beat(&mut m, 24, 8, "X..x..x.X..x..x.", "....X.......X..o", "", &[(46, "x.x.x.x.x.x.x.x.")]);
    k.crash(&mut m, &[0, 8, 16, 24]).fill(&mut m, &[7, 15, 23, 31]);
    m.drums(ROCK, &k.k, &k.s, &k.o, -3.5, 0.2);
    let g = cat(vec![m.riff(0, &a, "oooXoooXoooXoXX-", 40.0, 0.92), m.riff(8, &a, "X-oXo.oXX-oXo.X-", 40.0, 0.92), m.riff(16, &c, "X-------X---X---", 40.0, 0.92), m.riff(24, &a, "X-oXo.oXX-oXo.X-", 40.0, 0.95)]);
    m.guitars(&g, 9.0, 0.8, put(-10.5).room(0.08));
    let bs = cat(vec![m.bass(0, &a, "r-rrr-rrr-rrr-5-", 28.0, 0.95), m.bass(8, &a, "r-rrr-rrr-rrr-5-", 28.0, 0.95), m.bass(16, &c, "r-------r---r-5-", 28.0, 0.95), m.bass(24, &a, "r-rrr-rrr-rrr-5-", 28.0, 0.95)]);
    m.bass_guitar(&bs, put(-7.0).room(0.0).duck(0.35));
    let ar = cat(vec![m.arp(0, &a, "0.2.4.2.0.2.4.5.", 69.0, 0.75, 0.9), m.arp(16, &c, "0123456543212345", 64.0, 0.75, 0.8)]);
    m.synth(&PLUCK, &ar, put(-14.0).pan(0.25).room(0.2).echo(0.3).duck(0.4));
    let q = m.hold(16, &c, 55.0, 0.8, 4.0);
    m.play(48, &q, put(-9.0).room(0.4));
    let q = cat(vec![m.hold(8, &a, 57.0, 0.6, 4.0), m.hold(24, &a, 57.0, 0.6, 4.0)]);
    m.play(16, &q, put(-14.0).room(0.2));
    let t = m.line(8.0, hook, 0.95, 0.0, 0.95);
    m.lead(&t, put(-11.0).room(0.22).echo(0.22));
    let t = m.line(16.0, "C6/2 A5/1 F5/1 | B5/2 G5/1 D5/1 | C6/1.5 B5/.5 A5/1 E5/1 | G5/4 | A5/1 C6/1 F6/1 E6/1 | D6/1 B5/1 G5/1 B5/1 | E6/3 D6/1 | B5/1 G#5/1 B5/1 E6/1", 0.95, 0.0, 1.0);
    m.synth(&LEAD, &t, put(-11.0).room(0.3).echo(0.3));
    let t = m.line(24.0, hook, 1.0, 0.0, 0.95);
    m.lead(&t, put(-11.5).pan(-0.25).room(0.22).echo(0.2));
    m.synth(&LEAD, &t, put(-13.0).pan(0.25).room(0.25).echo(0.2));
    m.finish(LOUD, true)
}
