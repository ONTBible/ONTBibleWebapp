//! The Devir's furniture, as geometry: the ark, its cover and its keruvim,
//! and the two great keruvim of the house.
//!
//! Gloire, 24 December 2026: « à l'intérieur je veux l'arche de l'alliance,
//! avec les keruvim — une reproduction ultra qualité ». And of the keruvim:
//! « quatre faces, quatre ailes, comme elles sont décrites ».
//!
//! What the texts fix, and what this follows:
//!
//! - **the ark** (Exodus 25:10–16): two cubits and a half long, one and a
//!   half wide and high, acacia overlaid with gold within and without, a
//!   crown of gold round about, four rings at its four feet, two poles of
//!   acacia overlaid with gold that never leave the rings. The poles run
//!   along its width, toward the veil — Rashi on 1 Kings 8:8, where their
//!   ends were seen from the Holy;
//! - **the kapporet** (25:17–20): pure gold, as long and wide as the ark, a
//!   keruv beaten out of each end, faces toward one another and toward the
//!   cover, wings spread upward over it;
//! - **the keruvim's form** (Ezekiel 1:5–11): the likeness of a man; four
//!   faces — a man's before, a lion's on the right, an ox's on the left, an
//!   eagle's behind; four wings, two joined above to the other's, two
//!   covering the body; legs straight, feet like a calf's hoof; a man's
//!   hands under the wings;
//! - **the great keruvim** (1 Kings 6:23–28, 2 Chronicles 3:10–13): olive
//!   wood overlaid with gold, ten cubits high, each wing five cubits, the
//!   outer wings touching the walls and the inner touching each other over
//!   the ark, standing on their feet, faces toward the house. Two wings each,
//!   as the text counts them; the same four faces, as Gloire asked.
//!
//! The cubit is the scene's: the Heikhal's twenty cubits are its width,
//! 7.2 m, so a cubit is 0.36 m.
//!
//! Pure, like the rest of the scene: tested without a canvas.

use super::door_scene::{cross, normalize, Material, Mesh};
use super::sanctuary_scene::{DEVIR_BACK, HALF};

const CUBIT: f32 = 0.36;

/// The Devir's centre on the floor: the ark stands there.
pub const CENTRE: [f32; 3] = [0.0, 0.0, DEVIR_BACK + HALF];

/// The ark: half its length (across the house), half its width (along it),
/// its height without the cover.
pub const ARK_HALF: [f32; 2] = [1.25 * CUBIT, 0.75 * CUBIT];
pub const ARK_HIGH: f32 = 1.5 * CUBIT;
/// The top of the kapporet.
pub const COVER_TOP: f32 = ARK_HIGH + 0.06;

/// Where the voice was heard: between the two keruvim, above the cover
/// (Exodus 25:22). The light of the Devir comes from there.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub const BETWEEN: [f32; 3] = [CENTRE[0], COVER_TOP + 0.38, CENTRE[2]];

/// Where the great keruvim stand, along the house: behind the ark's middle,
/// so that it lies under their wings (1 Kings 8:7).
pub const GREAT_Z: f32 = CENTRE[2] - 0.45;

/// The great keruvim: their height and where each stands, across the house.
pub const GREAT_HIGH: f32 = 10.0 * CUBIT;
pub const GREAT_X: f32 = 5.0 * CUBIT;

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn neg(a: [f32; 3]) -> [f32; 3] {
    scale(a, -1.0)
}

/// A local frame: an origin, and three axes — `side` to the figure's right,
/// `up`, and `front` where its man's face looks.
#[derive(Clone, Copy)]
struct Frame {
    origin: [f32; 3],
    side: [f32; 3],
    up: [f32; 3],
    front: [f32; 3],
}

impl Frame {
    /// Standing at `origin`, facing `front` (horizontal), `height` tall: the
    /// frame's unit is the figure's height.
    fn standing(origin: [f32; 3], front: [f32; 3], height: f32) -> Self {
        let front = normalize(front);
        let up = [0.0, 1.0, 0.0];
        // Right-handed: looking along `front`, `side` is on the right.
        let side = normalize(cross(front, up));
        Self {
            origin,
            side: scale(side, height),
            up: scale(up, height),
            front: scale(front, height),
        }
    }

    /// A point given in the frame's units: across, up, forward.
    fn at(&self, [s, u, f]: [f32; 3]) -> [f32; 3] {
        add(
            self.origin,
            add(
                scale(self.side, s),
                add(scale(self.up, u), scale(self.front, f)),
            ),
        )
    }

    /// A direction given in the frame, as a unit vector in the world.
    fn dir(&self, [s, u, f]: [f32; 3]) -> [f32; 3] {
        normalize(add(
            scale(self.side, s),
            add(scale(self.up, u), scale(self.front, f)),
        ))
    }

    fn unit(&self) -> f32 {
        let [x, y, z] = self.up;
        (x * x + y * y + z * z).sqrt()
    }
}

/// An ellipsoid about `centre`, its three semi-axes along `a`, `b`, `c`
/// (world vectors, not unit): smooth normals, `rings` × `around` facets.
fn ellipsoid(
    mesh: &mut Mesh,
    centre: [f32; 3],
    a: [f32; 3],
    b: [f32; 3],
    c: [f32; 3],
    m: Material,
) {
    const RINGS: usize = 8;
    const AROUND: usize = 12;
    let point = |i: usize, j: usize| {
        let th = std::f32::consts::PI * i as f32 / RINGS as f32;
        let ph = std::f32::consts::TAU * j as f32 / AROUND as f32;
        let (x, y, z) = (th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
        let p = add(centre, add(scale(a, x), add(scale(b, y), scale(c, z))));
        // The normal of an ellipsoid: the gradient, i.e. each axis divided
        // by its length squared.
        let inv = |v: [f32; 3]| {
            let l2 = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).max(1e-9);
            scale(v, 1.0 / l2)
        };
        let n = normalize(add(
            scale(inv(a), x),
            add(scale(inv(b), y), scale(inv(c), z)),
        ));
        (p, n)
    };
    for i in 0..RINGS {
        for j in 0..AROUND {
            let (p0, n0) = point(i, j);
            let (p1, n1) = point(i, j + 1);
            let (p2, n2) = point(i + 1, j + 1);
            let (p3, n3) = point(i + 1, j);
            mesh.smooth_quad([p0, p3, p2, p1], [n0, n3, n2, n1], m);
        }
    }
}

/// A limb: one unbroken skin along a smooth curve through `points`, its
/// radius going from `r0` to `r1`, both ends rounded. Flesh and horn have no
/// joints: built of tubes end to end, the arms were a machine's.
fn limb(mesh: &mut Mesh, points: &[[f32; 3]], r0: f32, r1: f32, m: Material) {
    // A lock of hair on the cover's keruvim is three millimetres across: it
    // does not take the facets of a great keruv's arm.
    let (finer, sides, cap) = match r0 {
        r if r > 0.06 => (4, 12, 3),
        r if r > 0.02 => (2, 8, 2),
        _ => (2, 6, 1),
    };
    let last = points.len() - 1;
    let curve = |v: f32| {
        // Catmull–Rom, the ends doubled.
        let k = (v.floor() as usize).min(last.saturating_sub(1));
        let t = v - k as f32;
        let p = |i: isize| points[(k as isize + i).clamp(0, last as isize) as usize];
        let (t2, t3) = (t * t, t * t * t);
        let w = [
            -0.5 * t3 + t2 - 0.5 * t,
            1.5 * t3 - 2.5 * t2 + 1.0,
            -1.5 * t3 + 2.0 * t2 + 0.5 * t,
            0.5 * t3 - 0.5 * t2,
        ];
        (0..4).fold([0.0; 3], |sum, i| add(sum, scale(p(i as isize - 1), w[i])))
    };
    let steps = last * finer;
    let spine: Vec<[f32; 3]> = (0..=steps)
        .map(|i| curve(i as f32 / finer as f32))
        .collect();
    let heading = |i: usize| {
        normalize(add(
            spine[(i + 1).min(steps)],
            neg(spine[i.saturating_sub(1)]),
        ))
    };
    // Rings: (centre, radius, how much the normal leans along the heading).
    let mut rings: Vec<([f32; 3], f32, f32, [f32; 3])> = Vec::new();
    let quarter = |k: usize| std::f32::consts::FRAC_PI_2 * k as f32 / cap as f32;
    for k in 0..cap {
        let (h, a) = (heading(0), quarter(k));
        rings.push((
            add(spine[0], scale(h, -r0 * a.cos())),
            r0 * a.sin(),
            -a.cos(),
            h,
        ));
    }
    for (i, &centre) in spine.iter().enumerate() {
        rings.push((
            centre,
            r0 + (r1 - r0) * i as f32 / steps as f32,
            0.0,
            heading(i),
        ));
    }
    for k in (0..cap).rev() {
        let (h, a) = (heading(steps), quarter(k));
        rings.push((
            add(spine[steps], scale(h, r1 * a.cos())),
            r1 * a.sin(),
            a.cos(),
            h,
        ));
    }
    // One axis carried along the curve, so the skin does not twist.
    let first = rings[0].3;
    let mut across = normalize(cross(
        first,
        if first[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        },
    ));
    let mut previous: Option<Vec<([f32; 3], [f32; 3])>> = None;
    for (centre, radius, lean, h) in rings {
        let along = across[0] * h[0] + across[1] * h[1] + across[2] * h[2];
        across = normalize(add(across, scale(h, -along)));
        let other = cross(h, across);
        let ring: Vec<([f32; 3], [f32; 3])> = (0..=sides)
            .map(|j| {
                let a = std::f32::consts::TAU * j as f32 / sides as f32;
                let out = add(scale(across, a.cos()), scale(other, a.sin()));
                let flat = (1.0 - lean * lean).max(0.0).sqrt();
                (
                    add(centre, scale(out, radius)),
                    normalize(add(scale(out, flat), scale(h, lean))),
                )
            })
            .collect();
        if let Some(before) = previous.replace(ring.clone()) {
            for j in 0..sides {
                mesh.smooth_quad(
                    [before[j].0, before[j + 1].0, ring[j + 1].0, ring[j].0],
                    [before[j].1, before[j + 1].1, ring[j + 1].1, ring[j].1],
                    m,
                );
            }
        }
    }
}

/// A feather: a vane from `root` along `dir`, `length` long and `width` wide,
/// lying in the plane whose normal is `normal` and cambered toward it. Its
/// two halves fall away from the quill, so the light breaks along it. Both
/// faces are drawn, a hair apart: a wing is seen from both sides.
fn feather(
    mesh: &mut Mesh,
    root: [f32; 3],
    dir: [f32; 3],
    normal: [f32; 3],
    length: f32,
    width: f32,
    m: Material,
) {
    const SEGMENTS: usize = 5;
    let dir = normalize(dir);
    let across = normalize(cross(normal, dir));
    let normal = normalize(cross(dir, across));
    // Broad to the end and round at the tip, narrow at the quill.
    let half_width =
        |t: f32| width * 0.5 * (0.35 + t * 2.4).min(1.0) * (1.0 - t.powi(5)).max(0.0).sqrt();
    let centre = |t: f32| {
        let camber = 0.05 * length * (std::f32::consts::PI * t).sin();
        add(root, add(scale(dir, length * t), scale(normal, camber)))
    };
    let ridge = 0.14 * width;
    // Closer steps toward the tip, where the vane rounds.
    let step = |k: usize| 1.0 - (1.0 - k as f32 / SEGMENTS as f32).powf(1.7);
    for face in [1.0_f32, -1.0] {
        let off = scale(normal, face * 0.004 * length);
        for k in 0..SEGMENTS {
            let (t0, t1) = (step(k), step(k + 1));
            let spine = |t: f32| add(add(centre(t), off), scale(normal, ridge * (1.0 - t)));
            let edge = |t: f32, s: f32| add(add(centre(t), off), scale(across, s * half_width(t)));
            for s in [1.0_f32, -1.0] {
                let inner = normalize(add(scale(normal, face), scale(across, s * 0.12)));
                let outer = normalize(add(scale(normal, face), scale(across, s * 0.6)));
                let quad = [spine(t0), edge(t0, s), edge(t1, s), spine(t1)];
                let normals = [inner, outer, outer, inner];
                if s * face > 0.0 {
                    mesh.smooth_quad(quad, normals, m);
                } else {
                    mesh.smooth_quad(
                        [quad[3], quad[2], quad[1], quad[0]],
                        [normals[3], normals[2], normals[1], normals[0]],
                        m,
                    );
                }
            }
        }
    }
}

/// A wing. Its leading edge is a curve (`edge`, four Bézier points), its
/// feathers trail from it — `trail` and `normal` given at the shoulder and at
/// the tip, for a wing turns along its length. `size` is what the feathers'
/// lengths are measured against; `count` how many a row carries.
struct Wing {
    edge: [[f32; 3]; 4],
    trail: [[f32; 3]; 2],
    normal: [[f32; 3]; 2],
    size: f32,
    count: usize,
}

impl Wing {
    fn at(&self, t: f32) -> [f32; 3] {
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        (0..4).fold([0.0; 3], |sum, k| add(sum, scale(self.edge[k], w[k])))
    }

    /// Four rows, as a bird has them: two of coverts along the edge, the
    /// secondaries behind, the primaries fanned at the tip — the longest
    /// laid first, each shorter row over it.
    fn draw(&self, mesh: &mut Mesh, m: Material) {
        const BONE: usize = 14;
        let bone: Vec<[f32; 3]> = (0..=BONE)
            .map(|i| self.at(i as f32 / BONE as f32))
            .collect();
        limb(mesh, &bone, 0.034 * self.size, 0.012 * self.size, m);
        let between = |ends: &[[f32; 3]; 2], t: f32| {
            normalize(add(scale(ends[0], 1.0 - t), scale(ends[1], t)))
        };
        // (feathers, first, last, length, width, turn toward the tip)
        let n = self.count;
        let rows: [(usize, f32, f32, f32, f32, f32); 4] = [
            (n * 3 / 4, 0.62, 1.0, 0.62, 1.35, 0.95),
            (n, 0.04, 0.86, 0.44, 1.7, 0.3),
            (n, 0.02, 0.97, 0.25, 1.75, 0.35),
            (n * 5 / 4, 0.0, 0.98, 0.13, 1.8, 0.35),
        ];
        for (row, &(count, first, last, long, wide, turn)) in rows.iter().enumerate() {
            let spacing = {
                let (a, b) = (self.at(first), self.at(last));
                let d = add(b, neg(a));
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / count as f32
            };
            for i in 0..count {
                let share = (i as f32 + 0.5) / count as f32;
                let t = first + (last - first) * share;
                let along = normalize(add(self.at((t + 0.02).min(1.0)), neg(self.at(t - 0.02))));
                let trail = between(&self.trail, t);
                let normal = between(&self.normal, t);
                // The primaries fan: the innermost trail like the
                // secondaries, the last points where the wing points.
                let lean = turn * if row == 0 { share.powf(1.3) } else { t * t };
                let dir = normalize(add(scale(trail, 1.0 - lean), scale(along, lean)));
                let grow = if row == 0 {
                    0.82 + 0.28 * (std::f32::consts::PI * (0.2 + 0.65 * share)).sin()
                } else {
                    0.88 + 0.2 * t
                };
                let root = add(self.at(t), scale(normal, 0.012 * self.size * row as f32));
                let width = if row == 0 {
                    spacing.max(0.05 * self.size) * wide
                } else {
                    spacing * wide
                };
                feather(mesh, root, dir, normal, long * self.size * grow, width, m);
            }
        }
    }
}

/// A figure's body as rings of (height, half across, half deep, folds): the
/// folds are the pleats of a robe, as deep as given.
fn loft(mesh: &mut Mesh, f: &Frame, rings: &[(f32, f32, f32, f32)], around: usize, m: Material) {
    const PLEATS: f32 = 11.0;
    const FINER: usize = 3;
    let ring = |v: f32| {
        let k = (v.floor() as usize).min(rings.len() - 2);
        let t = v - k as f32;
        let (a, b) = (rings[k], rings[k + 1]);
        let mix = |x: f32, y: f32| x + (y - x) * t;
        (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3))
    };
    let point = |v: f32, u: f32| {
        let (y, a, b, fold) = ring(v.clamp(0.0, rings.len() as f32 - 1.0));
        let th = std::f32::consts::TAU * u;
        let r = 1.0 + fold * (th * PLEATS).cos();
        f.at([a * r * th.cos(), y, b * r * th.sin()])
    };
    let normal = |v: f32, u: f32| {
        let (e, g) = (0.02, 0.002);
        let du = add(point(v, u + g), neg(point(v, u - g)));
        let dv = add(point(v + e, u), neg(point(v - e, u)));
        let n = normalize(cross(du, dv));
        // Outward, whichever way the frame is handed.
        let (y, ..) = ring(v.clamp(0.0, rings.len() as f32 - 1.0));
        let out = add(point(v, u), neg(f.at([0.0, y, 0.0])));
        if out[0] * n[0] + out[1] * n[1] + out[2] * n[2] < 0.0 {
            neg(n)
        } else {
            n
        }
    };
    let steps = (rings.len() - 1) * FINER;
    for i in 0..steps {
        let (v0, v1) = (i as f32 / FINER as f32, (i + 1) as f32 / FINER as f32);
        for j in 0..around {
            let (u0, u1) = (j as f32 / around as f32, (j + 1) as f32 / around as f32);
            mesh.smooth_quad(
                [point(v0, u1), point(v0, u0), point(v1, u0), point(v1, u1)],
                [
                    normal(v0, u1),
                    normal(v0, u0),
                    normal(v1, u0),
                    normal(v1, u1),
                ],
                m,
            );
        }
    }
}

/// The four faces on one head (Ezekiel 1:10): a man's toward `front`, a
/// lion's on the right, an ox's on the left, an eagle's behind. Each is
/// modelled in its own frame, looking out of its side of the skull.
fn four_faces(mesh: &mut Mesh, f: &Frame, centre: [f32; 3], r: f32, m: Material) {
    let rr = r * f.unit();
    let middle = f.at(centre);
    let (side, up, front) = (
        f.dir([1.0, 0.0, 0.0]),
        f.dir([0.0, 1.0, 0.0]),
        f.dir([0.0, 0.0, 1.0]),
    );
    // Where each face looks, and what is on its right.
    let look = |x: [f32; 3], z: [f32; 3]| {
        move |p: [f32; 3]| {
            add(
                middle,
                add(
                    scale(x, p[0] * rr),
                    add(scale(up, p[1] * rr), scale(z, p[2] * rr)),
                ),
            )
        }
    };
    let blob = |mesh: &mut Mesh, c: [f32; 3], x: [f32; 3], z: [f32; 3], size: [f32; 3]| {
        ellipsoid(
            mesh,
            c,
            scale(x, rr * size[0]),
            scale(up, rr * size[1]),
            scale(z, rr * size[2]),
            m,
        );
    };
    blob(mesh, middle, side, front, [0.86, 1.06, 0.86]);

    // The man's, before.
    let (x, z) = (side, front);
    let at = look(x, z);
    blob(mesh, at([0.0, -0.1, 0.24]), x, z, [0.7, 0.96, 0.78]);
    limb(
        mesh,
        &[
            at([-0.5, 0.2, 0.72]),
            at([-0.25, 0.3, 0.9]),
            at([0.0, 0.2, 0.96]),
            at([0.25, 0.3, 0.9]),
            at([0.5, 0.2, 0.72]),
        ],
        rr * 0.075,
        rr * 0.075,
        m,
    );
    limb(
        mesh,
        &[
            at([0.0, 0.2, 0.94]),
            at([0.0, -0.05, 1.06]),
            at([0.0, -0.2, 1.1]),
        ],
        rr * 0.07,
        rr * 0.13,
        m,
    );
    for s in [-1.0_f32, 1.0] {
        blob(mesh, at([0.27 * s, 0.1, 0.84]), x, z, [0.13, 0.075, 0.1]);
    }
    limb(
        mesh,
        &[
            at([-0.24, -0.43, 0.8]),
            at([0.0, -0.4, 0.93]),
            at([0.24, -0.43, 0.8]),
        ],
        rr * 0.05,
        rr * 0.05,
        m,
    );
    limb(
        mesh,
        &[
            at([-0.19, -0.51, 0.8]),
            at([0.0, -0.53, 0.9]),
            at([0.19, -0.51, 0.8]),
        ],
        rr * 0.06,
        rr * 0.06,
        m,
    );
    // A long squared beard, in locks from the jaw, as the East carved them.
    for k in 0..9 {
        let q = (k as f32 / 8.0 - 0.5) * 2.0;
        let deep = 0.7 - 0.34 * q * q;
        limb(
            mesh,
            &[
                at([0.62 * q, -0.4 + 0.12 * q * q, deep - 0.04]),
                at([0.58 * q, -0.75, deep + 0.05]),
                at([0.5 * q, -1.1, deep - 0.04]),
                at([0.46 * q, -1.42 + 0.1 * q * q, deep - 0.06]),
            ],
            rr * 0.13,
            rr * 0.085,
            m,
        );
    }
    // Hair, bound above the brow.
    for k in 0..9 {
        let q = (k as f32 / 8.0 - 0.5) * 2.0;
        limb(
            mesh,
            &[
                at([0.5 * q, 0.5 - 0.1 * q * q, 0.78 - 0.24 * q * q]),
                at([0.52 * q, 0.86 - 0.1 * q * q, 0.52 - 0.2 * q * q]),
                at([0.4 * q, 1.06 - 0.1 * q * q, 0.1]),
            ],
            rr * 0.1,
            rr * 0.08,
            m,
        );
    }

    // The lion's, on the right.
    let (x, z) = (neg(front), side);
    let at = look(x, z);
    blob(mesh, at([0.0, 0.05, 0.45]), x, z, [0.62, 0.62, 0.5]);
    for s in [-1.0_f32, 1.0] {
        // The muzzle's two cushions, the brow over the eye, the round ear.
        blob(mesh, at([0.17 * s, -0.24, 0.98]), x, z, [0.24, 0.2, 0.26]);
        blob(mesh, at([0.29 * s, 0.17, 0.86]), x, z, [0.12, 0.08, 0.1]);
        limb(
            mesh,
            &[
                at([0.1 * s, 0.22, 0.98]),
                at([0.3 * s, 0.33, 0.92]),
                at([0.5 * s, 0.24, 0.74]),
            ],
            rr * 0.07,
            rr * 0.06,
            m,
        );
        blob(mesh, at([0.55 * s, 0.68, 0.42]), x, z, [0.17, 0.19, 0.09]);
    }
    limb(
        mesh,
        &[at([0.0, 0.25, 0.92]), at([0.0, -0.02, 1.16])],
        rr * 0.13,
        rr * 0.12,
        m,
    );
    blob(mesh, at([0.0, -0.05, 1.2]), x, z, [0.15, 0.09, 0.09]);
    blob(mesh, at([0.0, -0.48, 0.88]), x, z, [0.2, 0.12, 0.2]);
    // The mane: two wreaths of locks swept back and down, close to the skull.
    for (count, near, far, start, end) in [(18, 0.68, 1.12, 0.5, 0.05), (20, 0.86, 1.3, 0.2, -0.3)]
    {
        for k in 0..count {
            let a = std::f32::consts::TAU * (k as f32 + 0.5) / count as f32;
            // Short toward the man's face and the eagle's: no lock of the
            // lion's falls across another.
            let (c, h) = (a.cos() * 0.62, a.sin());
            let point = |t: f32, drop: f32| {
                let q = near + (far - near) * t;
                at([c * q, h * q * 1.05 - drop, start + (end - start) * t])
            };
            limb(
                mesh,
                &[
                    point(0.0, 0.0),
                    point(0.4, -0.05),
                    point(0.75, 0.04),
                    point(1.0, 0.2),
                ],
                rr * 0.17,
                rr * 0.05,
                m,
            );
        }
    }

    // The ox's, on the left.
    let (x, z) = (front, neg(side));
    let at = look(x, z);
    blob(mesh, at([0.0, 0.12, 0.5]), x, z, [0.6, 0.62, 0.46]);
    limb(
        mesh,
        &[
            at([0.0, 0.25, 0.75]),
            at([0.0, -0.1, 1.05]),
            at([0.0, -0.36, 1.24]),
        ],
        rr * 0.4,
        rr * 0.29,
        m,
    );
    blob(mesh, at([0.0, -0.44, 1.26]), x, z, [0.33, 0.25, 0.22]);
    for s in [-1.0_f32, 1.0] {
        blob(mesh, at([0.15 * s, -0.4, 1.44]), x, z, [0.07, 0.05, 0.05]);
        blob(mesh, at([0.42 * s, 0.22, 0.82]), x, z, [0.1, 0.09, 0.12]);
        limb(
            mesh,
            &[
                at([0.3 * s, 0.66, 0.5]),
                at([0.72 * s, 0.82, 0.56]),
                at([1.02 * s, 1.12, 0.62]),
                at([1.0 * s, 1.5, 0.66]),
                at([0.82 * s, 1.72, 0.66]),
            ],
            rr * 0.17,
            rr * 0.03,
            m,
        );
        limb(
            mesh,
            &[
                at([0.5 * s, 0.42, 0.42]),
                at([0.82 * s, 0.4, 0.42]),
                at([1.08 * s, 0.26, 0.42]),
            ],
            rr * 0.14,
            rr * 0.05,
            m,
        );
    }

    // The eagle's, behind.
    let (x, z) = (neg(side), neg(front));
    let at = look(x, z);
    blob(mesh, at([0.0, 0.14, 0.45]), x, z, [0.56, 0.6, 0.5]);
    limb(
        mesh,
        &[
            at([0.0, 0.16, 0.8]),
            at([0.0, 0.14, 1.12]),
            at([0.0, -0.02, 1.36]),
            at([0.0, -0.26, 1.42]),
            at([0.0, -0.42, 1.34]),
        ],
        rr * 0.24,
        rr * 0.03,
        m,
    );
    for s in [-1.0_f32, 1.0] {
        limb(
            mesh,
            &[
                at([0.08 * s, 0.32, 1.0]),
                at([0.32 * s, 0.38, 0.86]),
                at([0.52 * s, 0.28, 0.6]),
            ],
            rr * 0.09,
            rr * 0.05,
            m,
        );
        blob(mesh, at([0.32 * s, 0.22, 0.82]), x, z, [0.11, 0.1, 0.1]);
    }
}

/// What a keruv carries on its back.
#[derive(Clone, Copy, PartialEq)]
enum Wings {
    /// Ezekiel's four: two raised over the cover toward the other keruv, two
    /// covering the body.
    Four,
    /// The great keruvim's two, spread level: how far each reaches from the
    /// middle of the figure, in metres, to its right and to its left.
    Spread { right: f32, left: f32 },
}

/// A keruv standing at `origin`, its man's face toward `front`, `height`
/// tall to the crown of its head.
fn keruv(
    mesh: &mut Mesh,
    origin: [f32; 3],
    front: [f32; 3],
    height: f32,
    wings: Wings,
    m: Material,
) {
    let f = Frame::standing(origin, front, height);
    let h = height;
    let large = matches!(wings, Wings::Spread { .. });

    // Legs straight, feet like a calf's hoof: cloven, two toes each.
    for s in [-1.0_f32, 1.0] {
        let x = 0.052 * s;
        limb(
            mesh,
            &[
                f.at([x, 0.045, 0.004]),
                f.at([x, 0.08, -0.004]),
                f.at([x, 0.16, -0.006]),
                f.at([x, 0.3, 0.0]),
            ],
            0.024 * h,
            0.036 * h,
            m,
        );
        for toe in [-1.0_f32, 1.0] {
            limb(
                mesh,
                &[
                    f.at([x + 0.013 * toe, 0.05, 0.006]),
                    f.at([x + 0.0155 * toe, 0.0165, 0.034]),
                ],
                0.0165 * h,
                0.0155 * h,
                m,
            );
        }
    }
    // The robe to the shin, its girdle, the chest, the neck.
    let robe = [
        (0.15, 0.122, 0.1, 0.09),
        (0.17, 0.124, 0.102, 0.09),
        (0.34, 0.11, 0.092, 0.07),
        (0.48, 0.104, 0.084, 0.035),
        (0.545, 0.084, 0.066, 0.0),
        (0.56, 0.094, 0.076, 0.0),
        (0.585, 0.094, 0.076, 0.0),
        (0.6, 0.086, 0.068, 0.0),
        (0.67, 0.112, 0.082, 0.0),
        (0.73, 0.13, 0.08, 0.0),
        (0.765, 0.115, 0.066, 0.0),
        (0.79, 0.055, 0.048, 0.0),
        (0.84, 0.042, 0.042, 0.0),
    ];
    loft(mesh, &f, &robe, if large { 66 } else { 44 }, m);
    // Bands of gold wire: a collar in three rows, and the girdle's edges.
    let mut band = |y: f32, a: f32, b: f32, r: f32| {
        let points: Vec<[f32; 3]> = (0..=20)
            .map(|k| {
                let th = std::f32::consts::TAU * k as f32 / 20.0;
                f.at([a * th.cos(), y, b * th.sin()])
            })
            .collect();
        limb(mesh, &points, r * h, r * h, m);
    };
    band(0.792, 0.054, 0.05, 0.0055);
    band(0.779, 0.084, 0.058, 0.0055);
    band(0.766, 0.112, 0.067, 0.0055);
    band(0.558, 0.095, 0.077, 0.005);
    band(0.588, 0.095, 0.077, 0.005);

    // A man's hands under the wings (1:8): the arms bent, the palms before.
    // One skin from the breast to the wrist.
    for s in [-1.0_f32, 1.0] {
        let arm = [
            f.at([0.085 * s, 0.728, 0.0]),
            f.at([0.132 * s, 0.722, 0.0]),
            f.at([0.158 * s, 0.67, -0.004]),
            f.at([0.166 * s, 0.6, 0.004]),
            f.at([0.158 * s, 0.576, 0.045]),
            f.at([0.132 * s, 0.598, 0.105]),
            f.at([0.104 * s, 0.632, 0.165]),
        ];
        limb(mesh, &arm, 0.043 * h, 0.017 * h, m);
        blob_at(
            mesh,
            &f,
            [0.097 * s, 0.655, 0.186],
            [0.013, 0.031, 0.025],
            m,
        );
        for finger in 0..4 {
            let q = finger as f32 - 1.5;
            let long = 0.05 - 0.004 * (q - 0.3) * (q - 0.3);
            let knuckle = [0.095 * s, 0.676, 0.188 + 0.0115 * q];
            limb(
                mesh,
                &[
                    f.at(knuckle),
                    f.at([0.091 * s, 0.676 + long * 0.55, 0.19 + 0.0135 * q]),
                    f.at([0.083 * s, 0.676 + long, 0.194 + 0.0145 * q]),
                ],
                0.0066 * h,
                0.0045 * h,
                m,
            );
        }
        limb(
            mesh,
            &[
                f.at([0.095 * s, 0.645, 0.168]),
                f.at([0.084 * s, 0.668, 0.158]),
                f.at([0.076 * s, 0.692, 0.156]),
            ],
            0.0075 * h,
            0.005 * h,
            m,
        );
    }
    four_faces(
        mesh,
        &f,
        [0.0, 0.905, 0.0],
        if large { 0.082 } else { 0.092 },
        m,
    );

    let unit = f.unit();
    let edge = |p: [[f32; 3]; 4]| p.map(|q| f.at(q));
    match wings {
        Wings::Four => {
            for s in [-1.0_f32, 1.0] {
                // Raised behind the head and bent over the cover: « spreading
                // their wings upward, screening the cover » (Exodus 25:20).
                Wing {
                    edge: edge([
                        [0.08 * s, 0.74, -0.09],
                        [0.24 * s, 1.12, -0.3],
                        [0.2 * s, 1.38, 0.02],
                        [0.1 * s, 1.27, 0.33],
                    ]),
                    trail: [
                        f.dir([0.35 * s, -0.55, -0.7]),
                        f.dir([0.85 * s, -0.3, 0.05]),
                    ],
                    normal: [f.dir([0.9 * s, 0.35, 0.1]), f.dir([0.3 * s, 0.95, 0.0])],
                    size: 0.62 * unit,
                    count: 13,
                }
                .draw(mesh, m);
                // Folded down before the body, covering it (1:11).
                Wing {
                    edge: edge([
                        [0.13 * s, 0.75, -0.08],
                        [0.25 * s, 0.68, -0.1],
                        [0.2 * s, 0.42, -0.08],
                        [0.13 * s, 0.24, -0.04],
                    ]),
                    trail: [f.dir([0.1 * s, -0.7, 0.6]), f.dir([-0.1 * s, -0.8, 0.5])],
                    normal: [f.dir([0.95 * s, 0.1, 0.2]), f.dir([0.95 * s, 0.0, 0.2])],
                    size: 0.42 * unit,
                    count: 11,
                }
                .draw(mesh, m);
            }
        }
        Wings::Spread { right, left } => {
            for (s, reach) in [(1.0_f32, right), (-1.0, left)] {
                // The last primaries point past the bone's end by this much.
                let reach = reach / unit - 0.140;
                let x = |t: f32| s * (0.09 + (reach - 0.09) * t);
                Wing {
                    edge: edge([
                        [x(0.0), 0.745, -0.06],
                        [x(0.3), 0.87, -0.1],
                        [x(0.7), 0.87, -0.06],
                        [x(1.0), 0.8, -0.02],
                    ]),
                    trail: [f.dir([0.05 * s, -1.0, -0.12]), f.dir([0.3 * s, -0.95, 0.0])],
                    normal: [f.dir([0.0, 0.05, 1.0]), f.dir([0.0, 0.05, 1.0])],
                    size: 0.36 * unit,
                    count: 20,
                }
                .draw(mesh, m);
            }
        }
    }
}

/// An ellipsoid in a figure's own frame, its axes along the frame's.
fn blob_at(mesh: &mut Mesh, f: &Frame, centre: [f32; 3], size: [f32; 3], m: Material) {
    let h = f.unit();
    ellipsoid(
        mesh,
        f.at(centre),
        scale(f.dir([1.0, 0.0, 0.0]), size[0] * h),
        scale(f.dir([0.0, 1.0, 0.0]), size[1] * h),
        scale(f.dir([0.0, 0.0, 1.0]), size[2] * h),
        m,
    );
}

/// A ring of gold on the ark, its axis along `z`.
fn ring(mesh: &mut Mesh, centre: [f32; 3], radius: f32, thick: f32, m: Material) {
    const STEPS: usize = 14;
    let p = |k: usize| {
        let a = std::f32::consts::TAU * k as f32 / STEPS as f32;
        add(centre, [radius * a.cos(), radius * a.sin(), 0.0])
    };
    let points: Vec<[f32; 3]> = (0..=STEPS).map(p).collect();
    limb(mesh, &points, thick, thick, m);
}

/// Everything in the Devir: the ark and the four keruvim.
pub fn holy_of_holies() -> Mesh {
    let mut mesh = Mesh::default();
    let gold = Material::Gold;
    let [cx, _, cz] = CENTRE;
    let [hx, hz] = ARK_HALF;
    let foot = 0.045;

    // Four short feet, the rings above them (25:12).
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        mesh.cuboid(
            [
                cx + sx * hx - 0.05 * sx.max(0.0) - 0.0,
                0.0,
                cz + sz * hz - 0.05 * sz.max(0.0),
            ],
            [
                cx + sx * hx + 0.05 * (-sx).max(0.0),
                foot,
                cz + sz * hz + 0.05 * (-sz).max(0.0),
            ],
            gold,
        );
    }
    // The chest.
    mesh.cuboid([cx - hx, foot, cz - hz], [cx + hx, ARK_HIGH, cz + hz], gold);
    // Its panels: a raised frame on each long face, so the gold catches a
    // line of light rather than lying flat.
    for sz in [-1.0_f32, 1.0] {
        let z = cz + sz * hz;
        let (z0, z1) = if sz > 0.0 {
            (z, z + 0.008)
        } else {
            (z - 0.008, z)
        };
        for (y0, y1) in [
            (foot + 0.03, foot + 0.05),
            (ARK_HIGH - 0.08, ARK_HIGH - 0.06),
        ] {
            mesh.cuboid([cx - hx + 0.04, y0, z0], [cx + hx - 0.04, y1, z1], gold);
        }
        for x in [cx - hx + 0.04, cx + hx - 0.06, cx - 0.01] {
            mesh.cuboid([x, foot + 0.03, z0], [x + 0.02, ARK_HIGH - 0.06, z1], gold);
        }
    }
    // The crown round about (25:11): a rolled moulding at the top edge.
    let top = ARK_HIGH - 0.015;
    let corners = [
        [cx - hx - 0.012, top, cz - hz - 0.012],
        [cx + hx + 0.012, top, cz - hz - 0.012],
        [cx + hx + 0.012, top, cz + hz + 0.012],
        [cx - hx - 0.012, top, cz + hz + 0.012],
    ];
    for k in 0..4 {
        mesh.tube(corners[k], corners[(k + 1) % 4], 0.02, 0.02, gold);
    }
    // The kapporet, inside the crown.
    mesh.cuboid(
        [cx - hx + 0.005, ARK_HIGH - 0.01, cz - hz + 0.005],
        [cx + hx - 0.005, COVER_TOP, cz + hz - 0.005],
        gold,
    );

    // The rings and the poles, along the ark's width toward the veil.
    let pole_y = foot + 0.1;
    for sx in [-1.0_f32, 1.0] {
        let x = cx + sx * (hx - 0.08);
        for sz in [-1.0_f32, 1.0] {
            ring(
                &mut mesh,
                [x, pole_y, cz + sz * (hz + 0.035)],
                0.032,
                0.008,
                gold,
            );
        }
        let half_pole = 5.0 * CUBIT;
        mesh.tube(
            [x, pole_y, cz - half_pole],
            [x, pole_y, cz + half_pole],
            0.022,
            0.022,
            gold,
        );
        for sz in [-1.0_f32, 1.0] {
            let end = [x, pole_y, cz + sz * half_pole];
            mesh.tube(end, add(end, [0.0, 0.0, sz * 0.035]), 0.03, 0.018, gold);
        }
    }

    // The two keruvim of the cover, one at each end, faces toward each other.
    let small = 0.62;
    for sx in [-1.0_f32, 1.0] {
        keruv(
            &mut mesh,
            [cx + sx * (hx - 0.12), COVER_TOP, cz],
            [-sx, 0.0, 0.0],
            small,
            Wings::Four,
            gold,
        );
    }

    // The two great keruvim, faces toward the house, the ark under their
    // inner wings. Their wings reach from the walls to the middle.
    for sx in [-1.0_f32, 1.0] {
        let x = cx + sx * GREAT_X;
        // Each wing five cubits: from the wall to the middle of the house.
        let reach = GREAT_X - 0.01;
        keruv(
            &mut mesh,
            [x, 0.0, GREAT_Z],
            [0.0, 0.0, 1.0],
            GREAT_HIGH,
            Wings::Spread {
                right: reach,
                left: reach,
            },
            gold,
        );
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::design::door_scene::STRIDE;
    use crate::interface::design::sanctuary_scene::{BACK, DEVIR_DOOR};

    fn points(mesh: &Mesh) -> impl Iterator<Item = [f32; 3]> + '_ {
        mesh.data.chunks_exact(STRIDE).map(|v| [v[0], v[1], v[2]])
    }

    #[test]
    fn the_ark_keeps_the_measures_of_exodus() {
        assert!((ARK_HALF[0] * 2.0 - 2.5 * CUBIT).abs() < 1e-5);
        assert!((ARK_HALF[1] * 2.0 - 1.5 * CUBIT).abs() < 1e-5);
        assert!((ARK_HIGH - 1.5 * CUBIT).abs() < 1e-5);
    }

    #[test]
    fn everything_stays_inside_the_devir() {
        let mesh = holy_of_holies();
        // It is built in the browser and lives in the telephone's memory.
        let triangles = mesh.data.len() / STRIDE / 3;
        assert!(triangles < 130_000, "{triangles} triangles");
        assert!(mesh.data.len().is_multiple_of(STRIDE * 3));
        for p in points(&mesh) {
            assert!(p.iter().all(|v| v.is_finite()), "{p:?}");
            assert!(p[0].abs() <= HALF + 0.02, "through a side wall: {p:?}");
            assert!(p[2] >= DEVIR_BACK - 0.02, "through the back wall: {p:?}");
            assert!(
                p[2] <= BACK - super::super::door_scene::REVEAL + 0.02,
                "out of the doorway: {p:?}"
            );
            assert!(p[1] >= -0.01 && p[1] <= 2.0 * HALF, "{p:?}");
        }
    }

    #[test]
    fn the_great_wings_reach_from_wall_to_middle() {
        let mesh = holy_of_holies();
        let wide = points(&mesh)
            .filter(|p| p[1] > GREAT_HIGH * 0.6)
            .map(|p| p[0].abs())
            .fold(0.0_f32, f32::max);
        assert!(
            wide > HALF - 0.06,
            "the outer wings stop at {wide}, short of the walls"
        );
        let middle = points(&mesh)
            .filter(|p| p[1] > GREAT_HIGH * 0.6)
            .map(|p| p[0].abs())
            .fold(f32::MAX, f32::min);
        assert!(
            middle < 0.06,
            "the inner wings stop at {middle}, short of the middle"
        );
    }

    #[test]
    fn the_way_in_stays_clear_of_the_poles() {
        // Through the doorway and a step in: nothing stands in the walker's way.
        let mesh = holy_of_holies();
        let doorway = BACK - super::super::door_scene::REVEAL;
        for p in points(&mesh) {
            let in_the_way = p[0].abs() < DEVIR_DOOR[0] * 0.5 && p[1] < 2.0 && p[2] > doorway - 1.2;
            assert!(!in_the_way, "in the way in: {p:?}");
        }
    }
}
