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

    fn vertex(&mut self, p: [f32; 3], n: [f32; 3], m: Material) {
        self.data
            .extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], m as i32 as f32]);
    }

    fn triangle(&mut self, a: [f32; 3], b: [f32; 3], c: [f32; 3], n: [f32; 3], m: Material) {
        self.vertex(a, n, m);
        self.vertex(b, n, m);
        self.vertex(c, n, m);
    }

    /// A flat quad, corners in order around its edge.
    fn quad(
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

fn arc(radius: f32, i: usize, z: f32) -> [f32; 3] {
    let a = std::f32::consts::PI * i as f32 / ARC_SEGMENTS as f32;
    [radius * a.cos(), ARCH_SPRING + radius * a.sin(), z]
}

/// Everything that does not move: wall, frame, arch, sill, floor.
pub fn building() -> Mesh {
    let mut mesh = Mesh::default();
    let far = 14.0;
    let top = 12.0;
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

    // Flagstones in front. Nothing behind the door: there, the page shows.
    mesh.quad(
        [-far, 0.0, -REVEAL],
        [far, 0.0, -REVEAL],
        [far, 0.0, far],
        [-far, 0.0, far],
        [0.0, 1.0, 0.0],
        Material::Floor,
    );

    mesh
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

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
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
    /// The building itself: it fades once the camera is through, so the
    /// verse is the page again.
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
        fade: 1.0 - smoothstep(0.88, 0.93, p),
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

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(a: [f32; 3]) -> [f32; 3] {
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

/// The camera at a point of its travel, for a canvas of this aspect.
///
/// It starts as close as the portal allows — the whole arch in the height,
/// the doorway in nine tenths of the width on a phone, where the frame may
/// leave the screen — and ends past the wall, at eye height, under the lintel.
/// Looking level, so the frame is centred on the portal and nothing tilts.
pub fn camera(aspect: f32, travel: f32) -> ([f32; 3], Mat4) {
    let tan = (FIELD / 2.0).tan();
    let height = ARCH_SPRING + ARCHIVOLT + 0.5;
    let start = (height / 2.0 / tan).max((2.0 * HALF_WIDTH / 0.88) / 2.0 / (tan * aspect));
    let z = start + (-1.4 - start) * travel;
    let y = 2.3 + (1.6 - 2.3) * travel;
    let eye = [0.0, y, z];
    let view = look_at(eye, [0.0, y, z - start]);
    (
        eye,
        multiply(&perspective(FIELD, aspect, 0.05, 60.0), &view),
    )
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
    mesh.quad(
        [-x, 0.0, z1],
        [x, 0.0, z1],
        [x, h, z1],
        [-x, h, z1],
        [0.0, 0.0, 1.0],
        Material::Wall,
    );
    mesh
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
    fn the_building_is_gone_before_the_verse_is_reached() {
        let end = moment(1.0);
        assert!(end.dazzle < 1e-4 && end.fade < 1e-4);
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
}
