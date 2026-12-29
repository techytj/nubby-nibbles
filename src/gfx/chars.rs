//! The cast, sculpted from the original 2D drawings: Nubby with his headband, the
//! hooded Ember Gang, Master Moss, belts, star traps, the shield.
//!
//! Everyone faces +X, stands on y = 0 at the feet of their own space, and is about one
//! unit in radius; the pose functions place them.

use super::mesh::Builder;
use super::*;
use macroquad::prelude::{Quat, Vec3Swizzles};
use std::f32::consts::{PI, TAU};

pub const MINT: [f32; 3] = [0.24, 0.86, 0.62];

pub struct Lib {
    pub ball: MeshId,
    pub body: MeshId,
    pub band: MeshId,
    pub knot: MeshId,
    pub ribbon: MeshId,
    pub eye: MeshId,
    pub pupil: MeshId,
    pub brow: MeshId,
    pub hood: MeshId,
    pub mask: MeshId,
    pub fist: MeshId,
    pub grin: MeshId,
    pub belt: MeshId,
    pub star: MeshId,
    pub star5: MeshId,
    pub ring: MeshId,
    pub box_: MeshId,
    pub slim: MeshId,
    pub cone: MeshId,
    pub cyl: MeshId,
    pub crown: MeshId,
    pub shell: MeshId,
    pub turtle: MeshId,
    pub beard: MeshId,
    pub staff: MeshId,
    pub cup: MeshId,
    pub gem: MeshId,
    pub horn: MeshId,
}

/// Where a point on the closed head goes as the mouth opens (matches OBJ_VS).
fn jaw(a: f32, open: f32) -> f32 {
    a + a.signum() * open * (1.0 - a.abs() / PI) * if a < 0.0 { 1.25 } else { 0.75 }
}

impl Lib {
    pub fn new(add: &mut dyn FnMut(Builder) -> MeshId) -> Lib {
        let mut mk = |f: &dyn Fn(&mut Builder)| {
            let mut b = Builder::new();
            f(&mut b);
            add(b)
        };
        let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
        Lib {
            ball: mk(&|b| {
                b.tinted(1.0, 1.0).sphere(28, 18);
            }),
            // Nubby: a ball whose seam is the mouth. Angles run from the lips (0) round to
            // the back of the head (pi); the poles are his cheeks.
            body: mk(&|b| {
                let (n, m) = (30usize, 26usize);
                for half in [1.0f32, -1.0] {
                    let base = b.count() as u16;
                    for i in 0..=n {
                        // finer near the lips, where the shape changes fastest
                        let f = i as f32 / n as f32;
                        let a = half * (0.0001 + PI * f.powf(1.35));
                        for j in 0..=m {
                            let th = PI * j as f32 / m as f32;
                            let p = vec3(a.cos() * th.sin(), a.sin() * th.sin(), th.cos());
                            // darker lips, a paler tummy, rosy cheeks
                            let lip = (1.0 - (a.abs() / 0.075)).clamp(0.0, 1.0);
                            let cheek = (-(p - vec3(0.72, 0.10, 0.62 * p.z.signum())).length_squared() * 22.0).exp() * 0.75;
                            let sh = 1.0 - lip * 0.55 + (-(p.y + 0.5)).max(0.0) * 0.25;
                            b.tint = 1.0 - cheek * 0.8;
                            b.col = [sh * (1.0 - cheek) + cheek * 1.0, sh * (1.0 - cheek) + cheek * 0.42, sh * (1.0 - cheek) + cheek * 0.45, 1.0];
                            b.vert(p, p, a);
                        }
                    }
                    let w = m as u16 + 1;
                    for i in 0..n as u16 {
                        for j in 0..m as u16 {
                            let q = base + i * w + j;
                            b.quad(q, q + 1, q + w + 1, q + w);
                        }
                    }
                    // the inside of this half of the mouth: a shallow dish across the ball
                    let base = b.count() as u16;
                    let rings = 8usize;
                    for i in 0..=rings {
                        let r = i as f32 / rings as f32;
                        for j in 0..=m {
                            let th = PI * j as f32 / m as f32;
                            let dish = (1.0 - r * r) * 0.16 * th.sin();
                            let a = half * (0.0001 + dish);
                            let p = vec3(a.cos() * th.sin() * r - 0.06 * (1.0 - r), a.sin() * th.sin() * r, th.cos() * r);
                            let (mut c, mut rough) = ([0.10 + 0.10 * r, 0.012, 0.03 + 0.02 * r], 4.0);
                            if half < 0.0 {
                                // the tongue
                                let t = (1.0 - ((p.x - 0.42) / 0.36).powi(2) - (p.z / 0.34).powi(2)).clamp(0.0, 1.0);
                                let t = t * t * (3.0 - 2.0 * t);
                                c = [c[0] + 0.72 * t, c[1] + 0.13 * t, c[2] + 0.18 * t];
                                rough = if t > 0.25 { 2.6 } else { 4.0 };
                            }
                            b.fixed(c, rough);
                            b.vert(p, vec3(0.0, -half, 0.0), half * 0.0001);
                        }
                    }
                    for i in 0..rings as u16 {
                        for j in 0..m as u16 {
                            let q = base + i * w + j;
                            b.quad(q, q + 1, q + w + 1, q + w);
                        }
                    }
                }
            }),
            // the headband: a padded strip round a tilted slice of the head
            band: mk(&|b| {
                let (seg, side) = (56usize, 10usize);
                b.tinted(1.0, 1.0);
                let base = b.count() as u16;
                for i in 0..=side {
                    let t = PI * i as f32 / side as f32;
                    // across the strip: latitude and how proud of the head it stands
                    let lat = 0.70 + 0.125 * t.cos();
                    let r = 1.012 + 0.052 * t.sin().powf(0.6);
                    for s in 0..=seg {
                        let ph = TAU * s as f32 / seg as f32;
                        let n = vec3(lat.cos() * ph.cos(), lat.sin(), lat.cos() * ph.sin());
                        let nn = (n + vec3(0.0, t.cos() * 0.75, 0.0)).normalize();
                        let fold = 1.0 - 0.14 * ((i as f32 / side as f32 - 0.5).abs() * 2.0).powi(2);
                        b.tinted(fold, 1.0);
                        b.vert(n * r, nn, ph / TAU);
                    }
                }
                let w = seg as u16 + 1;
                for i in 0..side as u16 {
                    for s in 0..seg as u16 {
                        let q = base + i * w + s;
                        b.quad(q, q + 1, q + w + 1, q + w);
                    }
                }
            }),
            knot: mk(&|b| {
                b.tinted(1.0, 1.0).at(Mat4::from_scale(vec3(0.10, 0.14, 0.13))).sphere(16, 10);
            }),
            ribbon: mk(&|b| {
                b.tinted(1.0, 1.1).ribbon(1.0, 0.20, 0.30, 12);
            }),
            // an eye: a glossy white dome with a dark outline, looking along +X
            eye: mk(&|b| {
                b.fixed([0.015, 0.02, 0.05], 0.7).at(tr(-0.03, 0.0, 0.0) * Mat4::from_scale(vec3(0.40, 1.13, 1.13))).sphere(22, 14);
                b.fixed([0.93, 0.95, 1.0], 0.35).at(Mat4::from_scale(vec3(0.46, 1.0, 1.0))).sphere(22, 14);
            }),
            pupil: mk(&|b| {
                b.fixed([0.10, 0.07, 0.24], 0.25).at(Mat4::from_scale(vec3(0.22, 0.62, 0.62))).sphere(18, 12);
                b.fixed([0.006, 0.005, 0.02], 0.15).at(tr(0.09, 0.0, 0.0) * Mat4::from_scale(vec3(0.16, 0.42, 0.42))).sphere(16, 10);
                b.fixed([3.2, 3.2, 3.4], 0.4).at(tr(0.20, 0.24, -0.16) * Mat4::from_scale(vec3(0.07, 0.17, 0.17))).sphere(10, 6);
                b.fixed([1.6, 1.6, 1.9], 0.4).at(tr(0.21, -0.16, 0.20) * Mat4::from_scale(vec3(0.05, 0.09, 0.09))).sphere(8, 5);
            }),
            brow: mk(&|b| {
                b.tinted(1.0, 1.0).tube(&(0..=8).map(|k| { let t = k as f32 / 8.0 - 0.5; vec3(0.05 * (1.0 - 4.0 * t * t), 0.10 * (0.25 - t * t), t) }).collect::<Vec<_>>(), 0.10, 8);
            }),
            // a chaser's hood and robe: a teardrop with a swept tip and a ragged hem
            hood: mk(&|b| {
                let prof: Vec<(f32, f32)> = [
                    (0.0, 1.98), (0.05, 1.93), (0.13, 1.83), (0.27, 1.68), (0.46, 1.50), (0.64, 1.30), (0.77, 1.08), (0.84, 0.86), (0.865, 0.66), (0.85, 0.48), (0.82, 0.33), (0.80, 0.20), (0.77, 0.06),
                ]
                .to_vec();
                let hem = |p: Vec3, ph: f32, i: usize| {
                    let k = (1.0 - i as f32 / 12.0).max(0.0);
                    let tip = ((p.y - 1.35).max(0.0) / 0.63).powi(2);
                    // teeth along the hem
                    let z = ((ph * 9.0 / TAU).fract() * 2.0 - 1.0).abs();
                    let cut = if i >= 11 { (z - 0.35) * 0.26 * (i as f32 - 10.0) * 0.5 } else { 0.0 };
                    let fold = 1.0 + (ph * 9.0).cos() * 0.022 * (1.0 - k).powi(2);
                    vec3(p.x * fold - tip * 0.34, p.y + cut - tip * 0.05, p.z * fold)
                };
                b.tinted(1.0, 1.0).lathe(&prof, 72, hem);
                // the dark inside, so the ragged hem reads as teeth
                b.fixed([0.010, 0.010, 0.022], 4.0).lathe(&[(0.0, 0.36), (0.40, 0.33), (0.70, 0.22), (0.74, 0.10)], 36, |p, _, _| p);
                // a seam down the hood
                b.tinted(0.62, 1.0).tube(&(0..=10).map(|k| { let t = k as f32 / 10.0; let y = 1.90 - t * 0.55; let x = if y > 1.35 { let q = ((y - 1.35) / 0.63).powi(2); 0.10 + t * 0.56 - q * 0.34 } else { 0.66 }; vec3(x, y, 0.0) }).collect::<Vec<_>>(), 0.018, 6);
            }),
            // mask and belt, the same on every chaser
            mask: mk(&|b| {
                let strip = |b: &mut Builder, y: f32, h: f32, r: &dyn Fn(f32) -> f32, proud: f32| {
                    let prof: Vec<(f32, f32)> = (0..=8).map(|k| { let t = PI * k as f32 / 8.0; let yy = y + h * t.cos(); (r(yy) + proud * t.sin().powf(0.5), yy) }).collect();
                    b.lathe(&prof, 48, |p, _, _| p);
                };
                let hood = |y: f32| if y > 1.08 { 0.77 - (y - 1.08) * 0.60 } else if y > 0.66 { 0.865 - (y - 0.66) * 0.22 } else { 0.80 + (y - 0.20) * 0.14 };
                b.fixed([0.012, 0.012, 0.020], 0.55);
                strip(b, 1.02, 0.21, &hood, 0.045);
                b.fixed([0.016, 0.015, 0.024], 1.4);
                strip(b, 0.46, 0.065, &hood, 0.045);
                b.at(tr(0.90, 0.46, 0.0) * Mat4::from_scale(vec3(0.07, 0.10, 0.12))).sphere(12, 8);
                for s in [-1.0f32, 1.0] {
                    b.at(tr(0.90, 0.42, 0.03 * s) * Mat4::from_rotation_y(PI / 2.0) * Mat4::from_rotation_z(PI / 2.0 - s * 0.45)).ribbon(0.30, 0.09, 0.12, 4);
                }
                // the mask's knot at the back
                b.fixed([0.012, 0.012, 0.020], 0.8).at(tr(-0.84, 1.02, 0.0) * Mat4::from_scale(vec3(0.08, 0.12, 0.12))).sphere(12, 8);
            }),
            // a clenched fist, knuckles to +X
            fist: mk(&|b| {
                b.tinted(0.92, 1.0).at(Mat4::from_scale(vec3(0.82, 0.86, 0.95))).sphere(18, 12);
                for k in 0..4 {
                    let z = (k as f32 - 1.5) * 0.44;
                    b.tinted(1.08, 1.0).at(tr(0.55, 0.12 - z.abs() * 0.10, z) * Mat4::from_scale(vec3(0.42, 0.50, 0.25))).sphere(12, 8);
                }
                b.tinted(1.02, 1.0).at(tr(0.42, -0.42, -0.10) * Mat4::from_rotation_x(0.2) * Mat4::from_scale(vec3(0.36, 0.26, 0.62))).sphere(12, 8);
                b.fixed([0.014, 0.014, 0.022], 0.9).at(tr(-0.62, 0.0, 0.0) * Mat4::from_rotation_z(PI / 2.0)).torus(0.52, 0.16, 18, 8);
            }),
            // the frightened mouth
            grin: mk(&|b| {
                let pts: Vec<Vec3> = (0..=24)
                    .map(|k| {
                        let t = k as f32 / 24.0;
                        let a = (t - 0.5) * 1.15;
                        let z = ((t * 6.0).fract() * 2.0 - 1.0).abs();
                        vec3(0.895 * a.cos(), 0.66 + (z - 0.5) * 0.11, 0.895 * a.sin())
                    })
                    .collect();
                b.tinted(1.0, 1.0).tube(&pts, 0.034, 6);
            }),
            // a karate belt, tied: a loop, a knot and two hanging ends
            belt: mk(&|b| {
                b.tinted(1.0, 1.1);
                for s in [-1.0f32, 1.0] {
                    b.at(tr(0.0, 0.10, 0.36 * s) * Mat4::from_rotation_y(PI / 2.0) * Mat4::from_rotation_x(s * 0.25)).rbox(vec3(0.34, 0.155, 0.075), 0.06, 4);
                    b.at(tr(0.04, -0.34, 0.27 * s) * Mat4::from_rotation_x(-s * 0.55)).rbox(vec3(0.055, 0.36, 0.15), 0.045, 4);
                }
                b.tinted(1.12, 1.1).at(tr(0.05, 0.08, 0.0)).rbox(vec3(0.16, 0.20, 0.17), 0.09, 5);
                for s in [-1.0f32, 1.0] {
                    b.fixed([1.0, 0.72, 0.20], 0.5).at(tr(0.05, -0.56, 0.42 * s) * Mat4::from_rotation_x(-s * 0.55)).rbox(vec3(0.062, 0.030, 0.155), 0.02, 2);
                }
            }),
            // a throwing star: steel blades round a hub
            star: mk(&|b| {
                b.fixed([0.62, 0.66, 0.76], 0.7).star(4, 1.0, 0.30, 0.13);
                b.fixed([0.10, 0.10, 0.14], 0.8).at(Mat4::from_rotation_x(PI / 2.0)).torus(0.20, 0.075, 24, 10);
                b.fixed([3.0, 0.45, 0.25], 1.0).at(Mat4::from_scale(vec3(0.13, 0.13, 0.16))).sphere(14, 8);
            }),
            star5: mk(&|b| {
                b.tinted(1.0, 1.0).star(5, 1.0, 0.46, 0.28);
            }),
            ring: mk(&|b| {
                b.tinted(1.0, 1.0).torus(1.0, 0.045, 64, 10);
            }),
            box_: mk(&|b| {
                b.tinted(1.0, 1.0).rbox(vec3(1.0, 1.0, 1.0), 0.06, 3);
            }),
            slim: mk(&|b| {
                b.tinted(1.0, 1.0).rbox(vec3(1.0, 1.0, 1.0), 0.001, 1);
            }),
            cone: mk(&|b| {
                b.tinted(1.0, 1.0).cone(1.0, 1.0, 28);
            }),
            cyl: mk(&|b| {
                b.tinted(1.0, 1.0).lathe(&[(0.0, 1.0), (0.93, 1.0), (1.0, 0.95), (1.0, 0.05), (0.93, 0.0), (0.0, 0.0)], 32, |p, _, _| p);
            }),
            crown: mk(&|b| {
                b.fixed([1.0, 0.60, 0.13], 0.8);
                b.lathe(&[(0.60, 0.13), (0.63, 0.10), (0.63, 0.02), (0.60, 0.0)], 40, |p, _, _| p);
                for k in 0..7 {
                    let a = TAU * k as f32 / 7.0;
                    let (h, r) = if k == 0 { (0.46, 0.12) } else { (0.32, 0.10) };
                    b.fixed([1.0, 0.60, 0.13], 0.8).at(Mat4::from_rotation_y(-a) * tr(0.60, 0.08, 0.0) * Mat4::from_rotation_z(-0.18) * Mat4::from_scale(vec3(0.6, 1.0, 1.0))).cone(r, h, 12);
                    b.fixed([3.0, 0.35, 0.10], 0.5).at(Mat4::from_rotation_y(-a) * tr(0.655, 0.075, 0.0) * Mat4::from_scale(vec3(0.03, 0.045, 0.045))).sphere(10, 6);
                }
            }),
            // Master Moss: shell, then everything soft
            shell: mk(&|b| {
                b.tinted(1.0, 1.0).at(tr(0.0, 0.62, 0.0) * Mat4::from_scale(vec3(1.0, 0.78, 0.86)));
                b.lathe(&(0..=14).map(|k| { let t = PI * 0.56 * k as f32 / 14.0; (t.sin(), t.cos()) }).collect::<Vec<_>>(), 48, |p, _, _| p);
                // raised plates
                for (r, n, s, y0) in [(0.0f32, 1usize, 0.30f32, 0.0f32), (0.62, 6, 0.25, 0.0), (0.93, 12, 0.13, 0.0)] {
                    for k in 0..n {
                        let a = TAU * k as f32 / n as f32 + 0.26;
                        let d = vec3(r * a.cos(), (1.0 - r * r).max(0.02).sqrt() + y0, r * a.sin()).normalize();
                        let q = Quat::from_rotation_arc(Vec3::Y, d);
                        b.tinted(1.45, 0.8).at(tr(0.0, 0.62, 0.0) * Mat4::from_scale(vec3(1.0, 0.78, 0.86)) * Mat4::from_rotation_translation(q, d * 0.985) * Mat4::from_scale(vec3(s, 0.075, s)));
                        b.lathe(&[(0.0, 1.0), (0.62, 0.92), (0.88, 0.55), (1.0, 0.0)], 6, |p, _, _| p);
                    }
                }
                b.fixed([0.62, 0.05, 0.06], 1.0).at(tr(0.0, 0.42, 0.0) * Mat4::from_scale(vec3(1.0, 1.0, 0.86))).torus(1.0, 0.085, 48, 10);
            }),
            turtle: mk(&|b| {
                b.tinted(0.92, 1.2).at(tr(0.0, 0.42, 0.0) * Mat4::from_scale(vec3(0.94, 0.24, 0.80))).sphere(28, 12);
                b.tinted(1.0, 1.2).at(Mat4::IDENTITY).rod(vec3(0.72, 0.55, 0.0), vec3(1.10, 1.02, 0.0), 0.23, 0.20, 16);
                b.at(tr(1.22, 1.20, 0.0) * Mat4::from_scale(vec3(0.40, 0.35, 0.34))).sphere(24, 16);
                b.at(tr(1.48, 1.11, 0.0) * Mat4::from_scale(vec3(0.20, 0.16, 0.20))).sphere(16, 10);
                for (x, z) in [(0.55, 0.52), (0.55, -0.52), (-0.55, 0.52), (-0.55, -0.52)] {
                    b.at(Mat4::IDENTITY).rod(vec3(x, 0.40, z), vec3(x * 1.12, 0.13, z * 1.1), 0.20, 0.17, 14);
                }
                b.at(Mat4::IDENTITY).rod(vec3(-0.85, 0.42, 0.0), vec3(-1.18, 0.30, 0.0), 0.12, 0.03, 10);
                // wise, sleepy lids
                for s in [-1.0f32, 1.0] {
                    b.fixed([0.94, 0.95, 0.92], 0.4).at(tr(1.42, 1.28, 0.17 * s) * Mat4::from_scale(Vec3::splat(0.095))).sphere(14, 10);
                    b.fixed([0.02, 0.02, 0.02], 0.2).at(tr(1.495, 1.27, 0.185 * s) * Mat4::from_scale(Vec3::splat(0.045))).sphere(10, 8);
                    b.tinted(0.86, 1.2).at(tr(1.42, 1.315, 0.17 * s) * Mat4::from_scale(vec3(0.108, 0.075, 0.108))).sphere(14, 8);
                }
            }),
            beard: mk(&|b| {
                for (k, (z, l)) in [(0.0f32, 0.62f32), (-0.09, 0.50), (0.09, 0.50), (-0.16, 0.34), (0.16, 0.34)].iter().enumerate() {
                    b.fixed([0.90, 0.92, 0.90], 1.8).at(tr(1.45 - 0.02 * k as f32, 1.06, *z) * Mat4::from_rotation_z(PI + 0.12) * Mat4::from_scale(vec3(0.85, 1.0, 0.85))).cone(0.115, *l, 10);
                }
                for s in [-1.0f32, 1.0] {
                    b.at(tr(1.44, 1.40, 0.17 * s) * Mat4::from_rotation_x(s * 0.35) * Mat4::from_scale(vec3(0.07, 0.05, 0.14))).sphere(10, 8);
                }
            }),
            staff: mk(&|b| {
                b.fixed([0.24, 0.12, 0.05], 1.6).tube(&(0..=16).map(|k| { let t = k as f32 / 16.0; vec3((t * 9.0).sin() * 0.018, t * 2.1, (t * 7.0).cos() * 0.018) }).collect::<Vec<_>>(), 0.055, 10);
                b.fixed([0.32, 0.17, 0.07], 1.4).tube(&(0..=14).map(|k| { let a = k as f32 / 14.0 * 5.0; let r = 0.17 - a * 0.018; vec3(a.cos() * r - 0.15, 2.12 + a.sin() * r, 0.0) }).collect::<Vec<_>>(), 0.05, 8);
            }),
            cup: mk(&|b| {
                b.tinted(1.0, 1.0).lathe(
                    &[(0.0, 1.62), (0.50, 1.63), (0.60, 1.72), (0.64, 1.70), (0.60, 1.35), (0.50, 1.02), (0.30, 0.78), (0.13, 0.66), (0.10, 0.50), (0.13, 0.36), (0.30, 0.30), (0.42, 0.24), (0.42, 0.18), (0.0, 0.18)],
                    40,
                    |p, _, _| p,
                );
                for s in [-1.0f32, 1.0] {
                    b.at(Mat4::IDENTITY).tube(&(0..=14).map(|k| { let a = -1.35 + k as f32 / 14.0 * 2.75; vec3(0.0, 1.32 + a.sin() * 0.26, s * (0.50 + a.cos() * 0.30)) }).collect::<Vec<_>>(), 0.05, 8);
                }
                b.fixed([0.045, 0.03, 0.05], 0.8).at(tr(0.0, 0.09, 0.0)).rbox(vec3(0.44, 0.10, 0.44), 0.04, 3);
            }),
            gem: mk(&|b| {
                b.tinted(1.0, 0.6).lathe(&[(0.0, 1.0), (0.46, 0.44), (0.62, 0.18), (0.46, -0.30), (0.0, -1.0)], 6, |p, _, _| p);
            }),
            // a curved horn
            horn: mk(&|b| {
                let n = 12;
                for k in 0..n {
                    let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                    let at = |t: f32| vec3(0.0, t * 0.75, (t * 1.5).sin() * 0.30);
                    b.tinted(0.75 + 0.35 * t0, 0.8).at(Mat4::IDENTITY).rod(at(t0), at(t1), 0.17 * (1.0 - t0) + 0.012, 0.17 * (1.0 - t1) + 0.01, 12);
                }
            }),
        }
    }
}

/// How a character stands: which way it faces (radians, 0 is right, a quarter turn is
/// away from the camera), and a lean (negative tips it back, so faces read from above).
#[derive(Clone, Copy)]
pub struct Pose {
    pub at: Vec3,
    pub r: f32,
    pub yaw: f32,
    pub lean: f32,
    /// turned in the plane of the screen
    pub roll: f32,
    pub squash: f32,
}

impl Pose {
    pub fn new(at: Vec3, r: f32, yaw: f32) -> Self {
        Pose { at, r, yaw, lean: 0.0, roll: 0.0, squash: 0.0 }
    }

    fn root(&self) -> Mat4 {
        let s = vec3(1.0 + self.squash * 0.5, 1.0 - self.squash, 1.0 + self.squash * 0.5) * self.r;
        Mat4::from_translation(self.at) * Mat4::from_rotation_z(self.roll) * Mat4::from_rotation_x(self.lean) * Mat4::from_rotation_y(self.yaw) * Mat4::from_scale(s)
    }
}

/// The colour of each belt, in linear light.
pub fn belt_rgb(k: usize) -> [f32; 3] {
    [[0.86, 0.87, 0.92], [1.0, 0.62, 0.03], [1.0, 0.24, 0.02], [0.05, 0.52, 0.10], [0.04, 0.20, 0.95], [0.26, 0.10, 0.035], [0.022, 0.022, 0.030]][k.min(6)]
}

/// Nubby. `open` 0..1 is the mouth.
pub fn hero(s: &mut Scene, lib: &Lib, p: &Pose, open: f32, belt: usize, time: f32) {
    let open = open * 0.86;
    // his centre is one radius up: turn about it, not his feet
    let m = Mat4::from_translation(vec3(0.0, p.r, 0.0)) * p.root();
    let skin = Mat { tint: MINT, glow: [0.10, 0.62, 0.42], soft: 0.55, shape: [1.0, open, 0.0, 0.0], rough: 0.24, rim: 0.85, ..Default::default() };
    s.put(lib.body, m, skin);
    // on the head at angle `a` up from the mouth and `z` to the side
    let on = |a: f32, z: f32, r: f32| -> Mat4 {
        let a = jaw(a, open);
        let c = (1.0 - z * z).sqrt();
        let d = vec3(a.cos() * c, a.sin() * c, z);
        Mat4::from_rotation_translation(Quat::from_rotation_y(-(z.asin()) * 0.85) * Quat::from_rotation_z(a * 0.72), d * r)
    };
    let blink = {
        let t = (time * 0.31).fract();
        if t > 0.965 { 0.12 } else { 1.0 }
    };
    for z in [-1.0f32, 1.0] {
        let e = m * on(0.80, 0.335 * z, 0.93) * Mat4::from_scale(vec3(0.27, 0.285 * blink, 0.225));
        s.put(lib.eye, e, Mat { rim: 0.2, rough: 0.3, ..Default::default() });
        if blink > 0.5 {
            let look = Mat4::from_translation(vec3(0.36, -0.04, 0.08 * -z));
            s.put(lib.pupil, e * look, Mat { rim: 0.0, rough: 0.2, ..Default::default() });
        }
        // determined little brows
        let b = m * on(1.17, 0.335 * z, 1.0) * Mat4::from_rotation_x(z * 0.30) * Mat4::from_scale(Vec3::splat(0.33));
        s.put(lib.brow, b, Mat { tint: [0.03, 0.22, 0.17], rim: 0.1, ..Default::default() });
    }
    let bc = belt_rgb(belt);
    let cloth = Mat { tint: bc, rough: 0.62, rim: if belt == 6 { 1.4 } else { 0.45 }, soft: 0.10, glow: bc, ..Default::default() };
    // the band sits back on the head and tips a little as the mouth opens
    let tilt = 0.52 + open * 0.24;
    let bm = m * Mat4::from_rotation_z(tilt);
    s.put(lib.band, bm, cloth);
    let k = vec3(-(0.70f32).cos() * 1.06, (0.70f32).sin() * 1.06, 0.0);
    s.put(lib.knot, bm * Mat4::from_translation(k), cloth);
    for (i, d) in [0.30f32, -0.34].iter().enumerate() {
        let w = bm * Mat4::from_translation(k) * Mat4::from_rotation_y(*d * 0.8) * Mat4::from_rotation_z(-tilt * 0.75 + d * 0.5) * Mat4::from_scale(vec3(0.74 - i as f32 * 0.12, 0.95, 0.95));
        s.put(lib.ribbon, w, Mat { shape: [2.0, 0.15, i as f32 * 1.9, 9.0], ..cloth });
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Hunting,
    /// can be eaten; true while flashing its warning
    Scared(bool),
    Eyes,
}

/// What marks out each boss (and nobody else).
#[derive(Clone, Copy, PartialEq)]
pub enum Regalia {
    None,
    Sunny,
    Frost,
    Violet,
    Shadow,
    Blaze,
}

pub fn gang_rgb(i: usize) -> [f32; 3] {
    [[1.0, 0.17, 0.035], [0.46, 0.13, 1.0], [0.56, 0.74, 1.0], [1.0, 0.62, 0.02], [0.10, 0.11, 0.17]][i % 5]
}

/// One of the Ember Gang. `look` is the direction the eyes point (x right, y down screen).
pub fn chaser(s: &mut Scene, lib: &Lib, p: &Pose, who: usize, mood: Mood, look: Vec2, reg: Regalia, time: f32) {
    let t = time + who as f32 * 1.7;
    let col = gang_rgb(who);
    let bob = (t * 5.2).sin() * 0.035;
    let shiver = if let Mood::Scared(_) = mood { (t * 46.0).sin() * 0.022 } else { 0.0 };
    let m = Mat4::from_translation(vec3(shiver * p.r, (0.06 + bob) * p.r, 0.0)) * p.root();
    let (tint, glow, soft, rim) = match mood {
        Mood::Scared(false) => ([0.035, 0.12, 0.95], [0.10, 0.25, 1.0], 0.55, 1.1),
        Mood::Scared(true) => ([0.90, 0.92, 1.0], [0.8, 0.85, 1.0], 0.45, 0.9),
        _ => (col, col, 0.34, 0.85),
    };
    let eyes = mood == Mood::Eyes;
    let robe = Mat { tint, glow, soft, rim, rough: 0.46, shape: [3.0, 1.0, t, 0.0], ..Default::default() };
    if !eyes {
        s.put(lib.hood, m, robe);
        s.put(lib.mask, m, Mat { rim: 0.35, rough: 0.5, ..Default::default() });
    }
    // eyes, on the front of the mask
    let local = Mat4::from_rotation_y(-p.yaw).transform_vector3(vec3(look.x, 0.0, look.y));
    for z in [-1.0f32, 1.0] {
        let a = z * 0.37;
        let f = m * Mat4::from_rotation_y(-a) * Mat4::from_translation(vec3(0.80, 1.03, 0.0)) * Mat4::from_scale(vec3(0.20, 0.175, 0.185));
        s.put(lib.eye, f, Mat { rim: 0.1, rough: 0.3, glow: [0.5, 0.55, 0.7], style: 0.0, soft: 0.0, ..Default::default() });
        let mut off = vec3(0.34, 0.0, (local.z * 0.42).clamp(-0.4, 0.4));
        off.y = if local.x < -0.4 { 0.38 } else if local.x > 0.4 { -0.20 } else { -0.05 };
        let k = if matches!(mood, Mood::Scared(_)) { 0.62 } else { 0.88 };
        s.put(lib.pupil, f * Mat4::from_translation(off) * Mat4::from_scale(vec3(1.0, k, k)), Mat { rim: 0.0, rough: 0.2, ..Default::default() });
        if !eyes {
            let up = if matches!(mood, Mood::Scared(_)) { -0.38 } else { 0.42 };
            let b = m * Mat4::from_rotation_y(-a) * Mat4::from_translation(vec3(0.845, 1.245, 0.0)) * Mat4::from_rotation_x(z * up) * Mat4::from_scale(Vec3::splat(0.34));
            s.put(lib.brow, b, Mat { tint: [tint[0] * 0.30, tint[1] * 0.30, tint[2] * 0.30], rim: 0.2, ..Default::default() });
        }
    }
    if eyes {
        // a wisp of the mask streaming after them
        s.sprite(SMOKE, p.at + vec3(0.0, p.r * 1.0, 0.0), p.r * 0.75, [0.02, 0.02, 0.05], 0.55).seed = t.fract();
        return;
    }
    if let Mood::Scared(w) = mood {
        s.put(lib.grin, m, Mat { tint: if w { [1.0, 0.08, 0.12] } else { [0.75, 0.88, 1.0] }, glow: if w { [0.9, 0.05, 0.08] } else { [0.6, 0.8, 1.2] }, soft: 0.4, style: 1.0, ..Default::default() });
    }
    // fists: guard up while hunting, thrown up in fright
    let glove = Mat { tint, glow, soft: soft * 0.8, rim, rough: 0.42, ..Default::default() };
    for (i, z) in [-1.0f32, 1.0].iter().enumerate() {
        let j = (t * 6.4 + i as f32 * PI).sin();
        let (x, y) = if matches!(mood, Mood::Scared(_)) { (0.10, 1.32 + j * 0.06) } else { (0.48 + j * 0.16, 0.66 + j * 0.05) };
        let f = m * Mat4::from_translation(vec3(x, y, z * 0.95)) * Mat4::from_rotation_y(z * 0.25) * Mat4::from_scale(vec3(0.215, 0.205, 0.205 * if i == 0 { -1.0 } else { 1.0 }));
        s.put(lib.fist, f, glove);
    }
    // the ends of the mask, streaming behind
    let band = Mat { tint: [0.03, 0.03, 0.05], rough: 0.6, rim: 0.8, ..Default::default() };
    for (i, d) in [0.28f32, -0.30].iter().enumerate() {
        let w = m * Mat4::from_translation(vec3(-0.90, 1.02, 0.0)) * Mat4::from_rotation_y(*d) * Mat4::from_rotation_z(d * 0.5 - 0.1) * Mat4::from_scale(vec3(0.66, 0.85, 0.9));
        s.put(lib.ribbon, w, Mat { shape: [2.0, 0.17, i as f32 * 2.2 + who as f32, 7.5], ..band });
    }
    regalia(s, lib, &m, p, reg, matches!(mood, Mood::Scared(_)), time);
}

fn regalia(s: &mut Scene, lib: &Lib, m: &Mat4, p: &Pose, reg: Regalia, scared: bool, time: f32) {
    let tr = |x: f32, y: f32, z: f32| Mat4::from_translation(vec3(x, y, z));
    let gold = Mat { tint: [1.0, 0.60, 0.13], metal: 1.0, rough: 0.22, rim: 0.4, ..Default::default() };
    let k = if scared { 0.35 } else { 1.0 };
    match reg {
        Regalia::None => {}
        Regalia::Sunny => {
            // a sunburst turning behind the hood
            for i in 0..12 {
                let a = TAU * i as f32 / 12.0 + time * 0.5;
                let l = if i % 2 == 0 { 0.52 } else { 0.32 };
                s.put(lib.cone, *m * tr(-0.42, 1.12, 0.0) * Mat4::from_rotation_x(a) * tr(0.0, 0.92, 0.0) * Mat4::from_scale(vec3(0.09, l, 0.13)), Mat { glow: [1.6 * k, 0.85 * k, 0.08 * k], soft: 0.6, style: 1.0, ..gold });
            }
            s.put(lib.ring, *m * tr(-0.42, 1.12, 0.0) * Mat4::from_rotation_z(PI / 2.0) * Mat4::from_scale(vec3(0.92, 1.4, 0.92)), gold);
        }
        Regalia::Frost => {
            // a crown of ice, and shards circling
            for i in 0..9 {
                let a = TAU * i as f32 / 9.0;
                let l = [0.46, 0.27, 0.36][i % 3];
                s.put(lib.gem, *m * tr(-0.04, 1.44, 0.0) * Mat4::from_rotation_y(a) * tr(0.50, 0.12, 0.0) * Mat4::from_rotation_z(-0.42) * Mat4::from_scale(vec3(0.13, l, 0.13)), Mat { tint: [0.55, 0.85, 1.0], glow: [0.18 * k, 0.55 * k, 1.0 * k], rough: 0.08, rim: 1.4, style: 3.0, ..Default::default() });
            }
            for i in 0..5 {
                let a = TAU * i as f32 / 5.0 + time * 1.5;
                s.put(lib.gem, *m * tr(a.cos() * 1.42, 0.85 + (time * 2.0 + i as f32).sin() * 0.16, a.sin() * 1.42) * Mat4::from_rotation_y(time * 3.0) * Mat4::from_scale(vec3(0.12, 0.24, 0.12)), Mat { tint: [0.55, 0.85, 1.0], glow: [0.2 * k, 0.6 * k, 1.1 * k], rough: 0.08, rim: 1.4, style: 3.0, ..Default::default() });
            }
        }
        Regalia::Violet => {
            // ram's horns and orbiting storm orbs
            for z in [-1.0f32, 1.0] {
                s.put(lib.horn, *m * tr(0.10, 1.42, 0.42 * z) * Mat4::from_rotation_x(z * 0.75) * Mat4::from_scale(vec3(0.85, 0.95, 0.85 * z)), Mat { tint: [0.34, 0.24, 0.52], metal: 0.6, rough: 0.28, rim: 0.9, ..Default::default() });
            }
            for i in 0..3 {
                let a = TAU * i as f32 / 3.0 - time * 2.1;
                let q = vec3(a.cos() * 1.5, 0.95 + (a * 2.0).sin() * 0.25, a.sin() * 1.5);
                s.put(lib.ball, *m * Mat4::from_translation(q) * Mat4::from_scale(Vec3::splat(0.14)), Mat { tint: [0.8, 0.6, 1.0], glow: [1.5 * k, 0.8 * k, 3.2 * k], style: 1.0, soft: 0.5, ..Default::default() });
                let w = m.transform_point3(q);
                s.sprite(STAR, w, p.r * 0.62, [0.7, 0.45, 1.5], 0.8 * k).turn = time * 4.0 + i as f32;
            }
        }
        Regalia::Shadow => {
            // a halo of blades
            for i in 0..6 {
                let a = TAU * i as f32 / 6.0 + time * 1.1;
                s.put(lib.star, *m * tr(-0.30, 1.10, 0.0) * Mat4::from_rotation_x(a) * tr(0.0, 1.28, 0.0) * Mat4::from_rotation_y(PI / 2.0) * Mat4::from_rotation_z(time * 7.0) * Mat4::from_scale(Vec3::splat(0.24)), Mat { metal: 0.9, rough: 0.3, rim: 0.8, ..Default::default() });
            }
            for i in 0..5 {
                let f = s.sprite(SMOKE, p.at + vec3((i as f32 * 2.1 + time).cos() * p.r * 0.9, p.r * (0.3 + 0.3 * (i as f32 * 0.7 + time * 0.8).sin()), (i as f32 * 2.1 + time).sin() * p.r * 0.9), p.r * 0.95, [0.05, 0.02, 0.09], 0.5);
                f.seed = i as f32 * 0.17 + time * 0.05;
            }
        }
        Regalia::Blaze => {
            s.put(lib.crown, *m * tr(-0.02, 1.46, 0.0) * Mat4::from_rotation_z(0.10), Mat { metal: 1.0, rough: 0.24, rim: 0.5, ..Default::default() });
            if !scared {
                for i in 0..9 {
                    let a = TAU * i as f32 / 9.0;
                    let q = p.at + vec3(a.cos() * p.r * 0.74, p.r * 0.55, a.sin() * p.r * 0.74);
                    let f = s.sprite(FLAME, q, p.r * (0.74 + 0.10 * (time * 9.0 + i as f32 * 2.0).sin()), [2.3, 0.50, 0.06], 0.75);
                    f.seed = i as f32 * 0.113;
                    f.width = 0.7;
                }
                let top = m.transform_point3(vec3(-0.12, 2.15, 0.0));
                let f = s.sprite(FLAME, top, p.r * 0.72, [2.8, 0.75, 0.10], 1.0);
                f.width = 0.75;
                f.seed = 0.77;
            }
        }
    }
}

/// The bubble. `k` 0..1 fades it; `hit` makes it flare and break up.
pub fn shield(s: &mut Scene, lib: &Lib, at: Vec3, r: f32, k: f32, hit: bool, time: f32) {
    let c = if hit { [1.5, 0.75, 0.30] } else { [0.18, 0.85, 1.25] };
    let r = r * (1.32 + 0.02 * (time * 5.0).sin() + if hit { (1.0 - k) * 0.5 } else { 0.0 });
    s.put(lib.ball, Mat4::from_translation(at) * Mat4::from_rotation_y(time * 0.4) * Mat4::from_scale(Vec3::splat(r)), Mat { glow: c, alpha: k * 0.95, style: 2.0, ..Default::default() });
    for i in 0..3 {
        let a = time * (1.6 + i as f32 * 0.3) + i as f32 * 2.1;
        let q = Quat::from_rotation_z(0.5 + i as f32 * 1.05) * vec3(a.cos(), 0.0, a.sin()) * r;
        s.sprite(STAR, at + q, 0.30, [c[0] + 0.5, c[1] + 0.4, c[2]], k).turn = time * 3.0;
    }
}

/// A bonus belt, floating and turning gently.
pub fn belt(s: &mut Scene, lib: &Lib, at: Vec3, r: f32, k: usize, time: f32) {
    let c = belt_rgb(k);
    let m = Mat4::from_translation(at + vec3(0.0, r * 0.95 + (time * 2.6).sin() * r * 0.10, 0.0))
        * Mat4::from_rotation_x(-0.42)
        * Mat4::from_rotation_y(-PI / 2.0 + (time * 1.7).sin() * 0.55)
        * Mat4::from_scale(Vec3::splat(r * 1.02));
    s.put(lib.belt, m, Mat { tint: c, glow: c, soft: 0.22, rough: 0.55, rim: if k == 6 { 2.2 } else { 0.8 }, ..Default::default() });
}

pub fn star_trap(s: &mut Scene, lib: &Lib, at: Vec3, r: f32, t: f32) {
    let m = Mat4::from_translation(at + vec3(0.0, r * 0.62 + (t * 3.0).sin() * 0.05, 0.0)) * Mat4::from_rotation_x(-PI / 2.0 + 0.42) * Mat4::from_rotation_z(t * 5.0) * Mat4::from_scale(Vec3::splat(r));
    s.put(lib.star, m, Mat { metal: 0.95, rough: 0.22, rim: 0.8, ..Default::default() });
    s.sprite(GLOW, at + vec3(0.0, r * 0.6, 0.0), r * 2.0, [1.3, 0.22, 0.12], 0.30 + 0.10 * (t * 6.0).sin());
}

/// A power pill: a glowing core in a glass ball, with a ring round it.
pub fn pill(s: &mut Scene, lib: &Lib, at: Vec3, r: f32, c: [f32; 3], time: f32) {
    let p = 1.0 + 0.10 * (time * 5.0).sin();
    let q = at + vec3(0.0, 0.52 + 0.06 * (time * 2.2 + at.x).sin(), 0.0);
    let hot = [c[0] * 2.4, c[1] * 2.4, c[2] * 2.4];
    s.put(lib.ball, Mat4::from_translation(q) * Mat4::from_scale(Vec3::splat(r * 0.72 * p)), Mat { tint: c, glow: hot, soft: 0.6, style: 1.0, ..Default::default() });
    s.put(lib.ball, Mat4::from_translation(q) * Mat4::from_scale(Vec3::splat(r * 1.12)), Mat { glow: [c[0] * 0.9, c[1] * 0.9, c[2] * 0.9], alpha: 0.75, style: 2.0, ..Default::default() });
    s.put(lib.ring, Mat4::from_translation(q) * Mat4::from_rotation_x(0.6 + (time * 0.9).sin() * 0.5) * Mat4::from_rotation_z(time * 1.1) * Mat4::from_scale(Vec3::splat(r * 1.42)), Mat { tint: [1.0, 0.9, 0.7], metal: 1.0, rough: 0.2, ..Default::default() });
    s.sprite(GLOW, q, r * 3.4 * p, [c[0], c[1], c[2]], 0.34);
}

/// Master Moss, the old tortoise.
pub fn master(s: &mut Scene, lib: &Lib, p: &Pose, staff: bool, time: f32) {
    let m = p.root() * Mat4::from_translation(vec3(0.0, (time * 1.7).sin() * 0.012, 0.0));
    s.put(lib.shell, m, Mat { tint: [0.055, 0.20, 0.075], glow: [0.05, 0.25, 0.08], soft: 0.3, rough: 0.34, rim: 0.7, ..Default::default() });
    s.put(lib.turtle, m, Mat { tint: [0.24, 0.52, 0.20], glow: [0.15, 0.4, 0.10], soft: 0.35, rough: 0.6, rim: 0.6, ..Default::default() });
    s.put(lib.beard, m, Mat { rough: 0.8, rim: 0.9, ..Default::default() });
    if staff {
        s.put(lib.staff, m * Mat4::from_translation(vec3(1.02, 0.0, 0.62)) * Mat4::from_rotation_z(-0.10), Mat { rough: 0.8, rim: 0.4, ..Default::default() });
    }
}

pub fn trophy(s: &mut Scene, lib: &Lib, at: Vec3, r: f32, yaw: f32) {
    s.put(lib.cup, Mat4::from_translation(at) * Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(r)), Mat { tint: [1.0, 0.60, 0.12], glow: [0.55, 0.28, 0.03], soft: 0.6, metal: 0.8, rough: 0.2, rim: 0.9, ..Default::default() });
}

/// The turn (radians) for a compass direction, swung a little towards the camera when
/// going sideways so the face shows.
pub fn yaw_for(d: crate::game::Dir) -> f32 {
    use crate::game::Dir::*;
    match d {
        Right => -0.42,
        Left => PI + 0.42,
        // (not quite square to the back, so an eye and the mouth still show)
        Up => PI * 0.5 - 0.62,
        Down => -PI * 0.5,
        _ => -0.42,
    }
}

/// The nearest way round from one turn to another.
pub fn turn_towards(from: f32, to: f32, k: f32) -> f32 {
    let mut d = (to - from) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    from + d * k
}

#[allow(dead_code)]
pub fn flat(v: Vec3) -> Vec2 {
    v.xz()
}
