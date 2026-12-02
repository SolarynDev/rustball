//! Persistent top-10 high score table.
//! Stored as tab-separated lines (`score level name`) under
//! `$XDG_DATA_HOME/rustball/highscores.txt` (default `~/.local/share/...`).

use std::path::PathBuf;

pub const MAX_ENTRIES: usize = 10;
pub const MAX_NAME: usize = 10;

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub score: u32,
    pub level: u32,
}

pub struct HighScores {
    pub entries: Vec<Entry>,
    path: Option<PathBuf>,
}

impl HighScores {
    pub fn load() -> HighScores {
        let path = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|d| d.join("rustball").join("highscores.txt"));
        let mut entries = vec![];
        if let Some(text) = path.as_ref().and_then(|p| std::fs::read_to_string(p).ok()) {
            for line in text.lines() {
                let mut it = line.splitn(3, '\t');
                if let (Some(s), Some(l), Some(n)) = (it.next(), it.next(), it.next()) {
                    if let (Ok(score), Ok(level)) = (s.parse(), l.parse()) {
                        entries.push(Entry { name: n.to_owned(), score, level });
                    }
                }
            }
        }
        entries.sort_by(|a, b| b.score.cmp(&a.score));
        entries.truncate(MAX_ENTRIES);
        HighScores { entries, path }
    }

    pub fn top(&self) -> u32 {
        self.entries.first().map_or(0, |e| e.score)
    }

    pub fn qualifies(&self, score: u32) -> bool {
        score > 0 && (self.entries.len() < MAX_ENTRIES || self.entries.last().is_some_and(|e| score > e.score))
    }

    /// Insert a score; returns its rank (0-based) if it made the table.
    pub fn add(&mut self, name: &str, score: u32, level: u32) -> Option<usize> {
        let name: String = name.chars().filter(|c| !c.is_control()).take(MAX_NAME).collect();
        let name = if name.trim().is_empty() { "ANON".to_owned() } else { name.trim().to_owned() };
        // Insert after existing equal scores so earlier entries keep their rank.
        let pos = self.entries.iter().position(|e| e.score < score).unwrap_or(self.entries.len());
        self.entries.insert(pos, Entry { name, score, level });
        self.entries.truncate(MAX_ENTRIES);
        self.save();
        (pos < MAX_ENTRIES).then_some(pos)
    }

    fn save(&self) {
        let Some(path) = &self.path else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let text: String = self
            .entries
            .iter()
            .map(|e| format!("{}\t{}\t{}\n", e.score, e.level, e.name))
            .collect();
        let _ = std::fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> HighScores {
        HighScores { entries: vec![], path: None }
    }

    #[test]
    fn ranks_and_truncates() {
        let mut h = empty();
        assert!(!h.qualifies(0));
        for i in 1..=12u32 {
            h.add("P", i * 100, 1);
        }
        assert_eq!(h.entries.len(), MAX_ENTRIES);
        assert_eq!(h.top(), 1200);
        assert!(!h.qualifies(300));
        assert!(h.qualifies(350));
        assert_eq!(h.add("  ", 5000, 3), Some(0));
        assert_eq!(h.entries[0].name, "ANON");
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("rustball-test-{}", std::process::id()));
        std::env::set_var("XDG_DATA_HOME", &dir);
        let mut h = HighScores::load();
        h.add("Ada", 4200, 7);
        let h2 = HighScores::load();
        assert_eq!(h2.entries.len(), 1);
        assert_eq!(h2.entries[0].name, "Ada");
        assert_eq!(h2.entries[0].level, 7);
        let _ = std::fs::remove_dir_all(dir);
    }
}
