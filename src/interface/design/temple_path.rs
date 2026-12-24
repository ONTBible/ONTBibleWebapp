//! Where the camera goes when the page changes: one room of the temple per
//! page of the showcase, and a walk through the house between two of them
//! (Gloire, 24 December 2026).
//!
//! | page                     | room                                   |
//! |--------------------------|----------------------------------------|
//! | the homepage             | the court, then the Ulam as one scrolls |
//! | « Ce que l'ONT n'est pas » | the Ulam, looking out at the court     |
//! | « Le pourquoi »          | the Heikhal                             |
//! | the app, the legal pages | the scribe's chamber of the court      |
//! | the webapp               | the Devir — the way out of the showcase |
//!
//! The walk follows a **spine**: the points one passes through to go from the
//! chamber, across the court, through the door, down the Ulam, through its
//! doors and up the Heikhal to the veil. A move takes the stretch of spine
//! between the two rooms, so the camera never goes through a wall.
//!
//! Pure: no browser, no clock read here. The renderer passes the time.

use super::door_scene::{self as house, dot, normalize, smoothstep, sub, Pose};
use super::sanctuary_scene as sanctuary;

/// A room of the house, as a page of the showcase stands in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Court,
    Ulam,
    Heikhal,
    Lishkah,
}

impl Room {
    /// The room a page stands in, from its path. Any path of the showcase
    /// has one; the court is where a page with no room of its own stands.
    pub fn of(path: &str) -> Room {
        let rest = path.trim_matches('/');
        let rest = rest.split_once('/').map_or("", |(_, r)| r);
        match rest {
            "why" => Room::Heikhal,
            "what-ont-is-not" => Room::Ulam,
            "app" | "privacy" | "terms" | "support" | "accessibility" => Room::Lishkah,
            _ => Room::Court,
        }
    }
}

/// The spine of the house, from the chamber to the veil.
pub const SPINE: [[f32; 3]; 9] = [
    [10.6, 1.6, 2.2],
    [9.1, 1.6, 2.2],
    [7.6, 1.7, 2.7],
    [0.0, 1.7, 2.0],
    [0.0, 1.65, -1.6],
    [0.0, 1.65, -11.6],
    [0.0, 1.7, -15.0],
    [0.0, 1.7, -24.6],
    [0.0, 1.75, sanctuary::VEIL_Z + 0.9],
];

/// Where the camera rests in a room, `progress` from the top of the page (0)
/// to its foot (1). The court's poses are the homepage's own
/// (`door_scene::pose_at`); this covers the others.
pub fn rest(room: Room, progress: f32) -> Pose {
    let p = progress.clamp(0.0, 1.0);
    let lerp = |a: f32, b: f32| a + (b - a) * p;
    match room {
        // Up the Heikhal as one reads, between the lampstands, towards the
        // veil; the gaze drifts to one side and the other.
        Room::Heikhal => {
            let z = lerp(-15.2, -24.4);
            let glance = (p * std::f32::consts::PI * 3.0).sin() * 0.9;
            Pose {
                eye: [0.0, 1.7, z],
                look: [glance, 1.95, z - 6.0],
            }
        }
        // Inside the Ulam, turned back towards the door: the court and its
        // fire beyond, what stays outside. One walks towards it as one reads.
        Room::Ulam => {
            let z = lerp(-11.2, -4.0);
            Pose {
                eye: [0.0, 1.7, z],
                look: [0.0, 2.05, z + 8.0],
            }
        }
        // In the chamber, by the door, looking at the table and the window.
        Room::Lishkah | Room::Court => {
            let x = lerp(9.85, 10.45);
            Pose {
                eye: [x, 1.55, 2.05],
                look: [12.3, 0.95, 2.35],
            }
        }
    }
}

/// The eye leaned with the pointer, the way the homepage leans it: sideways
/// across the gaze and a little up, never forward.
pub fn lean(pose: Pose, sway: [f32; 2]) -> Pose {
    let ahead = normalize(sub(pose.look, pose.eye));
    let right = normalize([-ahead[2], 0.0, ahead[0]]);
    let shift = [
        right[0] * sway[0] * 0.18,
        sway[1] * 0.12,
        right[2] * sway[0] * 0.18,
    ];
    let add = |a: [f32; 3]| [a[0] + shift[0], a[1] + shift[1], a[2] + shift[2]];
    Pose {
        eye: add(pose.eye),
        look: add(pose.look),
    }
}

/// Which way a walk goes, by the holiness of where it starts and ends.
///
/// Going in and coming out are two different walks, not one played
/// backwards (Gloire, 24 December 2026: « je veux vraiment un autre
/// déplacement »). Two rules of the house give the difference:
///
/// - **one goes in by the right and out by the left** (Mishnah Middot 2:2):
///   inside the house the walk keeps to the right of its own way, so going
///   in and coming out take the two sides of the aisle;
/// - **one always walks facing one's way**: coming out, the eye first turns
///   round where it stands — a beat of its own — then walks out; going in,
///   it looks up at each lintel it passes under. Never backwards (Gloire,
///   the same day: « personne ne marche à reculons »).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    In,
    Out,
    Across,
}

/// How holy the place of a point is: the court and its chamber, the Ulam,
/// the Heikhal and what lies past it.
fn holiness(p: [f32; 3]) -> u8 {
    if p[2] < INNER_PLANE - 0.2 {
        3
    } else if p[2] < house::LEAF_PLANE - 0.2 {
        2
    } else {
        1
    }
}

/// How far to the right of its way a walk keeps inside the house.
const KEEP_RIGHT: f32 = 0.5;

/// A walk from one pose to another, along the spine.
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    start: Pose,
    via: Vec<[f32; 3]>,
    pub way: Way,
    /// The share of the walk spent turning round on the spot first — when
    /// the way lies behind the eye — and the turn's direction (+1 right).
    turn: f32,
    turn_side: f32,
    /// Seconds.
    pub began: f64,
    pub duration: f64,
}

/// The pace of a walk, in metres a second — a person walking, not a camera
/// flying (Gloire, 24 December 2026: « une vitesse de marche normale ») —
/// and its bounds in seconds. The scene is drawn in metres: the eye at 1.7,
/// the Heikhal's door three high.
const PACE: f32 = 1.4;
const SHORTEST: f64 = 1.6;
const LONGEST: f64 = 45.0;
/// Seconds to set off or to come to a stop: the walk is at its pace between.
const STRIDE: f64 = 1.1;
/// Seconds to turn round on the spot.
const TURNING: f64 = 1.2;

/// How far along its way a walk of `total` seconds is at `t` seconds: at
/// its pace throughout, with a gathering at the start and a slowing at the
/// end — not an ease spread over the whole walk, which would hurry through
/// the middle at twice the pace.
fn stride(t: f64, total: f64) -> f32 {
    let ramp = STRIDE.min(total / 3.0);
    let t = t.clamp(0.0, total);
    let top = 1.0 / (total - ramp);
    let covered = if t < ramp {
        0.5 * top * t * t / ramp
    } else if t > total - ramp {
        let left = total - t;
        1.0 - 0.5 * top * left * left / ramp
    } else {
        top * (t - ramp / 2.0)
    };
    covered.clamp(0.0, 1.0) as f32
}

/// A direction laid flat and of unit length.
fn flat(d: [f32; 3]) -> [f32; 3] {
    let f = [d[0], 0.0, d[2]];
    if dot(f, f) < 1e-8 {
        [0.0, 0.0, -1.0]
    } else {
        normalize(f)
    }
}

/// The heading of a flat direction, 0 facing −z, growing to the right.
fn heading(d: [f32; 3]) -> f32 {
    d[0].atan2(-d[2])
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

fn nearest(p: [f32; 3]) -> usize {
    (0..SPINE.len())
        .min_by(|&i, &j| distance(p, SPINE[i]).total_cmp(&distance(p, SPINE[j])))
        .unwrap_or(0)
}

/// The spine's points between `from` and `to`, in walking order — without an
/// end point that would make the walk go back on itself.
fn stretch(from: [f32; 3], to: [f32; 3]) -> Vec<[f32; 3]> {
    let (a, b) = (nearest(from), nearest(to));
    let mut points: Vec<[f32; 3]> = if a <= b {
        SPINE[a..=b].to_vec()
    } else {
        SPINE[b..=a].iter().rev().copied().collect()
    };
    // Already past the first point, towards the second: skip it.
    if points.len() >= 2 && distance(from, points[1]) < distance(points[0], points[1]) {
        points.remove(0);
    }
    let n = points.len();
    if n >= 2 && distance(to, points[n - 2]) < distance(points[n - 1], points[n - 2]) {
        points.pop();
    }
    if points.len() == 1 && (distance(from, points[0]) < 1.0 || distance(to, points[0]) < 1.0) {
        points.clear();
    }
    points
}

fn catmull(p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], t: f32) -> [f32; 3] {
    let (t2, t3) = (t * t, t * t * t);
    let mut out = [0.0; 3];
    for k in 0..3 {
        out[k] = 0.5
            * (2.0 * p1[k]
                + (-p0[k] + p2[k]) * t
                + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t2
                + (-p0[k] + 3.0 * p1[k] - 3.0 * p2[k] + p3[k]) * t3);
    }
    out
}

/// A point at `s` (0 → 1 by length) along the smooth curve through `points`.
fn along(points: &[[f32; 3]], s: f32) -> [f32; 3] {
    const SAMPLES: usize = 24;
    let n = points.len();
    if n == 1 {
        return points[0];
    }
    let point = |seg: usize, t: f32| {
        let at = |i: isize| points[i.clamp(0, n as isize - 1) as usize];
        let i = seg as isize;
        catmull(at(i - 1), at(i), at(i + 1), at(i + 2), t)
    };
    // Lengths of the samples, to walk at an even pace.
    let mut table = Vec::with_capacity((n - 1) * SAMPLES + 1);
    let mut total = 0.0;
    let mut last = points[0];
    table.push((0, 0.0_f32, 0.0_f32));
    for seg in 0..n - 1 {
        for k in 1..=SAMPLES {
            let t = k as f32 / SAMPLES as f32;
            let p = point(seg, t);
            total += distance(last, p);
            last = p;
            table.push((seg, t, total));
        }
    }
    let goal = s.clamp(0.0, 1.0) * total;
    for pair in table.windows(2) {
        let ((_, _, l0), (seg, t1, l1)) = (pair[0], pair[1]);
        if goal <= l1 {
            let t0 = if pair[0].0 == seg { pair[0].1 } else { 0.0 };
            let f = if l1 > l0 {
                (goal - l0) / (l1 - l0)
            } else {
                0.0
            };
            return point(seg, t0 + (t1 - t0) * f);
        }
    }
    points[n - 1]
}

fn path_length(points: &[[f32; 3]]) -> f32 {
    points.windows(2).map(|w| distance(w[0], w[1])).sum()
}

impl Walk {
    /// A walk starting now from `start`, towards wherever `end` will be.
    pub fn new(start: Pose, end: Pose, now: f64) -> Walk {
        let mut via = stretch(start.eye, end.eye);
        // Keep to the right of the way, inside the house.
        let points: Vec<[f32; 3]> = std::iter::once(start.eye)
            .chain(via.iter().copied())
            .chain(std::iter::once(end.eye))
            .collect();
        for (k, point) in via.iter_mut().enumerate() {
            if point[2] > 1.0 {
                continue;
            }
            // Laid flat first: two points one above the other have no
            // ahead, and normalising nothing gives NaN.
            let ahead = flat(sub(points[k + 2], points[k]));
            let right = [-ahead[2], 0.0, ahead[0]];
            point[0] += right[0] * KEEP_RIGHT;
            point[2] += right[2] * KEEP_RIGHT;
        }
        let way = match holiness(end.eye).cmp(&holiness(start.eye)) {
            std::cmp::Ordering::Greater => Way::In,
            std::cmp::Ordering::Less => Way::Out,
            std::cmp::Ordering::Equal => Way::Across,
        };
        let mut all = vec![start.eye];
        all.extend_from_slice(&via);
        all.push(end.eye);
        let walking = ((path_length(&all) / PACE) as f64).clamp(SHORTEST, LONGEST);
        // Is the way behind? Then the eye turns round where it stands first.
        let from = flat(sub(start.look, start.eye));
        let first = flat(sub(along(&all, 0.05), start.eye));
        let behind = dot(from, first) < 0.2;
        let turning = if behind { TURNING } else { 0.0 };
        let turn_side = if from[0] * first[2] - from[2] * first[0] > 0.0 {
            -1.0
        } else {
            1.0
        };
        Walk {
            start,
            via,
            way,
            turn: (turning / (turning + walking)) as f32,
            turn_side,
            began: now,
            duration: walking + turning,
        }
    }

    /// How far through the walk, 0 → 1, at `now`.
    pub fn progress(&self, now: f64) -> f32 {
        // Over the turn and the walk together.
        (((now - self.began) / self.duration) as f32).clamp(0.0, 1.0)
    }

    /// The pose at `now`, the end being where it is now — the page under
    /// the room may still be settling as one walks.
    pub fn at(&self, now: f64, end: Pose) -> Pose {
        let whole = self.progress(now);
        // First the turn on the spot, then the walk.
        let u = ((whole - self.turn) / (1.0 - self.turn)).clamp(0.0, 1.0);
        let walking = self.duration * (1.0 - self.turn as f64);
        let eased = stride(u as f64 * walking, walking);
        let mut points = vec![self.start.eye];
        points.extend_from_slice(&self.via);
        points.push(end.eye);
        let eye = along(&points, eased);
        let ahead = along(&points, (eased + 0.04).min(1.0));
        let mut tangent = sub(ahead, eye);
        // Look where one goes, but keep the head level.
        tangent[1] *= 0.35;
        let way = if dot(tangent, tangent) > 1e-6 {
            normalize(tangent)
        } else {
            normalize(sub(end.look, end.eye))
        };
        let from = normalize(sub(self.start.look, self.start.eye));
        let to = normalize(sub(end.look, end.eye));
        let blend = |x: [f32; 3], y: [f32; 3], t: f32| {
            [
                x[0] + (y[0] - x[0]) * t,
                x[1] + (y[1] - x[1]) * t,
                x[2] + (y[2] - x[2]) * t,
            ]
        };
        let b = smoothstep(0.72, 1.0, u);
        let mut gaze = match self.way {
            // Turning round first, then walking out facing the way.
            Way::Out => blend(blend(from, way, smoothstep(0.0, 0.3, u)), to, b),
            Way::In | Way::Across => blend(blend(from, way, smoothstep(0.0, 0.22, u)), to, b),
        };
        if self.turn > 0.0 && whole < self.turn + 1e-6 {
            // Turning round: the heading sweeps from where the eye looked to
            // its way, the eye still.
            let t = smoothstep(0.0, 1.0, whole / self.turn);
            let a = heading(flat(from));
            let mut b = heading(flat(way));
            let mut d = b - a;
            while d > std::f32::consts::PI {
                d -= std::f32::consts::TAU;
            }
            while d < -std::f32::consts::PI {
                d += std::f32::consts::TAU;
            }
            if (d.abs() - std::f32::consts::PI).abs() < 0.05 {
                d = std::f32::consts::PI * self.turn_side;
            }
            b = a + d * t;
            gaze = [b.sin(), from[1] * (1.0 - t), -b.cos()];
        }
        if self.way == Way::In {
            // Under each lintel, the eye goes up.
            let lintel =
                opening_near(eye[2], house::LEAF_PLANE).max(opening_near(eye[2], INNER_PLANE));
            gaze[1] += 0.45 * lintel * smoothstep(1.0, 0.6, u).max(0.0);
        }
        if dot(gaze, gaze) < 1e-6 {
            gaze = to;
        }
        let gaze = normalize(gaze);
        let reach = 4.0;
        Pose {
            eye,
            look: [
                eye[0] + gaze[0] * reach,
                eye[1] + gaze[1] * reach,
                eye[2] + gaze[2] * reach,
            ],
        }
    }

    pub fn done(&self, now: f64) -> bool {
        now - self.began >= self.duration
    }
}

/// How open a pair of doors stands while the eye walks through it: shut far
/// from its plane, wide as the eye comes within a few steps.
pub fn opening_near(eye_z: f32, plane_z: f32) -> f32 {
    1.0 - smoothstep(1.6, 5.5, (eye_z - plane_z).abs())
}

/// The plane of the doors between the Ulam and the Heikhal.
pub const INNER_PLANE: f32 = -house::HALL_DEPTH + house::LEAF_PLANE;

#[cfg(test)]
mod tests {
    use super::*;

    fn walls_between(a: [f32; 3], b: [f32; 3]) -> bool {
        // Through the façade or the hall's far wall anywhere but a doorway.
        for plane in [0.0_f32, -house::HALL_DEPTH, sanctuary::BACK] {
            if (a[2] - plane) * (b[2] - plane) < 0.0 {
                let t = (plane - a[2]) / (b[2] - a[2]);
                let x = a[0] + (b[0] - a[0]) * t;
                let y = a[1] + (b[1] - a[1]) * t;
                if x.abs() > house::HALF_WIDTH - 0.15 || y > house::HEIGHT - 0.2 {
                    return true;
                }
            }
        }
        false
    }

    #[test]
    fn each_page_stands_in_its_room() {
        assert_eq!(Room::of("/fr"), Room::Court);
        assert_eq!(Room::of("/en/"), Room::Court);
        assert_eq!(Room::of("/fr/why"), Room::Heikhal);
        assert_eq!(Room::of("/he/what-ont-is-not"), Room::Ulam);
        for page in ["app", "privacy", "terms", "support", "accessibility"] {
            assert_eq!(Room::of(&format!("/fr/{page}")), Room::Lishkah);
        }
    }

    #[test]
    fn every_walk_goes_through_doorways_and_never_through_a_wall() {
        let rooms = [Room::Ulam, Room::Heikhal, Room::Lishkah];
        let mut poses: Vec<Pose> = rooms
            .iter()
            .flat_map(|&r| [rest(r, 0.0), rest(r, 1.0)])
            .collect();
        poses.push(house::pose_at(
            1.6,
            house::Shot {
                approach: 0.0,
                travel: 0.0,
                stop: -1.0,
                sway: [0.0; 2],
            },
        ));
        for stop in [-0.9_f32, 0.0, 3.0, 6.0] {
            poses.push(house::pose_at(
                1.6,
                house::Shot {
                    approach: 1.0,
                    travel: 1.0,
                    stop,
                    sway: [0.0; 2],
                },
            ));
        }
        for a in &poses {
            for b in &poses {
                let walk = Walk::new(*a, *b, 0.0);
                let mut last = walk.at(0.0, *b).eye;
                for i in 1..=200 {
                    let now = walk.duration * i as f64 / 200.0;
                    let eye = walk.at(now, *b).eye;
                    assert!(eye.iter().all(|v| v.is_finite()));
                    assert!(
                        !walls_between(last, eye),
                        "{a:?} → {b:?} crosses a wall at {eye:?}"
                    );
                    last = eye;
                }
                let end = walk.at(walk.duration, *b);
                assert!(distance(end.eye, b.eye) < 1e-3);
            }
        }
    }

    #[test]
    fn a_walk_keeps_clear_of_the_altar_and_the_pillars() {
        let from = rest(Room::Lishkah, 0.0);
        let to = rest(Room::Heikhal, 0.0);
        let walk = Walk::new(from, to, 0.0);
        for i in 0..=300 {
            let eye = walk.at(walk.duration * i as f64 / 300.0, to).eye;
            let altar = eye[0].abs() < house::ALTAR_HALF + 0.3
                && (eye[2] - house::ALTAR_Z).abs() < house::ALTAR_HALF + 0.3;
            assert!(!altar, "through the altar at {eye:?}");
            for side in [-1.0_f32, 1.0] {
                let d = ((eye[0] - side * house::PILLAR_X).powi(2)
                    + (eye[2] - house::PILLAR_Z).powi(2))
                .sqrt();
                assert!(
                    d > house::PILLAR_RADIUS + 0.3,
                    "through a pillar at {eye:?}"
                );
            }
        }
    }

    #[test]
    fn a_walk_takes_its_time_but_not_too_long() {
        let short = Walk::new(rest(Room::Heikhal, 0.0), rest(Room::Heikhal, 0.2), 0.0);
        assert!((short.duration - SHORTEST).abs() < 1e-9);
        let long = Walk::new(rest(Room::Lishkah, 0.0), rest(Room::Heikhal, 1.0), 0.0);
        assert!(long.duration <= LONGEST + TURNING && long.duration > SHORTEST);
        // At a walking pace: some fifteen seconds across the court, not three.
        assert!(long.duration > 12.0, "{}", long.duration);
    }

    #[test]
    fn a_walk_keeps_its_pace_between_setting_off_and_stopping() {
        let total = 20.0;
        let pace = |t: f64| (stride(t + 0.01, total) - stride(t, total)) / 0.01;
        let middle = pace(10.0);
        assert!((middle - pace(4.0)).abs() < 1e-4 && (middle - pace(16.0)).abs() < 1e-4);
        assert!(pace(0.1) < middle * 0.2 && pace(total - 0.1) < middle * 0.2);
        assert!(stride(0.0, total) == 0.0 && (stride(total, total) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn going_in_and_coming_out_are_two_walks() {
        let court = house::pose_at(
            1.6,
            house::Shot {
                approach: 0.0,
                travel: 0.0,
                stop: -1.0,
                sway: [0.0; 2],
            },
        );
        let heikhal = rest(Room::Heikhal, 0.0);
        let inward = Walk::new(court, heikhal, 0.0);
        let outward = Walk::new(heikhal, court, 0.0);
        assert_eq!(inward.way, Way::In);
        assert_eq!(outward.way, Way::Out);
        // Down the Ulam, the two take the two sides of the aisle.
        let side = |w: &Walk, end: Pose| {
            (0..=400)
                .map(|i| w.at(w.duration * i as f64 / 400.0, end))
                .find(|p| (p.eye[2] + 7.0).abs() < 0.3)
                .map(|p| p.eye[0])
                .unwrap_or(0.0)
        };
        let (a, b) = (side(&inward, heikhal), side(&outward, court));
        assert!(
            a * b < 0.0 && a.abs() > 0.2 && b.abs() > 0.2,
            "same side: {a} and {b}"
        );
        // It turns round on the spot before it moves.
        let turning = outward.at(outward.duration * outward.turn as f64 * 0.5, court);
        assert!(
            distance(turning.eye, heikhal.eye) < 1e-3,
            "it moved while turning"
        );
        assert!(inward.turn == 0.0);
        // Coming out, once turned round, the eye faces its way: never backwards.
        let walking = outward.at(outward.duration * 0.5, court);
        assert!(walking.look[2] > walking.eye[2], "it walks backwards");
    }

    #[test]
    fn doors_open_only_as_the_eye_comes_to_them() {
        assert!(opening_near(INNER_PLANE, INNER_PLANE) > 0.99);
        assert!(opening_near(INNER_PLANE + 8.0, INNER_PLANE) < 0.01);
    }
}
