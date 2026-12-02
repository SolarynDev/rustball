mod levels;
mod scores;
mod sound;

use levels::*;
use scores::{HighScores, MAX_NAME};
use sound::{Audio, Sfx};
use macroquad::color::hsl_to_rgb;
use macroquad::prelude::*;

const W: f32 = 800.0;
const H: f32 = 640.0;
const TOP: f32 = 46.0;
const BALL_R: f32 = 7.0;
const PADDLE_Y: f32 = 590.0;
const PADDLE_H: f32 = 14.0;
const BRICK_W: f32 = W / COLS as f32;
const BRICK_H: f32 = 22.0;
const BRICK_TOP: f32 = 70.0;
const MAX_BALLS: usize = 12;

fn window_conf() -> Conf {
    Conf {
        window_title: "RustBall - a DX-Ball tribute".to_owned(),
        window_width: W as i32,
        window_height: H as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    Title,
    Playing,
    Paused,
    LevelDone,
    EnterName,
    GameOver,
    Won,
}

#[derive(Clone, Copy, PartialEq)]
enum PKind {
    Wide,
    Multi,
    Slow,
    Life,
    Laser,
    Fire,
    Sticky,
    Shield,
    Shrink,
    Fast,
    Death,
}

impl PKind {
    fn good(self) -> bool {
        !matches!(self, PKind::Shrink | PKind::Fast | PKind::Death)
    }
    fn label(self) -> &'static str {
        match self {
            PKind::Wide => "E",
            PKind::Multi => "M",
            PKind::Slow => "S",
            PKind::Life => "+",
            PKind::Laser => "L",
            PKind::Fire => "F",
            PKind::Sticky => "C",
            PKind::Shield => "B",
            PKind::Shrink => "-",
            PKind::Fast => ">",
            PKind::Death => "X",
        }
    }
    fn name(self) -> &'static str {
        match self {
            PKind::Wide => "Expand",
            PKind::Multi => "Multi-ball",
            PKind::Slow => "Slow",
            PKind::Life => "Extra life",
            PKind::Laser => "Laser",
            PKind::Fire => "Fireball",
            PKind::Sticky => "Catch",
            PKind::Shield => "Barrier",
            PKind::Shrink => "Shrink",
            PKind::Fast => "Fast ball",
            PKind::Death => "Death",
        }
    }
    fn random() -> PKind {
        const TABLE: [(PKind, u32); 11] = [
            (PKind::Wide, 14),
            (PKind::Multi, 12),
            (PKind::Slow, 8),
            (PKind::Life, 3),
            (PKind::Laser, 10),
            (PKind::Fire, 8),
            (PKind::Sticky, 8),
            (PKind::Shield, 7),
            (PKind::Shrink, 8),
            (PKind::Fast, 8),
            (PKind::Death, 2),
        ];
        let total: u32 = TABLE.iter().map(|t| t.1).sum();
        let mut roll = rand::gen_range(0, total);
        for (k, w) in TABLE {
            if roll < w {
                return k;
            }
            roll -= w;
        }
        PKind::Wide
    }
}

struct Ball {
    pos: Vec2,
    vel: Vec2,
    /// Some(offset from paddle centre) while resting on the paddle.
    stuck: Option<f32>,
}

struct Brick {
    rect: Rect,
    kind: Kind,
    hp: u8,
    max_hp: u8,
    hue: f32,
    flash: f32,
}

struct Capsule {
    pos: Vec2,
    kind: PKind,
}

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

struct Game {
    state: State,
    level: usize,
    score: u32,
    best: u32,
    lives: i32,
    next_life_at: u32,

    paddle_x: f32,
    paddle_w: f32,
    base_paddle_w: f32,
    base_speed: f32,

    balls: Vec<Ball>,
    bricks: Vec<Option<Brick>>,
    rows: usize,
    breakable_left: usize,
    level_name: &'static str,
    capsules: Vec<Capsule>,
    bolts: Vec<Vec2>,
    particles: Vec<Particle>,

    wide: f32,
    shrink: f32,
    slow: f32,
    fast: f32,
    laser: f32,
    fire: f32,
    sticky: f32,
    shield: bool,
    laser_cd: f32,

    banner: f32,
    toast: String,
    toast_t: f32,
    shake: f32,
    last_mouse_x: f32,
    stars: Vec<(f32, f32, f32)>,
    level_bonus: u32,
    audio: Audio,
    scores: HighScores,
    name_buf: String,
    name_delay: f32,
    won: bool,
    new_rank: Option<usize>,
    show_scores: bool,
    fullscreen: bool,
    view_scale: f32,
    mouse_dx: f32,
    quit: bool,
}

impl Game {
    fn new(start_level: usize) -> Game {
        let stars = (0..90)
            .map(|_| (rand::gen_range(0.0, W), rand::gen_range(0.0, H), rand::gen_range(0.3, 1.0)))
            .collect();
        let mut g = Game {
            state: State::Title,
            level: start_level,
            score: 0,
            best: 0,
            lives: 3,
            next_life_at: 10000,
            paddle_x: W / 2.0,
            paddle_w: 120.0,
            base_paddle_w: 120.0,
            base_speed: 340.0,
            balls: vec![],
            bricks: vec![],
            rows: 0,
            breakable_left: 0,
            level_name: "",
            capsules: vec![],
            bolts: vec![],
            particles: vec![],
            wide: 0.0,
            shrink: 0.0,
            slow: 0.0,
            fast: 0.0,
            laser: 0.0,
            fire: 0.0,
            sticky: 0.0,
            shield: false,
            laser_cd: 0.0,
            banner: 0.0,
            toast: String::new(),
            toast_t: 0.0,
            shake: 0.0,
            last_mouse_x: -1.0,
            stars,
            level_bonus: 0,
            audio: Audio::new(),
            scores: HighScores::load(),
            name_buf: String::new(),
            name_delay: 0.0,
            won: false,
            new_rank: None,
            show_scores: false,
            fullscreen: false,
            view_scale: 1.0,
            mouse_dx: 0.0,
            quit: false,
        };
        g.best = g.scores.top();
        g.load_level(start_level);
        g
    }

    fn new_game(&mut self) {
        let start = self.level.min(LEVEL_COUNT - 1);
        self.score = 0;
        self.lives = 3;
        self.next_life_at = 10000;
        self.load_level(start);
        self.state = State::Playing;
    }

    fn load_level(&mut self, n: usize) {
        self.level = n;
        let def = build(n);
        self.rows = def.rows;
        self.level_name = def.name;
        self.base_speed = def.ball_speed;
        self.base_paddle_w = def.paddle_w;
        self.bricks = def
            .cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                c.map(|cell| {
                    let (r, col) = (i / COLS, i % COLS);
                    let hp = match cell.kind {
                        Kind::Tough(h) => h,
                        _ => 1,
                    };
                    Brick {
                        rect: Rect::new(col as f32 * BRICK_W, BRICK_TOP + r as f32 * BRICK_H, BRICK_W, BRICK_H),
                        kind: cell.kind,
                        hp,
                        max_hp: hp,
                        hue: cell.hue,
                        flash: 0.0,
                    }
                })
            })
            .collect();
        self.breakable_left = self.bricks.iter().flatten().filter(|b| b.kind != Kind::Steel).count();
        self.capsules.clear();
        self.bolts.clear();
        self.reset_effects();
        self.paddle_w = self.base_paddle_w;
        self.spawn_stuck_ball();
        self.banner = 2.2;
    }

    fn reset_effects(&mut self) {
        self.wide = 0.0;
        self.shrink = 0.0;
        self.slow = 0.0;
        self.fast = 0.0;
        self.laser = 0.0;
        self.fire = 0.0;
        self.sticky = 0.0;
        self.shield = false;
    }

    fn spawn_stuck_ball(&mut self) {
        self.balls.clear();
        self.balls.push(Ball {
            pos: vec2(self.paddle_x, PADDLE_Y - BALL_R),
            vel: Vec2::ZERO,
            stuck: Some(0.0),
        });
    }

    fn ball_speed(&self) -> f32 {
        let mut s = self.base_speed;
        if self.slow > 0.0 {
            s *= 0.7;
        }
        if self.fast > 0.0 {
            s *= 1.35;
        }
        s
    }

    fn toast(&mut self, s: &str) {
        self.toast = s.to_owned();
        self.toast_t = 1.6;
    }

    fn add_score(&mut self, pts: u32) {
        self.score += pts;
        if self.score >= self.next_life_at {
            self.next_life_at += 10000;
            self.lives = (self.lives + 1).min(9);
            self.audio.play(Sfx::ExtraLife);
            self.toast("Bonus life!");
        }
        self.best = self.best.max(self.score);
    }

    // ------------------------------------------------------------------ update

    fn update(&mut self, dt: f32) {
        let confirm = is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
            || is_mouse_button_pressed(MouseButton::Left);
        // Mouse movement in game units. Tracked every frame so there is no jump
        // when the cursor is grabbed or released.
        let mx = mouse_position().0;
        self.mouse_dx = if self.last_mouse_x >= 0.0 { (mx - self.last_mouse_x) / self.view_scale } else { 0.0 };
        self.last_mouse_x = mx;

        if self.state != State::EnterName
            && (is_key_pressed(KeyCode::F11)
                || is_key_pressed(KeyCode::F)
                || (is_key_pressed(KeyCode::Enter) && is_key_down(KeyCode::LeftAlt)))
        {
            self.fullscreen = !self.fullscreen;
            set_fullscreen(self.fullscreen);
        }
        if is_key_pressed(KeyCode::M) && self.state != State::EnterName {
            self.audio.muted = !self.audio.muted;
            let msg = if self.audio.muted { "Sound off" } else { "Sound on" };
            self.toast(msg);
        }
        match self.state {
            State::Title => {
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Q) {
                    self.quit = true;
                } else if is_key_pressed(KeyCode::H) || is_key_pressed(KeyCode::Tab) {
                    self.show_scores = !self.show_scores;
                } else if confirm {
                    self.show_scores = false;
                    self.new_game();
                }
            }
            State::EnterName => {
                self.name_delay = (self.name_delay - dt).max(0.0);
                // Ignore characters typed while playing / just after the game ended.
                while let Some(c) = get_char_pressed() {
                    if self.name_delay <= 0.0
                        && self.name_buf.chars().count() < MAX_NAME
                        && (c.is_alphanumeric() || " -_.!".contains(c))
                    {
                        self.name_buf.push(c);
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    self.name_buf.pop();
                }
                if self.name_delay <= 0.0 && is_key_pressed(KeyCode::Enter) {
                    self.new_rank = self.scores.add(&self.name_buf, self.score, self.level as u32 + 1);
                    self.best = self.scores.top().max(self.best);
                    self.state = if self.won { State::Won } else { State::GameOver };
                }
            }
            State::GameOver | State::Won => {
                if confirm {
                    self.level = 0;
                    self.state = State::Title;
                    self.load_level(0);
                }
            }
            State::Paused => {
                if is_key_pressed(KeyCode::Q) {
                    self.finish_game(false);
                } else if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) || confirm {
                    self.state = State::Playing;
                }
            }
            State::LevelDone => {
                self.update_particles(dt);
                if confirm {
                    if self.level + 1 >= LEVEL_COUNT {
                        self.audio.play(Sfx::Win);
                        self.finish_game(true);
                    } else {
                        self.load_level(self.level + 1);
                        self.state = State::Playing;
                    }
                }
            }
            State::Playing => self.update_playing(dt),
        }
    }

    /// Move to the name-entry screen if the score qualifies, else straight to the end screen.
    fn finish_game(&mut self, won: bool) {
        self.won = won;
        self.new_rank = None;
        self.best = self.best.max(self.score);
        if self.scores.qualifies(self.score) {
            while get_char_pressed().is_some() {}
            self.name_delay = 0.6;
            self.state = State::EnterName;
        } else {
            self.state = if won { State::Won } else { State::GameOver };
        }
    }

    fn update_playing(&mut self, dt: f32) {
        if is_key_pressed(KeyCode::P) || is_key_pressed(KeyCode::Escape) {
            self.state = State::Paused;
            return;
        }
        // Debug/cheat: skip level with N
        if is_key_pressed(KeyCode::N) && is_key_down(KeyCode::LeftShift) {
            self.breakable_left = 0;
        }

        // Paddle input
        self.paddle_x += self.mouse_dx;
        let key_speed = 760.0;
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            self.paddle_x -= key_speed * dt;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.paddle_x += key_speed * dt;
        }

        // Paddle size
        let target = self.base_paddle_w
            * if self.wide > 0.0 {
                1.5
            } else if self.shrink > 0.0 {
                0.6
            } else {
                1.0
            };
        self.paddle_w += (target - self.paddle_w) * (dt * 10.0).min(1.0);
        self.paddle_x = self.paddle_x.clamp(self.paddle_w / 2.0, W - self.paddle_w / 2.0);

        // Timers
        for t in [
            &mut self.wide,
            &mut self.shrink,
            &mut self.slow,
            &mut self.fast,
            &mut self.laser,
            &mut self.fire,
            &mut self.sticky,
            &mut self.banner,
            &mut self.toast_t,
            &mut self.shake,
            &mut self.laser_cd,
        ] {
            *t = (*t - dt).max(0.0);
        }
        for b in self.bricks.iter_mut().flatten() {
            b.flash = (b.flash - dt).max(0.0);
        }

        // Fire / launch
        let fire_pressed = is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || is_mouse_button_pressed(MouseButton::Left);
        let fire_held = is_key_down(KeyCode::Space) || is_mouse_button_down(MouseButton::Left);
        if fire_pressed && self.balls.iter().any(|b| b.stuck.is_some()) {
            self.launch_balls();
        } else if self.laser > 0.0 && fire_held && self.laser_cd <= 0.0 {
            self.laser_cd = 0.22;
            self.audio.play(Sfx::Laser);
            let half = self.paddle_w / 2.0 - 6.0;
            self.bolts.push(vec2(self.paddle_x - half, PADDLE_Y - 4.0));
            self.bolts.push(vec2(self.paddle_x + half, PADDLE_Y - 4.0));
        }

        self.update_balls(dt);
        self.update_bolts(dt);
        self.update_capsules(dt);
        self.update_particles(dt);

        if self.breakable_left == 0 {
            self.level_bonus = 500 + 100 * (self.level as u32 + 1) + 250 * self.lives.max(0) as u32;
            self.add_score(self.level_bonus);
            self.state = State::LevelDone;
            self.audio.play(Sfx::LevelClear);
            self.capsules.clear();
            self.bolts.clear();
            return;
        }

        if self.balls.is_empty() {
            self.lose_life();
        }
    }

    fn launch_balls(&mut self) {
        self.audio.play(Sfx::Launch);
        let speed = self.ball_speed();
        let half = self.paddle_w / 2.0;
        for b in self.balls.iter_mut() {
            if let Some(off) = b.stuck.take() {
                let mut a = (off / half).clamp(-1.0, 1.0) * 0.8;
                if a.abs() < 0.12 {
                    a = rand::gen_range(-0.35, 0.35);
                }
                b.vel = vec2(a.sin(), -a.cos()) * speed;
            }
        }
    }

    fn lose_life(&mut self) {
        self.lives -= 1;
        self.shake = 0.4;
        self.capsules.clear();
        self.bolts.clear();
        self.reset_effects();
        if self.lives <= 0 {
            self.audio.play(Sfx::GameOver);
            self.finish_game(false);
        } else {
            self.audio.play(Sfx::LoseLife);
            self.spawn_stuck_ball();
        }
    }

    fn update_balls(&mut self, dt: f32) {
        let speed = self.ball_speed();
        let fire = self.fire > 0.0;
        let (px, pw) = (self.paddle_x, self.paddle_w);
        let sticky = self.sticky > 0.0;
        let mut balls = std::mem::take(&mut self.balls);
        let mut shield_hit = false;

        for b in balls.iter_mut() {
            if let Some(off) = b.stuck {
                let off = off.clamp(-pw / 2.0, pw / 2.0);
                b.stuck = Some(off);
                b.pos = vec2(px + off, PADDLE_Y - BALL_R);
                continue;
            }
            let len = b.vel.length();
            b.vel = if len > 0.01 { b.vel / len * speed } else { vec2(0.0, -speed) };

            let steps = ((speed * dt) / 3.0).ceil().max(1.0) as i32;
            let sdt = dt / steps as f32;
            for _ in 0..steps {
                b.pos += b.vel * sdt;

                // Walls
                if b.pos.x < BALL_R {
                    b.pos.x = BALL_R;
                    b.vel.x = b.vel.x.abs();
                    self.audio.play(Sfx::Wall);
                } else if b.pos.x > W - BALL_R {
                    b.pos.x = W - BALL_R;
                    b.vel.x = -b.vel.x.abs();
                    self.audio.play(Sfx::Wall);
                }
                if b.pos.y < TOP + BALL_R {
                    b.pos.y = TOP + BALL_R;
                    b.vel.y = b.vel.y.abs();
                    self.audio.play(Sfx::Wall);
                }

                // Shield barrier
                if self.shield && !shield_hit && b.vel.y > 0.0 && b.pos.y + BALL_R >= PADDLE_Y + PADDLE_H + 10.0 {
                    b.vel.y = -b.vel.y.abs();
                    b.pos.y = PADDLE_Y + PADDLE_H + 10.0 - BALL_R;
                    shield_hit = true;
                }

                // Paddle
                if b.vel.y > 0.0
                    && b.pos.y + BALL_R >= PADDLE_Y
                    && b.pos.y < PADDLE_Y + PADDLE_H * 0.5
                    && b.pos.x >= px - pw / 2.0 - BALL_R * 0.6
                    && b.pos.x <= px + pw / 2.0 + BALL_R * 0.6
                {
                    b.pos.y = PADDLE_Y - BALL_R;
                    self.audio.play(Sfx::Paddle);
                    let hit = ((b.pos.x - px) / (pw / 2.0)).clamp(-1.0, 1.0);
                    let a = hit * 1.12;
                    b.vel = vec2(a.sin(), -a.cos()) * speed;
                    if sticky {
                        b.stuck = Some(b.pos.x - px);
                        b.vel = Vec2::ZERO;
                        break;
                    }
                }

                // Bricks
                let mut bounced = false;
                for i in 0..self.bricks.len() {
                    let (rect, kind) = match &self.bricks[i] {
                        Some(br) => (br.rect, br.kind),
                        None => continue,
                    };
                    if (b.pos.x - rect.center().x).abs() > BRICK_W / 2.0 + BALL_R
                        || (b.pos.y - rect.center().y).abs() > BRICK_H / 2.0 + BALL_R
                    {
                        continue;
                    }
                    let closest = vec2(
                        b.pos.x.clamp(rect.left(), rect.right()),
                        b.pos.y.clamp(rect.top(), rect.bottom()),
                    );
                    let d = b.pos - closest;
                    if d.length_squared() >= BALL_R * BALL_R {
                        continue;
                    }
                    let through = fire && kind != Kind::Steel;
                    if !through {
                        if bounced {
                            continue;
                        }
                        bounced = true;
                        if d.length_squared() < 1e-6 {
                            b.vel.y = -b.vel.y;
                        } else {
                            if d.x.abs() > d.y.abs() {
                                b.vel.x = d.x.signum() * b.vel.x.abs();
                            } else {
                                b.vel.y = d.y.signum() * b.vel.y.abs();
                            }
                            b.pos = closest + d.normalize() * (BALL_R + 0.01);
                        }
                    }
                    self.hit_brick(i, if through { 99 } else { 1 });
                }

                // Keep the ball from travelling almost horizontally forever.
                let min_vy = speed * 0.22;
                if b.vel.y.abs() < min_vy {
                    b.vel.y = if b.vel.y < 0.0 { -min_vy } else { min_vy };
                }
            }
        }

        if shield_hit {
            self.shield = false;
            self.audio.play(Sfx::Steel);
            self.toast("Barrier used");
        }
        balls.retain(|b| b.pos.y < H + 20.0);
        self.balls = balls;

        if fire {
            let pts: Vec<Vec2> = self.balls.iter().filter(|b| b.stuck.is_none()).map(|b| b.pos).collect();
            for p in pts {
                self.spawn_particles(p, 1, Color::new(1.0, 0.55, 0.1, 1.0), 40.0, 0.35);
            }
        }
    }

    /// Damage brick `i`. `dmg` of 99 means "destroy outright".
    fn hit_brick(&mut self, i: usize, dmg: u8) {
        let mut stack = vec![(i, dmg)];
        while let Some((i, dmg)) = stack.pop() {
            let Some(br) = self.bricks[i].as_mut() else { continue };
            if br.kind == Kind::Steel {
                br.flash = 0.12;
                self.audio.play(Sfx::Steel);
                continue;
            }
            br.hp = br.hp.saturating_sub(dmg);
            if br.hp > 0 {
                br.flash = 0.12;
                self.audio.play(Sfx::Tough);
                self.add_score(5);
                continue;
            }
            // Destroyed
            let br = self.bricks[i].take().unwrap();
            self.breakable_left -= 1;
            self.audio.play(if br.kind == Kind::Explosive { Sfx::Explode } else { Sfx::brick(i / COLS) });
            let pts = match br.kind {
                Kind::Explosive => 30,
                _ => 10 * br.max_hp as u32,
            };
            self.add_score(pts);
            let color = brick_color(&br);
            self.spawn_particles(br.rect.center(), 10, color, 160.0, 0.7);
            if rand::gen_range(0.0, 1.0) < 0.17 {
                self.capsules.push(Capsule { pos: br.rect.center(), kind: PKind::random() });
            }
            if br.kind == Kind::Explosive {
                self.shake = self.shake.max(0.25);
                self.spawn_particles(br.rect.center(), 24, ORANGE, 300.0, 0.6);
                let (r, c) = ((i / COLS) as i32, (i % COLS) as i32);
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        let (nr, nc) = (r + dr, c + dc);
                        if (dr, dc) != (0, 0) && nr >= 0 && nc >= 0 && (nr as usize) < self.rows && (nc as usize) < COLS {
                            stack.push((nr as usize * COLS + nc as usize, 99));
                        }
                    }
                }
            }
        }
    }

    fn update_bolts(&mut self, dt: f32) {
        let mut bolts = std::mem::take(&mut self.bolts);
        bolts.retain_mut(|p| {
            p.y -= 720.0 * dt;
            if p.y < TOP {
                return false;
            }
            for i in 0..self.bricks.len() {
                if let Some(br) = &self.bricks[i] {
                    if br.rect.contains(*p) {
                        self.hit_brick(i, 1);
                        return false;
                    }
                }
            }
            true
        });
        self.bolts = bolts;
    }

    fn update_capsules(&mut self, dt: f32) {
        let paddle = Rect::new(self.paddle_x - self.paddle_w / 2.0, PADDLE_Y, self.paddle_w, PADDLE_H);
        let mut caught = vec![];
        self.capsules.retain_mut(|c| {
            c.pos.y += 150.0 * dt;
            let r = Rect::new(c.pos.x - 20.0, c.pos.y - 9.0, 40.0, 18.0);
            if r.overlaps(&paddle) {
                caught.push(c.kind);
                return false;
            }
            c.pos.y < H + 20.0
        });
        for k in caught {
            self.apply_powerup(k);
        }
    }

    fn apply_powerup(&mut self, k: PKind) {
        self.add_score(50);
        self.audio.play(if k.good() { Sfx::Good } else { Sfx::Bad });
        self.toast(k.name());
        match k {
            PKind::Wide => {
                self.wide = 20.0;
                self.shrink = 0.0;
            }
            PKind::Shrink => {
                self.shrink = 15.0;
                self.wide = 0.0;
            }
            PKind::Slow => {
                self.slow = 15.0;
                self.fast = 0.0;
            }
            PKind::Fast => {
                self.fast = 12.0;
                self.slow = 0.0;
            }
            PKind::Laser => self.laser = 20.0,
            PKind::Fire => self.fire = 12.0,
            PKind::Sticky => self.sticky = 20.0,
            PKind::Shield => self.shield = true,
            PKind::Life => {
                self.lives = (self.lives + 1).min(9);
                self.audio.play(Sfx::ExtraLife);
            }
            PKind::Death => self.lose_life(),
            PKind::Multi => {
                let snapshot: Vec<(Vec2, Vec2)> =
                    self.balls.iter().filter(|b| b.stuck.is_none()).map(|b| (b.pos, b.vel)).collect();
                for (pos, vel) in snapshot {
                    for ang in [0.45f32, -0.45] {
                        if self.balls.len() < MAX_BALLS {
                            let (s, c) = ang.sin_cos();
                            let v = vec2(vel.x * c - vel.y * s, vel.x * s + vel.y * c);
                            self.balls.push(Ball { pos, vel: v, stuck: None });
                        }
                    }
                }
            }
        }
    }

    fn spawn_particles(&mut self, pos: Vec2, n: usize, color: Color, speed: f32, life: f32) {
        for _ in 0..n {
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            let s = rand::gen_range(0.2, 1.0) * speed;
            let l = rand::gen_range(0.4, 1.0) * life;
            self.particles.push(Particle {
                pos,
                vel: vec2(a.cos(), a.sin()) * s,
                life: l,
                max_life: l,
                color,
                size: rand::gen_range(1.5, 3.5),
            });
        }
        if self.particles.len() > 900 {
            self.particles.drain(0..200);
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in self.particles.iter_mut() {
            p.life -= dt;
            p.vel.y += 380.0 * dt;
            p.pos += p.vel * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    // -------------------------------------------------------------------- draw

    fn draw(&self) {
        // Background gradient
        let strips = 32;
        for i in 0..strips {
            let t = i as f32 / strips as f32;
            let c = Color::new(0.03 + 0.05 * t, 0.03 + 0.03 * t, 0.10 + 0.12 * t, 1.0);
            draw_rectangle(0.0, t * H, W, H / strips as f32 + 1.0, c);
        }
        let time = get_time() as f32;
        for (i, (x, y, s)) in self.stars.iter().enumerate() {
            let tw = 0.5 + 0.5 * (time * 1.5 + i as f32).sin();
            draw_circle(*x, *y, s * 1.3, Color::new(1.0, 1.0, 1.0, 0.15 + 0.25 * tw * s));
        }

        let shake = if self.shake > 0.0 {
            vec2(rand::gen_range(-1.0, 1.0), rand::gen_range(-1.0, 1.0)) * self.shake * 14.0
        } else {
            Vec2::ZERO
        };

        if matches!(self.state, State::Title) {
            self.draw_title(time);
            return;
        }

        // Bricks
        for br in self.bricks.iter().flatten() {
            draw_brick(br, shake);
        }

        // Shield barrier
        if self.shield {
            let y = PADDLE_Y + PADDLE_H + 10.0 + shake.y;
            draw_rectangle(0.0, y, W, 4.0, Color::new(0.4, 0.9, 1.0, 0.9));
            draw_rectangle(0.0, y - 3.0, W, 10.0, Color::new(0.4, 0.9, 1.0, 0.2));
        }

        // Capsules
        for c in &self.capsules {
            draw_capsule(c, shake);
        }

        // Bolts
        for p in &self.bolts {
            draw_rectangle(p.x - 1.5 + shake.x, p.y - 8.0 + shake.y, 3.0, 14.0, Color::new(1.0, 0.3, 0.3, 1.0));
            draw_rectangle(p.x - 3.5 + shake.x, p.y - 8.0 + shake.y, 7.0, 14.0, Color::new(1.0, 0.3, 0.3, 0.3));
        }

        // Particles
        for p in &self.particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            draw_rectangle(
                p.pos.x + shake.x,
                p.pos.y + shake.y,
                p.size,
                p.size,
                Color::new(p.color.r, p.color.g, p.color.b, a),
            );
        }

        self.draw_paddle(shake);

        // Balls
        for b in &self.balls {
            let p = b.pos + shake;
            if self.fire > 0.0 {
                draw_circle(p.x, p.y, BALL_R + 5.0, Color::new(1.0, 0.4, 0.0, 0.25));
                draw_circle(p.x, p.y, BALL_R, Color::new(1.0, 0.6, 0.1, 1.0));
                draw_circle(p.x, p.y, BALL_R * 0.55, Color::new(1.0, 0.95, 0.6, 1.0));
            } else {
                draw_circle(p.x, p.y, BALL_R + 4.0, Color::new(0.7, 0.85, 1.0, 0.15));
                draw_circle(p.x, p.y, BALL_R, Color::new(0.85, 0.9, 1.0, 1.0));
                draw_circle(p.x - 2.0, p.y - 2.0, BALL_R * 0.4, WHITE);
            }
        }

        self.draw_hud();

        // Banner / overlays
        match self.state {
            State::Playing => {
                if self.banner > 0.0 {
                    let a = self.banner.min(1.0);
                    center_text(&format!("LEVEL {}", self.level + 1), 330.0, 54.0, Color::new(1.0, 1.0, 1.0, a));
                    center_text(self.level_name, 368.0, 28.0, Color::new(0.8, 0.9, 1.0, a));
                }
                if self.balls.iter().any(|b| b.stuck.is_some()) {
                    center_text("Click or press SPACE to launch", 520.0, 22.0, Color::new(1.0, 1.0, 1.0, 0.6 + 0.4 * (time * 4.0).sin()));
                }
            }
            State::Paused => {
                overlay();
                center_text("PAUSED", 300.0, 60.0, WHITE);
                center_text("P / Esc / click to resume", 345.0, 24.0, LIGHTGRAY);
                center_text("F - fullscreen    M - mute    Q - end game", 385.0, 22.0, LIGHTGRAY);
            }
            State::LevelDone => {
                overlay();
                center_text("LEVEL CLEARED!", 270.0, 56.0, YELLOW);
                center_text(&format!("Bonus  +{}", self.level_bonus), 320.0, 30.0, WHITE);
                center_text(&format!("Score  {}", self.score), 355.0, 30.0, WHITE);
                center_text("Press ENTER or click to continue", 420.0, 24.0, LIGHTGRAY);
            }
            State::EnterName => {
                overlay();
                let (head, col) = if self.won {
                    ("YOU WIN!", YELLOW)
                } else {
                    ("GAME OVER", Color::new(1.0, 0.35, 0.35, 1.0))
                };
                center_text(head, 230.0, 64.0, col);
                center_text(&format!("Score {}   Level {}", self.score, self.level + 1), 280.0, 28.0, WHITE);
                center_text("NEW HIGH SCORE!", 340.0, 36.0, YELLOW);
                center_text("Enter your name:", 385.0, 26.0, LIGHTGRAY);
                let cursor = if (time * 2.0) as i32 % 2 == 0 { "_" } else { " " };
                center_text(&format!("{}{}", self.name_buf, cursor), 430.0, 40.0, WHITE);
                center_text("Press ENTER to save", 490.0, 22.0, LIGHTGRAY);
            }
            State::GameOver | State::Won => {
                overlay();
                if self.state == State::Won {
                    center_text("YOU WIN!", 120.0, 64.0, YELLOW);
                    center_text(&format!("All 50 levels cleared!   Final score {}", self.score), 160.0, 26.0, WHITE);
                } else {
                    center_text("GAME OVER", 120.0, 64.0, Color::new(1.0, 0.35, 0.35, 1.0));
                    center_text(&format!("Reached level {}   Score {}", self.level + 1, self.score), 160.0, 26.0, WHITE);
                }
                self.draw_scores(215.0, 28.0, self.new_rank);
                center_text("Press ENTER or click to return to title", 580.0, 24.0, LIGHTGRAY);
            }
            State::Title => {}
        }
    }

    fn draw_title(&self, time: f32) {
        for br in self.bricks.iter().flatten() {
            let mut b = Brick { rect: br.rect, kind: br.kind, hp: br.hp, max_hp: br.max_hp, hue: br.hue, flash: 0.0 };
            b.rect.y -= 0.0;
            draw_brick(&b, Vec2::ZERO);
        }
        overlay();
        center_text("RUSTBALL", 130.0, 96.0, Color::new(0.4, 0.8, 1.0, 1.0));
        center_text("a DX-Ball tribute written in Rust", 170.0, 26.0, LIGHTGRAY);
        if self.show_scores {
            self.draw_scores(235.0, 28.0, None);
            center_text("H / Tab - back", 570.0, 20.0, LIGHTGRAY);
            return;
        }
        let lines = [
            "Mouse or Left/Right (A/D) - move paddle",
            "Click / Space - launch ball, fire laser",
            "P or Esc - pause",
            "",
            "E expand  M multi-ball  S slow  L laser  F fireball",
            "C catch  B barrier  + extra life",
            "Avoid:  - shrink   > fast ball   X death",
            "",
            "F / F11 - fullscreen    M - mute    H - high scores    Esc - quit",
        ];
        for (i, l) in lines.iter().enumerate() {
            center_text(l, 250.0 + i as f32 * 26.0, 22.0, WHITE);
        }
        let a = 0.6 + 0.4 * (time * 3.0).sin();
        center_text("Press ENTER or click to start", 540.0, 30.0, Color::new(1.0, 1.0, 0.4, a));
        if self.level > 0 {
            center_text(&format!("(starting at level {})", self.level + 1), 575.0, 20.0, LIGHTGRAY);
        }
    }

    fn draw_scores(&self, y0: f32, row_h: f32, highlight: Option<usize>) {
        center_text("HIGH SCORES", y0, 34.0, Color::new(1.0, 0.9, 0.3, 1.0));
        if self.scores.entries.is_empty() {
            center_text("No scores yet - be the first!", y0 + 50.0, 24.0, LIGHTGRAY);
            return;
        }
        for (i, e) in self.scores.entries.iter().enumerate() {
            let y = y0 + 38.0 + i as f32 * row_h;
            let col = if Some(i) == highlight {
                YELLOW
            } else if i < 3 {
                WHITE
            } else {
                LIGHTGRAY
            };
            if Some(i) == highlight {
                draw_rectangle(215.0, y - 20.0, 370.0, row_h - 2.0, Color::new(1.0, 1.0, 0.3, 0.15));
            }
            draw_text(&format!("{:>2}.", i + 1), 230.0, y, 24.0, col);
            draw_text(&e.name, 275.0, y, 24.0, col);
            draw_text(&format!("Lv {}", e.level), 435.0, y, 24.0, col);
            let sc = e.score.to_string();
            let w = measure_text(&sc, None, 24, 1.0).width;
            draw_text(&sc, 575.0 - w, y, 24.0, col);
        }
    }

    fn draw_paddle(&self, shake: Vec2) {
        let x = self.paddle_x - self.paddle_w / 2.0 + shake.x;
        let y = PADDLE_Y + shake.y;
        let w = self.paddle_w;
        let base = if self.shrink > 0.0 { Color::new(0.9, 0.3, 0.3, 1.0) } else { Color::new(0.55, 0.65, 0.8, 1.0) };
        draw_rectangle(x + 6.0, y, w - 12.0, PADDLE_H, base);
        draw_circle(x + 6.0, y + PADDLE_H / 2.0, PADDLE_H / 2.0, base);
        draw_circle(x + w - 6.0, y + PADDLE_H / 2.0, PADDLE_H / 2.0, base);
        draw_rectangle(x + 6.0, y + 1.0, w - 12.0, 4.0, Color::new(1.0, 1.0, 1.0, 0.4));
        draw_rectangle(x + 6.0, y + PADDLE_H - 4.0, w - 12.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.25));
        if self.laser > 0.0 {
            for cx in [x + 6.0, x + w - 6.0] {
                draw_rectangle(cx - 3.0, y - 8.0, 6.0, 10.0, Color::new(1.0, 0.3, 0.3, 1.0));
            }
        }
        if self.sticky > 0.0 {
            draw_rectangle(x + 4.0, y - 3.0, w - 8.0, 3.0, Color::new(0.4, 1.0, 0.5, 0.9));
        }
    }

    fn draw_hud(&self) {
        draw_rectangle(0.0, 0.0, W, TOP, Color::new(0.0, 0.0, 0.0, 0.55));
        draw_line(0.0, TOP, W, TOP, 2.0, Color::new(0.4, 0.6, 1.0, 0.6));
        draw_text(&format!("SCORE {}", self.score), 12.0, 30.0, 28.0, WHITE);
        let lvl = format!("LEVEL {}/{}  {}", self.level + 1, LEVEL_COUNT, self.level_name);
        let d = measure_text(&lvl, None, 24, 1.0);
        draw_text(&lvl, W / 2.0 - d.width / 2.0, 30.0, 24.0, Color::new(0.8, 0.9, 1.0, 1.0));
        for i in 0..self.lives.max(0) {
            let x = W - 24.0 - i as f32 * 26.0;
            draw_circle(x, 24.0, 7.0, Color::new(0.85, 0.9, 1.0, 1.0));
        }

        // Active effects
        let mut fx: Vec<(&str, f32, Color)> = vec![];
        if self.wide > 0.0 { fx.push(("Expand", self.wide, GREEN)); }
        if self.shrink > 0.0 { fx.push(("Shrink", self.shrink, RED)); }
        if self.slow > 0.0 { fx.push(("Slow", self.slow, SKYBLUE)); }
        if self.fast > 0.0 { fx.push(("Fast", self.fast, RED)); }
        if self.laser > 0.0 { fx.push(("Laser", self.laser, ORANGE)); }
        if self.fire > 0.0 { fx.push(("Fire", self.fire, ORANGE)); }
        if self.sticky > 0.0 { fx.push(("Catch", self.sticky, LIME)); }
        if self.shield { fx.push(("Barrier", 20.0, SKYBLUE)); }
        for (i, (n, t, c)) in fx.iter().enumerate() {
            let y = H - 14.0 - i as f32 * 16.0;
            draw_text(n, 8.0, y, 16.0, *c);
            draw_rectangle(70.0, y - 9.0, (t / 20.0).min(1.0) * 60.0, 6.0, *c);
        }
        if self.toast_t > 0.0 {
            center_text(&self.toast, 500.0, 28.0, Color::new(1.0, 1.0, 0.6, self.toast_t.min(1.0)));
        }
    }
}

fn brick_color(b: &Brick) -> Color {
    match b.kind {
        Kind::Normal => hsl_to_rgb(b.hue, 0.75, 0.52),
        Kind::Tough(_) => {
            let t = b.hp as f32 / b.max_hp.max(1) as f32;
            hsl_to_rgb(0.60 + 0.05 * b.max_hp as f32, 0.35 + 0.2 * t, 0.30 + 0.2 * (1.0 - t))
        }
        Kind::Steel => Color::new(0.6, 0.62, 0.68, 1.0),
        Kind::Explosive => Color::new(0.95, 0.35, 0.1, 1.0),
    }
}

fn draw_brick(b: &Brick, shake: Vec2) {
    let r = Rect::new(b.rect.x + shake.x, b.rect.y + shake.y, b.rect.w, b.rect.h);
    let mut c = brick_color(b);
    if b.flash > 0.0 {
        c = Color::new((c.r + 0.5).min(1.0), (c.g + 0.5).min(1.0), (c.b + 0.5).min(1.0), 1.0);
    }
    draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, c);
    draw_rectangle(r.x + 1.0, r.y + 1.0, r.w - 2.0, 5.0, Color::new(1.0, 1.0, 1.0, 0.35));
    draw_rectangle(r.x + 1.0, r.y + r.h - 6.0, r.w - 2.0, 5.0, Color::new(0.0, 0.0, 0.0, 0.28));
    draw_rectangle_lines(r.x + 1.0, r.y + 1.0, r.w - 2.0, r.h - 2.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.5));
    match b.kind {
        Kind::Steel => {
            for (dx, dy) in [(6.0, 6.0), (r.w - 6.0, 6.0), (6.0, r.h - 6.0), (r.w - 6.0, r.h - 6.0)] {
                draw_circle(r.x + dx, r.y + dy, 1.8, Color::new(0.3, 0.3, 0.35, 1.0));
            }
        }
        Kind::Explosive => {
            draw_circle(r.center().x, r.center().y, 6.0, Color::new(0.1, 0.05, 0.05, 1.0));
            draw_circle(r.center().x, r.center().y, 3.0, Color::new(1.0, 0.85, 0.2, 1.0));
        }
        Kind::Tough(_) => {
            // Pips show remaining hits.
            for i in 0..b.hp {
                draw_circle(r.center().x - (b.hp as f32 - 1.0) * 4.0 + i as f32 * 8.0, r.center().y, 2.2, WHITE);
            }
        }
        Kind::Normal => {}
    }
}

fn draw_capsule(c: &Capsule, shake: Vec2) {
    let col = if c.kind.good() { Color::new(0.2, 0.75, 0.35, 1.0) } else { Color::new(0.85, 0.2, 0.2, 1.0) };
    let (x, y) = (c.pos.x + shake.x, c.pos.y + shake.y);
    draw_rectangle(x - 14.0, y - 9.0, 28.0, 18.0, col);
    draw_circle(x - 14.0, y, 9.0, col);
    draw_circle(x + 14.0, y, 9.0, col);
    draw_rectangle(x - 14.0, y - 8.0, 28.0, 5.0, Color::new(1.0, 1.0, 1.0, 0.3));
    let d = measure_text(c.kind.label(), None, 22, 1.0);
    draw_text(c.kind.label(), x - d.width / 2.0, y + 7.0, 22.0, WHITE);
}

fn overlay() {
    draw_rectangle(0.0, 0.0, W, H, Color::new(0.0, 0.0, 0.05, 0.72));
}

fn center_text(s: &str, y: f32, size: f32, color: Color) {
    let d = measure_text(s, None, size as u16, 1.0);
    draw_text(s, W / 2.0 - d.width / 2.0, y, size, color);
}

#[macroquad::main(window_conf)]
async fn main() {
    // Optional: `rustball 17` starts at level 17.
    let start = std::env::args()
        .nth(1)
        .and_then(|a| a.parse::<usize>().ok())
        .map(|n| n.clamp(1, LEVEL_COUNT) - 1)
        .unwrap_or(0);
    rand::srand((get_time() * 1_000_000.0) as u64);
    let mut game = Game::new(start);
    let mut grabbed = false;

    while !game.quit {
        // Scale the fixed 800x640 playfield to fit the window, keeping aspect ratio.
        let (sw, sh) = (screen_width(), screen_height());
        game.view_scale = (sw / W).min(sh / H).max(0.01);
        let dt = get_frame_time().min(1.0 / 30.0);
        game.update(dt);

        // Lock the mouse to the window while playing; release it everywhere else.
        let want_grab = game.state == State::Playing;
        if want_grab != grabbed {
            set_cursor_grab(want_grab);
            show_mouse(!want_grab);
            grabbed = want_grab;
        }

        clear_background(BLACK);
        let s = game.view_scale;
        set_camera(&Camera2D {
            target: vec2(W / 2.0, H / 2.0),
            zoom: vec2(2.0 * s / sw, 2.0 * s / sh),
            ..Default::default()
        });
        game.draw();
        set_default_camera();
        next_frame().await;
    }
}
