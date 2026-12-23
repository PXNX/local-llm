//! Small UI animations: spring easing, confetti particles, and toast pulses.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2};

#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: Pos2,
    pub vel: Vec2,
    pub rot: f32,
    pub vr: f32,
    pub life: f32,
    pub size: Vec2,
    pub color: Color32,
    pub shape: u8, // 0 rect, 1 circle
}

#[derive(Default)]
pub struct AnimState {
    particles: Vec<Particle>,
    last_t: Option<f64>,
}

impl AnimState {
    pub fn burst_confetti(&mut self, origin: Pos2, count: usize) {
        let palette = [
            Color32::from_rgb(255, 99, 132),
            Color32::from_rgb(255, 205, 86),
            Color32::from_rgb(75, 192, 192),
            Color32::from_rgb(54, 162, 235),
            Color32::from_rgb(153, 102, 255),
            Color32::from_rgb(255, 159, 64),
            Color32::from_rgb(46, 204, 113),
        ];
        for i in 0..count {
            let k = (i * 1103515245 + 12345) as u32;
            let f = |n: u32| (n % 1000) as f32 / 1000.0;
            let a = -std::f32::consts::PI * (0.15 + 0.7 * f(k));
            let speed = 120.0 + 260.0 * f(k.rotate_left(7));
            let vx = a.cos() * speed * if f(k.rotate_left(3)) > 0.5 { 1.0 } else { -1.0 };
            let vy = a.sin() * speed - 80.0 * f(k.rotate_left(11));
            self.particles.push(Particle {
                pos: origin + Vec2::new((f(k.rotate_left(5)) - 0.5) * 40.0, 0.0),
                vel: Vec2::new(vx, vy),
                rot: f(k.rotate_left(9)) * std::f32::consts::TAU,
                vr: (f(k.rotate_left(13)) - 0.5) * 10.0,
                life: 1.8 + f(k.rotate_left(17)) * 1.2,
                size: Vec2::new(4.0 + f(k.rotate_left(19)) * 6.0, 3.0 + f(k.rotate_left(23)) * 5.0),
                color: palette[(k as usize) % palette.len()],
                shape: if i % 3 == 0 { 1 } else { 0 },
            });
        }
    }

    pub fn tick_and_paint(&mut self, ctx: &egui::Context) {
        let t = ctx.input(|i| i.time);
        let dt = self.last_t.map(|l| (t - l) as f32).unwrap_or(1.0 / 60.0).clamp(0.001, 0.05);
        self.last_t = Some(t);
        if self.particles.is_empty() { return; }
        let screen = ctx.content_rect();
        for p in &mut self.particles {
            p.life -= dt;
            // physics: gravity + drag
            p.vel.y += 420.0 * dt;
            p.vel.x *= (1.0 - 0.8 * dt).max(0.0);
            p.vel.y *= (1.0 - 0.15 * dt).max(0.0);
            p.pos += p.vel * dt;
            p.rot += p.vr * dt;
            // soft floor bounce
            if p.pos.y > screen.bottom() - 10.0 && p.vel.y > 0.0 {
                p.pos.y = screen.bottom() - 10.0;
                p.vel.y *= -0.25;
                p.vel.x *= 0.7;
            }
        }
        self.particles.retain(|p| p.life > 0.0 && p.pos.y < screen.bottom() + 40.0);

        #[allow(deprecated)]
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("confetti")));
        for p in &self.particles {
            let alpha = (p.life / 0.5).clamp(0.0, 1.0);
            let mut c = p.color;
            c = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (alpha * 220.0) as u8);
            if p.shape == 1 {
                painter.circle_filled(p.pos, p.size.x * 0.5, c);
            } else {
                let rect = Rect::from_center_size(p.pos, p.size);
                let pts: Vec<Pos2> = [
                    rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()
                ].iter().map(|pt| {
                    let v = *pt - p.pos;
                    let (s, co) = p.rot.sin_cos();
                    p.pos + Vec2::new(v.x * co - v.y * s, v.x * s + v.y * co)
                }).collect();
                painter.add(egui::Shape::convex_polygon(pts, c, egui::Stroke::NONE));
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    #[allow(dead_code)]
    pub fn is_active(&self) -> bool { !self.particles.is_empty() }
}

#[allow(dead_code)]
/// Simple spring value for smooth UI motion.
pub fn spring(current: f32, target: f32, vel: &mut f32, dt: f32, stiffness: f32, damping: f32) -> f32 {
    let a = (target - current) * stiffness - *vel * damping;
    *vel += a * dt;
    (current + *vel * dt).clamp(0.0, 1.0)
}
