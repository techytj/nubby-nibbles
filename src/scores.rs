//! Top-10 leaderboards, one per game mode, kept in a small text file next to
//! the old best-score file. Each line: `<mode 0|1> <NAME> <score> <level>`.

pub const SIZE: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub score: u32,
    pub level: u32,
}

pub struct Boards {
    pub lists: [Vec<Entry>; 2],
    /// None while testing: nothing is read from or written to disk.
    path: Option<std::path::PathBuf>,
}

fn file_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))?;
    Some(base.join("neon-chomp").join("leaderboard.txt"))
}

impl Boards {
    /// In-memory boards that never touch disk (self-test and screenshots).
    pub fn empty() -> Self {
        Boards { lists: [Vec::new(), Vec::new()], path: None }
    }

    pub fn load() -> Self {
        let mut b = Boards { lists: [Vec::new(), Vec::new()], path: file_path() };
        if let Some(p) = &b.path {
            if let Ok(text) = std::fs::read_to_string(p) {
                for line in text.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() != 4 {
                        continue;
                    }
                    let (Ok(m), Ok(score), Ok(level)) = (parts[0].parse::<usize>(), parts[2].parse::<u32>(), parts[3].parse::<u32>()) else {
                        continue;
                    };
                    if m < 2 {
                        b.lists[m].push(Entry { name: clean_name(parts[1]), score, level });
                    }
                }
            }
        }
        for l in &mut b.lists {
            l.sort_by(|a, b| b.score.cmp(&a.score));
            l.truncate(SIZE);
        }
        b
    }

    pub fn save(&self) {
        let Some(p) = &self.path else { return };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut out = String::new();
        for (m, l) in self.lists.iter().enumerate() {
            for e in l {
                out.push_str(&format!("{} {} {} {}\n", m, e.name, e.score, e.level));
            }
        }
        let _ = std::fs::write(p, out);
    }

    /// Would this score earn a place on the board?
    pub fn qualifies(&self, mode: usize, score: u32) -> bool {
        let l = &self.lists[mode];
        score > 0 && (l.len() < SIZE || l.last().map_or(true, |e| score > e.score))
    }

    /// The place (0-based) a score would take, ties going below older entries.
    pub fn rank_of(&self, mode: usize, score: u32) -> usize {
        self.lists[mode].iter().take_while(|e| e.score >= score).count()
    }

    /// Insert and return the 0-based rank, or None if it didn't make the board.
    pub fn insert(&mut self, mode: usize, e: Entry) -> Option<usize> {
        if !self.qualifies(mode, e.score) {
            return None;
        }
        let rank = self.rank_of(mode, e.score);
        self.lists[mode].insert(rank, e);
        self.lists[mode].truncate(SIZE);
        Some(rank)
    }

    pub fn best(&self, mode: usize) -> u32 {
        self.lists[mode].first().map_or(0, |e| e.score)
    }
}

/// Three capital letters (or spaces); anything else becomes a dash.
pub fn clean_name(s: &str) -> String {
    let mut n: String = s
        .chars()
        .take(3)
        .map(|c| {
            let c = c.to_ascii_uppercase();
            if c.is_ascii_uppercase() {
                c
            } else {
                '-'
            }
        })
        .collect();
    while n.len() < 3 {
        n.push('-');
    }
    n
}
