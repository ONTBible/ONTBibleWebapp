//! The great court before the house — le parvis.
//!
//! Every walk that leaves the temple comes out here, and there was nothing:
//! three steps, then the night (Gloire, 25 December 2026: « on voit le vide,
//! or normalement il y a le parvis »).
//!
//! « The great court round about had three courses of dressed stone, and a
//! course of cedar beams » (1 Kings 7:12) — that is its wall, all round. Along
//! it a portico of cedar on stone columns; a paved way from the steps to the
//! gate, which opens to the east; braziers on the way out.
//!
//! In the scene's frame: the house's door at the origin, the gate ahead of
//! whoever comes out of it, along `+z`.

use super::door_scene::{Material, Mesh, COURT_FRONT, GROUND};

/// Half the width of the court, its back, and its front, where the gate is.
pub const HALF: f32 = 17.0;
pub const BACK: f32 = -39.0;
pub const FRONT: f32 = 40.0;
/// The wall's three courses, and the beams laid on them.
const COURSE: f32 = 1.0;
const BEAMS: f32 = 0.34;
/// The gate: half its opening, the towers' outer edge, their height.
const GATE_HALF: f32 = 2.6;
const TOWER_OUT: f32 = 6.4;
const TOWER_HIGH: f32 = 7.2;
/// The portico's columns stand this far from the axis, one every `BAY`.
const COLONNADE: f32 = 14.2;
const BAY: f32 = 6.0;
const PORTICO_HIGH: f32 = 3.3;

/// The braziers of the court: along the colonnade, then by the gate.
pub const BRAZIERS: [[f32; 2]; 8] = [
    [-12.6, 10.0],
    [12.6, 10.0],
    [-12.6, 22.0],
    [12.6, 22.0],
    [-12.6, 34.0],
    [12.6, 34.0],
    [-4.6, 36.6],
    [4.6, 36.6],
];
/// The height of a brazier's coals.
pub const BRAZIER_TOP: f32 = GROUND + 1.3;

pub fn parvis() -> Mesh {
    let mut mesh = Mesh::default();
    paving(&mut mesh);
    for side in [-1.0_f32, 1.0] {
        wall_along_z(&mut mesh, side * HALF, BACK, FRONT);
        portico(&mut mesh, side);
        // The front wall, up to the gate's tower.
        let (a, b) = (side * TOWER_OUT, side * HALF);
        wall_along_x(&mut mesh, FRONT, a.min(b), a.max(b));
        tower(&mut mesh, side);
    }
    wall_along_x(&mut mesh, BACK, -HALF, HALF);
    // The gate's lintel, and the course that crowns it.
    let (z0, z1) = (FRONT - 0.7, FRONT + 0.9);
    let y = GROUND;
    mesh.cuboid(
        [-GATE_HALF - 0.3, y + 4.4, z0],
        [GATE_HALF + 0.3, y + 5.2, z1],
        Material::Dressed,
    );
    mesh.cuboid(
        [-GATE_HALF - 0.3, y + 5.2, z0 - 0.12],
        [GATE_HALF + 0.3, y + 5.45, z1 + 0.12],
        Material::Cedar,
    );
    mesh.cuboid(
        [-GATE_HALF - 0.3, y + 5.45, z0 + 0.1],
        [GATE_HALF + 0.3, y + 6.0, z1 - 0.1],
        Material::Wall,
    );
    for [x, z] in BRAZIERS {
        brazier(&mut mesh, x, z);
    }
    mesh
}

fn paving(mesh: &mut Mesh) {
    let up = [0.0, 1.0, 0.0];
    mesh.quad(
        [-HALF, GROUND, BACK],
        [HALF, GROUND, BACK],
        [HALF, GROUND, FRONT + 1.0],
        [-HALF, GROUND, FRONT + 1.0],
        up,
        Material::Floor,
    );
    // The way out: long slabs with a joint between them, a finger proud.
    let slab = 1.6;
    let mut z = COURT_FRONT + 1.5;
    while z < FRONT + 1.0 {
        for x in [-1.55_f32, 0.03] {
            mesh.cuboid(
                [x, GROUND, z],
                [x + 1.52, GROUND + 0.035, z + slab - 0.05],
                Material::Dressed,
            );
        }
        z += slab;
    }
}

/// Three courses, each a hand narrower than the one below, and the beams.
fn wall_along_z(mesh: &mut Mesh, x: f32, z0: f32, z1: f32) {
    for k in 0..3 {
        let y = GROUND + COURSE * k as f32;
        let t = 0.5 - 0.06 * k as f32;
        mesh.cuboid([x - t, y, z0], [x + t, y + COURSE, z1], Material::Wall);
    }
    let y = GROUND + 3.0 * COURSE;
    mesh.cuboid([x - 0.6, y, z0], [x + 0.6, y + BEAMS, z1], Material::Cedar);
}

fn wall_along_x(mesh: &mut Mesh, z: f32, x0: f32, x1: f32) {
    for k in 0..3 {
        let y = GROUND + COURSE * k as f32;
        let t = 0.5 - 0.06 * k as f32;
        mesh.cuboid([x0, y, z - t], [x1, y + COURSE, z + t], Material::Wall);
    }
    let y = GROUND + 3.0 * COURSE;
    mesh.cuboid([x0, y, z - 0.6], [x1, y + BEAMS, z + 0.6], Material::Cedar);
}

/// Columns, the beam they carry, and a flat roof of boards back to the wall.
fn portico(mesh: &mut Mesh, side: f32) {
    let x = side * COLONNADE;
    let y = GROUND;
    let mut z = BACK + 4.0;
    while z < FRONT - 1.0 {
        mesh.cuboid(
            [x - 0.34, y, z - 0.34],
            [x + 0.34, y + 0.24, z + 0.34],
            Material::Dressed,
        );
        mesh.cylinder(
            [x, z],
            0.23,
            y + 0.24,
            y + PORTICO_HIGH - 0.3,
            Material::Dressed,
        );
        mesh.cuboid(
            [x - 0.32, y + PORTICO_HIGH - 0.3, z - 0.32],
            [x + 0.32, y + PORTICO_HIGH, z + 0.32],
            Material::Dressed,
        );
        z += BAY;
    }
    let (z0, z1) = (BACK + 0.5, FRONT - 0.5);
    mesh.cuboid(
        [x - 0.2, y + PORTICO_HIGH, z0],
        [x + 0.2, y + PORTICO_HIGH + 0.36, z1],
        Material::Cedar,
    );
    let (a, b) = (x - side * 0.5, side * HALF);
    mesh.cuboid(
        [a.min(b), y + PORTICO_HIGH + 0.36, z0],
        [a.max(b), y + PORTICO_HIGH + 0.5, z1],
        Material::Cedar,
    );
}

fn tower(mesh: &mut Mesh, side: f32) {
    let y = GROUND;
    let across = |a: f32, b: f32| {
        let (a, b) = (side * a, side * b);
        (a.min(b), a.max(b))
    };
    let (x0, x1) = across(GATE_HALF, TOWER_OUT);
    mesh.cuboid(
        [x0, y, FRONT - 1.2],
        [x1, y + TOWER_HIGH, FRONT + 1.6],
        Material::Wall,
    );
    // A footing, a string course, and the parapet's teeth.
    mesh.cuboid(
        [x0 - 0.1, y, FRONT - 1.35],
        [x1 + 0.1, y + 0.5, FRONT + 1.75],
        Material::Dressed,
    );
    mesh.cuboid(
        [x0 - 0.1, y + TOWER_HIGH - 0.9, FRONT - 1.35],
        [x1 + 0.1, y + TOWER_HIGH - 0.65, FRONT + 1.75],
        Material::Dressed,
    );
    for k in 0..4 {
        let x = x0 + (x1 - x0) * (k as f32 + 0.15) / 4.0;
        let wide = (x1 - x0) / 4.0 * 0.62;
        for z in [FRONT - 1.2, FRONT + 1.2] {
            mesh.cuboid(
                [x, y + TOWER_HIGH, z],
                [x + wide, y + TOWER_HIGH + 0.55, z + 0.4],
                Material::Dressed,
            );
        }
    }
    // The leaf of the gate, thrown open against its tower.
    let (l0, l1) = across(GATE_HALF - 0.02, GATE_HALF - 0.18);
    mesh.cuboid(
        [l0, y + 0.06, FRONT - 3.3],
        [l1, y + 4.3, FRONT - 0.7],
        Material::Wood,
    );
    for h in [0.7_f32, 2.2, 3.7] {
        let (b0, b1) = across(GATE_HALF - 0.17, GATE_HALF - 0.21);
        mesh.cuboid(
            [b0, y + h, FRONT - 3.25],
            [b1, y + h + 0.14, FRONT - 0.75],
            Material::Bronze,
        );
    }
}

fn brazier(mesh: &mut Mesh, x: f32, z: f32) {
    let y = GROUND;
    mesh.lathe(
        [x, z],
        &[
            (0.34, y),
            (0.30, y + 0.08),
            (0.08, y + 0.16),
            (0.06, y + 0.55),
            (0.11, y + 0.62),
            (0.06, y + 0.7),
            (0.09, y + 0.94),
            (0.30, y + 1.06),
            (0.38, BRAZIER_TOP),
            (0.31, BRAZIER_TOP),
            (0.24, BRAZIER_TOP - 0.1),
            (0.0, BRAZIER_TOP - 0.08),
        ],
        Material::Bronze,
    );
}

#[cfg(test)]
mod tests {
    use super::super::sanctuary_scene::LISHKAH;
    use super::*;

    #[test]
    fn the_court_holds_the_house_and_the_scribe_s_chamber() {
        const { assert!(LISHKAH[1] + 0.3 < COLONNADE - 0.34) };
        // Behind the Devir: the wall never crosses the house.
        const { assert!(BACK < super::super::sanctuary_scene::DEVIR_BACK - 1.0) };
        let mesh = parvis();
        assert!(mesh.vertex_count() > 3_000);
        assert!(mesh.data.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn the_way_out_is_clear() {
        for [x, z] in BRAZIERS {
            assert!(x.abs() > 1.6 + 0.4, "a brazier on the way");
            assert!(x.abs() < COLONNADE - 0.7 && z < FRONT - 1.5);
        }
    }
}
