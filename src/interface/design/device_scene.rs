//! The devices of « Sur chaque écran », as meshes.
//!
//! Pure geometry, in millimetres, taken from the makers' published
//! dimensions: an iPhone 16 Pro, a Pixel 9, a 13-inch iPad Pro, a 14-inch
//! MacBook Pro, and a generic 14-inch PC laptop. No maker's mark is drawn —
//! the silhouette says which device it is, and a logo would say it on the
//! maker's behalf.
//!
//! Everything a device is made of comes from one primitive, [`Slab`]: a
//! rounded rectangle extruded into a thickness, its edge rounded too. A phone
//! is a slab, a key is a slab, a button is a slab — what changes is the
//! outline, the rounding and the finish.
//!
//! Kept apart from `device_gl.rs` so it is tested without a browser: sizes,
//! screen proportions, and the winding of every triangle, which the renderer
//! relies on to cull back faces.

#![cfg_attr(not(feature = "hydrate"), allow(dead_code))]

use std::f32::consts::{FRAC_PI_2, PI};

use crate::domain::device::Device;

/// Floats per vertex: position 3, normal 3, texture coordinate 2, finish 1.
pub const STRIDE: usize = 9;

/// What a surface is made of. The renderer gives each its colour, roughness
/// and metal; the codes are read by the fragment shader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// The band around the device, the laptop's shell: bare metal.
    Frame = 0,
    /// The back panel: frosted glass on a phone, metal on a tablet.
    Back = 1,
    /// The black glass over the front.
    Glass = 2,
    /// The display, textured with the capture.
    Screen = 3,
    /// A camera lens.
    Lens = 4,
    /// A keyboard key.
    Key = 5,
    /// A trackpad.
    Pad = 6,
    /// A speaker grille: the shader drills its holes.
    Grille = 7,
    /// Matte black plastic: a PC's bezel.
    Rubber = 8,
    /// The dark well the keys sit in.
    Well = 9,
    /// The soft shadow under a laptop.
    Shadow = 10,
}

/// A rigid placement: a rotation, then a translation.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    m: [[f32; 3]; 3],
    t: [f32; 3],
}

impl Place {
    pub const IDENTITY: Place = Place {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        t: [0.0; 3],
    };

    pub fn at(x: f32, y: f32, z: f32) -> Self {
        Place {
            t: [x, y, z],
            ..Self::IDENTITY
        }
    }

    /// A turn about the x axis: +y goes towards +z.
    pub fn turn_x(a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Place {
            m: [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
            t: [0.0; 3],
        }
    }

    /// `self` first, then `outer`.
    pub fn then(self, outer: Place) -> Place {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| outer.m[r][k] * self.m[k][c]).sum();
            }
        }
        let t = outer.vector(self.t);
        Place {
            m,
            t: [t[0] + outer.t[0], t[1] + outer.t[1], t[2] + outer.t[2]],
        }
    }

    pub fn point(&self, p: [f32; 3]) -> [f32; 3] {
        let v = self.vector(p);
        [v[0] + self.t[0], v[1] + self.t[1], v[2] + self.t[2]]
    }

    pub fn vector(&self, v: [f32; 3]) -> [f32; 3] {
        [
            self.m[0][0] * v[0] + self.m[0][1] * v[1] + self.m[0][2] * v[2],
            self.m[1][0] * v[0] + self.m[1][1] * v[1] + self.m[1][2] * v[2],
            self.m[2][0] * v[0] + self.m[2][1] * v[1] + self.m[2][2] * v[2],
        ]
    }
}

/// A rounded rectangle extruded along z, between `z0` (back) and `z1` (front).
///
/// The corners are a superellipse of exponent `n`: 2 is a circle, and a
/// little above it, about 2.7, is the « continuous corner » Apple draws,
/// where the curve leaves the straight edge without a kink. At 4 the corner
/// already reads square — the first iPhone here had it, and Gloire saw it at
/// once on the simulator, next to the real device's frame. `edge` rounds the rim front and back.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub hw: f32,
    pub hh: f32,
    pub r: f32,
    pub n: f32,
    pub z0: f32,
    pub z1: f32,
    pub edge: f32,
    /// Points per corner, ends included.
    pub seg: usize,
    /// Steps per quarter of the rounded rim.
    pub steps: usize,
    pub side: Finish,
    pub front: Option<Finish>,
    pub back: Option<Finish>,
}

type Vertex = ([f32; 3], [f32; 3], [f32; 2]);

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub data: Vec<f32>,
    place: Option<Place>,
}

impl Mesh {
    pub fn vertex_count(&self) -> i32 {
        (self.data.len() / STRIDE) as i32
    }

    fn place(&self) -> Place {
        self.place.unwrap_or(Place::IDENTITY)
    }

    /// Builds in a local frame: what `build` adds is placed by `place`, then by
    /// whatever placement was already current.
    fn placed(&mut self, place: Place, build: impl FnOnce(&mut Mesh)) {
        let saved = self.place;
        self.place = Some(place.then(self.place()));
        build(self);
        self.place = saved;
    }

    fn vertex(&mut self, (p, n, uv): Vertex, finish: Finish) {
        let place = self.place();
        let p = place.point(p);
        let n = normalize(place.vector(n));
        self.data
            .extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], uv[0], uv[1]]);
        self.data.push(finish as u8 as f32);
    }

    fn tri(&mut self, a: Vertex, b: Vertex, c: Vertex, finish: Finish) {
        self.vertex(a, finish);
        self.vertex(b, finish);
        self.vertex(c, finish);
    }

    pub fn slab(&mut self, s: &Slab) {
        let rim = outline(s.hw, s.hh, s.r, s.n, s.seg);
        let e = s.edge.min((s.z1 - s.z0) / 2.0).max(0.0);
        // The profile, back to front: (inset, z, radial normal, z normal).
        let mut rings: Vec<(f32, f32, f32, f32)> = Vec::new();
        if e > 0.0 {
            let steps = s.steps.max(1);
            for k in 0..=steps {
                let phi = -FRAC_PI_2 + FRAC_PI_2 * k as f32 / steps as f32;
                rings.push((
                    e * (1.0 - phi.cos()),
                    s.z0 + e + e * phi.sin(),
                    phi.cos(),
                    phi.sin(),
                ));
            }
            for k in 0..=steps {
                let phi = FRAC_PI_2 * k as f32 / steps as f32;
                rings.push((
                    e * (1.0 - phi.cos()),
                    s.z1 - e + e * phi.sin(),
                    phi.cos(),
                    phi.sin(),
                ));
            }
        } else {
            rings.push((0.0, s.z0, 1.0, 0.0));
            rings.push((0.0, s.z1, 1.0, 0.0));
        }

        let count = rim.len();
        let at = |i: usize, j: usize| -> Vertex {
            let (p, n) = rim[i % count];
            let (inset, z, nr, nz) = rings[j];
            (
                [p[0] - n[0] * inset, p[1] - n[1] * inset, z],
                [n[0] * nr, n[1] * nr, nz],
                [i as f32 / count as f32, j as f32 / (rings.len() - 1) as f32],
            )
        };
        for j in 0..rings.len() - 1 {
            for i in 0..count {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                self.tri(a, b, c, s.side);
                self.tri(a, c, d, s.side);
            }
        }

        let uv = |x: f32, y: f32| [(x + s.hw) / (2.0 * s.hw), (s.hh - y) / (2.0 * s.hh)];
        let cap = |j: usize, z: f32, nz: f32| -> Vec<Vertex> {
            let inset = rings[j].0;
            rim.iter()
                .map(|(p, n)| {
                    let (x, y) = (p[0] - n[0] * inset, p[1] - n[1] * inset);
                    ([x, y, z], [0.0, 0.0, nz], uv(x, y))
                })
                .collect()
        };
        if let Some(finish) = s.front {
            let ring = cap(rings.len() - 1, s.z1, 1.0);
            let centre = ([0.0, 0.0, s.z1], [0.0, 0.0, 1.0], [0.5, 0.5]);
            for i in 0..count {
                self.tri(centre, ring[i], ring[(i + 1) % count], finish);
            }
        }
        if let Some(finish) = s.back {
            let ring = cap(0, s.z0, -1.0);
            let centre = ([0.0, 0.0, s.z0], [0.0, 0.0, -1.0], [0.5, 0.5]);
            for i in 0..count {
                self.tri(centre, ring[(i + 1) % count], ring[i], finish);
            }
        }
    }

    /// A flat rounded rectangle facing +z: a screen, a trackpad, a lens.
    /// Its texture coordinates run left to right and top to bottom, the
    /// way an image is stored.
    pub fn plate(
        &mut self,
        centre: [f32; 2],
        [hw, hh]: [f32; 2],
        (r, n): (f32, f32),
        z: f32,
        finish: Finish,
    ) {
        let rim = outline(hw, hh, r, n, 10);
        let point = |x: f32, y: f32| -> Vertex {
            (
                [centre[0] + x, centre[1] + y, z],
                [0.0, 0.0, 1.0],
                [(x + hw) / (2.0 * hw), (hh - y) / (2.0 * hh)],
            )
        };
        let middle = point(0.0, 0.0);
        for i in 0..rim.len() {
            let (a, b) = (rim[i].0, rim[(i + 1) % rim.len()].0);
            self.tri(middle, point(a[0], a[1]), point(b[0], b[1]), finish);
        }
    }

    /// A small rounded block centred at `c`: a button, a hinge.
    pub fn bar(&mut self, c: [f32; 3], half: [f32; 3], r: f32, finish: Finish) {
        self.placed(Place::at(c[0], c[1], c[2]), |m| {
            m.slab(&Slab {
                hw: half[0],
                hh: half[1],
                r: r.min(half[0]).min(half[1]),
                n: 2.0,
                z0: -half[2],
                z1: half[2],
                edge: half[2].min(r) * 0.8,
                seg: 3,
                steps: 2,
                side: finish,
                front: Some(finish),
                back: Some(finish),
            })
        });
    }

    /// A round boss facing -z, set on a back: a lens and its ring.
    fn lens(&mut self, c: [f32; 2], radius: f32, z_face: f32, depth: f32) {
        self.placed(Place::at(c[0], c[1], 0.0), |m| {
            m.slab(&Slab {
                hw: radius,
                hh: radius,
                r: radius,
                n: 2.0,
                z0: z_face - depth,
                z1: z_face + 0.05,
                edge: depth.min(0.5),
                seg: 6,
                steps: 2,
                side: Finish::Frame,
                front: None,
                back: Some(Finish::Lens),
            })
        });
    }

    /// The soft shadow under a laptop, on the plane y.
    fn shadow(&mut self, hw: f32, z: [f32; 2], y: f32) {
        let v =
            |x: f32, zz: f32, u: f32, w: f32| -> Vertex { ([x, y, zz], [0.0, 1.0, 0.0], [u, w]) };
        let (a, b, c, d) = (
            v(-hw, z[0], 0.0, 0.0),
            v(-hw, z[1], 0.0, 1.0),
            v(hw, z[1], 1.0, 1.0),
            v(hw, z[0], 1.0, 0.0),
        );
        self.tri(a, b, c, Finish::Shadow);
        self.tri(a, c, d, Finish::Shadow);
    }

    /// A shell on the plane z = 0, rising to `height`: straight walls for its
    /// lower `wall` part, then a dome — a mouse. The footprint is the rounded
    /// rectangle of `slab`; `hump` draws the top towards -y, where a palm rests.
    fn dome(&mut self, [hw, hh, r, n]: [f32; 4], height: f32, wall: f32, hump: f32, finish: Finish) {
        let rim = outline(hw, hh, r, n, 8);
        let walls = height * wall;
        let rise = height - walls;
        // The profile, bottom to top: (scale, z, y shift, radial normal, z normal).
        let mut rings = vec![(1.0, 0.0, 0.0, 1.0, 0.0), (1.0, walls, 0.0, 1.0, 0.0)];
        let steps = 10;
        for k in 1..=steps {
            let phi = FRAC_PI_2 * k as f32 / steps as f32;
            let (sin, cos) = phi.sin_cos();
            // An ellipse's normal: its radius over each semi-axis.
            let (nr, nz) = (cos / hw, sin / rise);
            let l = (nr * nr + nz * nz).sqrt();
            rings.push((cos, walls + rise * sin, -hump * sin, nr / l, nz / l));
        }
        let count = rim.len();
        let at = |i: usize, j: usize| -> Vertex {
            let (p, nm) = rim[i % count];
            let (scale, z, shift, nr, nz) = rings[j];
            (
                [p[0] * scale, p[1] * scale + shift, z],
                [nm[0] * nr, nm[1] * nr, nz],
                [i as f32 / count as f32, j as f32 / (rings.len() - 1) as f32],
            )
        };
        for j in 0..rings.len() - 1 {
            for i in 0..count {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                self.tri(a, b, c, finish);
                self.tri(a, c, d, finish);
            }
        }
    }
}

/// The rim of a rounded rectangle, counter-clockwise seen from +z, with its
/// outward normals.
fn outline(hw: f32, hh: f32, r: f32, n: f32, seg: usize) -> Vec<([f32; 2], [f32; 2])> {
    let r = r.min(hw).min(hh).max(0.01);
    let seg = seg.max(1);
    let corners = [
        (hw - r, hh - r, 0.0),
        (-(hw - r), hh - r, FRAC_PI_2),
        (-(hw - r), -(hh - r), PI),
        (hw - r, -(hh - r), PI + FRAC_PI_2),
    ];
    let mut out = Vec::with_capacity(4 * (seg + 1));
    for (cx, cy, start) in corners {
        for k in 0..=seg {
            let (s, c) = (start + FRAC_PI_2 * k as f32 / seg as f32).sin_cos();
            let x = c.signum() * c.abs().powf(2.0 / n);
            let y = s.signum() * s.abs().powf(2.0 / n);
            let nx = x.signum() * x.abs().powf(n - 1.0);
            let ny = y.signum() * y.abs().powf(n - 1.0);
            let l = (nx * nx + ny * ny).sqrt().max(1e-6);
            out.push(([cx + r * x, cy + r * y], [nx / l, ny / l]));
        }
    }
    out
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / l, v[1] / l, v[2] / l]
}

/// The screen as the shader needs it: its size, and what is cut out of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    /// Width and height of the lit area, in millimetres.
    pub size: [f32; 2],
    /// `[kind, a, b, c]`: 0 nothing; 1 an island (width, height, from the
    /// top); 2 a punch hole (radius, centre from the top); 3 a notch (width,
    /// height, corner radius).
    pub cutout: [f32; 4],
}

/// Colours in sRGB, as a designer reads them; the renderer linearises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub frame: [f32; 3],
    /// Roughness, metal.
    pub frame_finish: [f32; 2],
    pub back: [f32; 3],
    pub back_finish: [f32; 2],
    pub key: [f32; 3],
}

/// A laptop's lid: its own mesh, built standing upright with its hinge at
/// the origin, then turned about the x axis by the renderer.
#[derive(Clone, Debug)]
pub struct Lid {
    pub mesh: Mesh,
    /// Where the hinge sits on the base.
    pub hinge: [f32; 3],
    /// The angle between base and lid once open, in degrees.
    pub open: f32,
}

/// The turn that opens a lid to `degrees` from the base: 90° is upright,
/// 0° is shut.
pub fn lid_turn(degrees: f32) -> Place {
    Place::turn_x((90.0 - degrees).to_radians())
}

#[derive(Clone, Debug)]
pub struct Model {
    pub device: Device,
    pub body: Mesh,
    pub lid: Option<Lid>,
    pub screen: Screen,
    pub palette: Palette,
    /// The centre the device turns about, and the radius the camera frames.
    pub frame: ([f32; 3], f32),
}

pub fn model(device: Device) -> Model {
    let mut model = match device {
        Device::IPhone => iphone(),
        Device::Pixel => pixel(),
        Device::IPad => ipad(),
        Device::MacBook => laptop(&MACBOOK),
        Device::Pc => laptop(&PC),
        Device::Browser => browser(),
    };
    model.device = device;
    model.frame = framing(&model);
    model
}

/// The box the device fills once open, as a centre and a radius.
fn framing(model: &Model) -> ([f32; 3], f32) {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    let mut take = |data: &[f32], place: Place| {
        for v in data.as_chunks::<STRIDE>().0 {
            if v[8] as u8 == Finish::Shadow as u8 {
                continue;
            }
            let p = place.point([v[0], v[1], v[2]]);
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    };
    take(&model.body.data, Place::IDENTITY);
    if let Some(lid) = &model.lid {
        let h = lid.hinge;
        take(
            &lid.mesh.data,
            lid_turn(lid.open).then(Place::at(h[0], h[1], h[2])),
        );
    }
    let centre = [
        (lo[0] + hi[0]) / 2.0,
        (lo[1] + hi[1]) / 2.0,
        (lo[2] + hi[2]) / 2.0,
    ];
    let half = [
        (hi[0] - lo[0]) / 2.0,
        (hi[1] - lo[1]) / 2.0,
        (hi[2] - lo[2]) / 2.0,
    ];
    (
        centre,
        (half[0] * half[0] + half[1] * half[1] + half[2] * half[2]).sqrt(),
    )
}

fn hex(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
    ]
}

/// The common shape of a phone or a tablet: the band, the black glass, the
/// back, and the screen just over the glass.
struct Slate {
    size: [f32; 3],
    r: f32,
    n: f32,
    edge: f32,
    screen: [f32; 2],
    screen_r: f32,
}

fn slate(s: &Slate) -> Mesh {
    let mut m = Mesh::default();
    let hz = s.size[2] / 2.0;
    m.slab(&Slab {
        hw: s.size[0] / 2.0,
        hh: s.size[1] / 2.0,
        r: s.r,
        n: s.n,
        z0: -hz,
        z1: hz,
        edge: s.edge,
        seg: 12,
        steps: 4,
        side: Finish::Frame,
        front: Some(Finish::Glass),
        back: Some(Finish::Back),
    });
    m.plate(
        [0.0, 0.0],
        [s.screen[0] / 2.0, s.screen[1] / 2.0],
        (s.screen_r, s.n),
        hz + 0.02,
        Finish::Screen,
    );
    m
}

/// A raised camera block on the back, its face `depth` proud of it.
/// The block is given as half its side, corner radius and exponent, then
/// the back it stands on and how far it stands out.
fn plateau(
    m: &mut Mesh,
    c: [f32; 2],
    (half, r, n): (f32, f32, f32),
    (back, depth): (f32, f32),
    finish: Finish,
) {
    m.placed(Place::at(c[0], c[1], back), |m| {
        m.slab(&Slab {
            hw: half,
            hh: half,
            r,
            n,
            z0: -depth,
            z1: 0.05,
            edge: depth * 0.55,
            seg: 10,
            steps: 3,
            side: finish,
            front: None,
            back: Some(finish),
        })
    });
}

/// iPhone 16 Pro: 71.5 × 149.6 × 8.25 mm, a 6.3-inch display of 1206 × 2622,
/// desert titanium.
fn iphone() -> Model {
    let (w, h, t) = (71.5, 149.6, 8.25);
    let hz = t / 2.0;
    let screen = [64.6, 140.5];
    let mut m = slate(&Slate {
        size: [w, h, t],
        r: 14.5,
        n: 2.7,
        edge: 1.0,
        screen,
        screen_r: 10.6,
    });
    // Left: the action button, then volume up and down.
    for (y, len) in [(44.0, 7.5), (28.5, 13.0), (13.0, 13.0)] {
        m.bar(
            [-w / 2.0 - 0.3, y, 0.0],
            [0.6, len / 2.0, 1.35],
            0.6,
            Finish::Frame,
        );
    }
    // Right: the side button, then the camera control under its sapphire.
    m.bar(
        [w / 2.0 + 0.3, 30.0, 0.0],
        [0.6, 9.5, 1.35],
        0.6,
        Finish::Frame,
    );
    m.bar(
        [w / 2.0 + 0.1, -20.0, 0.0],
        [0.45, 6.5, 1.45],
        0.45,
        Finish::Glass,
    );
    // The camera plateau, top-left seen from the back — so +x from the front.
    let (cx, cy) = (w / 2.0 - 3.4 - 19.0, h / 2.0 - 3.4 - 19.0);
    plateau(&mut m, [cx, cy], (19.0, 8.6, 4.0), (-hz, 1.3), Finish::Back);
    let face = -hz - 1.3;
    for (dx, dy) in [(8.4, 8.4), (8.4, -8.4), (-8.7, 0.0)] {
        m.lens([cx + dx, cy + dy], 6.7, face, 1.5);
    }
    Model {
        device: Device::IPhone,
        body: m,
        lid: None,
        screen: Screen {
            size: screen,
            // The Dynamic Island: 126 × 37.33 pt at 11 pt from the top, on a
            // 402 pt-wide display.
            cutout: [
                1.0,
                screen[0] * 126.0 / 402.0,
                screen[0] * 37.33 / 402.0,
                screen[0] * 11.0 / 402.0,
            ],
        },
        palette: Palette {
            frame: hex(0xBFA68E),
            frame_finish: [0.3, 1.0],
            back: hex(0xC7B19B),
            back_finish: [0.55, 0.0],
            key: [0.0; 3],
        },
        frame: ([0.0; 3], 1.0),
    }
}

/// Pixel 9: 72 × 152.8 × 8.5 mm, a 6.3-inch display of 1080 × 2424,
/// porcelain.
fn pixel() -> Model {
    let (w, h, t) = (72.0, 152.8, 8.5);
    let hz = t / 2.0;
    let screen = [64.4, 144.6];
    let mut m = slate(&Slate {
        size: [w, h, t],
        r: 12.5,
        n: 2.3,
        edge: 1.7,
        screen,
        screen_r: 9.0,
    });
    // Right: the power key above the volume rocker.
    m.bar(
        [w / 2.0 + 0.3, 30.0, 0.0],
        [0.6, 6.0, 1.4],
        0.6,
        Finish::Frame,
    );
    m.bar(
        [w / 2.0 + 0.3, 8.0, 0.0],
        [0.6, 12.0, 1.4],
        0.6,
        Finish::Frame,
    );
    // The camera visor across the back, and the black pill of lenses in it.
    m.placed(Place::at(0.0, 52.0, -hz), |m| {
        m.slab(&Slab {
            hw: 33.0,
            hh: 8.4,
            r: 8.4,
            n: 2.0,
            z0: -2.4,
            z1: 0.05,
            edge: 1.4,
            seg: 10,
            steps: 3,
            side: Finish::Frame,
            front: None,
            back: Some(Finish::Frame),
        })
    });
    m.placed(Place::at(9.0, 52.0, -hz - 2.4), |m| {
        m.slab(&Slab {
            hw: 18.5,
            hh: 5.8,
            r: 5.8,
            n: 2.0,
            z0: -0.25,
            z1: 0.05,
            edge: 0.2,
            seg: 8,
            steps: 1,
            side: Finish::Lens,
            front: None,
            back: Some(Finish::Lens),
        })
    });
    for dx in [2.0, 16.0] {
        m.lens([dx, 52.0], 4.6, -hz - 2.65, 0.4);
    }
    Model {
        device: Device::Pixel,
        body: m,
        lid: None,
        screen: Screen {
            size: screen,
            cutout: [2.0, 1.65, 4.4, 0.0],
        },
        palette: Palette {
            frame: hex(0xDDD6CA),
            frame_finish: [0.34, 1.0],
            back: hex(0xEBE5DA),
            back_finish: [0.6, 0.0],
            key: [0.0; 3],
        },
        frame: ([0.0; 3], 1.0),
    }
}

/// iPad Pro 13-inch: 215.5 × 281.6 × 5.1 mm, a display of 2064 × 2752,
/// silver.
fn ipad() -> Model {
    let (w, h, t) = (215.5, 281.6, 5.1);
    let hz = t / 2.0;
    let screen = [198.6, 264.8];
    let mut m = slate(&Slate {
        size: [w, h, t],
        r: 21.0,
        n: 2.7,
        edge: 0.6,
        screen,
        screen_r: 13.0,
    });
    // The front camera sits on the long edge: the right, in portrait.
    m.plate(
        [w / 2.0 - 4.2, 0.0],
        [1.1, 1.1],
        (1.1, 2.0),
        hz + 0.02,
        Finish::Lens,
    );
    m.bar(
        [76.0, h / 2.0 + 0.3, 0.0],
        [9.0, 0.6, 1.0],
        0.6,
        Finish::Frame,
    );
    m.bar(
        [w / 2.0 + 0.3, 108.0, 0.0],
        [0.6, 8.0, 1.0],
        0.6,
        Finish::Frame,
    );
    m.bar(
        [w / 2.0 + 0.3, 89.0, 0.0],
        [0.6, 8.0, 1.0],
        0.6,
        Finish::Frame,
    );
    let (cx, cy) = (w / 2.0 - 7.0 - 14.0, h / 2.0 - 7.0 - 14.0);
    plateau(&mut m, [cx, cy], (14.0, 6.5, 4.0), (-hz, 1.1), Finish::Back);
    m.lens([cx + 6.2, cy + 6.2], 5.2, -hz - 1.1, 1.2);
    m.lens([cx + 6.2, cy - 6.2], 5.2, -hz - 1.1, 1.2);
    Model {
        device: Device::IPad,
        body: m,
        lid: None,
        screen: Screen {
            size: screen,
            cutout: [0.0; 4],
        },
        palette: Palette {
            frame: hex(0xD5D6D8),
            frame_finish: [0.33, 1.0],
            back: hex(0xD2D3D5),
            back_finish: [0.42, 1.0],
            key: [0.0; 3],
        },
        frame: ([0.0; 3], 1.0),
    }
}

/// A browser window on the home page, standing, and a mouse on the ground
/// before it to the right: the app page's picture where no app can be
/// installed. The window's chrome — tab, address — is in the picture
/// (`scripts/device-screens.py`), so the glass is the whole front.
fn browser() -> Model {
    // The picture is 1600 × 1096: a 16:10 page under 96 px of chrome.
    let screen = [316.0, 316.0 * 1096.0 / 1600.0];
    let (hw, hh) = (screen[0] / 2.0 + 2.0, screen[1] / 2.0 + 2.0);
    // Floating a little over its own shadow.
    let lift = 14.0;
    let mut m = Mesh::default();
    m.shadow(hw * 0.86, [-26.0, 26.0], 0.0);
    m.placed(Place::at(0.0, lift + hh, 0.0), |m| {
        m.slab(&Slab {
            hw,
            hh,
            r: 7.0,
            n: 2.4,
            z0: -3.0,
            z1: 0.0,
            edge: 1.2,
            seg: 10,
            steps: 3,
            side: Finish::Frame,
            front: Some(Finish::Rubber),
            back: Some(Finish::Frame),
        });
        m.plate(
            [0.0, 0.0],
            [screen[0] / 2.0, screen[1] / 2.0],
            (5.5, 2.4),
            0.03,
            Finish::Screen,
        );
    });

    // The mouse: 62 × 112 × 36 mm, its buttons towards the window. Built
    // lying in xy, then turned so that local +z is up and +y points away.
    let (mx, mz) = (hw + 30.0, 78.0);
    m.placed(Place::at(mx, 0.0, mz), |m| {
        m.shadow(40.0, [-66.0, 66.0], 0.0);
    });
    let lay = Place::turn_x(-FRAC_PI_2).then(Place::at(mx, 0.05, mz));
    m.placed(lay, |m| {
        let (half_w, half_h, height) = (31.0, 56.0, 36.0);
        m.dome(
            [half_w, half_h, 26.0, 2.2],
            height,
            0.28,
            14.0,
            Finish::Back,
        );
        // The wheel, sunk halfway into the shell where its top is.
        let (sin, top) = (0.89_f32, height * (0.28 + 0.72 * 0.89));
        m.bar(
            [0.0, half_h * 0.46 - 14.0 * sin, top - 1.2],
            [2.0, 6.5, 3.2],
            2.0,
            Finish::Rubber,
        );
    });

    Model {
        device: Device::Browser,
        body: m,
        lid: None,
        screen: Screen {
            size: screen,
            cutout: [0.0; 4],
        },
        palette: Palette {
            frame: hex(0xD5D6D8),
            frame_finish: [0.36, 1.0],
            back: hex(0xE6E3DE),
            back_finish: [0.38, 0.0],
            key: [0.0; 3],
        },
        frame: ([0.0; 3], 1.0),
    }
}

/// What tells one laptop from another.
struct LaptopSpec {
    /// Width, depth, base thickness.
    size: [f32; 3],
    lid: [f32; 2],
    corner: f32,
    edge: f32,
    screen: [f32; 2],
    chin: f32,
    screen_r: f32,
    glass_bezel: bool,
    pad: [f32; 2],
    keyboard_width: f32,
    grilles: bool,
    hinge_bar: bool,
    hinge: [f32; 2],
    open: f32,
    cutout: [f32; 4],
    palette: Palette,
}

/// MacBook Pro 14-inch: 312.6 × 221.2 × 15.5 mm, a display of 3024 × 1964
/// with its notch, silver.
const MACBOOK: LaptopSpec = LaptopSpec {
    size: [312.6, 221.2, 10.4],
    lid: [214.0, 4.9],
    corner: 9.0,
    edge: 2.2,
    screen: [302.4, 196.4],
    chin: 12.0,
    screen_r: 5.0,
    glass_bezel: true,
    pad: [130.0, 80.0],
    keyboard_width: 276.0,
    grilles: true,
    hinge_bar: false,
    hinge: [0.85, 4.0],
    open: 108.0,
    // The notch: about a eighth of the width, as tall as the menu bar.
    cutout: [3.0, 37.0, 6.3, 2.0],
    palette: Palette {
        frame: [0.835, 0.839, 0.847],
        frame_finish: [0.36, 1.0],
        back: [0.82, 0.825, 0.835],
        back_finish: [0.4, 1.0],
        key: [0.012, 0.012, 0.014],
    },
};

/// A 14-inch PC laptop, 16:10, graphite: a thicker base, a matte bezel with
/// its webcam, a visible hinge.
const PC: LaptopSpec = LaptopSpec {
    size: [314.0, 224.0, 13.5],
    lid: [208.0, 5.8],
    corner: 6.0,
    edge: 1.6,
    screen: [296.0, 185.0],
    chin: 13.0,
    screen_r: 1.0,
    glass_bezel: false,
    pad: [116.0, 72.0],
    keyboard_width: 280.0,
    grilles: false,
    hinge_bar: true,
    hinge: [4.0, 5.0],
    open: 112.0,
    cutout: [0.0; 4],
    palette: Palette {
        frame: [0.38, 0.38, 0.40],
        frame_finish: [0.42, 1.0],
        back: [0.36, 0.36, 0.38],
        back_finish: [0.46, 1.0],
        key: [0.03, 0.03, 0.033],
    },
};

/// The rows of a laptop keyboard, back to front, as key widths in units of
/// one key. Each row adds up to 14.5. The first row is the function row, at
/// half height; the last ends with the arrows, up and down stacked.
const ROWS: [&[f32]; 6] = [
    &[
        1.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    ],
    &[
        1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.5,
    ],
    &[
        1.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    ],
    &[
        1.75, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.75,
    ],
    &[2.25, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.25],
    &[1.0, 1.0, 1.0, 1.25, 5.0, 1.25, 1.0, 1.0, 1.0, 1.0],
];

fn laptop(spec: &LaptopSpec) -> Model {
    let [w, d, t] = spec.size;
    let mut base = Mesh::default();
    base.shadow(w * 0.6, [-d * 0.12, d * 1.14], -0.4);
    // The base is built lying in xy, then stood on its back so that its front
    // cap faces up: local +y becomes the far side, the hinge at z = 0.
    let lay = |y: f32| Place::turn_x(-FRAC_PI_2).then(Place::at(0.0, y, d / 2.0));
    base.placed(lay(0.0), |m| {
        m.slab(&Slab {
            hw: w / 2.0,
            hh: d / 2.0,
            r: spec.corner,
            n: 2.0,
            z0: 0.0,
            z1: t,
            edge: spec.edge,
            seg: 10,
            steps: 3,
            side: Finish::Frame,
            front: Some(Finish::Frame),
            back: Some(Finish::Frame),
        })
    });

    // On the deck, in its own frame: x across, y towards the hinge, z up.
    let unit = spec.keyboard_width / 14.5;
    let rows_depth = unit * 5.55;
    let front_margin = 9.0;
    let pad_y = -d / 2.0 + front_margin + spec.pad[1] / 2.0;
    let keys_front = pad_y + spec.pad[1] / 2.0 + 10.0;
    let keys_y = keys_front + rows_depth / 2.0;
    base.placed(lay(t), |m| {
        m.plate(
            [0.0, pad_y],
            [spec.pad[0] / 2.0, spec.pad[1] / 2.0],
            (5.0, 2.0),
            0.03,
            Finish::Pad,
        );
        m.plate(
            [0.0, keys_y],
            [spec.keyboard_width / 2.0 + 2.5, rows_depth / 2.0 + 2.5],
            (3.0, 2.0),
            0.02,
            Finish::Well,
        );
        if spec.grilles {
            let x = (spec.keyboard_width / 2.0 + 2.5 + w / 2.0 - 4.0) / 2.0;
            let half = (w / 2.0 - 4.0 - spec.keyboard_width / 2.0 - 2.5) / 2.0 - 2.0;
            for side in [-1.0, 1.0] {
                m.plate(
                    [side * x, keys_y],
                    [half, rows_depth / 2.0],
                    (1.5, 2.0),
                    0.02,
                    Finish::Grille,
                );
            }
        }
        let gap = unit * 0.16;
        let mut top = keys_front + rows_depth;
        for (row, widths) in ROWS.iter().enumerate() {
            let height = if row == 0 { unit * 0.55 } else { unit };
            let y = top - height / 2.0;
            let mut x = -spec.keyboard_width / 2.0;
            for (k, &width) in widths.iter().enumerate() {
                let span = width * unit;
                let cx = x + span / 2.0;
                // The arrows: up and down share one cell, stacked.
                let stacked = row == 5 && k == 8;
                let halves: &[(f32, f32)] = if stacked {
                    &[
                        (y + height / 4.0, height / 2.0),
                        (y - height / 4.0, height / 2.0),
                    ]
                } else if row == 5 && (k == 7 || k == 9) {
                    &[(y - height / 4.0, height / 2.0)]
                } else {
                    &[(y, height)]
                };
                for &(ky, kh) in halves {
                    m.placed(Place::at(cx, ky, 0.0), |m| {
                        m.slab(&Slab {
                            hw: (span - gap) / 2.0,
                            hh: (kh - gap) / 2.0,
                            r: 1.4,
                            n: 2.0,
                            z0: 0.0,
                            z1: 0.8,
                            edge: 0.35,
                            seg: 2,
                            steps: 1,
                            side: Finish::Key,
                            front: Some(Finish::Key),
                            back: None,
                        })
                    });
                }
                x += span;
            }
            top -= height;
        }
    });

    let hinge = [0.0, t + spec.hinge[0], spec.hinge[1]];
    if spec.hinge_bar {
        base.bar(
            [0.0, t + 3.0, spec.hinge[1]],
            [w * 0.36, 3.0, 3.6],
            3.0,
            Finish::Frame,
        );
    }

    // The lid, upright, its hinge at the origin and its screen facing +z.
    let [lid_h, lid_t] = spec.lid;
    let mut lid = Mesh::default();
    lid.placed(Place::at(0.0, lid_h / 2.0, 0.0), |m| {
        m.slab(&Slab {
            hw: w / 2.0,
            hh: lid_h / 2.0,
            r: spec.corner,
            n: 2.0,
            z0: -lid_t,
            z1: 0.0,
            edge: (lid_t * 0.4).min(1.8),
            seg: 10,
            steps: 3,
            side: Finish::Frame,
            front: Some(if spec.glass_bezel {
                Finish::Glass
            } else {
                Finish::Rubber
            }),
            back: Some(Finish::Back),
        })
    });
    let screen_y = spec.chin + spec.screen[1] / 2.0;
    lid.plate(
        [0.0, screen_y],
        [spec.screen[0] / 2.0, spec.screen[1] / 2.0],
        (spec.screen_r, 2.0),
        0.03,
        Finish::Screen,
    );
    if !spec.glass_bezel {
        let above = spec.chin + spec.screen[1];
        lid.plate(
            [0.0, (above + lid_h) / 2.0],
            [1.2, 1.2],
            (1.2, 2.0),
            0.03,
            Finish::Lens,
        );
    }

    Model {
        device: Device::Pc,
        body: base,
        lid: Some(Lid {
            mesh: lid,
            hinge,
            open: spec.open,
        }),
        screen: Screen {
            size: spec.screen,
            cutout: spec.cutout,
        },
        palette: spec.palette,
        frame: ([0.0; 3], 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Device; 6] = [
        Device::IPhone,
        Device::Pixel,
        Device::IPad,
        Device::MacBook,
        Device::Pc,
        Device::Browser,
    ];

    fn meshes(m: &Model) -> Vec<&Mesh> {
        let mut out = vec![&m.body];
        if let Some(lid) = &m.lid {
            out.push(&lid.mesh);
        }
        out
    }

    fn bounds(data: &[f32]) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for v in data.chunks_exact(STRIDE) {
            if v[8] as u8 == Finish::Shadow as u8 {
                continue;
            }
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        (lo, hi)
    }

    #[test]
    fn every_device_is_whole_triangles_of_finite_numbers() {
        for device in ALL {
            let m = model(device);
            assert_eq!(m.device, device);
            for mesh in meshes(&m) {
                assert!(mesh.vertex_count() > 0);
                assert_eq!(mesh.data.len() % (STRIDE * 3), 0, "{device:?}");
                assert!(mesh.data.iter().all(|x| x.is_finite()), "{device:?}");
            }
            assert!(m.frame.1 > 0.0 && m.frame.1.is_finite());
        }
    }

    /// The renderer culls back faces: every triangle must turn its front, the
    /// side its normals point to, outwards. A wrong winding makes a face
    /// vanish exactly when it faces the camera.
    #[test]
    fn every_face_turns_outwards() {
        for device in ALL {
            let m = model(device);
            for mesh in meshes(&m) {
                for tri in mesh.data.chunks_exact(STRIDE * 3) {
                    let p = |i: usize| [tri[i * STRIDE], tri[i * STRIDE + 1], tri[i * STRIDE + 2]];
                    let (a, b, c) = (p(0), p(1), p(2));
                    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                    let cross = [
                        u[1] * v[2] - u[2] * v[1],
                        u[2] * v[0] - u[0] * v[2],
                        u[0] * v[1] - u[1] * v[0],
                    ];
                    let area =
                        (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
                    if area < 1e-4 {
                        continue;
                    }
                    let n: [f32; 3] =
                        std::array::from_fn(|k| (0..3).map(|i| tri[i * STRIDE + 3 + k]).sum());
                    let dot = cross[0] * n[0] + cross[1] * n[1] + cross[2] * n[2];
                    assert!(
                        dot > -1e-3 * area,
                        "{device:?}: a face turned inwards at {a:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn each_device_has_its_real_size() {
        for (device, w, h) in [
            (Device::IPhone, 71.5, 149.6),
            (Device::Pixel, 72.0, 152.8),
            (Device::IPad, 215.5, 281.6),
        ] {
            let (lo, hi) = bounds(&model(device).body.data);
            // Buttons stand proud of the band by a little over half a millimetre.
            assert!(
                (hi[0] - lo[0] - w).abs() < 2.0,
                "{device:?} width {}",
                hi[0] - lo[0]
            );
            assert!(
                (hi[1] - lo[1] - h).abs() < 1.5,
                "{device:?} height {}",
                hi[1] - lo[1]
            );
        }
        let (lo, hi) = bounds(&model(Device::MacBook).body.data);
        assert!((hi[0] - lo[0] - 312.6).abs() < 0.5);
        assert!((hi[2] - lo[2] - 221.2).abs() < 0.5);
    }

    /// The screens carry the captures: their proportions must be the
    /// pictures', or the app is stretched.
    #[test]
    fn each_screen_has_the_proportions_of_its_picture() {
        for (device, picture) in [
            (Device::IPhone, 880.0 / 1912.0),
            (Device::Pixel, 720.0 / 1616.0),
            (Device::IPad, 1032.0 / 1376.0),
            (Device::MacBook, 1600.0 / 1039.0),
            (Device::Pc, 1600.0 / 1000.0),
            (Device::Browser, 1600.0 / 1096.0),
        ] {
            let s = model(device).screen.size;
            let ratio = s[0] / s[1];
            assert!(
                (ratio / picture - 1.0).abs() < 0.012,
                "{device:?}: screen {ratio}, picture {picture}"
            );
        }
    }

    #[test]
    fn a_shut_lid_rests_above_the_keys() {
        for device in [Device::MacBook, Device::Pc] {
            let m = model(device);
            let lid = m.lid.as_ref().map(|l| (l.hinge, l.mesh.data.clone()));
            let Some((hinge, data)) = lid else {
                panic!("{device:?} has no lid");
            };
            let shut = lid_turn(0.0).then(Place::at(hinge[0], hinge[1], hinge[2]));
            let lowest = data
                .chunks_exact(STRIDE)
                .map(|v| shut.point([v[0], v[1], v[2]])[1])
                .fold(f32::MAX, f32::min);
            let keys_top = m
                .body
                .data
                .chunks_exact(STRIDE)
                .filter(|v| v[8] as u8 == Finish::Key as u8)
                .map(|v| v[1])
                .fold(f32::MIN, f32::max);
            assert!(
                lowest >= keys_top - 0.05,
                "{device:?}: lid {lowest} under keys {keys_top}"
            );
        }
    }

    #[test]
    fn every_keyboard_row_fills_the_same_width() {
        for row in ROWS {
            let sum: f32 = row.iter().sum();
            // The last row's arrows: left, the stacked pair, right — three cells.
            assert!((sum - 14.5).abs() < 1e-4, "{row:?} sums to {sum}");
        }
    }
}
