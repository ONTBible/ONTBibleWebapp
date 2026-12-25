//! The door of the threshold, as geometry: what the WebGL scene draws.
//!
//! World units, chosen so the numbers read as a building: the doorway is
//! **2 wide and 3 high**, its sill at `y = 0`, the face of the wall at `z = 0`,
//! and the camera stands on `+z`. The leaves swing **inward** (towards `-z`),
//! like the door of a nave: one enters, the door gives way.
//!
//! Pure on purpose — no browser, no GL — so its invariants are tested without
//! a canvas; `door_gl` only uploads what this module builds.

/// Half the width of the doorway, between the inner faces of the jambs.
pub const HALF_WIDTH: f32 = 1.0;
/// Height of the leaves, up to the underside of the lintel.
pub const HEIGHT: f32 = 3.0;
/// Depth of the reveal: how far the opening runs into the wall.
pub const REVEAL: f32 = 0.6;
/// The plane the leaves stand in, inside the reveal.
pub const LEAF_PLANE: f32 = -0.45;
/// Thickness of a leaf — what makes it a door and not a picture of one.
pub const LEAF_THICKNESS: f32 = 0.12;
/// Top of the lintel, and centre of the arch above it.
pub const ARCH_SPRING: f32 = 3.4;
/// Radius of the tympanum; the archivolt runs from here to `ARCHIVOLT`.
pub const TYMPANUM: f32 = 1.15;
pub const ARCHIVOLT: f32 = 1.45;
/// Half the width of the stone frame around the opening.
pub const FRAME: f32 = 1.45;
/// Where the leaves open to, in degrees: past square, against the reveal.
pub const OPEN_ANGLE: f32 = 98.0;
/// The façade: its half width, the top of its wall, the string course, and
/// the top of the parapet above the cornice.
pub const FACADE_HALF: f32 = 6.0;
pub const FACADE_TOP: f32 = 8.0;
pub const COURSE: f32 = 5.6;
pub const PARAPET: f32 = 9.2;
/// How bright the temple stays once one is inside and reading: the hall is
/// the page's backdrop from then on, not its subject.
pub const REST: f32 = 0.5;

/// The plain, three steps below the forecourt.
pub const GROUND: f32 = -0.54;
/// The forecourt: a platform of flagstones, its front edge, its half width.
pub const COURT_FRONT: f32 = 6.0;
pub const COURT_HALF: f32 = 9.0;
/// The two pillars before the porch — Yakhin and Boaz, 1 Kings 7:21 — on
/// either side of the way, freestanding.
pub const PILLAR_X: f32 = 3.4;
pub const PILLAR_Z: f32 = 1.5;
pub const PILLAR_RADIUS: f32 = 0.36;
pub const PILLAR_TOP: f32 = 6.3;
/// The braziers by the way: where their fire burns. The renderer lights the
/// court from these two points.
/// The altar of bronze before the porch — the *mizbeach ha-nechoshet*, on
/// the axis, where the court has it — and the fire that does not go out on
/// it, the *esh tamid* (Leviticus 6:6). The proportions are the Mishkan's,
/// five cubits square and three high (Exodus 27:1); Shlomo's, twenty by ten,
/// would wall off the door.
pub const ALTAR_Z: f32 = 4.0;
pub const ALTAR_HALF: f32 = 1.15;
pub const ALTAR_TOP: f32 = 1.4;
/// The tongues of the fire on the grating: centre `x`, centre `z`, half
/// width, and height in half widths. Uneven on purpose — a fire laid in a
/// row reads as a row of candles.
pub const FLAMES: [[f32; 4]; 7] = [
    [0.0, ALTAR_Z, 0.32, 4.2],
    [-0.6, ALTAR_Z + 0.05, 0.28, 3.4],
    [0.62, ALTAR_Z - 0.06, 0.27, 3.6],
    [-0.3, ALTAR_Z + 0.45, 0.2, 2.8],
    [0.32, ALTAR_Z + 0.42, 0.2, 3.1],
    [-0.36, ALTAR_Z - 0.46, 0.19, 2.6],
    [0.28, ALTAR_Z - 0.5, 0.18, 2.9],
];
/// Where the walk slows to cross the fire, in travel; how wide the slow
/// stretch is; how much slower at its heart. The eye goes through the
/// flames, not over them (Gloire, 24 December 2026), and takes its time.
const LINGER: [f32; 3] = [0.41, 0.2, 0.7];
/// The sea of cast bronze on its twelve oxen, at the right side of the house,
/// to the south-east (1 Kings 7:23–25, 39) — on the viewer's left.
pub const SEA: [f32; 2] = [-5.0, 3.6];
/// Where the hill before the house stands, and the plain ends.
const OLIVES: f32 = 58.0;

/// Floats per vertex: position (3), normal (3), material (1).
pub const STRIDE: usize = 7;

/// What a surface is made of. The fragment shader reads the number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    /// Coursed stone: the wall.
    Wall = 0,
    /// Dressed stone: jambs, lintel, archivolt, sill.
    Dressed = 1,
    /// The leaves.
    Wood = 2,
    /// Straps and studs, in the gold of the mark.
    Metal = 3,
    /// Flagstones, in front of the door and in the hall.
    Floor = 4,
    /// The beaten earth of the plain below the forecourt.
    Earth = 5,
    /// The far mountains, a silhouette on the sky.
    Far = 7,
    /// Cast bronze, dark and patinated: the altar, the sea, the stands, the
    /// bands of the pillars. Not the gold of the door's straps.
    Bronze = 8,
    /// Beaten gold over carved cedar: the walls, floor and furniture of the
    /// Heikhal (1 Kings 6:22, 6:29–30) — keruvim, palms and open flowers.
    Gold = 9,
    /// Cedar beams and boards: the Heikhal's ceiling, the scribe's table.
    Cedar = 10,
    /// The parokhet before the Devir: blue, purple, scarlet and fine linen,
    /// keruvim woven into it (2 Chronicles 3:14).
    Veil = 11,
    /// A scroll's parchment.
    Linen = 12,
    /// Fired clay: jars, a lamp, an inkwell.
    Clay = 13,
    /// Lime plaster: the walls of a chamber of the court.
    Plaster = 14,
}

/// Interleaved triangles, ready for `ARRAY_BUFFER`.
#[derive(Default)]
pub struct Mesh {
    pub data: Vec<f32>,
}

impl Mesh {
    pub fn vertex_count(&self) -> i32 {
        (self.data.len() / STRIDE) as i32
    }

    pub(super) fn vertex(&mut self, p: [f32; 3], n: [f32; 3], m: Material) {
        self.data
            .extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], m as i32 as f32]);
    }

    pub(super) fn triangle(
        &mut self,
        a: [f32; 3],
        b: [f32; 3],
        c: [f32; 3],
        n: [f32; 3],
        m: Material,
    ) {
        self.vertex(a, n, m);
        self.vertex(b, n, m);
        self.vertex(c, n, m);
    }

    /// A quad whose corners each carry their own normal, so a round thing
    /// shades round instead of showing its facets.
    pub(super) fn smooth_quad(&mut self, p: [[f32; 3]; 4], n: [[f32; 3]; 4], m: Material) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.vertex(p[i], n[i], m);
        }
    }

    /// A body turned on a lathe about the upright through `[x, z]`: the
    /// profile is a list of `(height, radius)` from the foot up, and each
    /// ring's normal follows the slope of the profile there. A jar, a basin.
    pub fn lathe(&mut self, [x, z]: [f32; 2], profile: &[(f32, f32)], m: Material) {
        let around = |i: usize| {
            let a = std::f32::consts::TAU * i as f32 / ROUND as f32;
            (a.cos(), a.sin())
        };
        // The slope at each ring: along the profile, from its neighbours.
        let slope = |k: usize| {
            let (a, b) = (
                profile[k.saturating_sub(1)],
                profile[(k + 1).min(profile.len() - 1)],
            );
            let (dy, dr) = (b.0 - a.0, b.1 - a.1);
            let length = (dy * dy + dr * dr).sqrt().max(1e-6);
            // Outward and up: perpendicular to the profile's direction.
            (dy / length, -dr / length)
        };
        for k in 0..profile.len() - 1 {
            let ((y0, r0), (y1, r1)) = (profile[k], profile[k + 1]);
            let ((h0, v0), (h1, v1)) = (slope(k), slope(k + 1));
            for i in 0..ROUND {
                let ((c0, s0), (c1, s1)) = (around(i), around(i + 1));
                self.smooth_quad(
                    [
                        [x + r0 * c1, y0, z + r0 * s1],
                        [x + r0 * c0, y0, z + r0 * s0],
                        [x + r1 * c0, y1, z + r1 * s0],
                        [x + r1 * c1, y1, z + r1 * s1],
                    ],
                    [
                        [h0 * c1, v0, h0 * s1],
                        [h0 * c0, v0, h0 * s0],
                        [h1 * c0, v1, h1 * s0],
                        [h1 * c1, v1, h1 * s1],
                    ],
                    m,
                );
            }
        }
    }

    /// A flat quad, corners in order around its edge.
    pub(super) fn quad(
        &mut self,
        a: [f32; 3],
        b: [f32; 3],
        c: [f32; 3],
        d: [f32; 3],
        n: [f32; 3],
        m: Material,
    ) {
        self.triangle(a, b, c, n, m);
        self.triangle(a, c, d, n, m);
    }

    /// An axis-aligned box: six faces, each with its own normal so the edges
    /// stay sharp — a bevel would need a seventh, and stone does not round.
    /// An upright cylinder: its side and its top.
    pub fn cylinder(&mut self, [x, z]: [f32; 2], radius: f32, y0: f32, y1: f32, m: Material) {
        let at = |i: usize| {
            let a = std::f32::consts::TAU * i as f32 / ROUND as f32;
            (a.cos(), a.sin())
        };
        for i in 0..ROUND {
            let ((c0, s0), (c1, s1)) = (at(i), at(i + 1));
            self.smooth_quad(
                [
                    [x + radius * c1, y0, z + radius * s1],
                    [x + radius * c0, y0, z + radius * s0],
                    [x + radius * c0, y1, z + radius * s0],
                    [x + radius * c1, y1, z + radius * s1],
                ],
                [[c1, 0.0, s1], [c0, 0.0, s0], [c0, 0.0, s0], [c1, 0.0, s1]],
                m,
            );
            self.triangle(
                [x, y1, z],
                [x + radius * c1, y1, z + radius * s1],
                [x + radius * c0, y1, z + radius * s0],
                [0.0, 1.0, 0.0],
                m,
            );
        }
    }

    /// Where a fire burns: two crossed upright panes, one facing along `z`,
    /// one along `x`. They hold no shape of their own — the shader draws the
    /// flame on them. Each carries its flame's number in place of a material,
    /// so the shader knows which of [`FLAMES`] it is drawing.
    fn flame(&mut self, index: usize, [x, z, half, tall]: [f32; 4]) {
        let tag = (FLAME_TAG + index) as f32;
        let (y0, y1) = (ALTAR_TOP - 0.05, ALTAR_TOP + half * tall);
        let mut pane = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], n: [f32; 3]| {
            for p in [a, b, c, a, c, d] {
                self.data
                    .extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], tag]);
            }
        };
        pane(
            [x - half, y0, z],
            [x + half, y0, z],
            [x + half, y1, z],
            [x - half, y1, z],
            [0.0, 0.0, 1.0],
        );
        pane(
            [x, y0, z + half],
            [x, y0, z - half],
            [x, y1, z - half],
            [x, y1, z + half],
            [1.0, 0.0, 0.0],
        );
    }

    /// A tapered round limb from `a` to `b`, radius `ra` at one end and `rb`
    /// at the other, closed at both: the stuff the oxen are made of.
    pub fn tube(&mut self, a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, m: Material) {
        let axis = normalize(sub(b, a));
        let helper = if axis[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = normalize(cross(axis, helper));
        let v = cross(axis, u);
        let ring = |c: [f32; 3], r: f32, k: usize| {
            let t = std::f32::consts::TAU * k as f32 / LIMB as f32;
            let (cs, sn) = (t.cos(), t.sin());
            let n = [
                u[0] * cs + v[0] * sn,
                u[1] * cs + v[1] * sn,
                u[2] * cs + v[2] * sn,
            ];
            ([c[0] + n[0] * r, c[1] + n[1] * r, c[2] + n[2] * r], n)
        };
        for k in 0..LIMB {
            let (pa0, n0) = ring(a, ra, k);
            let (pa1, n1) = ring(a, ra, k + 1);
            let (pb0, _) = ring(b, rb, k);
            let (pb1, _) = ring(b, rb, k + 1);
            self.smooth_quad([pa0, pa1, pb1, pb0], [n0, n1, n1, n0], m);
            self.triangle(a, pa1, pa0, [-axis[0], -axis[1], -axis[2]], m);
            self.triangle(b, pb0, pb1, axis, m);
        }
    }

    pub fn cuboid(&mut self, min: [f32; 3], max: [f32; 3], m: Material) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        self.quad(
            [x0, y0, z1],
            [x1, y0, z1],
            [x1, y1, z1],
            [x0, y1, z1],
            [0.0, 0.0, 1.0],
            m,
        );
        self.quad(
            [x1, y0, z0],
            [x0, y0, z0],
            [x0, y1, z0],
            [x1, y1, z0],
            [0.0, 0.0, -1.0],
            m,
        );
        self.quad(
            [x1, y0, z1],
            [x1, y0, z0],
            [x1, y1, z0],
            [x1, y1, z1],
            [1.0, 0.0, 0.0],
            m,
        );
        self.quad(
            [x0, y0, z0],
            [x0, y0, z1],
            [x0, y1, z1],
            [x0, y1, z0],
            [-1.0, 0.0, 0.0],
            m,
        );
        self.quad(
            [x0, y1, z1],
            [x1, y1, z1],
            [x1, y1, z0],
            [x0, y1, z0],
            [0.0, 1.0, 0.0],
            m,
        );
        self.quad(
            [x0, y0, z0],
            [x1, y0, z0],
            [x1, y0, z1],
            [x0, y0, z1],
            [0.0, -1.0, 0.0],
            m,
        );
    }
}

const ARC_SEGMENTS: usize = 48;
/// Facets of a round thing: enough that a pillar reads round under the fire.
const ROUND: usize = 24;
/// Facets of a limb: fewer, it is small.
const LIMB: usize = 10;
/// Fire panes carry `FLAME_TAG + n` where a surface carries its material.
pub const FLAME_TAG: usize = 16;

fn arc(radius: f32, i: usize, z: f32) -> [f32; 3] {
    let a = std::f32::consts::PI * i as f32 / ARC_SEGMENTS as f32;
    [radius * a.cos(), ARCH_SPRING + radius * a.sin(), z]
}

/// Everything that does not move: wall, frame, arch, sill, floor.
pub fn building() -> Mesh {
    let mut mesh = Mesh::default();
    let far = FACADE_HALF;
    let top = FACADE_TOP;
    let front = [0.0, 0.0, 1.0];

    // The wall, around a hole that is the frame plus the half-disc of the
    // archivolt. The two corners above the arch are filled by fans, so the
    // wall meets the archivolt's outer edge exactly — no seam to hide.
    let crown = ARCH_SPRING + ARCHIVOLT;
    mesh.quad(
        [-far, 0.0, 0.0],
        [-FRAME, 0.0, 0.0],
        [-FRAME, top, 0.0],
        [-far, top, 0.0],
        front,
        Material::Wall,
    );
    mesh.quad(
        [FRAME, 0.0, 0.0],
        [far, 0.0, 0.0],
        [far, top, 0.0],
        [FRAME, top, 0.0],
        front,
        Material::Wall,
    );
    mesh.quad(
        [-FRAME, crown, 0.0],
        [FRAME, crown, 0.0],
        [FRAME, top, 0.0],
        [-FRAME, top, 0.0],
        front,
        Material::Wall,
    );
    for i in 0..ARC_SEGMENTS {
        let corner = if i < ARC_SEGMENTS / 2 {
            [FRAME, crown, 0.0]
        } else {
            [-FRAME, crown, 0.0]
        };
        mesh.triangle(
            arc(ARCHIVOLT, i, 0.0),
            arc(ARCHIVOLT, i + 1, 0.0),
            corner,
            front,
            Material::Wall,
        );
    }

    // The jambs: a pilaster each side, standing proud of the wall, and the
    // inner face that runs back through the wall — the reveal.
    let proud = 0.1;
    mesh.cuboid(
        [HALF_WIDTH, 0.0, -REVEAL],
        [FRAME, HEIGHT, proud],
        Material::Dressed,
    );
    mesh.cuboid(
        [-FRAME, 0.0, -REVEAL],
        [-HALF_WIDTH, HEIGHT, proud],
        Material::Dressed,
    );

    // The lintel overhangs the frame: a lintel flush with the wall reads as a
    // line, one that comes forward reads as a stone.
    mesh.cuboid(
        [-FRAME - 0.15, HEIGHT, -REVEAL],
        [FRAME + 0.15, ARCH_SPRING, 0.16],
        Material::Dressed,
    );

    // The archivolt: a half-ring standing proud, its outer side, and an inner
    // side running back to the recessed tympanum.
    let recess = -0.25;
    for i in 0..ARC_SEGMENTS {
        let (a, b) = (arc(TYMPANUM, i, proud), arc(TYMPANUM, i + 1, proud));
        let (c, d) = (arc(ARCHIVOLT, i + 1, proud), arc(ARCHIVOLT, i, proud));
        mesh.quad(a, b, c, d, front, Material::Dressed);

        let mid = std::f32::consts::PI * (i as f32 + 0.5) / ARC_SEGMENTS as f32;
        let outward = [mid.cos(), mid.sin(), 0.0];
        let inward = [-mid.cos(), -mid.sin(), 0.0];
        mesh.quad(
            arc(ARCHIVOLT, i, 0.0),
            arc(ARCHIVOLT, i + 1, 0.0),
            c,
            d,
            outward,
            Material::Dressed,
        );
        mesh.quad(
            arc(TYMPANUM, i, recess),
            arc(TYMPANUM, i + 1, recess),
            b,
            a,
            inward,
            Material::Dressed,
        );

        // The tympanum itself, a fan from the spring of the arch.
        mesh.triangle(
            [0.0, ARCH_SPRING, recess],
            arc(TYMPANUM, i, recess),
            arc(TYMPANUM, i + 1, recess),
            front,
            Material::Wall,
        );
    }

    // The sill, one step up, running into the reveal.
    mesh.cuboid(
        [-FRAME, 0.0, -REVEAL],
        [FRAME, 0.07, 0.28],
        Material::Dressed,
    );

    add_court(&mut mesh);

    // The building has an end, and a top: it is there from the first screen,
    // behind the title, so it never comes out of nowhere (Gloire, 24 December
    // 2026). Sober on purpose — mass and shadow, no ornament: a busy temple
    // would tip the page into an antique shop.
    //
    // Its flanks, running back, give it a volume once the eye moves.
    for side in [-1.0_f32, 1.0] {
        let x = side * FACADE_HALF;
        mesh.quad(
            [x, 0.0, 0.0],
            [x, 0.0, -HALL_DEPTH - 1.0],
            [x, top, -HALL_DEPTH - 1.0],
            [x, top, 0.0],
            [side, 0.0, 0.0],
            Material::Wall,
        );
        // A corner pilaster, standing proud, the height of the wall.
        let (inner, outer) = (x - side * 0.7, x + side * 0.05);
        mesh.cuboid(
            [inner.min(outer), 0.0, -0.05],
            [inner.max(outer), top, 0.22],
            Material::Dressed,
        );
    }
    // A string course at two thirds: a band of dressed stone that gives the
    // wall its scale.
    mesh.cuboid(
        [-FACADE_HALF, COURSE, -0.05],
        [FACADE_HALF, COURSE + 0.22, 0.12],
        Material::Dressed,
    );
    // The cornice, overhanging, then a parapet and its coping: the top of the
    // temple, against the night.
    mesh.cuboid(
        [-FACADE_HALF - 0.4, top, -0.3],
        [FACADE_HALF + 0.4, top + 0.42, 0.42],
        Material::Dressed,
    );
    mesh.cuboid(
        [-FACADE_HALF - 0.15, top + 0.42, -0.15],
        [FACADE_HALF + 0.15, PARAPET, 0.14],
        Material::Wall,
    );
    mesh.cuboid(
        [-FACADE_HALF - 0.25, PARAPET, -0.22],
        [FACADE_HALF + 0.25, PARAPET + 0.16, 0.22],
        Material::Dressed,
    );

    mesh
}

/// What surrounds the temple (Gloire, 24 December 2026: the ground before
/// it was poor, and it wanted more around it).
///
/// A platform of flagstones the temple stands on, a way of dressed stone to
/// the sill, three steps down to a plain of earth; the two pillars of the
/// porch, two braziers by the way, and far behind, mountains on the sky —
/// the mountain of the mark. Mass and fire, still no ornament.
fn add_court(mesh: &mut Mesh) {
    let up = [0.0, 1.0, 0.0];
    let back = -HALL_DEPTH - 2.0;
    // The platform's top: in front of the façade, and on either side of the
    // building — never under the hall, whose own floor is there.
    mesh.quad(
        [-COURT_HALF, 0.0, -REVEAL],
        [COURT_HALF, 0.0, -REVEAL],
        [COURT_HALF, 0.0, COURT_FRONT],
        [-COURT_HALF, 0.0, COURT_FRONT],
        up,
        Material::Floor,
    );
    for side in [-1.0_f32, 1.0] {
        let (a, b) = (side * FACADE_HALF, side * COURT_HALF);
        mesh.quad(
            [a.min(b), 0.0, back],
            [a.max(b), 0.0, back],
            [a.max(b), 0.0, -REVEAL],
            [a.min(b), 0.0, -REVEAL],
            up,
            Material::Floor,
        );
        // Its side, down to the plain.
        let x = side * COURT_HALF;
        mesh.quad(
            [x, GROUND, COURT_FRONT],
            [x, GROUND, back],
            [x, 0.0, back],
            [x, 0.0, COURT_FRONT],
            [side, 0.0, 0.0],
            Material::Dressed,
        );
    }
    // The way: slabs of dressed stone, a finger proud of the flagstones,
    // from the sill to the steps.
    mesh.cuboid(
        [-1.3, 0.0, 0.28],
        [1.3, 0.035, COURT_FRONT],
        Material::Dressed,
    );
    // Three steps down, the width of the platform.
    let rise = -GROUND / 3.0;
    for k in 0..3 {
        let top = -rise * k as f32;
        let z = COURT_FRONT + 0.5 * k as f32;
        mesh.cuboid(
            [-COURT_HALF, top - rise, z],
            [COURT_HALF, top, z + 0.5],
            Material::Dressed,
        );
    }
    // The plain, out to where the night takes it; the great court is paved
    // over it (`parvis_scene.rs`).
    mesh.quad(
        [-90.0, GROUND - 0.06, -40.0],
        [90.0, GROUND - 0.06, -40.0],
        [90.0, GROUND - 0.06, OLIVES],
        [-90.0, GROUND - 0.06, OLIVES],
        up,
        Material::Earth,
    );

    for side in [-1.0_f32, 1.0] {
        // A pillar: a square base, a round shaft, a capital that swells, and
        // a band of bronze where shaft meets capital.
        let (x, z) = (side * PILLAR_X, PILLAR_Z);
        let r = PILLAR_RADIUS;
        mesh.cuboid(
            [x - 0.55, 0.0, z - 0.55],
            [x + 0.55, 0.5, z + 0.55],
            Material::Dressed,
        );
        mesh.cylinder([x, z], r * 1.25, 0.5, 0.7, Material::Dressed);
        mesh.cylinder([x, z], r, 0.7, PILLAR_TOP - 1.0, Material::Dressed);
        mesh.cylinder(
            [x, z],
            r * 1.08,
            PILLAR_TOP - 1.0,
            PILLAR_TOP - 0.85,
            Material::Bronze,
        );
        mesh.cylinder(
            [x, z],
            r * 1.45,
            PILLAR_TOP - 0.85,
            PILLAR_TOP - 0.2,
            Material::Dressed,
        );
        mesh.cuboid(
            [x - r * 1.7, PILLAR_TOP - 0.2, z - r * 1.7],
            [x + r * 1.7, PILLAR_TOP, z + r * 1.7],
            Material::Dressed,
        );

        // A low wall along each side of the platform, so the court is an
        // enclosure and not a slab floating on the plain.
        //
        // On the right it opens on the scribe's chamber that stands against
        // it (`sanctuary_scene::lishkah`): a gap the width of its door.
        let wx = side * (COURT_HALF - 0.25);
        let runs: &[[f32; 2]] = if side > 0.0 {
            &[
                [-HALL_DEPTH - 2.0, super::sanctuary_scene::LISHKAH_GATE[0]],
                [super::sanctuary_scene::LISHKAH_GATE[1], COURT_FRONT - 0.6],
            ]
        } else {
            &[[-HALL_DEPTH - 2.0, COURT_FRONT - 0.6]]
        };
        for &[z0, z1] in runs {
            mesh.cuboid([wx - 0.25, 0.0, z0], [wx + 0.25, 0.9, z1], Material::Wall);
            mesh.cuboid(
                [wx - 0.33, 0.9, z0],
                [wx + 0.33, 1.02, z1],
                Material::Dressed,
            );
        }
    }

    // The altar: a hollow chest of bronze-plated wood (Exodus 27:1–8), a
    // horn at each corner, the grating halfway up, and its fire.
    let (h, z) = (ALTAR_HALF, ALTAR_Z);
    mesh.cuboid([-h, 0.0, z - h], [h, ALTAR_TOP, z + h], Material::Bronze);
    mesh.cuboid(
        [-h - 0.06, 0.62, z - h - 0.06],
        [h + 0.06, 0.74, z + h + 0.06],
        Material::Bronze,
    );
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (cx, cz) = (sx * (h - 0.14), z + sz * (h - 0.14));
        mesh.cuboid(
            [cx - 0.14, ALTAR_TOP, cz - 0.14],
            [cx + 0.14, ALTAR_TOP + 0.2, cz + 0.14],
            Material::Bronze,
        );
        mesh.cuboid(
            [cx - 0.08, ALTAR_TOP + 0.2, cz - 0.08],
            [cx + 0.08, ALTAR_TOP + 0.32, cz + 0.08],
            Material::Bronze,
        );
    }

    // The sea: a great basin of cast bronze with a flared brim, standing on
    // twelve oxen, three facing each way, their hindquarters inward.
    let [sx, sz] = SEA;
    for (dx, dz) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        for i in [-1.0_f32, 0.0, 1.0] {
            // Side by side across the facing direction, hindquarters inward.
            let at = [sx + dx * 0.7 - dz * i * 0.42, sz + dz * 0.7 + dx * i * 0.42];
            add_ox(mesh, at, [dx, dz]);
        }
    }
    // Turned, not stacked: a foot, a round belly, and a brim that flares
    // « like the brim of a cup, like a lily blossom » (1 Kings 7:26).
    mesh.lathe(
        [sx, sz],
        &[
            (0.74, 0.9),
            (0.86, 1.08),
            (1.02, 1.24),
            (1.22, 1.32),
            (1.44, 1.34),
            (1.6, 1.36),
            (1.7, 1.44),
            (1.76, 1.52),
        ],
        Material::Bronze,
    );
    // The water, dark under the brim.
    mesh.cylinder([sx, sz], 1.38, 1.6, 1.62, Material::Bronze);

    // The ten stands, five on each side of the house (1 Kings 7:27–39): a
    // square base on wheels, a laver on it.
    for side in [-1.0_f32, 1.0] {
        for k in 0..5 {
            // On the right they stand clear of the way to the chamber's gate.
            let row = if side > 0.0 && k >= 3 {
                [1.15, 0.2][k - 3]
            } else {
                5.2 - [1.1, 0.95][usize::from(side > 0.0)] * k as f32
            };
            let (x, z) = (side * 7.1, row);
            mesh.cuboid(
                [x - 0.38, 0.12, z - 0.38],
                [x + 0.38, 0.72, z + 0.38],
                Material::Bronze,
            );
            for (wx, wz) in [(-0.3_f32, -0.3_f32), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
                mesh.cuboid(
                    [x + wx - 0.04, 0.0, z + wz - 0.1],
                    [x + wx + 0.04, 0.2, z + wz + 0.1],
                    Material::Bronze,
                );
            }
            mesh.cylinder([x, z], 0.16, 0.72, 0.82, Material::Bronze);
            mesh.cylinder([x, z], 0.34, 0.82, 1.02, Material::Bronze);
        }
    }

    // Two ranges, the nearer lower: the eye reads the depth from the order.
    // And before the house, across the valley, the long hill of the olive
    // trees: what one sees turning one's back to the door.
    for (z, base, swell, phase, span) in [
        (-58.0_f32, 10.0, 5.0, 1.3, 140.0),
        (-42.0, 5.0, 3.0, 4.1, 110.0),
        (OLIVES, 5.6, 2.2, 0.4, 120.0),
    ] {
        let ridge = |x: f32| {
            base + swell * (x * 0.045 + phase).sin()
                + swell * 0.55 * (x * 0.11 + phase * 1.7).sin()
                + swell * 0.3 * (x * 0.29 + phase * 0.6).sin().abs()
                + swell * 0.12 * (x * 0.71 + phase * 2.3).sin()
        };
        let step = 1.5;
        let mut x = -span;
        while x < span {
            let (x1, x2) = (x, x + step);
            mesh.quad(
                [x1, GROUND, z],
                [x2, GROUND, z],
                [x2, ridge(x2), z],
                [x1, ridge(x1), z],
                [0.0, 0.0, -z.signum()],
                Material::Far,
            );
            x = x2;
        }
    }
}

/// The fire on the altar: three tongues across its grating, the middle one
/// tallest. Drawn in a pass of its own, added into the light (`door_gl.rs`):
/// a flame has no edge, and an opaque pane would give it one.
pub fn fires() -> Mesh {
    let mut mesh = Mesh::default();
    for (i, flame) in FLAMES.iter().enumerate() {
        mesh.flame(i, *flame);
    }
    mesh
}

/// One ox of the sea, standing at `at`, facing `facing` (a unit vector on
/// the ground). Drawn along `+x` in its own frame, from round limbs: a
/// barrel of a body, the hump of the withers, a dewlap, a head that drops to
/// the muzzle, horns that sweep out and forward, the legs in two segments on
/// their hooves, and the tail.
fn add_ox(mesh: &mut Mesh, at: [f32; 2], facing: [f32; 2]) {
    const S: f32 = 0.85;
    let [fx, fz] = facing;
    let place = |[x, y, z]: [f32; 3]| {
        [
            at[0] + (fx * x - fz * z) * S,
            y * S,
            at[1] + (fz * x + fx * z) * S,
        ]
    };
    let mut limb = |a: [f32; 3], b: [f32; 3], ra: f32, rb: f32| {
        mesh.tube(place(a), place(b), ra * S, rb * S, Material::Bronze);
    };
    // The body: rump, barrel, chest, withers.
    limb([-0.4, 0.56, 0.0], [-0.3, 0.56, 0.0], 0.1, 0.17);
    limb([-0.3, 0.56, 0.0], [0.2, 0.57, 0.0], 0.17, 0.19);
    limb([0.2, 0.57, 0.0], [0.33, 0.6, 0.0], 0.19, 0.14);
    limb([0.05, 0.66, 0.0], [0.28, 0.68, 0.0], 0.08, 0.1);
    // The neck, the dewlap under it, the head down to the muzzle.
    limb([0.31, 0.6, 0.0], [0.46, 0.56, 0.0], 0.13, 0.1);
    limb([0.34, 0.47, 0.0], [0.46, 0.42, 0.0], 0.05, 0.02);
    limb([0.45, 0.59, 0.0], [0.61, 0.41, 0.0], 0.1, 0.066);
    limb([0.61, 0.41, 0.0], [0.65, 0.37, 0.0], 0.066, 0.06);
    for side in [-1.0_f32, 1.0] {
        // Horns, out then forward to a point; ears behind them.
        limb(
            [0.48, 0.64, side * 0.06],
            [0.5, 0.7, side * 0.17],
            0.026,
            0.018,
        );
        limb(
            [0.5, 0.7, side * 0.17],
            [0.57, 0.77, side * 0.15],
            0.018,
            0.004,
        );
        limb(
            [0.46, 0.6, side * 0.08],
            [0.44, 0.6, side * 0.17],
            0.03,
            0.01,
        );
        // Fore legs, straight; hind legs, bent at the hock.
        let z = side * 0.1;
        limb([0.2, 0.48, z], [0.2, 0.22, z], 0.056, 0.04);
        limb([0.2, 0.22, z], [0.21, 0.04, z], 0.035, 0.032);
        limb([0.21, 0.05, z], [0.22, 0.0, z], 0.045, 0.047);
        limb([-0.26, 0.48, z], [-0.31, 0.25, z], 0.065, 0.04);
        limb([-0.31, 0.25, z], [-0.27, 0.04, z], 0.035, 0.032);
        limb([-0.27, 0.05, z], [-0.26, 0.0, z], 0.045, 0.047);
    }
    limb([-0.39, 0.6, 0.0], [-0.43, 0.26, 0.0], 0.016, 0.01);
}

/// One leaf, in its own frame: the hinge on the `y` axis, the leaf running
/// towards the centre of the doorway — `+x` for the left one (`side = 1`),
/// `-x` for the right one (`side = -1`). Its thickness is centred on `z = 0`.
pub fn leaf(side: f32) -> Mesh {
    let mut local = Mesh::default();
    let half = LEAF_THICKNESS / 2.0;
    // A hair short of the centre: the two leaves leave a seam between them,
    // and the light behind the door comes through it before anything opens.
    let width = HALF_WIDTH - 0.006;

    local.cuboid(
        [0.0, 0.02, -half],
        [width, HEIGHT - 0.02, half],
        Material::Wood,
    );

    // A raised frame around a single tall panel. One panel, not two: with the
    // seam down the middle, two panels per leaf would draw a cross across the
    // entrance — an assertion the author never made (see CLAUDE.md §5).
    let (x0, x1, y0, y1) = (0.16, width - 0.16, 0.34, HEIGHT - 0.42);
    let bead = 0.05;
    let raised = half + 0.03;
    local.cuboid(
        [x0 - bead, y0 - bead, half],
        [x1 + bead, y0, raised],
        Material::Wood,
    );
    local.cuboid(
        [x0 - bead, y1, half],
        [x1 + bead, y1 + bead, raised],
        Material::Wood,
    );
    local.cuboid([x0 - bead, y0, half], [x0, y1, raised], Material::Wood);
    local.cuboid([x1, y0, half], [x1 + bead, y1, raised], Material::Wood);

    // Two straps from the hinge, studded, and a ring-plate near the seam.
    for y in [0.62, HEIGHT - 0.7] {
        local.cuboid(
            [0.0, y, half],
            [0.62, y + 0.09, half + 0.018],
            Material::Metal,
        );
        for x in [0.12, 0.32, 0.52] {
            local.cuboid(
                [x, y + 0.02, half + 0.018],
                [x + 0.05, y + 0.07, half + 0.04],
                Material::Metal,
            );
        }
    }
    local.cuboid(
        [width - 0.14, 1.38, half],
        [width - 0.06, 1.62, half + 0.05],
        Material::Metal,
    );

    // Mirror for the right leaf: positions and normals both.
    for vertex in local.data.as_chunks_mut::<STRIDE>().0 {
        vertex[0] *= side;
        vertex[3] *= side;
    }
    local
}

/// Half the width of the gap the leaves leave, seen from straight behind:
/// what the light can pass through. Closed, only the seam; past square, all.
pub fn aperture(angle_degrees: f32) -> f32 {
    let open = HALF_WIDTH * (1.0 - angle_degrees.to_radians().cos());
    open.clamp(0.006, HALF_WIDTH)
}

pub(super) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where the scene stands at a point of the scroll, `progress` from 0 (the
/// stage has just pinned) to 1 (it lets go).
///
/// Five beats, the way one enters a lit room from the night:
///
/// 1. **closed** — a thread of gold in the seam, dust in the dark;
/// 2. **opening** — the leaves swing in, shafts of light come out and lay
///    themselves on the flagstones, the dust catches fire in them;
/// 3. **approach** — the room beyond brightens as one draws near;
/// 4. **threshold** — passing under the lintel, the light dazzles;
/// 5. **inside** — the eye adjusts, and the verse is there.
///
/// The camera's travel is quadratic: it barely moves while the leaves swing,
/// and crosses the wall at the end. An object one walks through does not
/// grow evenly, it passes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub angle: f32,
    /// 0 → 1 along the camera's travel.
    pub travel: f32,
    /// The oculus: the light of the room, the one that comes out the door.
    pub lamp: f32,
    /// The sun through the high windows — the beams that cross the hall. They
    /// come on at once, as the door clears: a dark room, and a beam crossing it.
    pub sun: f32,
    /// How much the air holds: what makes a beam visible at all.
    pub haze: f32,
    /// The eye dazzled at the threshold, then adjusting.
    pub dazzle: f32,
    /// The whole scene: it dims to `REST` once the camera is through, and
    /// stays — the temple is the backdrop of the rest of the page.
    pub fade: f32,
}

pub fn moment(progress: f32) -> Moment {
    let p = progress.clamp(0.0, 1.0);
    let travel = ((p - 0.25) / 0.68).clamp(0.0, 1.0);
    Moment {
        angle: OPEN_ANGLE * smoothstep(0.04, 0.6, p),
        travel: travel * travel,
        lamp: 0.6 + 1.4 * smoothstep(0.0, 0.5, p),
        sun: smoothstep(0.16, 0.3, p),
        haze: 1.0 - 0.4 * smoothstep(0.7, 0.9, p),
        dazzle: smoothstep(0.78, 0.88, p) * (1.0 - smoothstep(0.88, 0.99, p)),
        fade: 1.0 - (1.0 - REST) * smoothstep(0.88, 0.93, p),
    }
}

/// A column-major 4×4 matrix, the layout WebGL expects.
pub type Mat4 = [f32; 16];

pub fn multiply(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            out[col * 4 + row] = (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum();
        }
    }
    out
}

pub fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fovy / 2.0).tan();
    let range = 1.0 / (near - far);
    [
        f / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        f,
        0.0,
        0.0,
        0.0,
        0.0,
        (far + near) * range,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * range,
        0.0,
    ]
}

pub(super) fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn normalize(a: [f32; 3]) -> [f32; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

pub fn look_at(eye: [f32; 3], target: [f32; 3]) -> Mat4 {
    let z = normalize(sub(eye, target));
    let x = normalize(cross([0.0, 1.0, 0.0], z));
    let y = cross(z, x);
    [
        x[0],
        y[0],
        z[0],
        0.0,
        x[1],
        y[1],
        z[1],
        0.0,
        x[2],
        y[2],
        z[2],
        0.0,
        -dot(x, eye),
        -dot(y, eye),
        -dot(z, eye),
        1.0,
    ]
}

/// An orthographic projection — the sun's, whose rays are parallel.
pub fn orthographic(half: f32, near: f32, far: f32) -> Mat4 {
    let mut m = [0.0; 16];
    m[0] = 1.0 / half;
    m[5] = 1.0 / half;
    m[10] = -2.0 / (far - near);
    m[14] = -(far + near) / (far - near);
    m[15] = 1.0;
    m
}

/// The sun's view of the hall, for its shadow map.
pub fn sun_view_projection() -> Mat4 {
    let centre = [0.0, 2.0, -6.5];
    let d = normalize(SUN_STEP);
    let eye = [
        centre[0] - d[0] * 20.0,
        centre[1] - d[1] * 20.0,
        centre[2] - d[2] * 20.0,
    ];
    multiply(&orthographic(9.0, 1.0, 40.0), &look_at(eye, centre))
}

/// The inverse of a matrix, by cofactors; `None` when it has none.
pub fn inverse(m: &Mat4) -> Option<Mat4> {
    let mut inv = [0.0f32; 16];
    inv[0] = m[5] * m[10] * m[15] - m[5] * m[11] * m[14] - m[9] * m[6] * m[15]
        + m[9] * m[7] * m[14]
        + m[13] * m[6] * m[11]
        - m[13] * m[7] * m[10];
    inv[4] = -m[4] * m[10] * m[15] + m[4] * m[11] * m[14] + m[8] * m[6] * m[15]
        - m[8] * m[7] * m[14]
        - m[12] * m[6] * m[11]
        + m[12] * m[7] * m[10];
    inv[8] = m[4] * m[9] * m[15] - m[4] * m[11] * m[13] - m[8] * m[5] * m[15]
        + m[8] * m[7] * m[13]
        + m[12] * m[5] * m[11]
        - m[12] * m[7] * m[9];
    inv[12] = -m[4] * m[9] * m[14] + m[4] * m[10] * m[13] + m[8] * m[5] * m[14]
        - m[8] * m[6] * m[13]
        - m[12] * m[5] * m[10]
        + m[12] * m[6] * m[9];
    inv[1] = -m[1] * m[10] * m[15] + m[1] * m[11] * m[14] + m[9] * m[2] * m[15]
        - m[9] * m[3] * m[14]
        - m[13] * m[2] * m[11]
        + m[13] * m[3] * m[10];
    inv[5] = m[0] * m[10] * m[15] - m[0] * m[11] * m[14] - m[8] * m[2] * m[15]
        + m[8] * m[3] * m[14]
        + m[12] * m[2] * m[11]
        - m[12] * m[3] * m[10];
    inv[9] = -m[0] * m[9] * m[15] + m[0] * m[11] * m[13] + m[8] * m[1] * m[15]
        - m[8] * m[3] * m[13]
        - m[12] * m[1] * m[11]
        + m[12] * m[3] * m[9];
    inv[13] = m[0] * m[9] * m[14] - m[0] * m[10] * m[13] - m[8] * m[1] * m[14]
        + m[8] * m[2] * m[13]
        + m[12] * m[1] * m[10]
        - m[12] * m[2] * m[9];
    inv[2] = m[1] * m[6] * m[15] - m[1] * m[7] * m[14] - m[5] * m[2] * m[15]
        + m[5] * m[3] * m[14]
        + m[13] * m[2] * m[7]
        - m[13] * m[3] * m[6];
    inv[6] = -m[0] * m[6] * m[15] + m[0] * m[7] * m[14] + m[4] * m[2] * m[15]
        - m[4] * m[3] * m[14]
        - m[12] * m[2] * m[7]
        + m[12] * m[3] * m[6];
    inv[10] = m[0] * m[5] * m[15] - m[0] * m[7] * m[13] - m[4] * m[1] * m[15]
        + m[4] * m[3] * m[13]
        + m[12] * m[1] * m[7]
        - m[12] * m[3] * m[5];
    inv[14] = -m[0] * m[5] * m[14] + m[0] * m[6] * m[13] + m[4] * m[1] * m[14]
        - m[4] * m[2] * m[13]
        - m[12] * m[1] * m[6]
        + m[12] * m[2] * m[5];
    inv[3] = -m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11]
        - m[5] * m[3] * m[10]
        - m[9] * m[2] * m[7]
        + m[9] * m[3] * m[6];
    inv[7] = m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11]
        + m[4] * m[3] * m[10]
        + m[8] * m[2] * m[7]
        - m[8] * m[3] * m[6];
    inv[11] = -m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11]
        - m[4] * m[3] * m[9]
        - m[8] * m[1] * m[7]
        + m[8] * m[3] * m[5];
    inv[15] = m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10]
        + m[4] * m[2] * m[9]
        + m[8] * m[1] * m[6]
        - m[8] * m[2] * m[5];
    let det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12];
    if det.abs() < 1e-12 {
        return None;
    }
    Some(inv.map(|v| v / det))
}

pub const IDENTITY: Mat4 = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// A leaf's placement: on its hinge, turned inward by `angle` degrees.
pub fn leaf_model(side: f32, angle_degrees: f32) -> Mat4 {
    // `side = 1` is the left leaf, hinged at `x = -1`; turning it by `+θ`
    // about `y` sends its free edge towards `-z`, into the building.
    let a = (angle_degrees * side).to_radians();
    let (s, c) = (a.sin(), a.cos());
    [
        c,
        0.0,
        -s,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        s,
        0.0,
        c,
        0.0,
        -side * HALF_WIDTH,
        0.0,
        LEAF_PLANE,
        1.0,
    ]
}

/// Vertical field of view, in radians.
pub const FIELD: f32 = 0.66;

/// The vertical field of view for a canvas of this aspect.
///
/// The homepage's lens has one vertical angle everywhere, `FIELD`. On a
/// landscape screen that gives some fifty-eight degrees across; on a phone held
/// upright — an aspect near 0.46 — it gives eighteen, a slit through which a
/// room shows one pillar. So the camera keeps a **horizontal** angle instead: at
/// least what a 4:3 screen sees across, the vertical angle opening as the
/// screen narrows (24 December 2026, « là c'est étroit »).
///
/// It stops at seventy-seven degrees vertically: past that the edges of the
/// frame stretch, and a lampstand at the border leans out of the picture. A
/// phone in portrait then sees some forty degrees across — twice what it saw.
/// A landscape screen keeps `FIELD` exactly.
pub fn field(aspect: f32) -> f32 {
    const ACROSS_AT: f32 = 1.33;
    const WIDEST: f32 = 1.35;
    let tan = (FIELD / 2.0).tan();
    let aspect = aspect.max(0.1);
    let needed = 2.0 * (tan * ACROSS_AT / aspect).atan();
    needed.clamp(FIELD, WIDEST)
}

/// The field for an eye standing here: `field`, opened a little more as the
/// eye comes to the veil. Before the Devir the great keruvim stand 3.6 m high
/// and the altar of gold keeps one from stepping back: a landscape screen,
/// which keeps the homepage's 38 degrees, cut their heads (24 December 2026).
/// It opens to 46 over the last metre and a half before the veil — a function
/// of where the eye is, so it opens as one walks and never jumps.
pub fn field_at(aspect: f32, eye: [f32; 3]) -> f32 {
    const BEFORE_THE_ARK: f32 = 0.8;
    let near = 1.0 - smoothstep(1.0, 2.5, eye[2] - super::sanctuary_scene::VEIL_Z);
    field(aspect).max(FIELD + (BEFORE_THE_ARK - FIELD) * near)
}

/// The camera at a point of its travel, for a canvas of this aspect.
///
/// It starts as close as the portal allows — the whole arch in the height,
/// the doorway in nine tenths of the width on a phone, where the frame may
/// leave the screen — and ends past the wall, at eye height, under the lintel.
/// Looking level, so the frame is centred on the portal and nothing tilts.
#[cfg(test)]
pub fn camera(aspect: f32, travel: f32) -> ([f32; 3], Mat4) {
    camera_at(
        aspect,
        Shot {
            approach: 1.0,
            travel,
            stop: -1.0,
            sway: [0.0, 0.0],
        },
    )
}

/// Where the camera is along the whole homepage, in three stretches that
/// follow one another as the page scrolls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// 0 on arrival — the whole façade, its top against the night, behind
    /// the title — to 1 where the door fills the frame.
    pub approach: f32,
    /// Through the door: the threshold's travel, as `moment` gives it.
    pub travel: f32,
    /// Down the nave, from stèle to stèle — see [`walk_view`]. −1 until the
    /// door is crossed.
    pub stop: f32,
    /// The pointer, −1 to 1 each way: the eye leans with it, so the wall moves
    /// behind the text and the text reads as standing in front of it.
    pub sway: [f32; 2],
}

/// How far back the arrival is, and at what height: the façade and its
/// parapet in the frame, the title over the wall above the arch.
pub const ARRIVAL: [f32; 2] = [22.0, 5.6];

/// Where the eye stands and the point it looks at — what a camera is, before
/// a lens is put on it. Two poses blend; two matrices do not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub eye: [f32; 3],
    pub look: [f32; 3],
}

impl Pose {
    /// The view through this pose, for a canvas of this aspect.
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        multiply(
            &perspective(field_at(aspect, self.eye), aspect, 0.05, 80.0),
            &look_at(self.eye, self.look),
        )
    }
}

#[cfg(test)]
pub fn camera_at(aspect: f32, shot: Shot) -> ([f32; 3], Mat4) {
    let pose = pose_at(aspect, shot);
    (pose.eye, pose.view_projection(aspect))
}

/// The homepage's camera, as a pose.
pub fn pose_at(aspect: f32, shot: Shot) -> Pose {
    let tan = (field(aspect) / 2.0).tan();
    let height = ARCH_SPRING + ARCHIVOLT + 0.5;
    // The crown, seen from the eye's height and not from the middle of the
    // portal: with the lens a phone held upright gets, the height term no
    // longer leaves room for it. On a landscape screen this term is the
    // smaller one and changes nothing.
    let crown = (ARCH_SPRING + ARCHIVOLT - 2.3) / (0.97 * tan) + 0.1;
    let start = (height / 2.0 / tan)
        .max(crown)
        .max((2.0 * HALF_WIDTH / 0.88) / 2.0 / (tan * aspect));
    let [far_z, far_y] = ARRIVAL;
    let far_z = far_z.max(start);
    if shot.stop > -1.0 {
        let (eye, yaw, look) = walk_view(shot.stop);
        let ahead = [yaw.sin(), 0.0, -yaw.cos()];
        let right = [yaw.cos(), 0.0, yaw.sin()];
        let lean = [
            eye[0] + right[0] * shot.sway[0] * 0.18,
            eye[1] + shot.sway[1] * 0.12,
            eye[2] + right[2] * shot.sway[0] * 0.18,
        ];
        let target = [eye[0] + ahead[0] * 4.0, look, eye[2] + ahead[2] * 4.0];
        return Pose {
            eye: lean,
            look: target,
        };
    }
    let a = smoothstep(0.0, 1.0, shot.approach);
    let walked = linger(shot.travel);
    let z = far_z + (start - far_z) * a + (-1.4 - start) * walked;
    let y = far_y + (2.3 - far_y) * a + (1.6 - 2.3) * walked;
    let eye = [shot.sway[0] * 0.45, y + shot.sway[1] * 0.25, z];
    // Looking level, at a point some way ahead: leaning the eye turns the
    // view a little, and what is near moves more than what is far.
    Pose {
        eye,
        look: [0.0, y, z - 9.0],
    }
}

/// The share of the way walked at `travel`: the same ends, but slower across
/// the fire. The integral of a speed that dips there, normalised — so it
/// rises monotonically. A little quicker on the forecourt to make up for it;
/// from the altar on it is behind the plain walk, so never at the door
/// before the door opens.
fn linger(travel: f32) -> f32 {
    let [at, wide, slow] = LINGER;
    let walked = |u: f32| {
        const STEPS: usize = 48;
        let h = u / STEPS as f32;
        (0..STEPS)
            .map(|i| {
                let t = (i as f32 + 0.5) * h;
                1.0 - slow * (1.0 - smoothstep(0.0, wide, (t - at).abs()))
            })
            .sum::<f32>()
            * h
    };
    walked(travel.clamp(0.0, 1.0)) / walked(1.0)
}

/// How deep in the altar's fire the eye stands, from 0 (clear of it) to 1
/// (in the heart of a tongue). The screen takes the fire's heat from it.
pub fn burn_at(eye: [f32; 3]) -> f32 {
    FLAMES
        .iter()
        .map(|&[x, z, half, tall]| {
            let across = ((eye[0] - x).powi(2) + (eye[2] - z).powi(2)).sqrt();
            let side = 1.0 - smoothstep(half * 0.4, half + 0.7, across);
            let t = (eye[1] - ALTAR_TOP) / (half * tall);
            let height = smoothstep(-0.1, 0.1, t) * (1.0 - smoothstep(0.7, 1.05, t));
            side * height
        })
        .fold(0.0, f32::max)
}

/// The hall behind the door: half its width, its depth, its height.
pub const HALL_HALF: f32 = 3.6;
pub const HALL_DEPTH: f32 = 13.0;
pub const HALL_HEIGHT: f32 = 7.0;

/// The oculus, a round window high in the far wall: the light of the room,
/// the one that comes out through the door.
pub const LIGHT: [f32; 3] = [0.0, 4.6, -12.9];
pub const OCULUS_RADIUS: f32 = 0.6;

/// The sun through the high windows of the right wall: the step it takes for
/// every unit it falls. Low and raking, so the beams cross the aisle at eye
/// height, where the camera ends.
pub const SUN_STEP: [f32; 3] = [-1.1, -1.0, 0.3];
/// The windows: centres along `z`, half width, and the band of height.
pub const WINDOWS: [f32; 3] = [-3.5, -6.5, -9.5];
pub const WINDOW_HALF: f32 = 0.45;
pub const WINDOW_LOW: f32 = 4.6;
pub const WINDOW_HIGH: f32 = 6.2;

/// The hall's shell: floor, walls, ceiling. It casts no shadow — the sun
/// comes in through windows in its own wall, and the shader cuts them
/// analytically.
pub fn hall() -> Mesh {
    let mut mesh = Mesh::default();
    let (x, z0, z1, h) = (HALL_HALF, -REVEAL, -HALL_DEPTH, HALL_HEIGHT);
    mesh.quad(
        [-x, 0.0, z0],
        [-x, 0.0, z1],
        [x, 0.0, z1],
        [x, 0.0, z0],
        [0.0, 1.0, 0.0],
        Material::Floor,
    );
    mesh.quad(
        [-x, 0.0, z1],
        [-x, 0.0, z0],
        [-x, h, z0],
        [-x, h, z1],
        [1.0, 0.0, 0.0],
        Material::Wall,
    );
    mesh.quad(
        [x, 0.0, z0],
        [x, 0.0, z1],
        [x, h, z1],
        [x, h, z0],
        [-1.0, 0.0, 0.0],
        Material::Wall,
    );
    mesh.quad(
        [-x, h, z0],
        [-x, h, z1],
        [x, h, z1],
        [x, h, z0],
        [0.0, -1.0, 0.0],
        Material::Wall,
    );
    // The far wall, pierced by the doorway to the Heikhal: the same opening
    // as the door of the house, so its leaves are the same leaves
    // (`sanctuary_scene::inner_leaf_model`). Under the oculus.
    let (d, top, back) = (HALF_WIDTH, HEIGHT, z1 - REVEAL);
    let toward = [0.0, 0.0, 1.0];
    mesh.quad(
        [-x, 0.0, z1],
        [-d, 0.0, z1],
        [-d, h, z1],
        [-x, h, z1],
        toward,
        Material::Wall,
    );
    mesh.quad(
        [d, 0.0, z1],
        [x, 0.0, z1],
        [x, h, z1],
        [d, h, z1],
        toward,
        Material::Wall,
    );
    mesh.quad(
        [-d, top, z1],
        [d, top, z1],
        [d, h, z1],
        [-d, h, z1],
        toward,
        Material::Wall,
    );
    // The reveal: jambs, lintel's underside, sill.
    mesh.quad(
        [-d, 0.0, z1],
        [-d, 0.0, back],
        [-d, top, back],
        [-d, top, z1],
        [1.0, 0.0, 0.0],
        Material::Dressed,
    );
    mesh.quad(
        [d, 0.0, back],
        [d, 0.0, z1],
        [d, top, z1],
        [d, top, back],
        [-1.0, 0.0, 0.0],
        Material::Dressed,
    );
    mesh.quad(
        [-d, top, z1],
        [-d, top, back],
        [d, top, back],
        [d, top, z1],
        [0.0, -1.0, 0.0],
        Material::Dressed,
    );
    mesh.quad(
        [-d, 0.0, back],
        [-d, 0.0, z1],
        [d, 0.0, z1],
        [d, 0.0, back],
        [0.0, 1.0, 0.0],
        Material::Floor,
    );
    // Its frame of dressed stone on the hall's side, a hand proud of the wall.
    let f = 0.32;
    mesh.cuboid(
        [-d - f, 0.0, z1],
        [-d, top + f, z1 + 0.06],
        Material::Dressed,
    );
    mesh.cuboid([d, 0.0, z1], [d + f, top + f, z1 + 0.06], Material::Dressed);
    mesh.cuboid([-d, top, z1], [d, top + f, z1 + 0.06], Material::Dressed);
    add_steles(&mut mesh);
    mesh
}

/// The stèles: one panel of dressed stone per section of the homepage, on
/// the walls of the nave, left then right. Each section of the page halts the
/// walk in front of its stèle — the text stands before the wall it belongs to
/// (Gloire, 24 December 2026: « on voit le contenu écrit sur les murs »).
///
/// The text itself stays HTML, sharp and frontal; only short marks are cut
/// in the stone.
pub const STELES: usize = 7;

/// The stèle `k`: which wall (−1 left, 1 right) and where along the nave.
pub fn stele(k: usize) -> (f32, f32) {
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    (side, -1.6 - 1.4 * k as f32)
}

/// The stèle's face: half its width along the nave, its foot and its head.
pub const STELE_HALF: f32 = 0.8;
pub const STELE_LOW: f32 = 0.9;
pub const STELE_HIGH: f32 = 3.7;

fn add_steles(mesh: &mut Mesh) {
    for k in 0..STELES {
        let (side, z) = stele(k);
        let wall = side * HALL_HALF;
        let span = |depth: f32| {
            let face = wall - side * depth;
            (wall.min(face), wall.max(face))
        };
        // The slab, standing proud of the wall.
        let (x0, x1) = span(0.1);
        mesh.cuboid(
            [x0, STELE_LOW, z - STELE_HALF],
            [x1, STELE_HIGH, z + STELE_HALF],
            Material::Dressed,
        );
        // Its plinth and its cap come forward further: a stone, not a sheet.
        let (x0, x1) = span(0.2);
        mesh.cuboid(
            [x0, STELE_LOW - 0.22, z - STELE_HALF - 0.08],
            [x1, STELE_LOW, z + STELE_HALF + 0.08],
            Material::Dressed,
        );
        mesh.cuboid(
            [x0, STELE_HIGH, z - STELE_HALF - 0.1],
            [x1, STELE_HIGH + 0.16, z + STELE_HALF + 0.1],
            Material::Dressed,
        );
    }
}

/// Where the camera stands for the stèle `k`, and what it looks at: across
/// the aisle from it, a little above eye height, so the stèle fills the frame
/// on any screen.
pub fn stele_view(k: usize) -> ([f32; 3], [f32; 3]) {
    let (side, z) = stele(k);
    ([-side * 0.6, 1.75, z], [side * HALL_HALF, 2.25, z])
}

/// The view at a point of the walk: `stop` is −1 just through the door,
/// looking down the nave, then `k` in front of the stèle `k`. Between two
/// stops the walk eases out and in, so the camera rests while a section is
/// read and moves while the page moves on.
pub fn walk_view(stop: f32) -> ([f32; 3], f32, f32) {
    let last = STELES as f32 - 1.0;
    let stop = stop.clamp(-1.0, last);
    let pose = |k: i32| -> ([f32; 3], f32, f32) {
        if k < 0 {
            ([0.0, 1.6, -1.4], 0.0, 1.6)
        } else {
            let (eye, target) = stele_view(k as usize);
            let yaw = (target[0] - eye[0]).atan2(-(target[2] - eye[2]));
            (eye, yaw, target[1])
        }
    };
    let i = stop.floor() as i32;
    let f = smoothstep(0.2, 0.8, stop - i as f32);
    let (a, b) = (pose(i), pose((i + 1).min(last as i32)));
    let mix = |x: f32, y: f32| x + (y - x) * f;
    (
        [
            mix(a.0[0], b.0[0]),
            mix(a.0[1], b.0[1]),
            mix(a.0[2], b.0[2]),
        ],
        mix(a.1, b.1),
        mix(a.2, b.2),
    )
}

/// Two rows of columns down the hall. They are what the sun's shadow map is
/// for: each cuts a dark bar out of the beams, the way a nave is lit.
pub fn columns() -> Mesh {
    let mut mesh = Mesh::default();
    for z in [-2.6, -5.4, -8.2, -11.0] {
        for x in [-2.3_f32, 2.3] {
            let (w, plinth, capital) = (0.27, 0.38, 0.36);
            mesh.cuboid(
                [x - plinth, 0.0, z - plinth],
                [x + plinth, 0.32, z + plinth],
                Material::Dressed,
            );
            mesh.cuboid(
                [x - w, 0.32, z - w],
                [x + w, HALL_HEIGHT - 0.3, z + w],
                Material::Dressed,
            );
            mesh.cuboid(
                [x - capital, HALL_HEIGHT - 0.3, z - capital],
                [x + capital, HALL_HEIGHT, z + capital],
                Material::Dressed,
            );
        }
    }
    mesh
}

/// Stars: `count` seeds — two for a place in the sky, one for brightness,
/// one for the beat of its twinkling. The same sky on every visit.
pub fn stars(count: usize) -> Vec<f32> {
    let mut state: u32 = 0x57A2_5EED;
    let mut next = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1u32 << 24) as f32
    };
    (0..count * 4).map(|_| next()).collect()
}

/// Floats per mote: a position in the unit cube, and a phase.
pub const MOTE_STRIDE: usize = 4;

/// Dust in the air: `count` motes, each a seed the vertex shader turns into
/// a drifting, falling point. Deterministic — the same dust on every visit —
/// from a linear congruential generator, which is all randomness needs here.
pub fn motes(count: usize) -> Vec<f32> {
    let mut state: u32 = 0x5EED_D05E;
    let mut next = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1u32 << 24) as f32
    };
    (0..count * MOTE_STRIDE).map(|_| next()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
        let v = [p[0], p[1], p[2], 1.0];
        let mut out = [0.0; 4];
        for (row, slot) in out.iter_mut().enumerate() {
            *slot = (0..4).map(|k| m[k * 4 + row] * v[k]).sum();
        }
        [out[0], out[1], out[2]]
    }

    #[test]
    fn the_way_in_passes_between_the_pillars_and_through_the_altar_fire() {
        for side in [-1.0_f32, 1.0] {
            // The pillars stand clear of the doorway and of the façade's corner.
            let x = side * PILLAR_X;
            assert!(x.abs() - PILLAR_RADIUS * 1.7 > FRAME + 0.15);
            assert!(x.abs() + 0.55 < FACADE_HALF - 0.7);
        }
        // Across the altar the eye goes through the fire: above the bronze
        // chest, clear of the horns at its corners, and deep in the flames at
        // some point — whichever way the pointer leans it.
        for sway in [[0.0, -1.0], [1.0, 1.0], [-1.0, 0.0]] {
            let mut deepest = 0.0_f32;
            for i in 0..=400 {
                let shot = Shot {
                    approach: 1.0,
                    travel: i as f32 / 400.0,
                    stop: -1.0,
                    sway,
                };
                let (eye, _) = camera_at(1.6, shot);
                if (eye[2] - ALTAR_Z).abs() < ALTAR_HALF + 0.3 {
                    assert!(
                        eye[1] > ALTAR_TOP + 0.25,
                        "the eye goes into the bronze at z = {}: y = {}",
                        eye[2],
                        eye[1]
                    );
                    assert!(
                        eye[0].abs() < ALTAR_HALF - 0.3,
                        "the eye grazes a horn at z = {}: x = {}",
                        eye[2],
                        eye[0]
                    );
                }
                deepest = deepest.max(burn_at(eye));
            }
            assert!(deepest > 0.6, "the eye never enters the fire: {deepest}");
        }
        // The walk keeps its ends and only ever moves forward.
        assert!(linger(0.0).abs() < 1e-6 && (linger(1.0) - 1.0).abs() < 1e-6);
        for i in 0..100 {
            let (u, v) = (i as f32 / 100.0, (i + 1) as f32 / 100.0);
            assert!(linger(v) > linger(u));
            if u >= LINGER[0] {
                assert!(linger(u) <= u + 1e-4, "ahead of the plain walk at {u}");
            }
        }
        // The sea stands off the way, clear of the pillar on its side.
        assert!(SEA[0].abs() - 1.42 > 1.3);
        assert!((SEA[0] + PILLAR_X).abs() + (SEA[1] - PILLAR_Z).abs() > 1.42 + 0.55);
    }

    #[test]
    fn the_identity_moves_nothing() {
        assert_eq!(apply(&IDENTITY, [1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert_eq!(
            multiply(&IDENTITY, &leaf_model(1.0, 30.0)),
            leaf_model(1.0, 30.0)
        );
    }

    #[test]
    fn every_mesh_is_whole_triangles() {
        for mesh in [building(), leaf(1.0), leaf(-1.0), hall(), columns()] {
            assert_eq!(mesh.data.len() % (STRIDE * 3), 0);
            assert!(mesh.vertex_count() > 0);
        }
    }

    #[test]
    fn the_leaves_open_into_the_building() {
        // The free edge of the left leaf, at the centre of the doorway.
        let edge = [HALF_WIDTH, 1.5, 0.0];
        let closed = apply(&leaf_model(1.0, 0.0), edge);
        assert!((closed[0]).abs() < 1e-5 && (closed[2] - LEAF_PLANE).abs() < 1e-5);
        let open = apply(&leaf_model(1.0, 90.0), edge);
        assert!(
            open[2] < LEAF_PLANE - 0.9,
            "inward, not towards the reader: {open:?}"
        );
        let right = apply(&leaf_model(-1.0, 90.0), [-HALF_WIDTH, 1.5, 0.0]);
        assert!(right[2] < LEAF_PLANE - 0.9 && (right[0] - HALF_WIDTH).abs() < 1e-4);
    }

    #[test]
    fn the_door_opens_before_the_camera_arrives() {
        // Wide open while the camera is still in front of the wall: one never
        // walks into a door that is still swinging.
        let mut p = 0.0;
        while p <= 1.0 {
            let m = moment(p);
            let (eye, _) = camera(0.46, m.travel);
            if eye[2] < 1.0 {
                assert!(m.angle > OPEN_ANGLE - 1.0, "p = {p}: {m:?}");
            }
            p += 0.01;
        }
    }

    #[test]
    fn the_temple_settles_into_a_backdrop_before_the_verse() {
        let end = moment(1.0);
        assert!(end.dazzle < 1e-4 && (end.fade - REST).abs() < 1e-4);
        let start = moment(0.0);
        assert!(start.lamp > 0.5 && start.fade > 0.99 && start.dazzle < 1e-4 && start.sun < 1e-4);
    }

    #[test]
    fn the_sun_comes_on_once_the_door_is_ajar() {
        let first = (0..=100)
            .map(|i| i as f32 / 100.0)
            .find(|p| moment(*p).sun > 0.01);
        let p = first.unwrap_or(1.0);
        assert!(moment(p).angle > 10.0 && moment(p).travel < 0.05, "p = {p}");
    }

    #[test]
    fn a_matrix_times_its_inverse_is_the_identity() {
        let (_, m) = camera(1.6, 0.3);
        let inv = inverse(&m).unwrap_or(IDENTITY);
        let product = multiply(&m, &inv);
        for (a, b) in product.iter().zip(IDENTITY.iter()) {
            assert!((a - b).abs() < 1e-3, "{product:?}");
        }
    }

    #[test]
    fn the_sun_frames_the_whole_hall() {
        let sun = sun_view_projection();
        for corner in [
            [-HALL_HALF, 0.0, -REVEAL],
            [HALL_HALF, HALL_HEIGHT, -HALL_DEPTH],
            [-HALL_HALF, 0.0, -HALL_DEPTH],
            [HALL_HALF, HALL_HEIGHT, -REVEAL],
        ] {
            let p = apply(&sun, corner);
            assert!(p.iter().all(|v| v.abs() <= 1.0), "{corner:?} at {p:?}");
        }
    }

    #[test]
    fn the_beams_cross_the_aisle_at_eye_height() {
        // A ray from the top and bottom of a window, followed down to x = 0.
        let [sx, sy, _] = SUN_STEP;
        let at_aisle = |y: f32| y + sy * (HALL_HALF / -sx);
        assert!(at_aisle(WINDOW_HIGH) > 2.0 && at_aisle(WINDOW_LOW) < 2.0);
    }

    #[test]
    fn the_threshold_dazzles_while_the_camera_passes_it() {
        let peak = (0..=100)
            .map(|i| i as f32 / 100.0)
            .max_by(|a, b| moment(*a).dazzle.total_cmp(&moment(*b).dazzle))
            .unwrap_or(0.0);
        let (eye, _) = camera(1.6, moment(peak).travel);
        assert!(
            eye[2] < 1.5 && eye[2] > -1.5,
            "peak at {peak}, camera at {eye:?}"
        );
    }

    #[test]
    fn the_dust_is_in_the_unit_cube() {
        let dust = motes(500);
        assert_eq!(dust.len(), 500 * MOTE_STRIDE);
        assert!(dust.iter().all(|v| (0.0..1.0).contains(v)));
        assert_eq!(dust, motes(500));
    }

    #[test]
    fn closed_only_the_seam_lets_light_through() {
        assert!(aperture(0.0) < 0.01);
        assert!((aperture(OPEN_ANGLE) - HALF_WIDTH).abs() < 1e-6);
        assert!(aperture(30.0) < aperture(60.0));
    }

    #[test]
    fn the_whole_portal_fits_the_first_frame() {
        for aspect in [0.46, 0.75, 1.6, 2.4] {
            let (_, view_projection) = camera(aspect, 0.0);
            let crown = [0.0, ARCH_SPRING + ARCHIVOLT, 0.1];
            let doorway = [[-HALF_WIDTH, 0.0, 0.0], [HALF_WIDTH, 0.0, 0.0], crown];
            for corner in doorway {
                let v = [corner[0], corner[1], corner[2], 1.0];
                let clip: Vec<f32> = (0..4)
                    .map(|row| (0..4).map(|k| view_projection[k * 4 + row] * v[k]).sum())
                    .collect();
                let (x, y) = (clip[0] / clip[3], clip[1] / clip[3]);
                assert!(
                    x.abs() < 0.95 && y.abs() < 0.98,
                    "aspect {aspect}: {corner:?} at {x}, {y}"
                );
            }
        }
    }

    #[test]
    fn on_arrival_the_whole_facade_and_its_top_are_in_frame() {
        // On a laptop the façade fits whole; on a phone at least the parapet
        // and the arch, the flanks may leave the screen.
        for (aspect, whole) in [(1.6, true), (2.4, true), (0.46, false)] {
            let shot = Shot {
                approach: 0.0,
                travel: 0.0,
                stop: -1.0,
                sway: [0.0, 0.0],
            };
            let (_, vp) = camera_at(aspect, shot);
            let mut corners = vec![[0.0, PARAPET + 0.16, 0.2], [0.0, 0.0, 0.3]];
            if whole {
                corners.push([-FACADE_HALF, PARAPET, 0.2]);
                corners.push([FACADE_HALF, PARAPET, 0.2]);
            }
            for c in corners {
                let v = [c[0], c[1], c[2], 1.0];
                let clip: Vec<f32> = (0..4)
                    .map(|row| (0..4).map(|k| vp[k * 4 + row] * v[k]).sum())
                    .collect();
                let (x, y) = (clip[0] / clip[3], clip[1] / clip[3]);
                assert!(
                    x.abs() < 1.0 && y.abs() < 1.0,
                    "aspect {aspect}: {c:?} at {x}, {y}"
                );
            }
        }
    }

    #[test]
    fn the_three_stretches_meet_without_a_jump() {
        let at = |approach, travel, stop| {
            camera_at(
                1.6,
                Shot {
                    approach,
                    travel,
                    stop,
                    sway: [0.0, 0.0],
                },
            )
            .0
        };
        let close = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4);
        // The end of the arrival is the start of the threshold…
        assert!(close(at(1.0, 0.0, -1.0), camera(1.6, 0.0).0));
        // …and the end of the threshold the start of the nave.
        assert!(close(at(1.0, 1.0, -0.999), camera(1.6, 1.0).0));
        let end = at(1.0, 1.0, STELES as f32);
        assert!(end[2] > -HALL_DEPTH + 1.0, "{end:?}");
    }

    #[test]
    fn each_stele_is_in_the_hall_and_clear_of_the_columns() {
        for k in 0..STELES {
            let (side, z) = stele(k);
            assert!(side.abs() == 1.0);
            assert!(
                z - STELE_HALF > -HALL_DEPTH && z + STELE_HALF < -REVEAL,
                "stèle {k} at {z}"
            );
            for c in [-2.6_f32, -5.4, -8.2, -11.0] {
                // A column may frame a stèle; it must not stand square in it.
                assert!((z - c).abs() > 0.3, "stèle {k} behind the column at {c}");
            }
        }
    }

    #[test]
    fn at_each_stop_the_stele_fills_the_middle_of_the_frame() {
        for k in 0..STELES {
            let shot = Shot {
                approach: 1.0,
                travel: 1.0,
                stop: k as f32,
                sway: [0.0, 0.0],
            };
            let (_, vp) = camera_at(0.75, shot);
            let (side, z) = stele(k);
            let face = [side * (HALL_HALF - 0.1), 2.3, z];
            let v = [face[0], face[1], face[2], 1.0];
            let clip: Vec<f32> = (0..4)
                .map(|row| (0..4).map(|kk| vp[kk * 4 + row] * v[kk]).sum())
                .collect();
            let (x, y) = (clip[0] / clip[3], clip[1] / clip[3]);
            assert!(
                clip[3] > 0.0 && x.abs() < 0.15 && y.abs() < 0.3,
                "stèle {k} at {x}, {y}"
            );
        }
    }
}
