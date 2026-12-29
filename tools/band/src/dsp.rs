//! Filters, drive, room, delay, compression and loudness.

pub const SR: f32 = 44100.0;

#[derive(Clone)]
pub struct St {
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

impl St {
    pub fn new(n: usize) -> St {
        St { l: vec![0.0; n], r: vec![0.0; n] }
    }
    pub fn mono(v: Vec<f32>) -> St {
        St { l: v.clone(), r: v }
    }
    pub fn len(&self) -> usize {
        self.l.len()
    }
    pub fn add(&mut self, o: &St, g: f32, pan: f32) {
        // equal power, unity in the middle
        let a = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (gl, gr) = (a.cos() * std::f32::consts::SQRT_2 * g, a.sin() * std::f32::consts::SQRT_2 * g);
        for i in 0..self.len().min(o.len()) {
            self.l[i] += o.l[i] * gl;
            self.r[i] += o.r[i] * gr;
        }
    }
    pub fn each(&mut self, mut f: impl FnMut(&mut Vec<f32>)) -> &mut Self {
        f(&mut self.l);
        f(&mut self.r);
        self
    }
    pub fn gain(&mut self, g: f32) -> &mut Self {
        self.each(|v| v.iter_mut().for_each(|x| *x *= g))
    }
    /// wider (above 1) or narrower
    pub fn width(&mut self, w: f32) -> &mut Self {
        for i in 0..self.len() {
            let (m, s) = ((self.l[i] + self.r[i]) * 0.5, (self.l[i] - self.r[i]) * 0.5 * w);
            self.l[i] = m + s;
            self.r[i] = m - s;
        }
        self
    }
}

pub fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn bi(&mut self) -> f32 {
        self.next() * 2.0 - 1.0
    }
}

/// A standard two-pole filter.
#[derive(Clone, Copy)]
pub struct Bq {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Bq {
    fn mk(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Bq {
        Bq { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [0.0; 2] }
    }
    fn wa(f: f32, q: f32) -> (f32, f32) {
        let w = std::f32::consts::TAU * (f / SR).min(0.49);
        (w.cos(), w.sin() / (2.0 * q))
    }
    pub fn lp(f: f32, q: f32) -> Bq {
        let (c, a) = Self::wa(f, q);
        Self::mk((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }
    pub fn hp(f: f32, q: f32) -> Bq {
        let (c, a) = Self::wa(f, q);
        Self::mk((1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a)
    }
    pub fn bp(f: f32, q: f32) -> Bq {
        let (c, a) = Self::wa(f, q);
        Self::mk(a, 0.0, -a, 1.0 + a, -2.0 * c, 1.0 - a)
    }
    pub fn peak(f: f32, q: f32, g: f32) -> Bq {
        let (c, a) = Self::wa(f, q);
        let k = 10f32.powf(g / 40.0);
        Self::mk(1.0 + a * k, -2.0 * c, 1.0 - a * k, 1.0 + a / k, -2.0 * c, 1.0 - a / k)
    }
    pub fn high(f: f32, g: f32) -> Bq {
        let (c, a) = Self::wa(f, 0.707);
        let k = 10f32.powf(g / 40.0);
        let s = 2.0 * k.sqrt() * a;
        Self::mk(k * ((k + 1.0) + (k - 1.0) * c + s), -2.0 * k * ((k - 1.0) + (k + 1.0) * c), k * ((k + 1.0) + (k - 1.0) * c - s), (k + 1.0) - (k - 1.0) * c + s, 2.0 * ((k - 1.0) - (k + 1.0) * c), (k + 1.0) - (k - 1.0) * c - s)
    }
    pub fn low(f: f32, g: f32) -> Bq {
        let (c, a) = Self::wa(f, 0.707);
        let k = 10f32.powf(g / 40.0);
        let s = 2.0 * k.sqrt() * a;
        Self::mk(k * ((k + 1.0) - (k - 1.0) * c + s), 2.0 * k * ((k - 1.0) - (k + 1.0) * c), k * ((k + 1.0) - (k - 1.0) * c - s), (k + 1.0) + (k - 1.0) * c + s, -2.0 * ((k - 1.0) + (k + 1.0) * c), (k + 1.0) + (k - 1.0) * c - s)
    }
    pub fn go(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
    pub fn run(mut self, v: &mut [f32]) {
        v.iter_mut().for_each(|x| *x = self.go(*x));
    }
}

/// A guitar amp and speaker: trims the lows, clips in two stages at four times the rate
/// (so the clipping doesn't alias), then a closed-back cabinet.
pub fn amp(v: &mut Vec<f32>, drive: f32, bright: f32) {
    Bq::hp(95.0, 0.7).run(v);
    Bq::peak(720.0, 0.7, 5.0).run(v);
    let mut last = 0.0f32;
    // a steep pair of filters on the way back down
    let (mut f1, mut f2) = (Bq::lp(SR * 0.105, 0.54), Bq::lp(SR * 0.105, 1.3));
    let mut dc = Bq::hp(20.0, 0.7);
    for x in v.iter_mut() {
        let mut y = 0.0;
        for k in 1..=4 {
            let u = last + (*x - last) * k as f32 / 4.0;
            let a = (u * drive).tanh();
            // the second stage leans to one side, as valves do
            let b = (a * 2.6 + 0.18).tanh() - 0.178;
            y = f2.go(f1.go(b));
        }
        last = *x;
        *x = dc.go(y);
    }
    Bq::hp(78.0, 0.9).run(v);
    Bq::peak(118.0, 1.1, 3.5).run(v);
    Bq::peak(430.0, 0.9, -4.0).run(v);
    Bq::peak(2300.0, 0.9, 3.0 + bright).run(v);
    Bq::lp(4700.0 + bright * 250.0, 0.85).run(v);
    Bq::lp(6200.0, 0.6).run(v);
}

pub fn drive(v: &mut [f32], k: f32) {
    let g = 1.0 / k.tanh();
    v.iter_mut().for_each(|x| *x = (*x * k).tanh() * g);
}

/// A hall: early taps into eight cross-fed delay lines.
pub fn hall(i: &St, secs: f32, damp: f32, pre: f32) -> St {
    let lens = [1687usize, 1949, 2269, 2557, 2879, 3217, 3547, 3907];
    let mut lines: Vec<Vec<f32>> = lens.iter().map(|n| vec![0.0; *n]).collect();
    let mut at = [0usize; 8];
    let mut lo = [0.0f32; 8];
    let g: Vec<f32> = lens.iter().map(|n| 10f32.powf(-3.0 * *n as f32 / SR / secs)).collect();
    let pre = (pre * SR) as usize;
    let mut o = St::new(i.len());
    // four little echoes smear the sound before the tank
    let ap = [(142usize, 0.72f32), (379, 0.70), (107, 0.68), (277, 0.66)];
    let mut abuf: Vec<[Vec<f32>; 2]> = ap.iter().map(|(n, _)| [vec![0.0; *n], vec![0.0; *n + 13]]).collect();
    let mut hp = [Bq::hp(170.0, 0.7), Bq::hp(170.0, 0.7)];
    for n in 0..i.len() {
        let mut x = if n >= pre { [i.l[n - pre], i.r[n - pre]] } else { [0.0; 2] };
        for c in 0..2 {
            x[c] = hp[c].go(x[c]);
            for (k, (_, a)) in ap.iter().enumerate() {
                let b = &mut abuf[k][c];
                let m = b.len();
                let d = b[n % m];
                let y = d - a * x[c];
                b[n % m] = x[c] + a * y;
                x[c] = y;
            }
        }
        let mut t = [0.0f32; 8];
        for k in 0..8 {
            let d = lines[k][at[k]];
            lo[k] += (d - lo[k]) * (1.0 - damp);
            t[k] = lo[k] * g[k];
        }
        // a Householder mix keeps every line feeding every other
        let s = t.iter().sum::<f32>() * 0.25;
        for k in 0..8 {
            lines[k][at[k]] = t[k] - s + x[k % 2] * 0.35;
            at[k] = (at[k] + 1) % lens[k];
        }
        o.l[n] = t[0] - t[2] + t[4] - t[7];
        o.r[n] = t[1] - t[3] + t[5] - t[6];
    }
    o
}

/// Echoes that swap sides and lose their top end.
pub fn echo(i: &St, time: f32, back: f32) -> St {
    let n = (time * SR) as usize;
    let mut o = St::new(i.len());
    let (mut fl, mut fr) = (Bq::lp(3200.0, 0.6), Bq::lp(3200.0, 0.6));
    for k in n..i.len() {
        let l = (i.l[k - n] + i.r[k - n]) * 0.5 + o.r[k - n] * back;
        let r = o.l[k - n] * back.max(0.6);
        o.l[k] = fl.go(l);
        o.r[k] = fr.go(r);
    }
    o
}

/// Compressor on both sides together. `key` (if any) is what it listens to.
pub fn squeeze(s: &mut St, key: Option<&[f32]>, thresh: f32, ratio: f32, att: f32, rel: f32, makeup: f32) {
    let (a, r) = ((-1.0 / (att * SR)).exp(), (-1.0 / (rel * SR)).exp());
    let mut e = 0.0f32;
    let m = db(makeup);
    // round the loop twice, so the start already knows how the end sounded
    for pass in 0..2 {
        for i in 0..s.len() {
            let x = match key {
                Some(k) => k.get(i).copied().unwrap_or(0.0).abs(),
                None => s.l[i].abs().max(s.r[i].abs()),
            };
            let k = if x > e { a } else { r };
            e = x + (e - x) * k;
            if pass == 1 {
                let over = 20.0 * (e.max(1e-6)).log10() - thresh;
                // a soft knee, six decibels wide
                let over = if over <= -3.0 { 0.0 } else if over < 3.0 { (over + 3.0).powi(2) / 12.0 } else { over };
                let g = db(-over * (1.0 - 1.0 / ratio)) * m;
                s.l[i] *= g;
                s.r[i] *= g;
            }
        }
    }
}

/// Nothing gets past `ceil`: looks 3 ms ahead and turns down smoothly.
pub fn limit(s: &mut St, ceil: f32, looped: bool) {
    let n = s.len();
    let look = (0.003 * SR) as usize;
    let need: Vec<f32> = (0..n).map(|i| (ceil / s.l[i].abs().max(s.r[i].abs()).max(1e-6)).min(1.0)).collect();
    let mut low = vec![1.0f32; n];
    // the lowest gain wanted in the next few milliseconds
    let mut q: std::collections::VecDeque<usize> = Default::default();
    let total = if looped { n + look } else { n };
    for j in 0..total + look {
        let v = |j: usize| if j < n { need[j] } else if looped { need[j % n] } else { 1.0 };
        while q.back().map_or(false, |b| v(*b) >= v(j)) {
            q.pop_back();
        }
        q.push_back(j);
        if j >= look {
            let i = j - look;
            while q.front().map_or(false, |f| *f < i) {
                q.pop_front();
            }
            if i < n {
                low[i] = v(*q.front().unwrap());
            }
        }
    }
    let rel = (-1.0 / (0.09 * SR)).exp();
    let att = (-1.0 / (0.0007 * SR)).exp();
    let mut g = 1.0f32;
    for pass in 0..2 {
        for i in 0..n {
            g = if low[i] < g { low[i] + (g - low[i]) * att } else { low[i] + (g - low[i]) * rel };
            if pass == 1 {
                s.l[i] = (s.l[i] * g).clamp(-ceil, ceil);
                s.r[i] = (s.r[i] * g).clamp(-ceil, ceil);
            }
        }
    }
}

/// Loudness the way broadcasters measure it (roughly: K-weighted, quiet parts ignored).
pub fn loudness(s: &St) -> f32 {
    let mut p = s.clone();
    p.each(|v| {
        Bq::high(1500.0, 4.0).run(v);
        Bq::hp(38.0, 0.5).run(v);
    });
    let w = (0.4 * SR) as usize;
    let mut b: Vec<f32> = vec![];
    let mut i = 0;
    while i + w / 2 <= p.len() {
        let e = (i + w).min(p.len());
        let sum: f32 = (i..e).map(|k| p.l[k] * p.l[k] + p.r[k] * p.r[k]).sum();
        b.push(sum / (e - i) as f32);
        i += w / 4;
    }
    let lufs = |m: f32| -0.691 + 10.0 * m.max(1e-12).log10();
    b.retain(|m| lufs(*m) > -70.0);
    if b.is_empty() {
        return -99.0;
    }
    let mean = b.iter().sum::<f32>() / b.len() as f32;
    b.retain(|m| lufs(*m) > lufs(mean) - 10.0);
    lufs(b.iter().sum::<f32>() / b.len() as f32)
}

pub fn write_wav(path: &std::path::Path, s: &St) {
    let n = s.len();
    let mut b = Vec::with_capacity(44 + n * 4);
    b.extend(b"RIFF");
    b.extend((36 + n as u32 * 4).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(44100u32.to_le_bytes());
    b.extend((44100u32 * 4).to_le_bytes());
    b.extend(4u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((n as u32 * 4).to_le_bytes());
    let mut d = Rng(0x1234_5678_9ABC);
    for i in 0..n {
        for v in [s.l[i], s.r[i]] {
            let x = v * 32767.0 + (d.next() - d.next()) * 0.5;
            b.extend((x.round().clamp(-32767.0, 32767.0) as i16).to_le_bytes());
        }
    }
    std::fs::write(path, b).unwrap();
}
