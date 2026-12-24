// Robô de balanceamento: joga muitas partidas com "habilidade" variável.
use ricochete::game::*;

fn run(seed: u32, noise: f32, react: f32) -> (u32, bool, f32) {
    let mut g = Game::new(seed, 700.0);
    g.begin();
    let mut r = seed.wrapping_mul(2654435761).max(1);
    let mut rnd = move || {
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        (r >> 8) as f32 / 16_777_216.0
    };
    let (mut t, mut think, mut aiming) = (0.0f32, react, 0.0f32);
    while t < 1200.0 {
        let dt = 1.0 / 60.0;
        t += dt;
        match g.state {
            State::Over => return (g.wave, false, t),
            State::Won => return (g.wave, true, t),
            State::Choosing => {
                g.choose((rnd() * 3.0) as usize % 3);
                continue;
            }
            State::Playing => {}
        }
        if g.cooldown <= 0.0 {
            think -= dt;
        }
        if think <= 0.0 {
            // mira no alvo que alinha mais inimigos
            let targets: Vec<V> = g.enemies.iter().filter(|e| e.spawn <= 0.0).map(|e| e.p).collect();
            let mut best: Option<(f32, V)> = None;
            for &a in &targets {
                let d = a.sub(g.p).norm();
                let mut s = 0.0;
                for &b in &targets {
                    let rel = b.sub(g.p);
                    let along = rel.dot(d);
                    if along > 0.0 && along < 450.0 && rel.sub(d.mul(along)).len() < 22.0 {
                        s += 1.0;
                    }
                }
                s -= a.sub(g.p).len() / 1000.0;
                if best.map_or(true, |x| s > x.0) {
                    best = Some((s, d));
                }
            }
            if let Some((_, d)) = best {
                let ang = d.y.atan2(d.x) + (rnd() - 0.5) * 2.0 * noise;
                g.set_aim(-ang.cos() * 90.0, -ang.sin() * 90.0);
                aiming += dt;
                if aiming > 0.2 {
                    g.release();
                    aiming = 0.0;
                    think = react * (0.5 + rnd());
                }
            }
        }
        g.update(dt);
        g.render();
        g.events.clear();
    }
    (g.wave, false, t)
}

fn main() {
    for (name, noise, react) in [("novato", 0.55, 1.4), ("iniciante", 0.30, 0.9), ("médio", 0.15, 0.45), ("bom", 0.06, 0.22)] {
        let n = 300;
        let res: Vec<_> = (1..=n).map(|s| run(s * 7919, noise, react)).collect();
        let mut waves: Vec<u32> = res.iter().map(|r| r.0).collect();
        waves.sort();
        let wins = res.iter().filter(|r| r.1).count();
        let time: f32 = res.iter().map(|r| r.2).sum::<f32>() / n as f32;
        let mut deaths = [0; 17];
        for r in &res {
            if !r.1 {
                deaths[(r.0 as usize).min(16)] += 1;
            }
        }
        println!("{name}: mediana onda {} p10 {} p90 {} vitórias {}% tempo {:.0}s", waves[n as usize / 2], waves[n as usize / 10], waves[n as usize * 9 / 10], wins * 100 / n as usize, time);
        println!("  mortes por onda {:?}", &deaths[1..]);
    }
}
