//! The rest of the house, as geometry: what lies past the hall of the stèles,
//! and the chamber that opens on the court.
//!
//! The homepage built the court, the door and the Ulam (`door_scene`). The
//! other pages of the showcase are other rooms of the same building, and the
//! camera walks from one to the next (Gloire, 24 December 2026: « comme un
//! changement de pièce »):
//!
//! ```text
//!   lishkah ── court ── door ── Ulam ── doors ── Heikhal ── veil ── Devir
//!   /app,       /fr             /what-ont-is-not  /why              the webapp
//!   the legal
//! ```
//!
//! The furniture follows 1 Kings 6–7 where it speaks: walls of cedar overlaid
//! with gold and carved with keruvim, palms and open flowers (6:29), ten
//! lampstands, five on the right and five on the left before the Devir
//! (7:49), the table of the bread of the Presence and the altar of gold
//! (7:48), chains of gold drawn across before the Devir (6:21), the veil of
//! 2 Chronicles 3:14. The chamber is a *lishkah* of the court, a scribe's —
//! the one of Gemaryahu, where Baruch read the scroll (Jeremiah 36:10).
//!
//! Pure, like `door_scene`: tested without a canvas.

use super::door_scene::{
    leaf_model, multiply, normalize, smoothstep, Mat4, Material, Mesh, GROUND, HALL_DEPTH,
    HALL_HALF, REVEAL,
};

/// The Heikhal: the inner face of its front wall, its depth, its back wall,
/// its half width and its height. Forty cubits by twenty, thirty high
/// (1 Kings 6:2, 6:17): the hall's width sets the cubit.
pub const FRONT: f32 = -HALL_DEPTH - REVEAL;
pub const DEPTH: f32 = 14.4;
pub const BACK: f32 = FRONT - DEPTH;
pub const HALF: f32 = HALL_HALF;
pub const HIGH: f32 = 10.8;

/// The doorway of the Devir, in the back wall, and the Devir behind it — a
/// cube of twenty cubits (6:20), never lit.
pub const DEVIR_DOOR: [f32; 2] = [1.0, 3.4];
pub const DEVIR_BACK: f32 = BACK - REVEAL - 2.0 * HALF;

/// The veil, hanging just before the doorway: its plane, its half width, its
/// height.
pub const VEIL_Z: f32 = BACK + 0.32;
pub const VEIL_HALF: f32 = 1.55;
pub const VEIL_HIGH: f32 = 4.3;

/// The altar of gold before the veil: its centre on the floor, its half
/// width, its height.
pub const ALTAR: [f32; 3] = [0.0, 0.0, BACK + 1.9];
pub const ALTAR_HALF: f32 = 0.3;
pub const ALTAR_TOP: f32 = 0.95;

/// The ten lampstands: `x` and `z` of each, five a side, before the Devir.
pub const MENOROT: [[f32; 2]; 10] = {
    let mut m = [[0.0; 2]; 10];
    let mut k = 0;
    while k < 5 {
        let z = FRONT - 1.7 - 2.15 * k as f32;
        m[2 * k] = [-2.7, z];
        m[2 * k + 1] = [2.7, z];
        k += 1;
    }
    m
};
/// The height of a lampstand's lamps, and the radii of its three pairs of
/// branches (Exodus 25:31–37).
pub const MENORAH_TOP: f32 = 1.64;
pub const ARMS: [f32; 3] = [0.17, 0.31, 0.45];
/// Half the width of a lamp's flame.
const LAMP_FLAME: f32 = 0.024;

/// Every small flame of the house: `[x, y, z, half]` — the seventy lamps of
/// the ten lampstands, then the scribe's lamp, then the braziers of the great
/// court, two tongues each.
pub const LAMPS: usize = 71 + 2 * super::parvis_scene::BRAZIERS.len();
/// Where a lamp's pane carries `LAMP_TAG + n` in place of a material.
pub const LAMP_TAG: usize = 32;

pub fn lamps() -> [[f32; 4]; LAMPS] {
    let mut out = [[0.0; 4]; LAMPS];
    let mut i = 0;
    for [x, z] in MENOROT {
        for offset in [-ARMS[2], -ARMS[1], -ARMS[0], 0.0, ARMS[0], ARMS[1], ARMS[2]] {
            out[i] = [x, MENORAH_TOP + 0.05, z + offset, LAMP_FLAME];
            i += 1;
        }
    }
    let [x, y, z] = LISHKAH_LAMP;
    out[i] = [x, y, z, LAMP_FLAME * 1.15];
    for [x, z] in super::parvis_scene::BRAZIERS {
        for (aside, half) in [(-0.08, 0.27), (0.12, 0.2)] {
            i += 1;
            out[i] = [
                x + aside,
                super::parvis_scene::BRAZIER_TOP,
                z + 0.6 * aside,
                half,
            ];
        }
    }
    out
}

/// The chamber of the court: the gap in the court's low wall in front of its
/// door (along `z`), its inside (`x0, x1, z0, z1`) and its height.
pub const LISHKAH_GATE: [f32; 2] = [1.55, 2.85];
pub const LISHKAH: [f32; 4] = [9.3, 13.3, 0.1, 4.3];
pub const LISHKAH_HIGH: f32 = 3.2;
/// Where the scribe's lamp burns, on the table.
pub const LISHKAH_LAMP: [f32; 3] = [11.42, 0.77, 2.78];
/// The window in the back wall: centre `z`, half width, sill and head.
pub const LISHKAH_WINDOW: [f32; 4] = [2.2, 0.42, 1.3, 2.1];

/// A translation, column-major.
pub fn translation(x: f32, y: f32, z: f32) -> Mat4 {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
    ]
}

/// A scaling along the axes, column-major.
pub fn scaling(x: f32, y: f32, z: f32) -> Mat4 {
    [
        x, 0.0, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, 0.0, z, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// A leaf of the doors between the Ulam and the Heikhal: the door of the
/// house's own leaves, set in the hall's far wall, swinging into the Heikhal.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub fn inner_leaf_model(side: f32, angle_degrees: f32) -> Mat4 {
    multiply(
        &translation(0.0, 0.0, -HALL_DEPTH),
        &leaf_model(side, angle_degrees),
    )
}

/// A half of the veil, `side` −1 for the left: hung from its outer edge and
/// drawn aside as `open` goes from 0 to 1, gathering into deep folds. This is
/// its movement at the rings; the hem follows in the vertex shader.
pub fn veil_model(side: f32, open: f32) -> Mat4 {
    let open = smoothstep(0.0, 1.0, open);
    let width = VEIL_HALF * (1.0 - 0.82 * open);
    multiply(
        &translation(side * VEIL_HALF, 0.0, VEIL_Z),
        &scaling(-side * width, 1.0, 1.0 + 1.6 * open),
    )
}

/// A half of the veil in its own frame: `x` from its outer edge (0) to the
/// middle (1), falling in round pleats. One face only: two at the same place
/// fought for every pixel, and the cloth was torn with black (filmed on
/// 24 December 2026).
pub fn veil_half() -> Mesh {
    const PLEATS: f32 = 9.0;
    const ACROSS: usize = 108;
    const DOWN: usize = 10;
    const DEEP: f32 = 0.032;
    let mut mesh = Mesh::default();
    let turn = std::f32::consts::TAU * PLEATS;
    let point = |i: usize, k: usize| {
        let x = i as f32 / ACROSS as f32;
        let y = VEIL_HIGH * k as f32 / DOWN as f32;
        // The pleats open out toward the hem.
        let deep = DEEP * (1.25 - 0.45 * y / VEIL_HIGH);
        let slope = -deep * turn * (turn * x).sin();
        (
            [x, y, deep * (turn * x).cos()],
            normalize([-slope, 0.0, 1.0]),
        )
    };
    for i in 0..ACROSS {
        for k in 0..DOWN {
            let ((a, na), (b, nb)) = (point(i, k), point(i + 1, k));
            let ((c, nc), (d, nd)) = (point(i + 1, k + 1), point(i, k + 1));
            mesh.smooth_quad([a, b, c, d], [na, nb, nc, nd], Material::Veil);
        }
    }
    mesh
}

/// What does not move in the Heikhal and the Devir.
pub fn heikhal() -> Mesh {
    let mut mesh = Mesh::default();
    let (x, z0, z1, h) = (HALF, FRONT, BACK, HIGH);
    let up = [0.0, 1.0, 0.0];
    // The floor, overlaid with gold (6:30).
    mesh.quad(
        [-x, 0.0, z0],
        [x, 0.0, z0],
        [x, 0.0, z1],
        [-x, 0.0, z1],
        up,
        Material::Gold,
    );
    // The side walls, and the ceiling of cedar (6:9, 6:15).
    mesh.quad(
        [-x, 0.0, z1],
        [-x, 0.0, z0],
        [-x, h, z0],
        [-x, h, z1],
        [1.0, 0.0, 0.0],
        Material::Gold,
    );
    mesh.quad(
        [x, 0.0, z0],
        [x, 0.0, z1],
        [x, h, z1],
        [x, h, z0],
        [-1.0, 0.0, 0.0],
        Material::Gold,
    );
    mesh.quad(
        [-x, h, z0],
        [-x, h, z1],
        [x, h, z1],
        [x, h, z0],
        [0.0, -1.0, 0.0],
        Material::Cedar,
    );
    let mut z = z0 - 0.6;
    while z > z1 + 0.3 {
        mesh.cuboid([-x, h - 0.34, z - 0.17], [x, h, z + 0.17], Material::Cedar);
        z -= 1.2;
    }
    // The front wall, the Heikhal's side of the doorway.
    let (d, top) = (super::door_scene::HALF_WIDTH, super::door_scene::HEIGHT);
    let away = [0.0, 0.0, -1.0];
    mesh.quad(
        [-d, 0.0, z0],
        [-x, 0.0, z0],
        [-x, h, z0],
        [-d, h, z0],
        away,
        Material::Gold,
    );
    mesh.quad(
        [x, 0.0, z0],
        [d, 0.0, z0],
        [d, h, z0],
        [x, h, z0],
        away,
        Material::Gold,
    );
    mesh.quad(
        [d, top, z0],
        [-d, top, z0],
        [-d, h, z0],
        [d, h, z0],
        away,
        Material::Gold,
    );
    // The back wall, pierced by the doorway of the Devir.
    let [dd, dt] = DEVIR_DOOR;
    let toward = [0.0, 0.0, 1.0];
    mesh.quad(
        [-x, 0.0, z1],
        [-dd, 0.0, z1],
        [-dd, h, z1],
        [-x, h, z1],
        toward,
        Material::Gold,
    );
    mesh.quad(
        [dd, 0.0, z1],
        [x, 0.0, z1],
        [x, h, z1],
        [dd, h, z1],
        toward,
        Material::Gold,
    );
    mesh.quad(
        [-dd, dt, z1],
        [dd, dt, z1],
        [dd, h, z1],
        [-dd, h, z1],
        toward,
        Material::Gold,
    );
    // Its reveal and posts of olive wood (6:31).
    let back = z1 - REVEAL;
    mesh.quad(
        [-dd, 0.0, z1],
        [-dd, 0.0, back],
        [-dd, dt, back],
        [-dd, dt, z1],
        [1.0, 0.0, 0.0],
        Material::Wood,
    );
    mesh.quad(
        [dd, 0.0, back],
        [dd, 0.0, z1],
        [dd, dt, z1],
        [dd, dt, back],
        [-1.0, 0.0, 0.0],
        Material::Wood,
    );
    mesh.quad(
        [-dd, dt, z1],
        [-dd, dt, back],
        [dd, dt, back],
        [dd, dt, z1],
        [0.0, -1.0, 0.0],
        Material::Wood,
    );
    mesh.cuboid(
        [-dd - 0.22, 0.0, z1],
        [-dd, dt + 0.22, z1 + 0.05],
        Material::Gold,
    );
    mesh.cuboid(
        [dd, 0.0, z1],
        [dd + 0.22, dt + 0.22, z1 + 0.05],
        Material::Gold,
    );
    mesh.cuboid(
        [-dd - 0.22, dt, z1],
        [dd + 0.22, dt + 0.22, z1 + 0.05],
        Material::Gold,
    );
    // The Devir: a cube of twenty cubits behind its doorway, overlaid with
    // pure gold (6:20) — dark until the veil is drawn.
    let (b0, b1, s) = (back, DEVIR_BACK, 2.0 * HALF);
    mesh.quad(
        [-x, 0.0, b0],
        [x, 0.0, b0],
        [x, 0.0, b1],
        [-x, 0.0, b1],
        up,
        Material::Gold,
    );
    mesh.quad(
        [-x, 0.0, b1],
        [-x, 0.0, b0],
        [-x, s, b0],
        [-x, s, b1],
        [1.0, 0.0, 0.0],
        Material::Gold,
    );
    mesh.quad(
        [x, 0.0, b0],
        [x, 0.0, b1],
        [x, s, b1],
        [x, s, b0],
        [-1.0, 0.0, 0.0],
        Material::Gold,
    );
    mesh.quad(
        [-x, s, b0],
        [-x, s, b1],
        [x, s, b1],
        [x, s, b0],
        [0.0, -1.0, 0.0],
        Material::Gold,
    );
    mesh.quad(
        [-x, 0.0, b1],
        [x, 0.0, b1],
        [x, s, b1],
        [-x, s, b1],
        toward,
        Material::Gold,
    );
    // Chains of gold drawn across before the Devir (6:21): two, hanging.
    for (top, sag) in [(4.7_f32, 0.45_f32), (5.2, 0.5)] {
        const LINKS: usize = 18;
        let at = |i: usize| {
            let u = i as f32 / LINKS as f32 * 2.0 - 1.0;
            [u * (x - 0.05), top - sag * (1.0 - u * u), z1 + 0.14]
        };
        for i in 0..LINKS {
            mesh.tube(at(i), at(i + 1), 0.022, 0.022, Material::Gold);
        }
    }

    // The altar of gold: a chest, a rim, four horns, the incense's coals on
    // top (the shader lights them).
    let [ax, _, az] = ALTAR;
    let a = ALTAR_HALF;
    mesh.cuboid(
        [ax - a, 0.0, az - a],
        [ax + a, ALTAR_TOP, az + a],
        Material::Gold,
    );
    mesh.cuboid(
        [ax - a - 0.04, ALTAR_TOP - 0.07, az - a - 0.04],
        [ax + a + 0.04, ALTAR_TOP, az + a + 0.04],
        Material::Gold,
    );
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (cx, cz) = (ax + sx * (a - 0.05), az + sz * (a - 0.05));
        mesh.cuboid(
            [cx - 0.05, ALTAR_TOP, cz - 0.05],
            [cx + 0.05, ALTAR_TOP + 0.1, cz + 0.05],
            Material::Gold,
        );
    }

    // The table of the bread of the Presence, on the north side (Exodus
    // 40:22), with its twelve loaves in two rows of six (Leviticus 24:6).
    let (tx, tz, tw, tl, th) = (-1.55_f32, BACK + 4.2, 0.3_f32, 0.55_f32, 0.82_f32);
    mesh.cuboid(
        [tx - tw, th - 0.05, tz - tl],
        [tx + tw, th, tz + tl],
        Material::Gold,
    );
    mesh.cuboid(
        [tx - tw + 0.03, th - 0.16, tz - tl + 0.03],
        [tx + tw - 0.03, th - 0.05, tz + tl - 0.03],
        Material::Gold,
    );
    for (sx, sz) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (cx, cz) = (tx + sx * (tw - 0.04), tz + sz * (tl - 0.04));
        mesh.cuboid(
            [cx - 0.03, 0.0, cz - 0.03],
            [cx + 0.03, th - 0.05, cz + 0.03],
            Material::Gold,
        );
    }
    for row in [-1.0_f32, 1.0] {
        for k in 0..6 {
            let y = th + 0.055 * k as f32;
            let cz = tz + row * 0.25;
            mesh.cuboid(
                [tx - 0.2, y, cz - 0.2],
                [tx + 0.2, y + 0.05, cz + 0.2],
                Material::Linen,
            );
        }
    }

    for [mx, mz] in MENOROT {
        add_menorah(&mut mesh, mx, mz);
    }
    mesh
}

/// One lampstand of beaten gold: a stepped foot, a shaft with its knops, three
/// pairs of branches rising to the height of the shaft, seven lamps. Its
/// branches spread along the wall, so one walking the aisle sees each face on
/// as one passes it.
fn add_menorah(mesh: &mut Mesh, x: f32, z: f32) {
    let top = MENORAH_TOP;
    for (half, y0, y1) in [
        (0.17_f32, 0.0_f32, 0.05_f32),
        (0.11, 0.05, 0.12),
        (0.06, 0.12, 0.2),
    ] {
        mesh.cuboid(
            [x - half, y0, z - half],
            [x + half, y1, z + half],
            Material::Gold,
        );
    }
    mesh.tube([x, 0.2, z], [x, top, z], 0.028, 0.02, Material::Gold);
    for r in ARMS {
        mesh.cylinder([x, z], 0.04, top - r - 0.03, top - r + 0.02, Material::Gold);
        const SEGMENTS: usize = 7;
        let at = |i: usize, side: f32| {
            let t = std::f32::consts::FRAC_PI_2 * i as f32 / SEGMENTS as f32;
            [x, top - r * t.cos(), z + side * r * t.sin()]
        };
        for side in [-1.0_f32, 1.0] {
            for i in 0..SEGMENTS {
                mesh.tube(at(i, side), at(i + 1, side), 0.015, 0.015, Material::Gold);
            }
        }
    }
    for offset in [-ARMS[2], -ARMS[1], -ARMS[0], 0.0, ARMS[0], ARMS[1], ARMS[2]] {
        mesh.cylinder(
            [x, z + offset],
            0.034,
            top - 0.01,
            top + 0.04,
            Material::Gold,
        );
    }
}

/// The small flames: two crossed panes each, tagged with their lamp's number.
pub fn lamp_flames() -> Mesh {
    let mut mesh = Mesh::default();
    for (i, [x, y, z, half]) in lamps().into_iter().enumerate() {
        let tag = (LAMP_TAG + i) as f32;
        let (y0, y1) = (y - half * 0.6, y + half * 3.6);
        let mut pane = |a: [f32; 3], b: [f32; 3], c: [f32; 3], d: [f32; 3], n: [f32; 3]| {
            for p in [a, b, c, a, c, d] {
                mesh.data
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
    mesh
}

/// The scribe's chamber against the right wall of the court: plastered
/// walls on a stone footing, a ceiling of cedar beams, a door on the court,
/// a window on the hills, a table with an open scroll, a lamp and an
/// inkwell, a bench, jars and a shelf of scrolls.
pub fn lishkah() -> Mesh {
    let mut mesh = Mesh::default();
    let [x0, x1, z0, z1] = LISHKAH;
    let (t, h) = (0.3_f32, LISHKAH_HIGH);
    let [g0, g1] = LISHKAH_GATE;
    let door = [g0 + 0.1, g1 - 0.1];
    let door_top = 2.2;
    mesh.cuboid(
        [x0 - t, GROUND, z0 - t],
        [x1 + t, 0.0, z1 + t],
        Material::Dressed,
    );
    mesh.quad(
        [x0, 0.0, z0],
        [x0, 0.0, z1],
        [x1, 0.0, z1],
        [x1, 0.0, z0],
        [0.0, 1.0, 0.0],
        Material::Floor,
    );
    // The front wall, on the court, and its door.
    mesh.cuboid([x0 - t, 0.0, z0 - t], [x0, h, door[0]], Material::Plaster);
    mesh.cuboid([x0 - t, 0.0, door[1]], [x0, h, z1 + t], Material::Plaster);
    mesh.cuboid(
        [x0 - t, door_top, door[0]],
        [x0, h, door[1]],
        Material::Plaster,
    );
    mesh.cuboid(
        [x0 - t - 0.04, door_top, door[0] - 0.12],
        [x0 + 0.02, door_top + 0.16, door[1] + 0.12],
        Material::Cedar,
    );
    // The back wall and its window.
    let [wz, ww, w0, w1] = LISHKAH_WINDOW;
    mesh.cuboid([x1, 0.0, z0 - t], [x1 + t, h, wz - ww], Material::Plaster);
    mesh.cuboid([x1, 0.0, wz + ww], [x1 + t, h, z1 + t], Material::Plaster);
    mesh.cuboid([x1, 0.0, wz - ww], [x1 + t, w0, wz + ww], Material::Plaster);
    mesh.cuboid([x1, w1, wz - ww], [x1 + t, h, wz + ww], Material::Plaster);
    mesh.cuboid(
        [x1 - 0.06, w0 - 0.05, wz - ww - 0.08],
        [x1 + 0.02, w0, wz + ww + 0.08],
        Material::Cedar,
    );
    // The side walls, the roof, the beams.
    mesh.cuboid([x0 - t, 0.0, z0 - t], [x1 + t, h, z0], Material::Plaster);
    mesh.cuboid([x0 - t, 0.0, z1], [x1 + t, h, z1 + t], Material::Plaster);
    mesh.cuboid(
        [x0 - t - 0.1, h, z0 - t - 0.1],
        [x1 + t + 0.1, h + 0.22, z1 + t + 0.1],
        Material::Dressed,
    );
    let mut bx = x0 + 0.45;
    while bx < x1 - 0.2 {
        mesh.cuboid(
            [bx - 0.09, h - 0.2, z0],
            [bx + 0.09, h, z1],
            Material::Cedar,
        );
        // The beam's ends come through the side walls, as a builder lays
        // them: a row of dark heads under the eaves, outside.
        mesh.cuboid(
            [bx - 0.09, h - 0.2, z0 - t - 0.16],
            [bx + 0.09, h, z0 - t],
            Material::Cedar,
        );
        mesh.cuboid(
            [bx - 0.09, h - 0.2, z1 + t],
            [bx + 0.09, h, z1 + t + 0.16],
            Material::Cedar,
        );
        bx += 0.8;
    }

    // Outside, the plaster stops above a course of dressed stone, as on
    // every wall that rain splashes; a worn sill before the door.
    let course = 0.55;
    let proud = 0.05;
    mesh.cuboid(
        [x0 - t - proud, 0.0, z0 - t - proud],
        [x0 - t, course, door[0]],
        Material::Dressed,
    );
    mesh.cuboid(
        [x0 - t - proud, 0.0, door[1]],
        [x0 - t, course, z1 + t + proud],
        Material::Dressed,
    );
    mesh.cuboid(
        [x1 + t, 0.0, z0 - t - proud],
        [x1 + t + proud, course, z1 + t + proud],
        Material::Dressed,
    );
    mesh.cuboid(
        [x0 - t - proud, 0.0, z0 - t - proud],
        [x1 + t + proud, course, z0 - t],
        Material::Dressed,
    );
    mesh.cuboid(
        [x0 - t - proud, 0.0, z1 + t],
        [x1 + t + proud, course, z1 + t + proud],
        Material::Dressed,
    );
    mesh.cuboid(
        [x0 - t - 0.45, 0.0, door[0] - 0.1],
        [x0, 0.06, door[1] + 0.1],
        Material::Dressed,
    );

    // The table, the open scroll on it, the lamp, the inkwell.
    let (tx0, tx1, tz0, tz1, th) = (11.25_f32, 12.5_f32, 1.55_f32, 2.95_f32, 0.72_f32);
    mesh.cuboid([tx0, th - 0.06, tz0], [tx1, th, tz1], Material::Cedar);
    for (lx, lz) in [
        (tx0 + 0.06, tz0 + 0.06),
        (tx1 - 0.06, tz0 + 0.06),
        (tx0 + 0.06, tz1 - 0.06),
        (tx1 - 0.06, tz1 - 0.06),
    ] {
        mesh.cuboid(
            [lx - 0.04, 0.0, lz - 0.04],
            [lx + 0.04, th - 0.06, lz + 0.04],
            Material::Cedar,
        );
    }
    mesh.cuboid(
        [11.62, th, 1.82],
        [12.18, th + 0.004, 2.58],
        Material::Linen,
    );
    for sx in [11.6_f32, 12.2] {
        mesh.tube(
            [sx, th + 0.045, 1.76],
            [sx, th + 0.045, 2.64],
            0.045,
            0.045,
            Material::Linen,
        );
        mesh.tube(
            [sx, th + 0.045, 1.68],
            [sx, th + 0.045, 2.72],
            0.014,
            0.014,
            Material::Cedar,
        );
    }
    let [lx, _, lz] = LISHKAH_LAMP;
    mesh.tube(
        [lx + 0.1, th + 0.02, lz],
        [lx - 0.02, th + 0.03, lz],
        0.05,
        0.02,
        Material::Clay,
    );
    mesh.cylinder([12.32, 2.78], 0.035, th, th + 0.07, Material::Clay);

    // The bench along the left wall.
    mesh.cuboid(
        [9.65, 0.42, z0 + 0.08],
        [11.0, 0.48, z0 + 0.5],
        Material::Cedar,
    );
    for bx in [9.75_f32, 10.9] {
        mesh.cuboid(
            [bx - 0.05, 0.0, z0 + 0.12],
            [bx + 0.05, 0.42, z0 + 0.46],
            Material::Cedar,
        );
    }

    // Jars along the right wall, and a shelf of scrolls above them.
    for (jx, jz) in [(12.85_f32, 3.95_f32), (12.4, 4.0), (11.95, 3.95)] {
        // A storage jar, turned: a narrow foot, a full shoulder, a neck
        // and a rolled lip — the earthen vessel of Jeremiah 32:14.
        mesh.lathe(
            [jx, jz],
            &[
                (0.0, 0.0),
                (0.0, 0.07),
                (0.06, 0.11),
                (0.18, 0.15),
                (0.32, 0.155),
                (0.42, 0.12),
                (0.49, 0.075),
                (0.53, 0.065),
                (0.555, 0.08),
                (0.57, 0.075),
                (0.57, 0.0),
            ],
            Material::Clay,
        );
    }
    mesh.cuboid([10.2, 1.55, z1 - 0.32], [12.9, 1.6, z1], Material::Cedar);
    for k in 0..5 {
        let sx = 10.4 + 0.5 * k as f32;
        mesh.tube(
            [sx, 1.645, z1 - 0.3],
            [sx, 1.645, z1 - 0.04],
            0.045,
            0.045,
            Material::Linen,
        );
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::design::door_scene::{HALF_WIDTH, STRIDE};

    fn finite(mesh: &Mesh) -> bool {
        mesh.data.len().is_multiple_of(STRIDE * 3) && mesh.data.iter().all(|v| v.is_finite())
    }

    #[test]
    fn every_room_is_whole_triangles_of_finite_numbers() {
        for mesh in [heikhal(), lishkah(), lamp_flames(), veil_half()] {
            assert!(finite(&mesh));
            assert!(mesh.vertex_count() > 0);
        }
    }

    #[test]
    fn the_lampstands_leave_the_aisle_free_and_stand_in_the_heikhal() {
        for [x, z] in MENOROT {
            assert!(
                x.abs() - ARMS[2] > HALF_WIDTH + 0.5,
                "a lampstand in the aisle"
            );
            assert!(x.abs() + 0.2 < HALF);
            assert!(z < FRONT - 1.0 && z > ALTAR[2] + 1.0);
        }
        assert_eq!(MENOROT.iter().filter(|m| m[0] < 0.0).count(), 5);
    }

    #[test]
    fn seventy_lamps_and_the_scribes_burn_where_they_stand() {
        let all = lamps();
        for [x, y, z, _] in &all[..70] {
            assert!(MENOROT
                .iter()
                .any(|m| m[0] == *x && (z - m[1]).abs() <= ARMS[2] + 1e-4));
            assert!((y - MENORAH_TOP).abs() < 0.1);
        }
        let [x, _, z, _] = all[70];
        let [x0, x1, z0, z1] = LISHKAH;
        assert!(x > x0 && x < x1 && z > z0 && z < z1);
        // And each brazier of the great court its two tongues, over its coals.
        let braziers = super::super::parvis_scene::BRAZIERS;
        assert_eq!(all.len(), 71 + 2 * braziers.len());
        for (k, [x, y, z, _]) in all[71..].iter().enumerate() {
            let [bx, bz] = braziers[k / 2];
            assert!((x - bx).hypot(z - bz) < 0.3);
            assert_eq!(*y, super::super::parvis_scene::BRAZIER_TOP);
        }
    }

    #[test]
    fn the_gate_in_the_court_wall_faces_the_chamber_door() {
        let [g0, g1] = LISHKAH_GATE;
        let [_, _, z0, z1] = LISHKAH;
        assert!(g0 > z0 && g1 < z1);
        assert!((g1 - g0) > 1.0, "the gate must let the eye through");
    }

    #[test]
    fn the_veil_hangs_before_the_devir_and_draws_aside() {
        const { assert!(VEIL_Z > BACK && VEIL_Z < ALTAR[2] - ALTAR_HALF) };
        const { assert!(VEIL_HALF > DEVIR_DOOR[0], "the veil must cover its doorway") };
        // Closed, each half reaches the middle; open, it is gathered at the side.
        for side in [-1.0_f32, 1.0] {
            let reach = |open: f32| {
                let m = veil_model(side, open);
                m[12] + m[0] * 1.0
            };
            assert!(reach(0.0).abs() < 1e-4);
            assert!(reach(1.0).abs() > DEVIR_DOOR[0]);
        }
    }
}
