//! Top-10 leaderboards, one per game mode and starting-lives choice (3, 5 or 7),
//! kept in a small text file next to the old best-score file.
//! Each line: `<mode 0|1> <NAME> <score> <level> <lives 3|5|7>`; older lines
//! without the lives count belong to the 3-lives boards.

use crate::tables::LIVES_CHOICES;

pub const SIZE: usize = 10;
/// Boards per mode, one for each starting-lives choice.
pub const PER_MODE: usize = LIVES_CHOICES.len();
pub const COUNT: usize = 2 * PER_MODE;

/// The story used to be 20 levels and a boss; it's 25 now. Files without this line were
/// written then.
const STORY_25: &str = "# story=25";

/// Where a level of the old story is in the new one: the old boss is the new last boss, and
/// a win (listed one past it) stays a win.
fn from_old(level: u32) -> u32 {
    if level > 20 { level + 4 } else { level }
}

/// Board index for a mode (0 Classic, 1 Random) and a lives choice (index into LIVES_CHOICES).
pub fn board(mode: usize, lives_opt: usize) -> usize {
    mode * PER_MODE + lives_opt.min(PER_MODE - 1)
}

/// (mode, lives choice) of a board index.
pub fn split(b: usize) -> (usize, usize) {
    (b / PER_MODE, b % PER_MODE)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub score: u32,
    pub level: u32,
}

pub struct Boards {
    pub lists: [Vec<Entry>; COUNT],
    /// None while testing: nothing is read from or written to disk.
    path: Option<std::path::PathBuf>,
}

/// The folder the game saves into: %APPDATA%\\neon-chomp, ~/Library/Application
/// Support/neon-chomp, ~/.local/share/neon-chomp, or the app's files on Android.
pub fn data_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    return crate::android::files_dir();
    #[allow(unreachable_code)]
    {
        let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from).or_else(|| {
            let home = std::path::PathBuf::from(std::env::var_os("HOME")?);
            Some(if cfg!(target_os = "macos") { home.join("Library/Application Support") } else { home.join(".local/share") })
        })?;
        Some(base.join("neon-chomp"))
    }
}

fn file_path() -> Option<std::path::PathBuf> {
    Some(data_dir()?.join("leaderboard.txt"))
}

impl Boards {
    /// In-memory boards that never touch disk (self-test and screenshots).
    pub fn empty() -> Self {
        Boards { lists: std::array::from_fn(|_| Vec::new()), path: None }
    }

    pub fn load() -> Self {
        let mut b = Boards { lists: std::array::from_fn(|_| Vec::new()), path: file_path() };
        if let Some(p) = &b.path {
            if let Ok(text) = std::fs::read_to_string(p) {
                b.lists = Self::parse(&text);
            }
        }
        b
    }

    fn parse(text: &str) -> [Vec<Entry>; COUNT] {
        let mut lists: [Vec<Entry>; COUNT] = std::array::from_fn(|_| Vec::new());
        let old = !text.lines().any(|l| l.trim() == STORY_25);
                for line in text.lines() {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() != 4 && parts.len() != 5 {
                        continue;
                    }
                    // no lives count: a score from before the per-lives boards, kept on the 3-lives board
                    let lives: u32 = parts.get(4).and_then(|v| v.parse().ok()).unwrap_or(3);
                    let Some(opt) = LIVES_CHOICES.iter().position(|&n| n == lives) else {
                        continue;
                    };
                    let (Ok(m), Ok(score), Ok(level)) = (parts[0].parse::<usize>(), parts[2].parse::<u32>(), parts[3].parse::<u32>()) else {
                        continue;
                    };
                    if m < 2 {
                        let level = if m == 0 && old { from_old(level) } else { level };
                        lists[board(m, opt)].push(Entry { name: clean_name(parts[1]), score, level });
                    }
                }
        for l in &mut lists {
            l.sort_by(|a, b| b.score.cmp(&a.score));
            l.truncate(SIZE);
        }
        lists
    }

    /// The furthest story level on any board (0 if there's none).
    pub fn furthest(&self) -> u32 {
        self.lists[..PER_MODE].iter().flatten().map(|e| e.level).max().unwrap_or(0)
    }

    pub fn save(&self) {
        let Some(p) = &self.path else { return };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut out = format!("{STORY_25}\n");
        for (i, l) in self.lists.iter().enumerate() {
            let (m, opt) = split(i);
            for e in l {
                out.push_str(&format!("{} {} {} {} {}\n", m, e.name, e.score, e.level, LIVES_CHOICES[opt]));
            }
        }
        let _ = std::fs::write(p, out);
    }

    /// Would this score earn a place on the board?
    pub fn qualifies(&self, b: usize, score: u32) -> bool {
        let l = &self.lists[b];
        score > 0 && (l.len() < SIZE || l.last().map_or(true, |e| score > e.score))
    }

    /// The place (0-based) a score would take, ties going below older entries.
    pub fn rank_of(&self, b: usize, score: u32) -> usize {
        self.lists[b].iter().take_while(|e| e.score >= score).count()
    }

    /// Insert and return the 0-based rank, or None if it didn't make the board.
    pub fn insert(&mut self, b: usize, e: Entry) -> Option<usize> {
        if !self.qualifies(b, e.score) {
            return None;
        }
        let rank = self.rank_of(b, e.score);
        self.lists[b].insert(rank, e);
        self.lists[b].truncate(SIZE);
        Some(rank)
    }

    pub fn best(&self, b: usize) -> u32 {
        self.lists[b].first().map_or(0, |e| e.score)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Scores from the 21-level story move to the right places in the 25-level one, once.
    #[test]
    fn old_story_levels_move_up() {
        let old = "0 NUB 90000 22 3\n0 ZOE 50000 21 3\n0 MAX 20000 12 5\n1 SKY 7000 21 3\n0 ACE 900 2\n";
        let l = Boards::parse(old);
        assert_eq!(l[0].iter().map(|e| e.level).collect::<Vec<_>>(), vec![26, 25, 2]);
        assert_eq!(l[1][0].level, 12);
        assert_eq!(l[board(1, 0)][0].level, 21, "random mode has no story");
        let new = Boards::parse(&format!("{STORY_25}\n{old}"));
        assert_eq!(new[0][0].level, 22);
        assert_eq!(l.iter().flatten().count(), 5);
    }
}
