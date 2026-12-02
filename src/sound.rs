//! Sound effects without any native audio libraries.
//!
//! Effects are synthesised in Rust at start-up, written as small WAV files to
//! the user's cache dir, and played by spawning whichever system player is
//! available (paplay, pw-play or aplay). If none is found the game is silent.

use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const SR: u32 = 22_050;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Paddle,
    Wall,
    Brick0,
    Brick1,
    Brick2,
    Brick3,
    Brick4,
    Tough,
    Steel,
    Explode,
    Good,
    Bad,
    Laser,
    Launch,
    LoseLife,
    LevelClear,
    GameOver,
    ExtraLife,
    Win,
}

impl Sfx {
    pub const ALL: [Sfx; 19] = [
        Sfx::Paddle,
        Sfx::Wall,
        Sfx::Brick0,
        Sfx::Brick1,
        Sfx::Brick2,
        Sfx::Brick3,
        Sfx::Brick4,
        Sfx::Tough,
        Sfx::Steel,
        Sfx::Explode,
        Sfx::Good,
        Sfx::Bad,
        Sfx::Laser,
        Sfx::Launch,
        Sfx::LoseLife,
        Sfx::LevelClear,
        Sfx::GameOver,
        Sfx::ExtraLife,
        Sfx::Win,
    ];

    /// A brick-break sound whose pitch follows the brick's row.
    pub fn brick(row: usize) -> Sfx {
        [Sfx::Brick0, Sfx::Brick1, Sfx::Brick2, Sfx::Brick3, Sfx::Brick4][row % 5]
    }

    fn idx(self) -> usize {
        self as usize
    }

    /// Minimum gap between two plays of the same effect.
    fn cooldown(self) -> Duration {
        Duration::from_millis(match self {
            Sfx::Wall | Sfx::Paddle => 45,
            Sfx::Explode => 60,
            _ => 25,
        })
    }
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Tri,
    Saw,
}

fn wave(w: Wave, ph: f32) -> f32 {
    let p = ph.fract();
    match w {
        Wave::Sine => (p * TAU).sin(),
        Wave::Square => {
            if p < 0.5 {
                0.6
            } else {
                -0.6
            }
        }
        Wave::Tri => 4.0 * (p - 0.5).abs() - 1.0,
        Wave::Saw => 2.0 * p - 1.0,
    }
}

/// A tone sweeping from `f0` to `f1` Hz with a decaying envelope.
fn tone(f0: f32, f1: f32, dur: f32, w: Wave, vol: f32) -> Vec<f32> {
    let n = (dur * SR as f32) as usize;
    let mut ph = 0.0f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let f = f0 + (f1 - f0) * t;
            ph += f / SR as f32;
            let attack = (i as f32 / (0.003 * SR as f32)).min(1.0);
            wave(w, ph) * vol * (1.0 - t).powf(1.6) * attack
        })
        .collect()
}

/// Low-passed noise burst (explosions).
fn noise(dur: f32, vol: f32) -> Vec<f32> {
    let n = (dur * SR as f32) as usize;
    let mut seed = 0x1234_5678u32;
    let mut lp = 0.0f32;
    (0..n)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let r = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            lp += (r - lp) * 0.35;
            let t = i as f32 / n as f32;
            lp * vol * (1.0 - t).powf(2.2)
        })
        .collect()
}

fn mix(a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| a.get(i).copied().unwrap_or(0.0) + b.get(i).copied().unwrap_or(0.0))
        .collect()
}

fn seq(parts: Vec<Vec<f32>>) -> Vec<f32> {
    parts.into_iter().flatten().collect()
}

fn notes(freqs: &[f32], each: f32, w: Wave, vol: f32) -> Vec<f32> {
    seq(freqs.iter().map(|&f| tone(f, f, each, w, vol)).collect())
}

fn render(s: Sfx) -> Vec<f32> {
    use Wave::*;
    match s {
        Sfx::Paddle => tone(340.0, 200.0, 0.08, Square, 0.35),
        Sfx::Wall => tone(190.0, 150.0, 0.05, Tri, 0.5),
        Sfx::Brick0 => tone(520.0, 480.0, 0.08, Square, 0.3),
        Sfx::Brick1 => tone(590.0, 550.0, 0.08, Square, 0.3),
        Sfx::Brick2 => tone(660.0, 620.0, 0.08, Square, 0.3),
        Sfx::Brick3 => tone(740.0, 700.0, 0.08, Square, 0.3),
        Sfx::Brick4 => tone(830.0, 790.0, 0.08, Square, 0.3),
        Sfx::Tough => mix(tone(300.0, 240.0, 0.09, Square, 0.3), tone(150.0, 120.0, 0.09, Tri, 0.5)),
        Sfx::Steel => mix(tone(1300.0, 1000.0, 0.06, Square, 0.18), tone(1900.0, 1700.0, 0.05, Sine, 0.3)),
        Sfx::Explode => mix(noise(0.55, 1.0), tone(90.0, 35.0, 0.5, Sine, 0.9)),
        Sfx::Good => notes(&[523.0, 659.0, 784.0, 1047.0], 0.06, Square, 0.25),
        Sfx::Bad => tone(420.0, 120.0, 0.35, Saw, 0.3),
        Sfx::Laser => tone(1500.0, 300.0, 0.12, Square, 0.22),
        Sfx::Launch => tone(300.0, 760.0, 0.1, Tri, 0.6),
        Sfx::LoseLife => tone(440.0, 90.0, 0.7, Saw, 0.35),
        Sfx::LevelClear => notes(&[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0], 0.1, Square, 0.25),
        Sfx::GameOver => notes(&[392.0, 330.0, 262.0, 196.0], 0.22, Saw, 0.28),
        Sfx::ExtraLife => notes(&[659.0, 784.0, 988.0, 1319.0, 1568.0], 0.07, Tri, 0.6),
        Sfx::Win => notes(
            &[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0, 1047.0, 1319.0, 1568.0, 2093.0],
            0.12,
            Square,
            0.25,
        ),
    }
}

fn write_wav(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&SR.to_le_bytes());
    b.extend_from_slice(&(SR * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 30_000.0) as i16).to_le_bytes());
    }
    std::fs::write(path, b)
}

fn find_player() -> Option<(PathBuf, &'static [&'static str])> {
    let path = std::env::var_os("PATH")?;
    for (name, args) in [("paplay", &[][..]), ("pw-play", &[][..]), ("aplay", &["-q"][..])] {
        for dir in std::env::split_paths(&path) {
            let p = dir.join(name);
            if p.is_file() {
                return Some((p, args));
            }
        }
    }
    None
}

pub struct Audio {
    files: Vec<PathBuf>,
    player: Option<(PathBuf, &'static [&'static str])>,
    children: Vec<Child>,
    last: Vec<Option<Instant>>,
    pub muted: bool,
}

impl Audio {
    pub fn new() -> Audio {
        let mut a = Audio {
            files: vec![],
            player: None,
            children: vec![],
            last: vec![None; Sfx::ALL.len()],
            muted: false,
        };
        let Some(player) = find_player() else { return a };
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(std::env::temp_dir)
            .join("rustball")
            .join("sfx");
        if std::fs::create_dir_all(&base).is_err() {
            return a;
        }
        for s in Sfx::ALL {
            let p = base.join(format!("{:?}.wav", s));
            if write_wav(&p, &render(s)).is_err() {
                return a;
            }
            a.files.push(p);
        }
        a.player = Some(player);
        a
    }

    pub fn play(&mut self, s: Sfx) {
        if self.muted || self.files.is_empty() {
            return;
        }
        let Some((exe, args)) = &self.player else { return };
        let now = Instant::now();
        if let Some(t) = self.last[s.idx()] {
            if now.duration_since(t) < s.cooldown() {
                return;
            }
        }
        // Reap finished players; cap concurrency so we never fork-bomb.
        self.children.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
        if self.children.len() >= 14 {
            return;
        }
        self.last[s.idx()] = Some(now);
        if let Ok(child) = Command::new(exe)
            .args(*args)
            .arg(&self.files[s.idx()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            self.children.push(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_effects_render_sanely() {
        for s in Sfx::ALL {
            let buf = render(s);
            assert!(buf.len() > 500, "{s:?} too short");
            assert!(buf.iter().all(|x| x.is_finite()), "{s:?} has NaN");
            assert!(buf.iter().any(|x| x.abs() > 0.05), "{s:?} silent");
        }
    }

    #[test]
    fn player_accepts_files() {
        let mut a = Audio::new();
        if a.files.is_empty() {
            return; // no player on this machine
        }
        a.play(Sfx::Good);
        assert_eq!(a.children.len(), 1);
        let status = a.children.remove(0).wait().unwrap();
        assert!(status.success(), "player exited with {status}");
    }
}
