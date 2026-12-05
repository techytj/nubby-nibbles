//! Maze layout, the symmetric maze generator and the neon wall outline geometry.

pub const W: i32 = 28;
pub const H: i32 = 31;

/// Door of the chasers' pen and the spot right above it.
pub const DOOR_X0: i32 = 13;
pub const DOOR_Y: i32 = 12;
pub const PEN_EXIT_X: f32 = 14.0;
pub const PEN_EXIT_Y: f32 = 11.5;
pub const PEN_MID_Y: f32 = 14.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Wall,
    Path,
    Tunnel,
    Door,
    Pen,
}

#[derive(Clone, Copy, Debug)]
pub enum FillPiece {
    /// x0, y0, x1, y1 in tile units
    Rect(f32, f32, f32, f32),
    /// fan from an apex through a quarter arc: apex x, y, arc centre x, y, radius, start angle
    Fan(f32, f32, f32, f32, f32, f32),
    /// quarter ring: centre x, y, inner radius, outer radius, start angle
    Ring(f32, f32, f32, f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub enum WallPiece {
    /// line in tile units
    Line(f32, f32, f32, f32),
    /// quarter arc: centre, radius, start angle (radians), sweep is +PI/2
    Arc(f32, f32, f32, f32),
    Dot(f32, f32),
}

#[derive(Clone)]
pub struct Maze {
    pub tiles: Vec<Tile>,
    /// 0 none, 1 dot, 2 power pellet
    pub dots: Vec<u8>,
    pub total_dots: usize,
    pub tunnel_rows: Vec<i32>,
    pub player_row: i32,
    pub walls: Vec<WallPiece>,
    pub seed: u64,
    /// false only if the generator fell back to the plain uncarved lattice
    pub carved: bool,
    /// steps from each corridor tile to the pen door (for returning eyes)
    pub home: Vec<u16>,
    /// solid tint inside closed wall blocks, bounded exactly by the rounded outline
    pub fills: Vec<FillPiece>,
    /// rounded caps at the free ends of outline strokes: x, y, outward dx, dy
    pub caps: Vec<(f32, f32, f32, f32)>,
}

pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03 | 1)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn range(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn float(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

impl Maze {
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if y < 0 || y >= H {
            return Tile::Wall;
        }
        if x < 0 || x >= W {
            return if self.tunnel_rows.contains(&y) { Tile::Tunnel } else { Tile::Wall };
        }
        self.tiles[(y * W + x) as usize]
    }
    /// Walkable for the hero and for chasers roaming the maze.
    pub fn open(&self, x: i32, y: i32) -> bool {
        matches!(self.tile(x, y), Tile::Path | Tile::Tunnel)
    }
    pub fn dot(&self, x: i32, y: i32) -> u8 {
        if x < 0 || x >= W || y < 0 || y >= H {
            return 0;
        }
        self.dots[(y * W + x) as usize]
    }
    pub fn take_dot(&mut self, x: i32, y: i32) -> u8 {
        if x < 0 || x >= W || y < 0 || y >= H {
            return 0;
        }
        let i = (y * W + x) as usize;
        let d = self.dots[i];
        self.dots[i] = 0;
        d
    }
    pub fn dots_left(&self) -> usize {
        self.dots.iter().filter(|&&d| d > 0).count()
    }
}

// ---------------------------------------------------------------------------
// Generator: a lattice of junctions on the left half, mirrored to the right.
// Edges are removed at random while every junction keeps at least two exits
// (no dead ends) and the whole maze stays connected.
// ---------------------------------------------------------------------------

struct Graph {
    rows: Vec<i32>,
    cols: [i32; 8],
    h: Vec<[bool; 7]>,      // h[r][c]: edge between col c and c+1
    v: Vec<[bool; 8]>,      // v[r][c]: edge between row r and r+1
    wrap: Vec<bool>,        // tunnel at row r (left col 0 <-> right col 7)
}

/// Fewest corridors between the top and bottom of the maze across any line
/// (2 per side), and across the two lines beside the pen (2 per side).
pub const MIN_CROSSINGS: usize = 4;
pub const MIN_CROSSINGS_PEN: usize = 4;
/// How much later passages along a row are considered for removal than
/// passages between rows (higher = flatter, wider wall blocks).
const H_EDGE_WEIGHT: f32 = 2.2;
/// Most bends without a junction away from the outer ring (both sides).
pub const MAX_INNER_CORNERS: usize = 4;
/// Fewest links between the outer columns and the middle of each half.
pub const MIN_SIDE_LINKS: usize = 3;
/// Longest corridor (tiles) allowed between two junctions.
pub const MAX_RUN: i32 = 14;

const HOUSE_RI: usize = 4; // row index of the pen's middle row (y = 14)

impl Graph {
    fn node(&self, r: usize, c: usize) -> bool {
        !(r == HOUSE_RI && (c == 3 || c == 4))
    }
    fn degree(&self, r: usize, c: usize) -> usize {
        let mut d = 0;
        if c > 0 && self.h[r][c - 1] {
            d += 1;
        }
        if c < 7 && self.h[r][c] {
            d += 1;
        }
        if r > 0 && self.v[r - 1][c] {
            d += 1;
        }
        if r + 1 < self.rows.len() && self.v[r][c] {
            d += 1;
        }
        if (c == 0 || c == 7) && self.wrap[r] {
            d += 1;
        }
        d
    }
    fn connected(&self) -> bool {
        let n = self.rows.len();
        let mut seen = vec![[false; 8]; n];
        let start = (0usize, 0usize);
        let mut stack = vec![start];
        seen[0][0] = true;
        while let Some((r, c)) = stack.pop() {
            let mut push = |rr: usize, cc: usize, st: &mut Vec<(usize, usize)>| {
                if !seen[rr][cc] {
                    seen[rr][cc] = true;
                    st.push((rr, cc));
                }
            };
            if c > 0 && self.h[r][c - 1] {
                push(r, c - 1, &mut stack);
            }
            if c < 7 && self.h[r][c] {
                push(r, c + 1, &mut stack);
            }
            if r > 0 && self.v[r - 1][c] {
                push(r - 1, c, &mut stack);
            }
            if r + 1 < n && self.v[r][c] {
                push(r + 1, c, &mut stack);
            }
            if c == 0 && self.wrap[r] {
                push(r, 7, &mut stack);
            }
            if c == 7 && self.wrap[r] {
                push(r, 0, &mut stack);
            }
        }
        for r in 0..n {
            for c in 0..8 {
                if self.node(r, c) && self.degree(r, c) > 0 && !seen[r][c] {
                    return false;
                }
            }
        }
        true
    }
    /// Every corridor lies on a loop: removing any single passage leaves the
    /// maze connected, so the hero always has a second way out of any area.
    fn no_bridges(&mut self) -> bool {
        let n = self.rows.len();
        for r in 0..n {
            for c in 0..8 {
                if c < 7 && self.h[r][c] {
                    self.h[r][c] = false;
                    let ok = self.connected();
                    self.h[r][c] = true;
                    if !ok {
                        return false;
                    }
                }
                if r + 1 < n && self.v[r][c] {
                    self.v[r][c] = false;
                    let ok = self.connected();
                    self.v[r][c] = true;
                    if !ok {
                        return false;
                    }
                }
            }
            if self.wrap[r] {
                self.wrap[r] = false;
                let ok = self.connected();
                self.wrap[r] = true;
                if !ok {
                    return false;
                }
            }
        }
        true
    }

    /// Neighbouring junctions with the corridor length (in tiles) to each.
    fn nbrs(&self, r: usize, c: usize) -> Vec<(usize, usize, i32)> {
        let mut out = Vec::new();
        if c > 0 && self.h[r][c - 1] {
            out.push((r, c - 1, self.cols[c] - self.cols[c - 1]));
        }
        if c < 7 && self.h[r][c] {
            out.push((r, c + 1, self.cols[c + 1] - self.cols[c]));
        }
        if r > 0 && self.v[r - 1][c] {
            out.push((r - 1, c, self.rows[r] - self.rows[r - 1]));
        }
        if r + 1 < self.rows.len() && self.v[r][c] {
            out.push((r + 1, c, self.rows[r + 1] - self.rows[r]));
        }
        if self.wrap[r] && (c == 0 || c == 7) {
            out.push((r, 7 - c, 3)); // out through the tunnel and back in
        }
        out
    }

    /// Longest stretch of corridor (tiles) with no side turning, i.e. between
    /// two junctions that have three or more exits.
    fn max_run(&self) -> i32 {
        let n = self.rows.len();
        let mut longest = 0;
        let mut visited = vec![[false; 8]; n];
        for r in 0..n {
            for c in 0..8 {
                if !self.node(r, c) || self.degree(r, c) < 3 {
                    continue;
                }
                for (nr, nc, len) in self.nbrs(r, c) {
                    let (mut pr, mut pc, mut cr, mut cc, mut total) = (r, c, nr, nc, len);
                    let mut steps = 0;
                    while self.degree(cr, cc) == 2 && steps < 64 {
                        visited[cr][cc] = true;
                        let next = self.nbrs(cr, cc).into_iter().find(|&(a, b, _)| (a, b) != (pr, pc));
                        let Some((a, b, l)) = next else { break };
                        pr = cr;
                        pc = cc;
                        cr = a;
                        cc = b;
                        total += l;
                        steps += 1;
                    }
                    longest = longest.max(total);
                }
            }
        }
        // a ring with no junction at all would be one endless corridor
        for r in 0..n {
            for c in 0..8 {
                if self.node(r, c) && self.degree(r, c) == 2 && !visited[r][c] {
                    return i32::MAX;
                }
            }
        }
        longest
    }

    /// Fewest corridors joining the part of the maze above any junction row
    /// to the part below it, and fewest joining the outer part of a half to
    /// the inner part (tunnels count, as they lead round to the other side).
    fn min_cuts(&self) -> (usize, usize) {
        let n = self.rows.len();
        // beside the pen two columns are blocked, so those lines need fewer
        let across = (0..n - 1)
            .map(|r| {
                let k = self.v[r].iter().filter(|&&e| e).count();
                if r + 1 == HOUSE_RI || r == HOUSE_RI { k + (MIN_CROSSINGS - MIN_CROSSINGS_PEN) } else { k }
            })
            .min()
            .unwrap_or(0);
        let wraps = self.wrap.iter().filter(|&&w| w).count();
        let side = (0..3).map(|c| (0..n).filter(|&r| self.h[r][c]).count() + wraps).min().unwrap_or(0);
        (across, side)
    }

    /// Open enough to escape: plenty of routes between the top and bottom and
    /// between the edges and the middle, and no long corridor without a turning.
    fn open_enough(&self) -> bool {
        let (across, side) = self.min_cuts();
        across >= MIN_CROSSINGS && side >= MIN_SIDE_LINKS && self.max_run() <= MAX_RUN && self.inner_corners() <= MAX_INNER_CORNERS
    }

    /// Bends with no junction away from the outer ring. A few are fine; many
    /// make winding single-file passages that are easy to get cornered in.
    fn inner_corners(&self) -> usize {
        let n = self.rows.len();
        let mut k = 0;
        for r in 1..n - 1 {
            for c in 1..7 {
                if !self.node(r, c) || self.degree(r, c) != 2 {
                    continue;
                }
                let horiz = (c > 0 && self.h[r][c - 1]) as u8 + (c < 7 && self.h[r][c]) as u8;
                if horiz == 1 {
                    k += 1;
                }
            }
        }
        k
    }

    fn ok_degrees(&self) -> bool {
        for r in 0..self.rows.len() {
            for c in 0..8 {
                if self.node(r, c) && self.degree(r, c) < 2 {
                    return false;
                }
            }
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq)]
enum EdgeRef {
    H(usize, usize),
    V(usize, usize),
}

fn set_edge(g: &mut Graph, e: EdgeRef, val: bool) {
    match e {
        EdgeRef::H(r, c) => {
            g.h[r][c] = val;
            g.h[r][6 - c] = val;
        }
        EdgeRef::V(r, c) => {
            g.v[r][c] = val;
            g.v[r][7 - c] = val;
        }
    }
}

pub fn generate(seed: u64) -> Maze {
    let mut rng = Rng::new(seed);
    for _ in 0..64 {
        if let Some(m) = try_generate(&mut rng, seed, true) {
            return m;
        }
    }
    let mut m = try_generate(&mut rng, seed, false).expect("lattice maze is always valid");
    m.carved = false;
    m
}

fn try_generate(rng: &mut Rng, seed: u64, carve: bool) -> Option<Maze> {
    let tops: [[i32; 4]; 3] = [[1, 4, 8, 11], [1, 5, 8, 11], [1, 4, 7, 11]];
    let bottoms: [&[i32]; 3] = [&[17, 20, 23, 26, 29], &[17, 21, 25, 29], &[17, 20, 24, 29]];
    let mut rows: Vec<i32> = tops[rng.range(3)].to_vec();
    rows.push(14);
    rows.extend_from_slice(bottoms[rng.range(3)]);
    let n = rows.len();
    let b = [4, 5, 6][rng.range(3)];
    let cols = [1, b, 9, 12, 15, 18, 27 - b, 26];
    let player_ri = HOUSE_RI + 3; // second junction row below the pen

    let mut g = Graph { rows: rows.clone(), cols, h: vec![[false; 7]; n], v: vec![[false; 8]; n], wrap: vec![false; n] };
    for r in 0..n {
        for c in 0..7 {
            g.h[r][c] = g.node(r, c) && g.node(r, c + 1);
        }
        if r + 1 < n {
            for c in 0..8 {
                g.v[r][c] = g.node(r, c) && g.node(r + 1, c);
            }
        }
    }
    // vertical edges through the pen are impossible
    for c in [3usize, 4] {
        g.v[HOUSE_RI - 1][c] = false;
        g.v[HOUSE_RI][c] = false;
    }

    // tunnels
    let mut tunnel_ri: Vec<usize> = Vec::new();
    let cands = [2usize, 3, 4, 5, 6];
    let first = if rng.float() < 0.5 { 4 } else { cands[rng.range(cands.len())] };
    tunnel_ri.push(first);
    if rng.float() < 0.8 {
        let opts: Vec<usize> = cands.iter().copied().filter(|&r| (r as i32 - first as i32).abs() >= 2).collect();
        if !opts.is_empty() {
            tunnel_ri.push(opts[rng.range(opts.len())]);
        }
    }
    let mut forced: Vec<EdgeRef> = vec![
        EdgeRef::H(HOUSE_RI - 1, 2),
        EdgeRef::H(HOUSE_RI - 1, 3),
        EdgeRef::H(HOUSE_RI + 1, 2),
        EdgeRef::H(HOUSE_RI + 1, 3),
        EdgeRef::V(HOUSE_RI - 1, 2),
        EdgeRef::V(HOUSE_RI, 2),
        EdgeRef::H(player_ri, 3),
    ];
    for &t in &tunnel_ri {
        g.wrap[t] = true;
        set_edge(&mut g, EdgeRef::V(t - 1, 0), false);
        set_edge(&mut g, EdgeRef::V(t, 0), false);
        forced.push(EdgeRef::H(t, 0));
    }
    if !g.ok_degrees() {
        return None;
    }

    if carve {
        let mut cand: Vec<EdgeRef> = Vec::new();
        for r in 0..n {
            for c in 0..4 {
                if g.h[r][c] && !forced.contains(&EdgeRef::H(r, c)) {
                    cand.push(EdgeRef::H(r, c));
                }
                if r + 1 < n && g.v[r][c] && !forced.contains(&EdgeRef::V(r, c)) {
                    cand.push(EdgeRef::V(r, c));
                }
            }
        }
        // random order, but passages between rows go first: removing those
        // makes wide, flat wall blocks and long side-to-side runs (the open,
        // flowing feel of the classic sequel's mazes) rather than tall
        // single-file columns
        let mut keyed: Vec<(f32, EdgeRef)> = cand
            .into_iter()
            .map(|e| {
                let k = rng.float();
                (if matches!(e, EdgeRef::V(..)) { k } else { k * H_EDGE_WEIGHT }, e)
            })
            .collect();
        keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let cand: Vec<EdgeRef> = keyed.into_iter().map(|(_, e)| e).collect();
        let frac = 0.26 + rng.float() * 0.14;
        let target = (cand.len() as f32 * frac).round() as usize;
        let mut removed = 0;
        for e in cand {
            if removed >= target {
                break;
            }
            set_edge(&mut g, e, false);
            if g.ok_degrees() && g.open_enough() && g.connected() && g.no_bridges() {
                removed += 1;
            } else {
                set_edge(&mut g, e, true);
            }
        }
    }
    if !g.connected() || !g.ok_degrees() || !g.no_bridges() || !g.open_enough() {
        return None;
    }

    let m = rasterize(&g, &tunnel_ri, rows[player_ri], seed);
    if validate(&m) {
        Some(m)
    } else {
        None
    }
}

fn rasterize(g: &Graph, tunnel_ri: &[usize], player_row: i32, seed: u64) -> Maze {
    let mut tiles = vec![Tile::Wall; (W * H) as usize];
    let set = |t: &mut Vec<Tile>, x: i32, y: i32, v: Tile| {
        if x >= 0 && x < W && y >= 0 && y < H {
            t[(y * W + x) as usize] = v;
        }
    };
    let n = g.rows.len();
    for r in 0..n {
        for c in 0..8 {
            if g.node(r, c) && g.degree(r, c) > 0 {
                set(&mut tiles, g.cols[c], g.rows[r], Tile::Path);
            }
        }
        for c in 0..7 {
            if g.h[r][c] {
                for x in g.cols[c]..=g.cols[c + 1] {
                    set(&mut tiles, x, g.rows[r], Tile::Path);
                }
            }
        }
        if r + 1 < n {
            for c in 0..8 {
                if g.v[r][c] {
                    for y in g.rows[r]..=g.rows[r + 1] {
                        set(&mut tiles, g.cols[c], y, Tile::Path);
                    }
                }
            }
        }
    }
    let mut tunnel_rows = Vec::new();
    for &t in tunnel_ri {
        let y = g.rows[t];
        tunnel_rows.push(y);
        for x in 0..g.cols[1] {
            set(&mut tiles, x, y, Tile::Tunnel);
            set(&mut tiles, W - 1 - x, y, Tile::Tunnel);
        }
    }
    // the pen
    for y in 12..=16 {
        for x in 10..=17 {
            set(&mut tiles, x, y, Tile::Wall);
        }
    }
    for y in 13..=15 {
        for x in 11..=16 {
            set(&mut tiles, x, y, Tile::Pen);
        }
    }
    set(&mut tiles, DOOR_X0, DOOR_Y, Tile::Door);
    set(&mut tiles, DOOR_X0 + 1, DOOR_Y, Tile::Door);

    finish(tiles, tunnel_rows, player_row, seed)
}

fn finish(tiles: Vec<Tile>, tunnel_rows: Vec<i32>, player_row: i32, seed: u64) -> Maze {
    let mut dots = vec![0u8; (W * H) as usize];
    for y in 0..H {
        for x in 0..W {
            let t = tiles[(y * W + x) as usize];
            if t != Tile::Path {
                continue;
            }
            let middle = (9..=19).contains(&y) && (7..=20).contains(&x);
            let start = y == player_row && (x == 13 || x == 14);
            if !middle && !start {
                dots[(y * W + x) as usize] = 1;
            }
        }
    }
    // power pellets near the four corners (left half then mirrored)
    for (tx, ty) in [(1.0f32, 3.0f32), (1.0, 23.0)] {
        let mut best: Option<(f32, i32, i32)> = None;
        for y in 0..H {
            for x in 0..W / 2 {
                if dots[(y * W + x) as usize] == 1 {
                    let d = (x as f32 - tx).powi(2) + (y as f32 - ty).powi(2);
                    if best.map_or(true, |b| d < b.0) {
                        best = Some((d, x, y));
                    }
                }
            }
        }
        if let Some((_, x, y)) = best {
            dots[(y * W + x) as usize] = 2;
            dots[(y * W + (W - 1 - x)) as usize] = 2;
        }
    }
    let total_dots = dots.iter().filter(|&&d| d > 0).count();
    let mut m = Maze { tiles, dots, total_dots, tunnel_rows, player_row, walls: Vec::new(), seed, carved: true, home: Vec::new(), fills: Vec::new(), caps: Vec::new() };
    let (walls, joins, mouths) = build_walls(&m);
    m.walls = walls;
    m.home = home_map(&m);
    let (fills, mut caps) = build_fills(&m, &mouths);
    caps.extend(joins);
    m.fills = fills;
    m.caps = caps;
    m
}

/// Breadth-first distance from the tiles above the pen door, with wrap-around.
fn home_map(m: &Maze) -> Vec<u16> {
    let mut d = vec![u16::MAX; (W * H) as usize];
    let mut q = std::collections::VecDeque::new();
    for x in [13, 14] {
        d[(11 * W + x) as usize] = 0;
        q.push_back((x, 11));
    }
    while let Some((x, y)) = q.pop_front() {
        let cur = d[(y * W + x) as usize];
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let mut nx = x + dx;
            let ny = y + dy;
            if nx < 0 {
                nx = W - 1;
            }
            if nx >= W {
                nx = 0;
            }
            if ny < 0 || ny >= H || !m.open(nx, ny) {
                continue;
            }
            let i = (ny * W + nx) as usize;
            if d[i] == u16::MAX {
                d[i] = cur + 1;
                q.push_back((nx, ny));
            }
        }
    }
    d
}

impl Maze {
    pub fn home_dist(&self, x: i32, y: i32) -> u16 {
        if x < 0 || x >= W || y < 0 || y >= H {
            // just outside a tunnel mouth: one more than the mouth tile
            let xx = x.clamp(0, W - 1);
            if (0..H).contains(&y) {
                return self.home[(y * W + xx) as usize].saturating_add(1);
            }
            return u16::MAX;
        }
        self.home[(y * W + x) as usize]
    }
}

/// Every dot is reachable from the hero's start, as is the pen's door step.
pub fn validate(m: &Maze) -> bool {
    let mut seen = vec![false; (W * H) as usize];
    let sx = 13;
    let sy = m.player_row;
    if !m.open(sx, sy) || !m.open(13, 11) || !m.open(14, 11) {
        return false;
    }
    let mut stack = vec![(sx, sy)];
    seen[(sy * W + sx) as usize] = true;
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let mut nx = x + dx;
            let ny = y + dy;
            if nx < 0 {
                nx = W - 1;
            }
            if nx >= W {
                nx = 0;
            }
            if ny < 0 || ny >= H || !m.open(nx, ny) {
                continue;
            }
            let i = (ny * W + nx) as usize;
            if !seen[i] {
                seen[i] = true;
                stack.push((nx, ny));
            }
        }
    }
    for i in 0..(W * H) as usize {
        if m.dots[i] > 0 && !seen[i] {
            return false;
        }
    }
    if !seen[(11 * W + 13) as usize] {
        return false;
    }
    // no 2x2 open blocks (corridors are one tile wide)
    for y in 0..H - 1 {
        for x in 0..W - 1 {
            if m.open(x, y) && m.open(x + 1, y) && m.open(x, y + 1) && m.open(x + 1, y + 1) {
                return false;
            }
        }
    }
    // tile level: every corridor tile has at least two ways out (no dead ends)
    for y in 0..H {
        for x in 0..W {
            if !m.open(x, y) {
                continue;
            }
            let exits = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(dx, dy)| m.open(x + dx, y + dy)).count();
            if exits < 2 {
                return false;
            }
        }
    }
    for y in 0..H {
        for x in 0..W {
            if m.open(x, y) && !m.home.is_empty() && m.home[(y * W + x) as usize] == u16::MAX {
                return false;
            }
        }
    }
    let (across, _, run) = quality(m);
    m.total_dots > 100 && across >= MIN_CROSSINGS && run <= MAX_RUN as usize
}

/// A rounded tunnel mouth: where the frame turns into a tunnel wall.
/// (corner point, arc centre, arc start angle)
type Mouth = (f32, f32, f32, f32, f32);
type Cap = (f32, f32, f32, f32);

/// Outline of the walls through the centres of the wall tiles that touch a
/// corridor, with rounded corners.
///
/// The outer border is a filled band with an outline on both sides. The wall
/// blocks above and below each tunnel belong to that band, so the border turns
/// in around them and the tunnel walls run straight out of the screen edge, as
/// in the arcade games. Every other wall block, including ones that reach the
/// edge elsewhere, is its own rounded island.
fn build_walls(m: &Maze) -> (Vec<WallPiece>, Vec<Cap>, Vec<Mouth>) {
    let s = border_set(m);
    let mut out = trace_walls(|x, y| island_wall(m, &s, x, y));
    let mut border = trace_walls(|x, y| border_wall(m, &s, x, y));
    let mut joins = Vec::new();
    let mut mouths = Vec::new();
    add_frame(m, &mut border, &mut joins, &mut mouths);
    out.extend(border);
    (out, joins, mouths)
}

/// Wall tiles inside the outer border ring.
fn inner_wall(m: &Maze, x: i32, y: i32) -> bool {
    x >= 1 && x < W - 1 && y >= 1 && y < H - 1 && m.tiles[(y * W + x) as usize] == Tile::Wall
}

/// The border ring tiles plus every wall block that touches it with no
/// corridor in between (including the blocks lining the tunnels): such a
/// block is drawn as part of the border, so there is never a fake gap that
/// looks like a passage but can't be walked.
fn border_set(m: &Maze) -> Vec<bool> {
    let idx = |x: i32, y: i32| (y * W + x) as usize;
    let mut s = vec![false; (W * H) as usize];
    for y in 0..H {
        for x in 0..W {
            if (x == 0 || y == 0 || x == W - 1 || y == H - 1) && m.tiles[idx(x, y)] == Tile::Wall {
                s[idx(x, y)] = true;
            }
        }
    }
    let mut stack = Vec::new();
    for y in 1..H - 1 {
        for x in 1..W - 1 {
            let touches = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                .iter()
                .any(|&(a, b)| (a == 0 || b == 0 || a == W - 1 || b == H - 1) && s[idx(a, b)]);
            if inner_wall(m, x, y) && touches && !s[idx(x, y)] {
                s[idx(x, y)] = true;
                stack.push((x, y));
            }
        }
    }
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if inner_wall(m, nx, ny) && !s[idx(nx, ny)] {
                s[idx(nx, ny)] = true;
                stack.push((nx, ny));
            }
        }
    }
    s
}

/// The border band: solid beyond the screen edge except straight out from a tunnel.
fn border_wall(m: &Maze, s: &[bool], x: i32, y: i32) -> bool {
    if x < 0 || x >= W || y < 0 || y >= H {
        return !((0..H).contains(&y) && m.tunnel_rows.contains(&y));
    }
    s[(y * W + x) as usize]
}

fn island_wall(m: &Maze, s: &[bool], x: i32, y: i32) -> bool {
    inner_wall(m, x, y) && !s[(y * W + x) as usize]
}

/// The outside edge of the border band, with rounded corners and rounded
/// turns into each tunnel.
fn add_frame(m: &Maze, walls: &mut Vec<WallPiece>, joins: &mut Vec<Cap>, mouths: &mut Vec<Mouth>) {
    use std::f32::consts::PI;
    let (w, h) = (W as f32, H as f32);
    walls.push(WallPiece::Arc(1.0, 1.0, 1.0, PI));
    walls.push(WallPiece::Arc(w - 1.0, 1.0, 1.0, -PI / 2.0));
    walls.push(WallPiece::Arc(w - 1.0, h - 1.0, 1.0, 0.0));
    walls.push(WallPiece::Arc(1.0, h - 1.0, 1.0, PI / 2.0));
    walls.push(WallPiece::Line(1.0, 0.0, w - 1.0, 0.0));
    walls.push(WallPiece::Line(1.0, h, w - 1.0, h));
    let mut rows = m.tunnel_rows.clone();
    rows.sort();
    for side in [0.0, w] {
        let left = side == 0.0;
        let inward = if left { 0.25 } else { -0.25 };
        // round the corner where the frame meets a tunnel wall at height wy;
        // returns where the frame line should stop
        let mut mouth = |walls: &mut Vec<WallPiece>, wy: f32, above: bool| -> f32 {
            let dy = if above { -0.25 } else { 0.25 };
            let hit = walls.iter().position(|p| match *p {
                WallPiece::Line(x0, y0, x1, y1) => {
                    (y0 - wy).abs() < 0.01 && (y1 - wy).abs() < 0.01 && ((x0 - side).abs() < 0.01 || (x1 - side).abs() < 0.01)
                }
                _ => false,
            });
            match hit {
                Some(i) => {
                    if let WallPiece::Line(x0, y0, x1, y1) = walls[i] {
                        let (x0, x1) = if (x0 - side).abs() < 0.01 { (side + inward, x1) } else { (x0, side + inward) };
                        walls[i] = WallPiece::Line(x0, y0, x1, y1);
                    }
                    let (ax, ay) = (side + inward, wy + dy);
                    let start = match (left, above) {
                        (true, true) => PI / 2.0,
                        (true, false) => PI,
                        (false, true) => 0.0,
                        (false, false) => -PI / 2.0,
                    };
                    walls.push(WallPiece::Arc(ax, ay, 0.25, start));
                    mouths.push((side, wy, ax, ay, start));
                    wy + dy
                }
                None => {
                    // the border itself curves out into the tunnel: a rounded joint
                    joins.push((side, wy, 0.0, if above { 1.0 } else { -1.0 }));
                    wy
                }
            }
        };
        let mut y = 1.0;
        for &t in &rows {
            let end = mouth(walls, t as f32 - 0.5, true);
            walls.push(WallPiece::Line(side, y, side, end));
            y = mouth(walls, t as f32 + 1.5, false);
        }
        walls.push(WallPiece::Line(side, y, side, h - 1.0));
    }
}

fn trace_walls(wall: impl Fn(i32, i32) -> bool) -> Vec<WallPiece> {
    let edge = |x: i32, y: i32| -> bool {
        if !wall(x, y) {
            return false;
        }
        for dy in -1..=1 {
            for dx in -1..=1 {
                if !wall(x + dx, y + dy) {
                    return true;
                }
            }
        }
        false
    };
    let mut out = Vec::new();
    for y in 0..H {
        for x in 0..W {
            if !edge(x, y) {
                continue;
            }
            let right = edge(x + 1, y)
                && (!wall(x, y - 1) || !wall(x + 1, y - 1) || !wall(x, y + 1) || !wall(x + 1, y + 1));
            let left = edge(x - 1, y)
                && (!wall(x, y - 1) || !wall(x - 1, y - 1) || !wall(x, y + 1) || !wall(x - 1, y + 1));
            let down = edge(x, y + 1)
                && (!wall(x - 1, y) || !wall(x - 1, y + 1) || !wall(x + 1, y) || !wall(x + 1, y + 1));
            let up = edge(x, y - 1)
                && (!wall(x - 1, y) || !wall(x - 1, y - 1) || !wall(x + 1, y) || !wall(x + 1, y - 1));
            let cx = x as f32 + 0.5;
            let cy = y as f32 + 0.5;
            let count = right as u8 + left as u8 + down as u8 + up as u8;
            use std::f32::consts::PI;
            if count == 2 && (right || left) && (up || down) {
                // rounded corner: arc centred on the tile corner between the two exits
                let (ax, ay, start) = match (right, down) {
                    (true, true) => (cx + 0.5, cy + 0.5, PI),
                    (false, true) => (cx - 0.5, cy + 0.5, -PI / 2.0),
                    (true, false) => (cx + 0.5, cy - 0.5, PI / 2.0),
                    (false, false) => (cx - 0.5, cy - 0.5, 0.0),
                };
                out.push(WallPiece::Arc(ax, ay, 0.5, start));
                continue;
            }
            if count == 0 {
                out.push(WallPiece::Dot(cx, cy));
            }
            if right {
                out.push(WallPiece::Line(cx, cy, cx + 0.5, cy));
            }
            if left {
                out.push(WallPiece::Line(cx - 0.5, cy, cx, cy));
            }
            if down {
                out.push(WallPiece::Line(cx, cy, cx, cy + 0.5));
            }
            if up {
                out.push(WallPiece::Line(cx, cy - 0.5, cx, cy));
            }
        }
    }
    out
}

/// Fixed maze seeds used in Classic mode (they never change, so players can
/// learn them), rotated by level like the classic sequel.
pub const CLASSIC_SEEDS: [u64; 4] = [0x51DE_0001, 0x51DE_0002, 0x51DE_0003, 0x51DE_0004];

pub fn classic_index(level: u32) -> usize {
    match level {
        1..=2 => 0,
        3..=5 => 1,
        6..=9 => 2,
        10..=13 => 3,
        _ => 2 + ((level - 14) / 4 % 2) as usize,
    }
}

/// Fill geometry for every wall area (the border band and the blocks), made of
/// quarter-tile squares and quarter-disc fans so the tint ends exactly on the
/// rounded outlines, plus round caps for stroke ends.
fn build_fills(m: &Maze, mouths: &[Mouth]) -> (Vec<FillPiece>, Vec<Cap>) {
    use std::collections::HashMap;
    use std::f32::consts::PI;
    let s = border_set(m);
    let mut arcs: HashMap<(i32, i32), (f32, f32, f32, f32)> = HashMap::new();
    for p in &m.walls {
        if let WallPiece::Arc(ax, ay, r, st) = *p {
            if (r - 0.5).abs() > 0.01 {
                continue; // frame corners and tunnel mouths are handled below
            }
            let mid = st + PI / 4.0;
            let tx = (ax + 0.70710677 * mid.cos() - 0.5).round() as i32;
            let ty = (ay + 0.70710677 * mid.sin() - 0.5).round() as i32;
            arcs.insert((tx, ty), (ax, ay, r, st));
        }
    }
    let mut fills = Vec::new();
    let corner = |x: i32, y: i32| (x == 0 || x == W - 1) && (y == 0 || y == H - 1);
    fill_pass(&mut fills, &arcs, |x, y| island_wall(m, &s, x, y), &|_, _| false, &[]);
    fill_pass(&mut fills, &arcs, |x, y| border_wall(m, &s, x, y), &corner, mouths);
    // the four frame corners: a quarter ring between the two outlines
    let (w, h) = (W as f32, H as f32);
    for (cx, cy, st) in [(1.0, 1.0, PI), (w - 1.0, 1.0, -PI / 2.0), (w - 1.0, h - 1.0, 0.0), (1.0, h - 1.0, PI / 2.0)] {
        fills.push(FillPiece::Ring(cx, cy, 0.5, 1.0, st));
    }
    // free stroke ends get round caps
    let key = |x: f32, y: f32| ((x * 4.0).round() as i32, (y * 4.0).round() as i32);
    let mut count: HashMap<(i32, i32), u32> = HashMap::new();
    for p in &m.walls {
        match *p {
            WallPiece::Line(x0, y0, x1, y1) => {
                *count.entry(key(x0, y0)).or_default() += 1;
                *count.entry(key(x1, y1)).or_default() += 1;
            }
            WallPiece::Arc(ax, ay, r, st) => {
                *count.entry(key(ax + st.cos() * r, ay + st.sin() * r)).or_default() += 1;
                let e = st + PI / 2.0;
                *count.entry(key(ax + e.cos() * r, ay + e.sin() * r)).or_default() += 1;
            }
            WallPiece::Dot(..) => {}
        }
    }
    let mut caps = Vec::new();
    for p in &m.walls {
        if let WallPiece::Line(x0, y0, x1, y1) = *p {
            let (dx, dy) = (x1 - x0, y1 - y0);
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            if count.get(&key(x0, y0)) == Some(&1) {
                caps.push((x0, y0, -dx / l, -dy / l));
            }
            if count.get(&key(x1, y1)) == Some(&1) {
                caps.push((x1, y1, dx / l, dy / l));
            }
        }
    }
    (fills, caps)
}

/// Tint for one wall mask: every 2x2 group of wall tiles fills the quarter of
/// each tile that faces the group's centre (a fan where the outline curves
/// round it), then the slivers inside concave corners.
fn fill_pass(
    fills: &mut Vec<FillPiece>,
    arcs: &std::collections::HashMap<(i32, i32), (f32, f32, f32, f32)>,
    wall: impl Fn(i32, i32) -> bool,
    skip: &dyn Fn(i32, i32) -> bool,
    mouths: &[Mouth],
) {
    let inside = |x: i32, y: i32| (0..W).contains(&x) && (0..H).contains(&y);
    for y in -1..H {
        for x in -1..W {
            if !(wall(x, y) && wall(x + 1, y) && wall(x, y + 1) && wall(x + 1, y + 1)) {
                continue;
            }
            let qx = x as f32 + 1.0;
            let qy = y as f32 + 1.0;
            for (tx, ty) in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
                if !inside(tx, ty) || skip(tx, ty) {
                    continue;
                }
                let cx = tx as f32 + 0.5;
                let cy = ty as f32 + 0.5;
                if let Some(&(ax, ay, r, st)) = arcs.get(&(tx, ty)) {
                    if (ax - qx).abs() < 0.01 && (ay - qy).abs() < 0.01 {
                        fills.push(FillPiece::Fan(qx, qy, ax, ay, r, st));
                        continue;
                    }
                }
                let (x0, y0, x1, y1) = (cx.min(qx), cy.min(qy), cx.max(qx), cy.max(qy));
                // a rounded tunnel mouth cuts the outside corner of this square
                let cut = mouths.iter().find(|mo| {
                    ((mo.0 - x0).abs() < 0.01 || (mo.0 - x1).abs() < 0.01) && ((mo.1 - y0).abs() < 0.01 || (mo.1 - y1).abs() < 0.01)
                });
                match cut {
                    Some(&(px, py, ax, ay, st)) => {
                        for (ux, uy) in [(x0, y0), (ax, y0), (x0, ay), (ax, ay)] {
                            let (ex, ey) = (ux + 0.25, uy + 0.25);
                            let has_corner = (px - ux).abs() < 0.01 || (px - ex).abs() < 0.01;
                            let has_corner_y = (py - uy).abs() < 0.01 || (py - ey).abs() < 0.01;
                            if !(has_corner && has_corner_y) {
                                fills.push(FillPiece::Rect(ux, uy, ex, ey));
                            }
                        }
                        fills.push(FillPiece::Fan(ax, ay, ax, ay, 0.25, st));
                    }
                    None => fills.push(FillPiece::Rect(x0, y0, x1, y1)),
                }
            }
        }
    }
    // inside (concave) corners of thick blocks: the sliver between the tile centre and the arc
    for (&(tx, ty), &(ax, ay, r, st)) in arcs {
        if !inside(tx, ty) || !wall(tx, ty) || skip(tx, ty) {
            continue;
        }
        let cx = tx as f32 + 0.5;
        let cy = ty as f32 + 0.5;
        let sx = if ax > cx { 1 } else { -1 };
        let sy = if ay > cy { 1 } else { -1 };
        if !wall(tx + sx, ty + sy) && wall(tx - sx, ty - sy) && wall(tx - sx, ty) && wall(tx, ty - sy) {
            fills.push(FillPiece::Fan(cx, cy, ax, ay, r, st));
        }
    }
}

/// No square three-way joints along the border: every point near the screen
/// edge where wall strokes meet joins at most two of them.
pub fn edges_tidy(m: &Maze) -> bool {
    use std::collections::HashMap;
    use std::f32::consts::PI;
    let key = |x: f32, y: f32| ((x * 4.0).round() as i32, (y * 4.0).round() as i32);
    let mut count: HashMap<(i32, i32), u32> = HashMap::new();
    let mut add = |x: f32, y: f32| *count.entry(key(x, y)).or_default() += 1;
    for p in &m.walls {
        match *p {
            WallPiece::Line(x0, y0, x1, y1) => {
                add(x0, y0);
                add(x1, y1);
            }
            WallPiece::Arc(ax, ay, r, st) => {
                add(ax + st.cos() * r, ay + st.sin() * r);
                let e = st + PI / 2.0;
                add(ax + e.cos() * r, ay + e.sin() * r);
            }
            WallPiece::Dot(..) => {}
        }
    }
    count.iter().all(|(&(kx, ky), &n)| {
        let (x, y) = (kx as f32 / 4.0, ky as f32 / 4.0);
        let near = x <= 1.01 || x >= W as f32 - 1.01 || y <= 1.01 || y >= H as f32 - 1.01;
        !near || n <= 2
    })
}

/// Openness of a maze in tile space: (fewest corridors crossing any
/// horizontal line, counted against MIN_CROSSINGS, so lines beside the pen
/// get credit for the two columns it blocks, fewest crossing any vertical line on one half, longest
/// run of corridor between two junctions, in tiles).
pub fn quality(m: &Maze) -> (usize, usize, usize) {
    let open = |x: i32, y: i32| -> bool {
        let x = if m.tunnel_rows.contains(&y) { (x + W) % W } else { x };
        (0..W).contains(&x) && (0..H).contains(&y) && matches!(m.tiles[(y * W + x) as usize], Tile::Path | Tile::Tunnel)
    };
    let mut min_h = usize::MAX;
    for y in 1..H - 2 {
        let mut n = (0..W).filter(|&x| open(x, y) && open(x, y + 1)).count();
        if (11..=16).contains(&y) {
            n += MIN_CROSSINGS - MIN_CROSSINGS_PEN; // the pen blocks two columns here
        }
        min_h = min_h.min(n);
    }
    let mut min_v = usize::MAX;
    for x in 1..W / 2 - 1 {
        let mut n = (1..H - 1).filter(|&y| open(x, y) && open(x + 1, y)).count();
        n += m.tunnel_rows.len(); // the tunnels lead round to the other side
        min_v = min_v.min(n);
    }
    let nb = |x: i32, y: i32| [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].into_iter().filter(|&(a, b)| open(a, b)).count();
    let idx = |x: i32, y: i32| (y * W + ((x + W) % W)) as usize;
    let mut seen = vec![false; (W * H) as usize];
    let mut longest = 0;
    for y in 0..H {
        for x in 0..W {
            if !open(x, y) || nb(x, y) != 2 || seen[idx(x, y)] {
                continue;
            }
            let mut stack = vec![(x, y)];
            seen[idx(x, y)] = true;
            let mut len = 0;
            while let Some((cx, cy)) = stack.pop() {
                len += 1;
                for (a, b) in [(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)] {
                    let a = if m.tunnel_rows.contains(&b) { (a + W) % W } else { a };
                    if open(a, b) && nb(a, b) == 2 && !seen[idx(a, b)] {
                        seen[idx(a, b)] = true;
                        stack.push((a, b));
                    }
                }
            }
            longest = longest.max(len + 1);
        }
    }
    (min_h, min_v, longest)
}

fn open_tile(m: &Maze, x: i32, y: i32) -> bool {
    let x = if m.tunnel_rows.contains(&y) { (x + W) % W } else { x };
    (0..W).contains(&x) && (0..H).contains(&y) && matches!(m.tiles[(y * W + x) as usize], Tile::Path | Tile::Tunnel)
}

/// Corridor bends with no junction, away from the outer ring (tile space).
pub fn bends(m: &Maze) -> usize {
    let mut k = 0;
    for y in 2..H - 2 {
        for x in 2..W - 2 {
            if !open_tile(m, x, y) {
                continue;
            }
            let h = open_tile(m, x - 1, y) as u8 + open_tile(m, x + 1, y) as u8;
            let v = open_tile(m, x, y - 1) as u8 + open_tile(m, x, y + 1) as u8;
            if h == 1 && v == 1 {
                k += 1;
            }
        }
    }
    k
}

/// Tiles where three or four corridors meet.
pub fn junctions(m: &Maze) -> usize {
    let mut k = 0;
    for y in 0..H {
        for x in 0..W {
            if open_tile(m, x, y) {
                let n = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].iter().filter(|&&(a, b)| open_tile(m, a, b)).count();
                if n >= 3 {
                    k += 1;
                }
            }
        }
    }
    k
}
