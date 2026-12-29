//! Renders the game's music and sound effects.
//!
//!   cargo run --release -- OUT_DIR [name...]
//!
//! Needs the FluidR3 soundfont (MIT licence), found at /usr/share/soundfonts or SF2=path.
mod dsp;
mod inst;
mod mix;
mod sfx;
mod songs;

use std::sync::Arc;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = std::path::PathBuf::from(args.first().expect("where to put the files"));
    std::fs::create_dir_all(&out).unwrap();
    let want = |n: &str| args.len() < 2 || args[1..].iter().any(|a| a == n || (a == "sfx" && n.starts_with("fx-")) || (a == "songs" && !n.starts_with("fx-")));
    let path = std::env::var("SF2").unwrap_or("/usr/share/soundfonts/FluidR3_GM.sf2".into());
    let font = Arc::new(rustysynth::SoundFont::new(&mut std::fs::File::open(&path).expect("the FluidR3 soundfont")).unwrap());
    if args.get(1).map_or(false, |a| a == "tune") {
        // one note at a time from each player, to check they're in tune
        for p in [40.0f32, 52.0, 64.0, 76.0] {
            let n = [inst::Note { t: 0.0, d: 2.0, p, v: 0.9, mute: false }];
            let len = (2.2 * dsp::SR) as usize;
            dsp::write_wav(&out.join(format!("tune-guitar-{p}.wav")), &{ let mut s = inst::guitars(&n, len, 2.0, 0.0, 1); s.gain(0.3); s });
            dsp::write_wav(&out.join(format!("tune-lead-{p}.wav")), &{ let mut s = inst::lead_guitar(&n, len, 1); s.gain(0.3); s });
            dsp::write_wav(&out.join(format!("tune-synth-{p}.wav")), &{ let mut s = inst::synth(&n, len, &inst::STAB, 1); s.gain(0.3); s });
        }
        return;
    }
    type Job = (String, Box<dyn Fn(&mix::Desk) -> dsp::St + Send + Sync>);
    let mut jobs: Vec<Job> = vec![];
    for (n, f) in songs::SONGS {
        if want(n) {
            jobs.push((n.to_string(), Box::new(f)));
        }
    }
    for (n, f) in sfx::SFX {
        let n = format!("fx-{n}");
        if want(&n) {
            jobs.push((n, Box::new(f)));
        }
    }
    let jobs = &jobs;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let log = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((name, f)) = jobs.get(i) else { break };
                let st = f(&mix::Desk { font: font.clone() });
                let peak = st.l.iter().chain(&st.r).fold(0.0f32, |a, b| a.max(b.abs()));
                assert!(st.l.iter().chain(&st.r).all(|x| x.is_finite()), "{name} has bad samples");
                log.lock().unwrap().push(format!("{name:<18} {:6.2} s  {:6.1} LUFS  peak {:.2}", st.len() as f32 / dsp::SR, dsp::loudness(&st), peak));
                dsp::write_wav(&out.join(format!("{name}.wav")), &st);
            });
        }
    });
    let mut l = log.into_inner().unwrap();
    l.sort();
    println!("{}", l.join("\n"));
}
