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
pub const SPINE: [[f32; 3]; 10] = [
    [10.6, 1.6, 2.2],
    [9.1, 1.6, 2.2],
    [7.6, 1.7, 2.7],
    // Past the pillar of the porch, not through it.
    [4.4, 1.7, 2.6],
    [0.0, 1.7, 1.3],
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
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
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
    /// The share spent turning on the spot at the end, when the room is to
    /// be faced the other way from the way one came.
    end_turn: f32,
    /// The homepage's view stands 5.6 m up, far out on the plain: no one
    /// walks there. A walk from it begins in the court, on foot, the view
    /// dissolving through the night into it; a walk to it ends there, and
    /// the night gives way to the view. `aerial_start` holds the view left.
    aerial_start: Option<Pose>,
    aerial_end: bool,
    /// The shares of the whole spent in each dissolve.
    dissolve_in: f32,
    dissolve_out: f32,
    /// Seconds.
    pub began: f64,
    pub duration: f64,
}

/// Where one stands in the court, on foot: at its front, to the right of
/// the altar and clear of its fire, facing the house.
pub const COURT_STAND: Pose = Pose {
    eye: [3.0, 1.7, 5.4],
    look: [0.4, 2.3, -2.0],
};

/// Seconds a dissolve through the night takes.
const DISSOLVE: f64 = 1.6;

/// Whether a pose is one no walker can hold.
fn aerial(pose: &Pose) -> bool {
    pose.eye[1] > 2.6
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

/// A gaze turned part of the way from `a` to `b`: the heading sweeps the
/// shorter way round — to `side` (+1 right) when the two are opposite — and
/// the pitch follows. A turn of the head, not a blend of two vectors, which
/// would sag through the middle.
fn turned(a: [f32; 3], b: [f32; 3], t: f32, side: f32) -> [f32; 3] {
    use std::f32::consts::{PI, TAU};
    let (ha, hb) = (heading(flat(a)), heading(flat(b)));
    let mut d = hb - ha;
    while d > PI {
        d -= TAU;
    }
    while d < -PI {
        d += TAU;
    }
    if (d.abs() - PI).abs() < 0.05 {
        d = PI * side;
    }
    let h = ha + d * t;
    let pitch = |v: [f32; 3]| v[1].clamp(-0.99, 0.99).asin();
    let p = pitch(a) + (pitch(b) - pitch(a)) * t;
    [h.sin() * p.cos(), p.sin(), -h.cos() * p.cos()]
}

/// The altars stand on the axis — the bronze one in the court, the golden
/// one before the veil — and nobody walks through an altar, nor through its
/// fire. A way that would is taken round it, on the right of whoever goes
/// in (Middot 2:2), which is also the left of whoever comes out.
fn around_the_altars(points: Vec<[f32; 3]>) -> Vec<[f32; 3]> {
    // Each altar, its reach, and how far beside it the way passes: the
    // bronze one burns high, the golden one only smokes.
    let altars = [
        (house::ALTAR_Z, house::ALTAR_HALF + 0.6, 1.05),
        (sanctuary::ALTAR[2], sanctuary::ALTAR_HALF + 0.45, 0.5),
    ];
    let mut points = points;
    for (z, half, beside) in altars {
        let inside = |p: [f32; 3]| p[0].abs() < half && (p[2] - z).abs() < half;
        let crosses = |a: [f32; 3], b: [f32; 3]| {
            (0..=48).any(|i| {
                let t = i as f32 / 48.0;
                inside([a[0] + (b[0] - a[0]) * t, 0.0, a[2] + (b[2] - a[2]) * t])
            })
        };
        // A point of the way that stands too near the altar is dropped
        // first — the way is taken round, not through its edge.
        let last = points.len() - 1;
        points = points
            .iter()
            .enumerate()
            .filter(|(i, p)| *i == 0 || *i == last || !inside(**p))
            .map(|(_, p)| *p)
            .collect();
        // Wide enough to pass the fire, narrow enough to keep off the
        // pillars of the porch.
        let side = half + beside;
        let mut k = 0;
        while k + 1 < points.len() {
            let (a, b) = (points[k], points[k + 1]);
            if !crosses(a, b) {
                k += 1;
                continue;
            }
            let y = (a[1] + b[1]) / 2.0;
            let mid = [side, y, z];
            let front = [side, y, z + half + 0.25];
            let back = [side, y, z - half - 0.25];
            let tries: [&[[f32; 3]]; 7] = [
                &[mid],
                &[back, mid],
                &[front, mid],
                &[mid, front],
                &[mid, back],
                &[back, mid, front],
                &[front, mid, back],
            ];
            let best = tries
                .iter()
                .filter(|detour| {
                    let mut way = vec![a];
                    way.extend_from_slice(detour);
                    way.push(b);
                    way.windows(2).all(|w| !crosses(w[0], w[1]))
                })
                .min_by(|x, y| {
                    let length = |d: &&&[[f32; 3]]| {
                        let mut way = vec![a];
                        way.extend_from_slice(d);
                        way.push(b);
                        path_length(&way)
                    };
                    length(x).total_cmp(&length(y))
                });
            match best {
                Some(detour) => {
                    for (j, p) in detour.iter().enumerate() {
                        points.insert(k + 1 + j, *p);
                    }
                    k += detour.len() + 1;
                }
                None => k += 1,
            }
        }
    }
    points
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
    // Already past the first point, towards the second — or reaching it
    // would be a long way round: skip it. The same at the other end.
    let roundabout = |p: [f32; 3], near: [f32; 3], next: [f32; 3]| {
        distance(p, next) < distance(near, next)
            || distance(p, near) + distance(near, next) > 1.35 * distance(p, next)
    };
    if points.len() >= 2 && roundabout(from, points[0], points[1]) {
        points.remove(0);
    }
    let n = points.len();
    if n >= 2 && roundabout(to, points[n - 1], points[n - 2]) {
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
        let aerial_start = aerial(&start).then_some(start);
        let aerial_end = aerial(&end);
        let start = if aerial_start.is_some() {
            COURT_STAND
        } else {
            start
        };
        let end = if aerial_end { COURT_STAND } else { end };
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
        let all = around_the_altars(all);
        let via: Vec<[f32; 3]> = all[1..all.len() - 1].to_vec();
        let length = path_length(&all);
        let walking = ((length / PACE) as f64).clamp(SHORTEST, LONGEST);
        // Is the room to be faced the other way from the way one arrives?
        // Then the eye stops, and turns round where it stands.
        let arriving = flat(sub(all[all.len() - 1], along(&all, 0.94)));
        let facing = flat(sub(end.look, end.eye));
        let end_turning = if length > 0.5 && dot(arriving, facing) < 0.2 {
            TURNING
        } else {
            0.0
        };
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
        let on_foot = turning + walking + end_turning;
        let into = if aerial_start.is_some() {
            DISSOLVE
        } else {
            0.0
        };
        let out = if aerial_end { DISSOLVE } else { 0.0 };
        let whole = into + on_foot + out;
        Walk {
            start,
            via,
            way,
            turn: (turning / on_foot) as f32,
            turn_side,
            end_turn: (end_turning / on_foot) as f32,
            aerial_start,
            aerial_end,
            dissolve_in: (into / whole) as f32,
            dissolve_out: (out / whole) as f32,
            began: now,
            duration: whole,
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
        let all = self.progress(now);
        // The dissolves: the view on one side of the night, the walker on
        // the other — a cut hidden in the dark, never a flight.
        if let Some(view) = self.aerial_start {
            if all < self.dissolve_in {
                return if all < self.dissolve_in / 2.0 {
                    view
                } else {
                    self.start
                };
            }
        }
        if self.aerial_end && all > 1.0 - self.dissolve_out {
            return if all < 1.0 - self.dissolve_out / 2.0 {
                COURT_STAND
            } else {
                end
            };
        }
        let end = if self.aerial_end { COURT_STAND } else { end };
        let whole = ((all - self.dissolve_in) / (1.0 - self.dissolve_in - self.dissolve_out))
            .clamp(0.0, 1.0);
        // The turn on the spot, the walk, and the turn at the end.
        let walk_share = 1.0 - self.turn - self.end_turn;
        let u = ((whole - self.turn) / walk_share).clamp(0.0, 1.0);
        let walking = self.duration * walk_share as f64;
        let eased = stride(u as f64 * walking, walking);
        let mut points = vec![self.start.eye];
        points.extend_from_slice(&self.via);
        points.push(end.eye);
        let eye = along(&points, eased);
        // Look where one goes, but keep the head level.
        let way_at = |at: f32| {
            let here = along(&points, at);
            let ahead = along(&points, (at + 0.04).min(1.0));
            let mut tangent = sub(ahead, here);
            if at >= 0.96 {
                tangent = sub(along(&points, 1.0), along(&points, 0.96));
            }
            tangent[1] *= 0.35;
            if dot(tangent, tangent) > 1e-6 {
                normalize(tangent)
            } else {
                normalize(sub(end.look, end.eye))
            }
        };
        let way = way_at(eased);
        let from = normalize(sub(self.start.look, self.start.eye));
        let to = normalize(sub(end.look, end.eye));
        let mut gaze = if self.turn > 0.0 && whole < self.turn {
            // Turning round where one stands, towards the way.
            turned(
                from,
                way_at(0.0),
                smoothstep(0.0, 1.0, whole / self.turn),
                self.turn_side,
            )
        } else if self.end_turn > 0.0 && whole > 1.0 - self.end_turn {
            // Arrived; turning round to face the room.
            let t = (whole - (1.0 - self.end_turn)) / self.end_turn;
            turned(way_at(1.0), to, smoothstep(0.0, 1.0, t), -self.turn_side)
        } else {
            let mut gaze = way;
            if self.turn == 0.0 {
                gaze = turned(from, gaze, smoothstep(0.0, 0.2, u), 1.0);
            }
            if self.end_turn == 0.0 {
                gaze = turned(gaze, to, smoothstep(0.75, 1.0, u), 1.0);
            }
            gaze
        };
        if self.way == Way::In && u > 0.0 && u < 1.0 {
            // Under each lintel, the eye goes up a little — not to the sky.
            let lintel =
                opening_near(eye[2], house::LEAF_PLANE).max(opening_near(eye[2], INNER_PLANE));
            gaze[1] += 0.14 * lintel;
        }
        if end.eye[2] < sanctuary::VEIL_Z {
            // Coming to the veil, one looks at what is behind it — round the
            // altar and under the doorway — and not at the wall one passes.
            let ark = normalize(sub(end.look, eye));
            let near = 1.0 - smoothstep(2.6, 4.8, eye[2] - sanctuary::VEIL_Z);
            gaze = turned(normalize(gaze), ark, near, 1.0);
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

    /// How much of the scene shows: dipping to the night and back through
    /// a dissolve, whole otherwise.
    pub fn shown(&self, now: f64) -> f32 {
        let all = self.progress(now);
        let dip = |t: f32| (2.0 * t - 1.0).abs().powf(0.8);
        if self.aerial_start.is_some() && all < self.dissolve_in {
            return dip(all / self.dissolve_in);
        }
        if self.aerial_end && all > 1.0 - self.dissolve_out {
            return dip((all - (1.0 - self.dissolve_out)) / self.dissolve_out);
        }
        1.0
    }

    /// When the page may come back over the scene: near the end of the
    /// walk, or — when it ends on the homepage's view — once the view is
    /// there, so the text never stands over the walker's court.
    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn reveal(&self) -> f32 {
        if self.aerial_end {
            1.0 - self.dissolve_out * 0.4
        } else {
            0.78
        }
    }

    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn done(&self, now: f64) -> bool {
        now - self.began >= self.duration
    }
}

/// Where the walk to the webapp ends, and the walk back from it begins: at the
/// doorway of the Devir, for a canvas of this aspect. From there the ark and
/// both great keruvim are seen whole, heads included.
///
/// The keruvim stand 3.6 m apart and 3.6 m high: a phone held upright, which
/// sees some forty degrees across, cannot hold them from the threshold. So the
/// eye stands back — as far as the frame needs and never nearer than the
/// threshold — and looks through the doorway, which still frames them
/// (24 December 2026).
pub fn devir(aspect: f32) -> Pose {
    let [x, _, z] = super::devir_scene::CENTRE;
    // The nearest stand that holds it all, and for it the aim — between the
    // keruvim's crowns and the ark's foot — that leaves the same margin above
    // and below. Where nothing holds, the farthest stand and a level aim.
    //
    // A landscape screen keeps the homepage's lens, whose vertical angle is
    // a degree short of a margin here: it gets the frame's very edge.
    let nearest = sanctuary::BACK + 0.18;
    for margin in [0.95, 0.995] {
        let mut z_eye = nearest;
        while z_eye <= FARTHEST + 1e-4 {
            for k in 0..=12 {
                let look = [x, 1.5 + 0.05 * k as f32, z];
                let eye = [0.0, 1.7, z_eye];
                if holds_the_devir(eye, look, aspect, margin) {
                    return Pose { eye, look };
                }
            }
            z_eye += 0.05;
        }
    }
    Pose {
        eye: [0.0, 1.7, FARTHEST],
        look: [x, 1.82, z],
    }
}

/// How far back the eye may stand: short of the altar of gold, which stands on
/// the axis before the veil, with room to pass it.
const FARTHEST: f32 = sanctuary::BACK + 1.3;

/// The points the Devir's frame must hold: the ark's front corners, and each
/// great keruv's crown — the top of what stands on its head, some 30 cm above
/// the crown itself —, shoulder and feet.
fn devir_marks() -> Vec<[f32; 3]> {
    use super::devir_scene::{ARK_HALF, CENTRE, COVER_TOP, GREAT_HIGH, GREAT_X, GREAT_Z};
    let front = CENTRE[2] + ARK_HALF[1];
    let mut marks = Vec::new();
    for s in [-1.0_f32, 1.0] {
        marks.push([s * ARK_HALF[0], 0.0, front]);
        marks.push([s * ARK_HALF[0], COVER_TOP, front]);
        marks.push([s * GREAT_X, GREAT_HIGH + 0.35, GREAT_Z]);
        marks.push([s * (GREAT_X + 0.3), 0.8 * GREAT_HIGH, GREAT_Z]);
        marks.push([s * GREAT_X, 0.0, GREAT_Z]);
    }
    marks
}

/// Whether every mark of the Devir falls inside the frame, with a margin.
fn holds_the_devir(eye: [f32; 3], look: [f32; 3], aspect: f32, margin: f32) -> bool {
    let vp = Pose { eye, look }.view_projection(aspect);
    devir_marks().into_iter().all(|m| {
        let v = [m[0], m[1], m[2], 1.0];
        let c: Vec<f32> = (0..4)
            .map(|row| (0..4).map(|k| vp[k * 4 + row] * v[k]).sum())
            .collect();
        c[3] > 0.0 && (c[0] / c[3]).abs() < margin && (c[1] / c[3]).abs() < margin
    })
}

/// Seconds one stands before the ark, before the webapp opens.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
pub const BEFORE_THE_ARK: f64 = 2.0;

/// The veil drawn aside and the light behind it, for an eye at `z`: shut and
/// dark far up the Heikhal, both whole as one goes through.
pub fn threshold(z: f32) -> (f32, f32) {
    let to_veil = z - sanctuary::VEIL_Z;
    (
        1.0 - smoothstep(1.3, 5.6, to_veil),
        // Full from a metre before the veil: the eye may stop there, on a
        // narrow screen (`devir`), and the Devir must be lit whole.
        1.0 - smoothstep(1.0, 5.0, to_veil),
    )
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

    #[test]
    fn the_ark_and_both_keruvim_fit_every_screen() {
        for aspect in [0.46, 0.56, 0.75, 1.0, 1.33, 1.6, 2.16, 2.4] {
            let pose = devir(aspect);
            assert!(
                holds_the_devir(pose.eye, pose.look, aspect, 0.995),
                "aspect {aspect}: eye at {:?}",
                pose.eye
            );
            // Seen through the doorway, not through its jambs or lintel.
            let [half, high] = sanctuary::DEVIR_DOOR;
            for m in devir_marks() {
                for plane in [sanctuary::BACK, sanctuary::BACK - house::REVEAL] {
                    let t = (pose.eye[2] - plane) / (pose.eye[2] - m[2]);
                    let x = pose.eye[0] + (m[0] - pose.eye[0]) * t;
                    let y = pose.eye[1] + (m[1] - pose.eye[1]) * t;
                    assert!(
                        x.abs() < half && y < high,
                        "aspect {aspect}: {m:?} hits the doorway"
                    );
                }
            }
        }
        // An iPad held upright sees it all from the threshold itself.
        assert_eq!(devir(0.75).eye[2], sanctuary::BACK + 0.18);
    }

    #[test]
    fn a_landscape_screen_keeps_the_homepage_lens() {
        for aspect in [1.33, 1.6, 2.16, 2.4] {
            assert_eq!(house::field(aspect), house::FIELD, "aspect {aspect}");
        }
    }

    #[test]
    fn a_narrow_screen_sees_at_least_twice_as_wide() {
        let across = |aspect: f32| 2.0 * ((house::field(aspect) / 2.0).tan() * aspect).atan();
        let before = 2.0 * ((house::FIELD / 2.0).tan() * 0.46).atan();
        assert!(
            across(0.46) > 2.0 * before,
            "{} vs {}",
            across(0.46),
            before
        );
        // An iPad held upright sees what a 4:3 screen sees across.
        let reference = 2.0 * ((house::FIELD / 2.0).tan() * 1.33).atan();
        assert!((across(0.75) - reference).abs() < 1e-4);
        // And the lens never opens past the cap.
        assert!(house::field(0.2) <= 1.35);
    }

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
        let court = house::pose_at(
            1.6,
            house::Shot {
                approach: 0.0,
                travel: 0.0,
                stop: -1.0,
                sway: [0.0; 2],
            },
        );
        let devir = devir(1.6);
        let mut poses = vec![court, devir];
        for room in [Room::Ulam, Room::Heikhal, Room::Lishkah] {
            poses.push(rest(room, 0.0));
            poses.push(rest(room, 1.0));
        }
        for from in &poses {
            for to in &poses {
                let (from, to) = (*from, *to);
                let walk = Walk::new(from, to, 0.0);
                for i in 0..=300 {
                    let eye = walk.at(walk.duration * i as f64 / 300.0, to).eye;
                    let altar = eye[0].abs() < house::ALTAR_HALF + 0.3
                        && (eye[2] - house::ALTAR_Z).abs() < house::ALTAR_HALF + 0.3;
                    assert!(!altar, "through the altar at {eye:?}");
                    let golden = eye[0].abs() < sanctuary::ALTAR_HALF + 0.25
                        && (eye[2] - sanctuary::ALTAR[2]).abs() < sanctuary::ALTAR_HALF + 0.25;
                    assert!(!golden, "through the golden altar at {eye:?}");
                    for side in [-1.0_f32, 1.0] {
                        let d = ((eye[0] - side * house::PILLAR_X).powi(2)
                            + (eye[2] - house::PILLAR_Z).powi(2))
                        .sqrt();
                        assert!(
                            d > house::PILLAR_RADIUS + 0.3,
                            "through a pillar at {eye:?}, {:?} → {:?}",
                            from.eye,
                            to.eye
                        );
                    }
                }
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
    fn the_veil_is_drawn_before_one_reaches_it() {
        assert_eq!(threshold(sanctuary::ALTAR[2] + 4.2), (0.0, 0.0));
        let (veil, _) = threshold(sanctuary::VEIL_Z + 1.2);
        assert_eq!(veil, 1.0, "one would walk into the cloth");
        for aspect in [0.46, 0.75, 1.6, 2.4] {
            assert_eq!(
                threshold(devir(aspect).eye[2]),
                (1.0, 1.0),
                "aspect {aspect}"
            );
        }
    }

    #[test]
    fn no_walk_flies_to_the_homepage_view() {
        let view = house::pose_at(
            1.6,
            house::Shot {
                approach: 0.0,
                travel: 0.0,
                stop: -1.0,
                sway: [0.0; 2],
            },
        );
        assert!(aerial(&view));
        for room in [Room::Ulam, Room::Heikhal, Room::Lishkah] {
            for (from, to) in [(view, rest(room, 0.0)), (rest(room, 0.0), view)] {
                let walk = Walk::new(from, to, 0.0);
                for i in 0..=400 {
                    let now = walk.duration * i as f64 / 400.0;
                    let eye = walk.at(now, to).eye;
                    // Either the view itself, or a walker's height: never between.
                    let at_view = distance(eye, view.eye) < 1e-3;
                    assert!(at_view || eye[1] < 2.0, "flying at {eye:?}");
                    if at_view && i > 0 && i < 400 {
                        // The cut happens in the dark.
                        let mid = walk.shown(now);
                        assert!(mid < 1.0, "a visible cut at {now}");
                    }
                }
            }
        }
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
