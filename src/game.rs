use std::f32::consts::{PI, TAU};

pub const W: f32 = 360.0;
pub const TOP: f32 = 64.0; // faixa do HUD
pub const FINAL_WAVE: u32 = 15;
pub const UPGRADES: usize = 12;

// poderes (mesma ordem da lista no JavaScript)
pub const FIRE: usize = 0;
pub const CHAIN: usize = 1;
pub const BLAST: usize = 2;
pub const BIG: usize = 3;
pub const POWER: usize = 4;
pub const FOCUS: usize = 5;
pub const LIFE: usize = 6;
pub const SHIELD: usize = 7;
pub const MAGNET: usize = 8;
pub const CLONE: usize = 9;
pub const NOVA: usize = 10;
pub const CRIT: usize = 11;

// sons/eventos
const S_LAUNCH: f32 = 0.0;
const S_HIT: f32 = 1.0;
const S_KILL: f32 = 2.0;
const S_HURT: f32 = 3.0;
const S_WALL: f32 = 4.0;
const S_BLOCK: f32 = 5.0;
const S_WAVE: f32 = 6.0;
const S_PICK: f32 = 7.0;
const S_SHARD: f32 = 8.0;
const S_BOSS: f32 = 9.0;
const S_BOOM: f32 = 10.0;
const S_OVER: f32 = 11.0;
const S_WIN: f32 = 12.0;
const S_SHOOT: f32 = 13.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Playing = 1,
    Choosing = 2,
    Over = 3,
    Won = 4,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Drifter,
    Dart,
    Shield,
    Shooter,
    Splitter,
    Mini,
    Boss,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct V {
    pub x: f32,
    pub y: f32,
}
pub fn v(x: f32, y: f32) -> V {
    V { x, y }
}
impl V {
    pub fn add(self, o: V) -> V {
        v(self.x + o.x, self.y + o.y)
    }
    pub fn sub(self, o: V) -> V {
        v(self.x - o.x, self.y - o.y)
    }
    pub fn mul(self, s: f32) -> V {
        v(self.x * s, self.y * s)
    }
    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn norm(self) -> V {
        let l = self.len();
        if l > 1e-5 {
            self.mul(1.0 / l)
        } else {
            v(0.0, 0.0)
        }
    }
    pub fn dot(self, o: V) -> f32 {
        self.x * o.x + self.y * o.y
    }
    pub fn from_angle(a: f32) -> V {
        v(a.cos(), a.sin())
    }
}

pub struct Enemy {
    pub kind: Kind,
    pub p: V,
    pub vel: V,
    pub hp: f32,
    pub max: f32,
    pub r: f32,
    pub spawn: f32, // aviso de surgimento; inofensivo enquanto > 0
    pub t: f32,
    pub phase: u8,
    pub face: f32,
    pub hit_cd: f32,
    pub flash: f32,
}

struct Particle {
    p: V,
    vel: V,
    life: f32,
    max: f32,
    r: f32,
    color: f32,
}
struct Text {
    p: V,
    life: f32,
    value: f32,
    kind: f32,
}
struct Ring {
    p: V,
    r: f32,
    max: f32,
    life: f32,
    color: f32,
}
struct Arc {
    a: V,
    b: V,
    life: f32,
}
struct Fire {
    p: V,
    life: f32,
}
struct Bullet {
    p: V,
    vel: V,
}
struct Shard {
    p: V,
    vel: V,
    life: f32,
}
struct Clone_ {
    p: V,
    vel: V,
    life: f32,
}

pub struct Game {
    pub h: f32,
    rng: u32,
    pub state: State,
    pub p: V,
    pub vel: V,
    pub lives: i32,
    max_lives: i32,
    pub invuln: f32,
    pub focus: f32,
    focus_max: f32,
    pub cooldown: f32,
    pub aim: Option<V>,
    pub combo: u32,
    pub best_combo: u32,
    pub score: u32,
    pub shards: u32,
    pub wave: u32,
    pub endless: bool,
    bounced: bool,
    moving: bool,
    shield_up: bool,
    perma_power: f32,
    pub levels: [u8; UPGRADES],
    pub offers: [usize; 3],
    pub enemies: Vec<Enemy>,
    queue: Vec<Kind>,
    spawn_t: f32,
    clear_t: f32,
    bullets: Vec<Bullet>,
    particles: Vec<Particle>,
    texts: Vec<Text>,
    rings: Vec<Ring>,
    arcs: Vec<Arc>,
    fires: Vec<Fire>,
    drops: Vec<Shard>,
    clones: Vec<Clone_>,
    trail: Vec<V>,
    shake: f32,
    hitstop: f32,
    banner: f32,
    time: f32,
    pub draw: Vec<f32>,
    pub hud: [f32; 20],
    pub events: Vec<f32>,
}

impl Game {
    pub fn new(seed: u32, height: f32) -> Game {
        let h = height.clamp(520.0, 820.0);
        Game {
            h,
            rng: seed.max(1),
            state: State::Playing,
            p: v(W / 2.0, h * 0.72),
            vel: V::default(),
            lives: 3,
            max_lives: 3,
            invuln: 0.0,
            focus: 1.0,
            focus_max: 1.0,
            cooldown: 0.0,
            aim: None,
            combo: 0,
            best_combo: 0,
            score: 0,
            shards: 0,
            wave: 0,
            endless: false,
            bounced: false,
            moving: false,
            shield_up: false,
            perma_power: 0.0,
            levels: [0; UPGRADES],
            offers: [0, 1, 2],
            enemies: Vec::new(),
            queue: Vec::new(),
            spawn_t: 0.0,
            clear_t: 0.0,
            bullets: Vec::new(),
            particles: Vec::new(),
            texts: Vec::new(),
            rings: Vec::new(),
            arcs: Vec::new(),
            fires: Vec::new(),
            drops: Vec::new(),
            clones: Vec::new(),
            trail: Vec::new(),
            shake: 0.0,
            hitstop: 0.0,
            banner: 0.0,
            time: 0.0,
            draw: Vec::with_capacity(16384),
            hud: [0.0; 20],
            events: Vec::new(),
        }
    }

    pub fn apply_perma(&mut self, life: u32, focus: u32, power: u32) {
        self.max_lives += life.min(2) as i32;
        self.lives = self.max_lives;
        self.focus_max = 1.0 + 0.15 * focus.min(3) as f32;
        self.focus = self.focus_max;
        self.perma_power = 0.04 * power.min(3) as f32;
    }

    pub fn begin(&mut self) {
        self.next_wave();
    }

    fn rand(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / 16_777_216.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.rand()
    }
    fn sound(&mut self, id: f32, pitch: f32) {
        if self.events.len() < 64 {
            self.events.push(id);
            self.events.push(pitch);
        }
    }
    pub fn radius(&self) -> f32 {
        11.0 + 3.0 * self.levels[BIG] as f32
    }
    fn max_speed(&self) -> f32 {
        980.0 * (1.0 + 0.12 * self.levels[POWER] as f32 + self.perma_power)
    }

    // ---------- ondas ----------
    pub fn wave_list(&mut self, w: u32) -> Vec<Kind> {
        use Kind::*;
        if w % 5 == 0 {
            let mut l = vec![Boss];
            for _ in 0..(w / 5 - 1).min(3) {
                l.push(Dart);
            }
            return l;
        }
        // cada inimigo novo estreia em pequena quantidade
        match w {
            1 => return vec![Drifter; 4],
            2 => return vec![Drifter; 6],
            3 => return vec![Dart, Dart, Drifter, Drifter, Drifter],
            4 => return vec![Shield, Shield, Drifter, Drifter, Drifter, Drifter],
            6 => return vec![Shooter, Shooter, Drifter, Drifter, Drifter, Dart],
            7 => return vec![Splitter, Splitter, Splitter, Drifter, Drifter, Dart],
            _ => {}
        }
        let count = (8 + w * 3 / 2).min(34);
        let pool = [Drifter, Drifter, Drifter, Dart, Dart, Shield, Shooter, Splitter];
        let mut l = Vec::new();
        let mut shooters = 0;
        for _ in 0..count {
            let mut k = pool[(self.rand() * pool.len() as f32) as usize % pool.len()];
            if k == Shooter {
                shooters += 1;
                if shooters > 1 + w / 6 {
                    k = Drifter;
                }
            }
            l.push(k);
        }
        l
    }

    fn next_wave(&mut self) {
        self.wave += 1;
        self.queue = self.wave_list(self.wave);
        self.queue.reverse();
        self.spawn_t = 0.6;
        self.clear_t = 0.0;
        self.banner = 1.6;
        self.state = State::Playing;
        self.bullets.clear();
        self.shield_up = self.levels[SHIELD] > 0;
        self.sound(if self.wave % 5 == 0 { S_BOSS } else { S_WAVE }, 1.0);
    }

    fn make(&mut self, kind: Kind, p: V) -> Enemy {
        let tier = self.wave / 5;
        let (mut hp, r) = match kind {
            Kind::Drifter => (1.0, 13.0),
            Kind::Dart => (1.0, 12.0),
            Kind::Shield => (2.0, 15.0),
            Kind::Shooter => (2.0, 14.0),
            Kind::Splitter => (2.0, 17.0),
            Kind::Mini => (1.0, 9.0),
            Kind::Boss => (10.0 + 12.0 * tier as f32, 38.0),
        };
        if self.wave > 10 && matches!(kind, Kind::Drifter | Kind::Dart) {
            hp += 1.0;
        }
        if kind != Kind::Boss && kind != Kind::Mini && self.wave > FINAL_WAVE {
            hp += ((self.wave - FINAL_WAVE) / 4) as f32;
        }
        Enemy {
            kind,
            p,
            vel: V::default(),
            hp,
            max: hp,
            r,
            spawn: if kind == Kind::Mini { 0.25 } else { 0.9 },
            t: self.range(0.5, 2.5),
            phase: 0,
            face: PI / 2.0,
            hit_cd: 0.0,
            flash: 0.0,
        }
    }

    fn spawn_point(&mut self) -> V {
        let mut best = v(W / 2.0, TOP + 80.0);
        for _ in 0..12 {
            let c = v(self.range(30.0, W - 30.0), self.range(TOP + 30.0, self.h - 40.0));
            best = c;
            if c.sub(self.p).len() > 150.0 {
                break;
            }
        }
        best
    }

    // ---------- entrada ----------
    pub fn set_aim(&mut self, dx: f32, dy: f32) {
        if self.state == State::Playing {
            self.aim = Some(v(dx, dy));
        }
    }

    pub fn launch_velocity(&self, drag: V) -> Option<V> {
        let l = drag.len();
        if l < 14.0 {
            return None;
        }
        let power = ((l - 14.0) / 76.0).min(1.0);
        Some(drag.norm().mul(-self.max_speed() * (0.45 + 0.55 * power)))
    }

    pub fn release(&mut self) {
        let Some(drag) = self.aim.take() else { return };
        if self.state != State::Playing || self.cooldown > 0.0 {
            return;
        }
        let Some(vel) = self.launch_velocity(drag) else { return };
        self.vel = vel;
        self.combo = 0;
        self.bounced = false;
        self.moving = true;
        self.cooldown = 0.8;
        self.sound(S_LAUNCH, vel.len() / self.max_speed());
        if self.levels[CLONE] > 0 {
            let n = self.levels[CLONE];
            for i in 0..n {
                let a = if i % 2 == 0 { 0.45 } else { -0.45 } * (1.0 + (i / 2) as f32);
                let (s, c) = (a as f32).sin_cos();
                let cv = v(vel.x * c - vel.y * s, vel.x * s + vel.y * c);
                self.clones.push(Clone_ { p: self.p, vel: cv, life: 0.9 });
            }
        }
    }

    pub fn choose(&mut self, i: usize) {
        if self.state != State::Choosing || i > 2 {
            return;
        }
        let u = self.offers[i];
        if u < UPGRADES {
            self.levels[u] += 1;
        }
        match u {
            LIFE => {
                self.max_lives += 1;
                self.lives = (self.lives + 2).min(self.max_lives);
            }
            FOCUS => {
                self.focus_max += 0.4;
                self.focus = self.focus_max;
            }
            _ => {}
        }
        self.sound(S_PICK, 1.0);
        self.next_wave();
    }

    pub fn continue_endless(&mut self) {
        if self.state == State::Won {
            self.endless = true;
            self.offer();
        }
    }

    fn offer(&mut self) {
        let mut pool: Vec<usize> = (0..UPGRADES)
            .filter(|&u| self.levels[u] < if u == SHIELD || u == CLONE { 2 } else { 3 })
            .collect();
        for slot in 0..3 {
            if pool.is_empty() {
                // tudo no máximo: cura
                self.offers[slot] = UPGRADES;
                continue;
            }
            let i = (self.rand() * pool.len() as f32) as usize % pool.len();
            self.offers[slot] = pool.remove(i);
        }
        if self.offers[0] == UPGRADES {
            self.lives = self.max_lives;
        }
        self.state = State::Choosing;
    }

    // ---------- efeitos ----------
    fn burst(&mut self, p: V, n: usize, speed: f32, color: f32) {
        for _ in 0..n {
            if self.particles.len() >= 260 {
                break;
            }
            let a = self.range(0.0, TAU);
            let s = self.range(0.25, 1.0) * speed;
            let life = self.range(0.25, 0.6);
            let r = self.range(1.5, 3.5);
            self.particles.push(Particle { p, vel: V::from_angle(a).mul(s), life, max: life, r, color });
        }
    }
    fn ring(&mut self, p: V, max: f32, color: f32) {
        self.rings.push(Ring { p, r: 4.0, max, life: 0.35, color });
    }

    // ---------- dano ----------
    fn damage(&mut self, i: usize, dmg: f32, secondary: bool) {
        let e = &mut self.enemies[i];
        if e.hp <= 0.0 {
            return;
        }
        e.hp -= dmg;
        e.flash = 0.12;
        let (p, dead, kind) = (e.p, e.hp <= 0.0, e.kind);
        if !dead {
            self.sound(S_HIT, 1.0);
            self.burst(p, 6, 160.0, color_of(kind));
            return;
        }
        self.combo += 1;
        self.best_combo = self.best_combo.max(self.combo);
        let base = match kind {
            Kind::Boss => 500,
            Kind::Mini => 10,
            Kind::Drifter => 20,
            _ => 35,
        };
        let pts = base * self.combo.min(20);
        self.score += pts;
        self.texts.push(Text { p, life: 0.8, value: pts as f32, kind: 0.0 });
        if self.combo >= 3 {
            self.texts.push(Text { p: v(p.x, p.y - 18.0), life: 0.8, value: self.combo as f32, kind: 1.0 });
        }
        self.sound(S_KILL, self.combo as f32);
        self.burst(p, if kind == Kind::Boss { 80 } else { 14 }, 280.0, color_of(kind));
        self.ring(p, if kind == Kind::Boss { 180.0 } else { 34.0 }, color_of(kind));
        self.shake = self.shake.max(if kind == Kind::Boss { 14.0 } else { 3.0 + self.combo.min(8) as f32 * 0.6 });
        if !secondary {
            self.hitstop = if kind == Kind::Boss { 0.18 } else { 0.035 };
        }
        // abate recarrega o lançamento
        self.cooldown = self.cooldown.min(0.15);
        self.focus = (self.focus + 0.15).min(self.focus_max);
        let drops = match kind {
            Kind::Boss => 15,
            Kind::Mini => 0,
            _ => {
                if self.rand() < 0.3 {
                    1
                } else {
                    0
                }
            }
        };
        for _ in 0..drops {
            let a = self.range(0.0, TAU);
            let s = self.range(40.0, 160.0);
            self.drops.push(Shard { p, vel: V::from_angle(a).mul(s), life: 8.0 });
        }
        if kind == Kind::Splitter {
            for d in [-1.0f32, 1.0] {
                let mut m = self.make(Kind::Mini, v((p.x + d * 14.0).clamp(10.0, W - 10.0), p.y));
                m.vel = v(d * 130.0, 0.0);
                m.hit_cd = 0.3;
                self.enemies.push(m);
            }
        }
        if self.levels[CHAIN] > 0 && !secondary {
            self.chain(p, self.levels[CHAIN] as usize);
        }
    }

    fn chain(&mut self, from: V, jumps: usize) {
        let mut a = from;
        let mut done: Vec<usize> = Vec::new();
        for _ in 0..jumps {
            let mut best: Option<(usize, f32)> = None;
            for (i, e) in self.enemies.iter().enumerate() {
                if e.hp <= 0.0 || e.spawn > 0.0 || done.contains(&i) {
                    continue;
                }
                let d = e.p.sub(a).len();
                if d < 130.0 && best.map_or(true, |b| d < b.1) {
                    best = Some((i, d));
                }
            }
            let Some((i, _)) = best else { break };
            let b = self.enemies[i].p;
            self.arcs.push(Arc { a, b, life: 0.18 });
            done.push(i);
            self.damage(i, 1.0, true);
            a = b;
        }
    }

    fn blast(&mut self, p: V, r: f32) {
        self.ring(p, r, 3.0);
        self.burst(p, 10, 220.0, 3.0);
        self.sound(S_BOOM, 1.0);
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.spawn <= 0.0 && e.p.sub(p).len() < r + e.r {
                self.damage(i, 1.0, true);
            }
        }
        self.bullets.retain(|b| b.p.sub(p).len() > r);
    }

    fn hurt(&mut self) {
        if self.invuln > 0.0 || self.state != State::Playing {
            return;
        }
        self.invuln = 1.5;
        if self.shield_up {
            self.shield_up = false;
            self.sound(S_BLOCK, 1.0);
            self.ring(self.p, 60.0, 1.0);
            if self.levels[SHIELD] > 1 {
                self.blast(self.p, 80.0);
            }
            return;
        }
        self.lives -= 1;
        self.combo = 0;
        self.shake = 12.0;
        self.hitstop = 0.12;
        self.sound(S_HURT, 1.0);
        self.burst(self.p, 30, 300.0, 2.0);
        self.ring(self.p, 90.0, 2.0);
        // afasta quem está perto para dar respiro
        for e in &mut self.enemies {
            let d = e.p.sub(self.p);
            if d.len() < 110.0 && e.kind != Kind::Boss {
                e.vel = d.norm().mul(320.0);
            }
        }
        self.bullets.retain(|b| b.p.sub(self.p).len() > 130.0);
        if self.lives <= 0 {
            self.state = State::Over;
            self.aim = None;
            self.sound(S_OVER, 1.0);
        }
    }

    // ---------- atualização ----------
    pub fn update(&mut self, real_dt: f32) {
        let real_dt = real_dt.clamp(0.0, 0.05);
        self.time += real_dt;
        self.shake = (self.shake - real_dt * 40.0).max(0.0);
        if self.state != State::Playing {
            self.effects(real_dt);
            return;
        }
        let mut dt = real_dt;
        if self.hitstop > 0.0 {
            self.hitstop -= real_dt;
            dt *= 0.08;
        }
        if self.aim.is_some() && self.focus > 0.0 {
            self.focus = (self.focus - real_dt * 0.55).max(0.0);
            dt *= 0.22;
        } else if self.aim.is_none() {
            self.focus = (self.focus + real_dt * 0.3).min(self.focus_max);
        }
        self.cooldown = (self.cooldown - real_dt).max(0.0);
        self.invuln = (self.invuln - dt).max(0.0);
        self.banner -= real_dt;

        // sub-passos para não atravessar inimigos nem paredes
        let steps = ((self.vel.len() * dt / 6.0).ceil() as i32).clamp(1, 12);
        for _ in 0..steps {
            self.step_player(dt / steps as f32);
            if self.state != State::Playing {
                return;
            }
        }
        self.step_enemies(dt);
        self.step_extras(dt);
        self.effects(dt);

        if !self.queue.is_empty() {
            self.spawn_t -= dt;
            let alive = self.enemies.len();
            let cap = (6 + self.wave as usize * 2 / 3).min(18);
            if (self.spawn_t <= 0.0 && alive < cap) || alive == 0 {
                let group = if alive == 0 { 4 } else { 2 };
                for _ in 0..group {
                    if let Some(k) = self.queue.pop() {
                        let p = if k == Kind::Boss { v(W / 2.0, TOP + 110.0) } else { self.spawn_point() };
                        let e = self.make(k, p);
                        self.enemies.push(e);
                    }
                }
                self.spawn_t = 1.6;
            }
        }
        if self.queue.is_empty() && self.enemies.is_empty() {
            self.clear_t += real_dt;
            self.bullets.clear();
            if self.clear_t > 0.9 {
                self.aim = None;
                self.shards += self.drops.len() as u32;
                self.drops.clear();
                self.fires.clear();
                self.clones.clear();
                self.vel = V::default();
                if self.wave == FINAL_WAVE && !self.endless {
                    self.state = State::Won;
                    self.sound(S_WIN, 1.0);
                } else {
                    self.offer();
                }
            }
        }
    }

    fn step_player(&mut self, dt: f32) {
        let r = self.radius();
        self.p = self.p.add(self.vel.mul(dt));
        self.vel = self.vel.mul((-1.7 * dt).exp());
        let mut hit_wall = false;
        if self.p.x < r {
            self.p.x = r;
            self.vel.x = self.vel.x.abs();
            hit_wall = true;
        }
        if self.p.x > W - r {
            self.p.x = W - r;
            self.vel.x = -self.vel.x.abs();
            hit_wall = true;
        }
        if self.p.y < TOP + r {
            self.p.y = TOP + r;
            self.vel.y = self.vel.y.abs();
            hit_wall = true;
        }
        if self.p.y > self.h - r {
            self.p.y = self.h - r;
            self.vel.y = -self.vel.y.abs();
            hit_wall = true;
        }
        let speed = self.vel.len();
        if hit_wall && speed > 120.0 {
            self.bounced = true;
            self.sound(S_WALL, speed / self.max_speed());
            self.burst(self.p, 4, 120.0, 0.0);
            if self.levels[BLAST] > 0 && speed > 250.0 {
                self.blast(self.p, 28.0 + 18.0 * self.levels[BLAST] as f32);
            }
        }
        let attacking = speed > 170.0;
        if self.moving && !attacking {
            self.moving = false;
            self.vel = self.vel.mul(0.5);
            if self.levels[NOVA] > 0 {
                self.blast(self.p, 35.0 + 22.0 * self.levels[NOVA] as f32);
            }
            // pequena folga ao parar
            self.invuln = self.invuln.max(0.25);
        }

        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.hp <= 0.0 || e.spawn > 0.0 {
                continue;
            }
            let d = e.p.sub(self.p);
            let dist = d.len();
            if dist > e.r + r {
                continue;
            }
            if attacking {
                if e.hit_cd > 0.0 {
                    continue;
                }
                let (kind, ep, face) = (e.kind, e.p, e.face);
                // escudo: bloqueia de frente, a não ser após ricochete
                if kind == Kind::Shield && !self.bounced && self.p.sub(ep).norm().dot(V::from_angle(face)) > 0.35 {
                    let n = self.p.sub(ep).norm();
                    let along = self.vel.dot(n);
                    if along < 0.0 {
                        self.vel = self.vel.sub(n.mul(2.0 * along));
                    }
                    self.enemies[i].hit_cd = 0.25;
                    self.invuln = self.invuln.max(0.25);
                    self.bounced = true;
                    self.sound(S_BLOCK, 1.0);
                    self.burst(self.p, 8, 200.0, 1.0);
                    continue;
                }
                let mut dmg = 1.0;
                if self.levels[CRIT] > 0 && self.rand() < 0.2 * self.levels[CRIT] as f32 {
                    dmg = 3.0;
                    self.texts.push(Text { p: ep, life: 0.6, value: 0.0, kind: 2.0 });
                }
                self.enemies[i].hit_cd = 0.22;
                if kind == Kind::Boss {
                    let n = self.p.sub(ep).norm();
                    let along = self.vel.dot(n);
                    if along < 0.0 {
                        self.vel = self.vel.sub(n.mul(2.0 * along));
                    }
                    self.p = ep.add(n.mul(self.enemies[i].r + r + 1.0));
                    self.invuln = self.invuln.max(0.3);
                    self.bounced = true;
                    self.shake = 6.0;
                    self.hitstop = 0.05;
                }
                self.damage(i, dmg, false);
                // sobreviveu ao golpe: inofensivo por um instante
                if self.enemies[i].hp > 0.0 {
                    self.invuln = self.invuln.max(0.3);
                }
            } else if dist < e.r + r - 3.0 && e.hit_cd <= 0.0 {
                self.hurt();
                if self.state != State::Playing {
                    return;
                }
            }
        }
    }

    fn step_enemies(&mut self, dt: f32) {
        let target = self.p;
        let speed_up = 1.0 + (self.wave.min(30) as f32) * 0.04;
        let mut shots: Vec<Bullet> = Vec::new();
        let mut summons: Vec<V> = Vec::new();
        let (h, wave) = (self.h, self.wave);
        for e in &mut self.enemies {
            e.hit_cd -= dt;
            e.flash -= dt;
            if e.spawn > 0.0 {
                e.spawn -= dt;
                continue;
            }
            let to = target.sub(e.p);
            let dir = to.norm();
            e.t -= dt;
            match e.kind {
                Kind::Drifter | Kind::Splitter | Kind::Mini => {
                    let s = match e.kind {
                        Kind::Mini => 85.0,
                        Kind::Splitter => 42.0,
                        _ => 56.0,
                    } * speed_up;
                    e.vel = e.vel.add(dir.mul(s).sub(e.vel).mul((2.5 * dt).min(1.0)));
                }
                Kind::Shield => {
                    // gira devagar: dá para contornar
                    let want = dir.y.atan2(dir.x);
                    let mut diff = (want - e.face + PI).rem_euclid(TAU) - PI;
                    diff = diff.clamp(-1.3 * dt, 1.3 * dt);
                    e.face += diff;
                    e.vel = e.vel.add(dir.mul(42.0 * speed_up).sub(e.vel).mul((2.5 * dt).min(1.0)));
                }
                Kind::Dart => match e.phase {
                    0 => {
                        e.vel = e.vel.mul((-3.0 * dt).exp());
                        e.face = dir.y.atan2(dir.x);
                        if e.t <= 0.0 {
                            e.phase = 1;
                            e.t = 0.75;
                        }
                    }
                    1 => {
                        e.vel = e.vel.mul((-6.0 * dt).exp());
                        if e.t <= 0.0 {
                            e.phase = 2;
                            e.t = 0.55;
                            e.vel = V::from_angle(e.face).mul(290.0 + 3.0 * wave.min(20) as f32);
                        }
                    }
                    _ => {
                        if e.t <= 0.0 {
                            e.phase = 0;
                            e.t = 1.1;
                        }
                    }
                },
                Kind::Shooter => {
                    let d = to.len();
                    let want = if d < 180.0 {
                        dir.mul(-45.0)
                    } else if d > 250.0 {
                        dir.mul(40.0)
                    } else {
                        v(-dir.y, dir.x).mul(25.0)
                    };
                    e.vel = e.vel.add(want.sub(e.vel).mul((2.0 * dt).min(1.0)));
                    if e.t <= 0.0 {
                        e.t = 2.2;
                        shots.push(Bullet { p: e.p, vel: dir.mul(125.0 * speed_up) });
                    }
                }
                Kind::Boss => {
                    let tier = wave / 5;
                    let enraged = e.hp < e.max * 0.5;
                    let home = v(W / 2.0 + (e.t * 0.5).sin() * 110.0, TOP + 150.0);
                    let drift = if enraged { dir.mul(34.0) } else { home.sub(e.p).norm().mul(30.0) };
                    e.vel = e.vel.add(drift.sub(e.vel).mul((1.5 * dt).min(1.0)));
                    if e.t <= 0.0 {
                        e.t = if enraged { 2.6 } else { 3.6 };
                        e.phase = e.phase.wrapping_add(1);
                        if e.phase % 2 == 1 || tier < 2 {
                            summons.push(e.p);
                        } else {
                            let n = 8 + 2 * tier.min(4);
                            for k in 0..n {
                                let a = k as f32 / n as f32 * TAU + e.phase as f32 * 0.3;
                                shots.push(Bullet { p: e.p, vel: V::from_angle(a).mul(95.0) });
                            }
                        }
                    }
                }
            }
            e.p = e.p.add(e.vel.mul(dt));
            let r = e.r;
            if e.p.x < r || e.p.x > W - r {
                e.vel.x = -e.vel.x;
                e.p.x = e.p.x.clamp(r, W - r);
            }
            if e.p.y < TOP + r || e.p.y > h - r {
                e.vel.y = -e.vel.y;
                e.p.y = e.p.y.clamp(TOP + r, h - r);
            }
        }
        // separação simples
        for i in 0..self.enemies.len() {
            for j in (i + 1)..self.enemies.len() {
                let d = self.enemies[j].p.sub(self.enemies[i].p);
                let min = self.enemies[i].r + self.enemies[j].r;
                let l = d.len();
                if l < min && l > 0.01 {
                    let push = d.norm().mul((min - l) * 0.5);
                    if self.enemies[i].kind != Kind::Boss {
                        self.enemies[i].p = self.enemies[i].p.sub(push);
                    }
                    if self.enemies[j].kind != Kind::Boss {
                        self.enemies[j].p = self.enemies[j].p.add(push);
                    }
                }
            }
        }
        if !shots.is_empty() {
            self.sound(S_SHOOT, 1.0);
            self.bullets.extend(shots);
        }
        for p in summons {
            if self.enemies.len() < 8 {
                for d in [-1.0f32, 1.0] {
                    let m = self.make(Kind::Drifter, v((p.x + d * 55.0).clamp(15.0, W - 15.0), p.y + 20.0));
                    self.enemies.push(m);
                }
            }
        }
    }

    fn step_extras(&mut self, dt: f32) {
        // balas
        let (r, p, h) = (self.radius(), self.p, self.h);
        let attacking = self.vel.len() > 170.0;
        let mut got_hit = false;
        let mut cut: Vec<V> = Vec::new();
        self.bullets.retain_mut(|b| {
            b.p = b.p.add(b.vel.mul(dt));
            if b.p.sub(p).len() < r + 5.0 {
                if attacking {
                    cut.push(b.p);
                } else {
                    got_hit = true;
                }
                return false;
            }
            b.p.x > -10.0 && b.p.x < W + 10.0 && b.p.y > TOP - 10.0 && b.p.y < h + 10.0
        });
        for c in cut {
            self.score += 5;
            self.burst(c, 5, 140.0, 2.0);
        }
        if got_hit {
            self.hurt();
        }
        // rastro de fogo
        if self.levels[FIRE] > 0 && attacking {
            if self.fires.last().map_or(true, |f| f.p.sub(self.p).len() > 16.0) {
                let life = 0.5 + 0.45 * self.levels[FIRE] as f32;
                self.fires.push(Fire { p: self.p, life });
            }
        }
        for f in &mut self.fires {
            f.life -= dt;
        }
        self.fires.retain(|f| f.life > 0.0);
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            if e.spawn > 0.0 || e.hit_cd > 0.0 || e.hp <= 0.0 {
                continue;
            }
            if self.fires.iter().any(|f| f.life < 0.5 + 0.45 * self.levels[FIRE] as f32 - 0.2 && f.p.sub(e.p).len() < e.r + 8.0) {
                self.enemies[i].hit_cd = 0.7;
                self.damage(i, 1.0, true);
            }
        }
        // clones
        let mut hits: Vec<usize> = Vec::new();
        for c in &mut self.clones {
            c.life -= dt;
            c.p = c.p.add(c.vel.mul(dt));
            c.vel = c.vel.mul((-1.7 * dt).exp());
            if c.p.x < 8.0 || c.p.x > W - 8.0 {
                c.vel.x = -c.vel.x;
                c.p.x = c.p.x.clamp(8.0, W - 8.0);
            }
            if c.p.y < TOP + 8.0 || c.p.y > h - 8.0 {
                c.vel.y = -c.vel.y;
                c.p.y = c.p.y.clamp(TOP + 8.0, h - 8.0);
            }
            for (i, e) in self.enemies.iter_mut().enumerate() {
                if e.spawn <= 0.0 && e.hit_cd <= 0.0 && e.hp > 0.0 && e.p.sub(c.p).len() < e.r + 8.0 {
                    e.hit_cd = 0.25;
                    hits.push(i);
                }
            }
        }
        self.clones.retain(|c| c.life > 0.0);
        for i in hits {
            self.damage(i, 1.0, true);
        }
        // fragmentos
        let reach = 34.0 + 60.0 * self.levels[MAGNET] as f32;
        let mut got = 0;
        self.drops.retain_mut(|s| {
            s.life -= dt;
            let d = p.sub(s.p);
            if d.len() < reach {
                s.vel = d.norm().mul(420.0);
            } else {
                s.vel = s.vel.mul((-3.0 * dt).exp());
            }
            s.p = s.p.add(s.vel.mul(dt));
            s.p.x = s.p.x.clamp(5.0, W - 5.0);
            s.p.y = s.p.y.clamp(TOP + 5.0, h - 5.0);
            if p.sub(s.p).len() < r + 6.0 {
                got += 1;
                return false;
            }
            s.life > 0.0
        });
        if got > 0 {
            self.shards += got;
            self.score += got * 10;
            self.sound(S_SHARD, 1.0);
        }
        self.enemies.retain(|e| e.hp > 0.0);
    }

    fn effects(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.life -= dt;
            p.p = p.p.add(p.vel.mul(dt));
            p.vel = p.vel.mul((-4.0 * dt).exp());
        }
        self.particles.retain(|p| p.life > 0.0);
        for t in &mut self.texts {
            t.life -= dt;
            t.p.y -= 30.0 * dt;
        }
        self.texts.retain(|t| t.life > 0.0);
        for r in &mut self.rings {
            r.life -= dt;
            r.r += (r.max - r.r) * (12.0 * dt).min(1.0);
        }
        self.rings.retain(|r| r.life > 0.0);
        for a in &mut self.arcs {
            a.life -= dt;
        }
        self.arcs.retain(|a| a.life > 0.0);
        self.trail.push(self.p);
        if self.trail.len() > 14 {
            self.trail.remove(0);
        }
    }

    // ---------- desenho ----------
    // cada comando: [tipo, x, y, a, b, c, cor, alfa]
    fn cmd(&mut self, t: f32, x: f32, y: f32, a: f32, b: f32, c: f32, col: f32, al: f32) {
        self.draw.extend_from_slice(&[t, x, y, a, b, c, col, al]);
    }
    fn circle(&mut self, p: V, r: f32, col: f32, al: f32) {
        self.cmd(0.0, p.x, p.y, r, 0.0, 0.0, col, al);
    }
    fn stroke(&mut self, p: V, r: f32, w: f32, col: f32, al: f32) {
        self.cmd(1.0, p.x, p.y, r, w, 0.0, col, al);
    }
    fn line(&mut self, a: V, b: V, w: f32, col: f32, al: f32) {
        self.cmd(2.0, a.x, a.y, b.x, b.y, w, col, al);
    }
    fn poly(&mut self, p: V, r: f32, sides: f32, rot: f32, col: f32, al: f32) {
        self.cmd(3.0, p.x, p.y, r, sides, rot, col, al);
    }
    fn glow(&mut self, p: V, r: f32, col: f32, al: f32) {
        self.cmd(5.0, p.x, p.y, r, 0.0, 0.0, col, al);
    }

    pub fn render(&mut self) {
        self.draw.clear();
        let t = self.time;
        for i in 0..self.fires.len() {
            let (p, l) = (self.fires[i].p, self.fires[i].life);
            self.glow(p, 16.0, 3.0, (l * 1.5).min(0.8));
        }
        for i in 0..self.drops.len() {
            let (p, l) = (self.drops[i].p, self.drops[i].life);
            if l > 2.0 || (l * 8.0) as i32 % 2 == 0 {
                self.glow(p, 10.0, 6.0, 0.7);
                self.poly(p, 5.0, 4.0, t * 3.0, 6.0, 1.0);
            }
        }
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let (p, r, kind, spawn, face, phase, flash, hp, max, et) =
                (e.p, e.r, e.kind, e.spawn, e.face, e.phase, e.flash, e.hp, e.max, e.t);
            let col = color_of(kind);
            if spawn > 0.0 {
                self.stroke(p, r + spawn * 22.0, 2.0, col, 0.7);
                self.circle(p, 3.0, col, 0.7);
                continue;
            }
            let c = if flash > 0.0 { 1.0 } else { col };
            self.glow(p, r * 2.0, col, 0.45);
            match kind {
                Kind::Drifter => self.poly(p, r, 4.0, t * 1.5, c, 1.0),
                Kind::Mini => self.poly(p, r, 3.0, t * 4.0, c, 1.0),
                Kind::Splitter => {
                    self.poly(p, r, 6.0, t * 0.7, c, 1.0);
                    self.circle(v(p.x - 5.0, p.y), 3.5, 7.0, 1.0);
                    self.circle(v(p.x + 5.0, p.y), 3.5, 7.0, 1.0);
                }
                Kind::Dart => {
                    if phase == 1 {
                        let end = p.add(V::from_angle(face).mul(190.0));
                        let blink = if (et * 14.0) as i32 % 2 == 0 { 0.7 } else { 0.3 };
                        self.line(p, end, 2.0, col, blink);
                    }
                    self.poly(p, r * 1.2, 3.0, face, c, 1.0);
                }
                Kind::Shield => {
                    self.poly(p, r * 0.85, 5.0, t, c, 1.0);
                    let mut prev = p.add(V::from_angle(face - 1.2).mul(r + 4.0));
                    for k in 1..=6 {
                        let next = p.add(V::from_angle(face - 1.2 + k as f32 * 0.4).mul(r + 4.0));
                        self.line(prev, next, 4.0, 1.0, 1.0);
                        prev = next;
                    }
                }
                Kind::Shooter => {
                    self.stroke(p, r, 4.0, c, 1.0);
                    let charge = (1.0 - et / 0.7).clamp(0.0, 1.0);
                    self.circle(p, 3.0 + charge * 6.0, c, 1.0);
                }
                Kind::Boss => {
                    self.poly(p, r, 6.0, t * 0.4, c, 1.0);
                    self.poly(p, r * 0.65, 6.0, -t * 0.8, 7.0, 1.0);
                    self.circle(p, r * 0.3 + (t * 6.0).sin() * 2.0, c, 1.0);
                }
            }
            if kind != Kind::Boss && max > 1.0 {
                for k in 0..(max.min(6.0) as i32) {
                    let x = p.x - (max.min(6.0) - 1.0) * 3.5 + k as f32 * 7.0;
                    self.circle(v(x, p.y + r + 8.0), 2.0, col, if (k as f32) < hp { 1.0 } else { 0.25 });
                }
            }
        }
        for i in 0..self.bullets.len() {
            let p = self.bullets[i].p;
            self.glow(p, 11.0, 2.0, 0.8);
            self.circle(p, 4.5, 1.0, 1.0);
        }
        // jogador
        let r = self.radius();
        for i in 1..self.trail.len() {
            let k = i as f32 / self.trail.len() as f32;
            let (a, b) = (self.trail[i - 1], self.trail[i]);
            if a.sub(b).len() > 0.5 {
                self.line(a, b, r * 1.6 * k, 0.0, k * 0.5);
            }
        }
        for i in 0..self.clones.len() {
            let (p, l) = (self.clones[i].p, self.clones[i].life);
            self.glow(p, 16.0, 0.0, l);
            self.circle(p, 6.0, 0.0, l.min(0.7));
        }
        let pp = self.p;
        let blink = self.invuln > 0.0 && self.vel.len() < 170.0 && (t * 16.0) as i32 % 2 == 0;
        if self.state != State::Over {
            self.glow(pp, r * 3.2, 0.0, 0.7);
            self.circle(pp, r, 0.0, if blink { 0.35 } else { 1.0 });
            self.circle(pp, r * 0.5, 1.0, 1.0);
            if self.shield_up {
                self.stroke(pp, r + 7.0, 2.0, 1.0, 0.8);
            }
            if self.cooldown > 0.0 {
                self.stroke(pp, r + 4.0, 2.0, 7.0, 0.9);
                self.stroke(pp, r + 4.0 + self.cooldown * 14.0, 1.0, 0.0, 0.5);
            }
        }
        // mira
        if let Some(drag) = self.aim {
            if let Some(vel) = self.launch_velocity(drag) {
                let ready = self.cooldown <= 0.0;
                let col = if ready { 1.0 } else { 7.0 };
                let (mut p, mut vv) = (pp, vel);
                let mut bounces = 0;
                for i in 0..34 {
                    for _ in 0..2 {
                        let dt = 0.009;
                        p = p.add(vv.mul(dt));
                        vv = vv.mul((-1.7 * dt as f32).exp());
                        if p.x < r || p.x > W - r {
                            vv.x = -vv.x;
                            p.x = p.x.clamp(r, W - r);
                            bounces += 1;
                        }
                        if p.y < TOP + r || p.y > self.h - r {
                            vv.y = -vv.y;
                            p.y = p.y.clamp(TOP + r, self.h - r);
                            bounces += 1;
                        }
                    }
                    if bounces > 1 {
                        break;
                    }
                    if i % 2 == 0 {
                        self.circle(p, 3.2 - i as f32 * 0.05, col, 0.9 - i as f32 * 0.022);
                    }
                }
                self.line(pp, pp.add(drag.norm().mul(drag.len().min(90.0))), 3.0, col, 0.35);
            }
        }
        for i in 0..self.particles.len() {
            let q = &self.particles[i];
            let (p, rr, c, a) = (q.p, q.r, q.color, q.life / q.max);
            self.circle(p, rr * (0.4 + a * 0.6), c, a);
        }
        for i in 0..self.rings.len() {
            let q = &self.rings[i];
            let (p, rr, c, a) = (q.p, q.r, q.color, q.life / 0.35);
            self.stroke(p, rr, 3.0 * a + 0.5, c, a);
        }
        for i in 0..self.arcs.len() {
            let (a, b, l) = (self.arcs[i].a, self.arcs[i].b, self.arcs[i].life);
            let n = v(-(b.y - a.y), b.x - a.x).norm();
            let j1 = self.range(-10.0, 10.0);
            let j2 = self.range(-10.0, 10.0);
            let m1 = a.add(b.sub(a).mul(0.33)).add(n.mul(j1));
            let m2 = a.add(b.sub(a).mul(0.66)).add(n.mul(j2));
            for (s, e) in [(a, m1), (m1, m2), (m2, b)] {
                self.line(s, e, 2.5, 4.0, l / 0.18);
            }
        }
        for i in 0..self.texts.len() {
            let q = &self.texts[i];
            let (p, l, val, kind) = (q.p, q.life, q.value, q.kind);
            self.cmd(4.0, p.x.clamp(30.0, W - 30.0), p.y, val, kind, 0.0, if kind == 0.0 { 1.0 } else { 6.0 }, (l * 2.0).min(1.0));
        }

        let boss = self.enemies.iter().find(|e| e.kind == Kind::Boss).map_or(-1.0, |e| (e.hp / e.max).max(0.0));
        let left = self.queue.len() + self.enemies.len();
        self.hud = [
            self.state as u8 as f32,
            self.wave as f32,
            self.lives as f32,
            self.max_lives as f32,
            self.score as f32,
            self.combo as f32,
            self.focus / self.focus_max,
            self.shards as f32,
            boss,
            left as f32,
            self.shake,
            self.banner,
            self.offers[0] as f32,
            self.offers[1] as f32,
            self.offers[2] as f32,
            self.best_combo as f32,
            self.levels.get(self.offers[0]).copied().unwrap_or(0) as f32,
            self.levels.get(self.offers[1]).copied().unwrap_or(0) as f32,
            self.levels.get(self.offers[2]).copied().unwrap_or(0) as f32,
            self.h,
        ];
    }
}

fn color_of(k: Kind) -> f32 {
    match k {
        Kind::Drifter => 2.0,
        Kind::Dart => 3.0,
        Kind::Shield => 4.0,
        Kind::Shooter => 5.0,
        Kind::Splitter | Kind::Mini => 8.0,
        Kind::Boss => 2.0,
    }
}
