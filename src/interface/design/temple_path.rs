//! Where the camera goes when the page changes: one room of the temple per
//! page of the showcase, and a walk through the house between two of them
//! (Gloire, 24 December 2026).
//!
//! | page                     | room                                   |
//! |--------------------------|----------------------------------------|
//! | the homepage             | the court, then the Ulam as one scrolls |
//! | « Ce que l'ONT n'est pas » | the Ulam, looking out at the court     |
//! | « Le pourquoi »          | the Heikhal                             |
//! | the app                  | the scribe's chamber of the court      |
//! | the privacy page         | before the veil, which stays shut      |
//! | the terms                | under a pillar of the porch            |
//! | the support page         | at the brim of the sea                 |
//! | the accessibility page   | at the foot of the steps               |
//! | the webapp               | the Devir — the way out of the showcase |
//!
//! Every page has its own place, so every page is a real walk away from every
//! other (Gloire, 25 December 2026: « construis une transition pour vraiment
//! chaque page vers chaque page »). No walk is written down: it is the
//! shortest way through the waypoints that crosses neither wall nor altar.
//! The homepage's view, high before the house, is reached and left in the
//! same movement — down the way « Entrer » goes, through the altar's flames.
//!
//! Pure: no browser, no clock read here. The renderer passes the time.

use super::door_scene::{self as house, dot, normalize, smoothstep, sub, Pose};
use super::sanctuary_scene as sanctuary;

/// Which room of the temple a page stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Court,
    Ulam,
    Heikhal,
    Lishkah,
    Veil,
    Pillar,
    Sea,
    Steps,
}

impl Room {
    /// The room of a showcase path. Every page of the showcase has its own:
    /// two pages sharing one would leave no way to walk between them.
    pub fn of(path: &str) -> Room {
        let rest = path.trim_matches('/');
        let rest = rest.split_once('/').map_or("", |(_, r)| r);
        match rest {
            "why" => Room::Heikhal,
            "what-ont-is-not" => Room::Ulam,
            "app" => Room::Lishkah,
            "privacy" => Room::Veil,
            "terms" => Room::Pillar,
            "support" => Room::Sea,
            "accessibility" => Room::Steps,
            _ => Room::Court,
        }
    }
}

/// Where the camera rests in a room, `progress` down its page (0 → 1).
/// The court is the homepage's, whose camera is `door_scene::pose_at`: here
/// it only answers for a page that has no place of its own.
pub fn rest(room: Room, progress: f32) -> Pose {
    let p = progress.clamp(0.0, 1.0);
    let lerp = |a: f32, b: f32| a + (b - a) * p;
    match room {
        // Up the aisle, from the doors to a few steps before the veil, the
        // gaze drifting from one wall to the other as one reads.
        Room::Heikhal => {
            let z = lerp(-15.2, -24.4);
            let glance = (p * std::f32::consts::PI * 3.0).sin() * 0.9;
            Pose {
                eye: [0.0, 1.7, z],
                look: [glance, 1.95, z - 6.0],
            }
        }
        // Inside the porch, turned round: the court through the open door —
        // the house seen from within.
        Room::Ulam => {
            let z = lerp(-11.2, -4.0);
            Pose {
                eye: [0.0, 1.7, z],
                look: [0.0, 2.05, z + 8.0],
            }
        }
        // At the scribe's table, leaning in as one reads.
        Room::Lishkah | Room::Court => {
            let x = lerp(9.85, 10.45);
            Pose {
                eye: [x, 1.55, 2.05],
                look: [12.3, 0.95, 2.35],
            }
        }
        // Before the veil, which stays shut: what is behind it is not shown.
        Room::Veil => Pose {
            eye: [0.8, 1.7, lerp(-21.6, -22.4)],
            look: [0.0, lerp(1.9, 2.5), sanctuary::VEIL_Z],
        },
        // Under the pillar, the gaze climbing it from the shaft to the
        // capital: what is established.
        Room::Pillar => Pose {
            eye: [lerp(2.3, 2.5), 1.7, lerp(5.9, 5.3)],
            look: [house::PILLAR_X, lerp(2.3, 4.7), house::PILLAR_Z],
        },
        // Along the brim of the sea, where one washes.
        Room::Sea => {
            let [x, z] = house::SEA;
            Pose {
                eye: [lerp(-2.4, -4.2), 1.75, 5.9],
                look: [x, 1.3, z],
            }
        }
        // At the foot of the steps, then up them: the way in.
        Room::Steps => {
            let z = lerp(11.0, 8.4);
            Pose {
                eye: [0.0, eye_level(z), z],
                look: [0.0, lerp(2.4, 2.1), 0.0],
            }
        }
    }
}

/// The height of a standing eye before the house: on the court's floor, down
/// its three steps, or on the plain.
fn eye_level(z: f32) -> f32 {
    1.7 + house::GROUND * smoothstep(house::COURT_FRONT, house::COURT_FRONT + 1.7, z)
}

/// The pose, leaning a little with the pointer — less than on the homepage,
/// these rooms are smaller.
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

/// The places one goes through, on foot. Which of them a walk takes is not
/// written down: it is the shortest way that is `clear`.
const WAYPOINTS: [[f32; 3]; 24] = [
    // The scribe's chamber, its gate, and the court towards the house.
    [9.75, 1.6, 2.2],
    [8.5, 1.65, 2.2],
    [6.4, 1.7, 2.3],
    [3.9, 1.7, 2.8],
    // Before the door, and round the altar.
    [0.0, 1.7, 1.2],
    [1.9, 1.7, 1.75],
    [2.45, 1.7, 4.0],
    [2.2, 1.7, 6.2],
    [-1.9, 1.7, 1.75],
    [-2.4, 1.7, 4.0],
    [-2.2, 1.7, 6.2],
    // The head and the foot of the steps.
    [0.0, 1.62, 6.6],
    [0.0, 1.16, 8.8],
    // Through the door, down the Ulam, through its doors, up the Heikhal.
    [0.0, 1.65, -1.6],
    [0.0, 1.65, -6.5],
    [0.0, 1.65, -11.6],
    [0.0, 1.7, -15.0],
    [0.0, 1.7, -19.8],
    [0.0, 1.7, -24.4],
    // Round the altar of gold, on either side.
    [1.2, 1.7, -26.1],
    [-1.2, 1.7, -26.1],
    [1.1, 1.7, -27.0],
    [-1.1, 1.7, -27.0],
    [0.0, 1.7, -27.0],
];

/// Whether someone could stand at `p` — clear of the walls, the altars, the
/// pillars and the sea, with room for the shoulders.
fn standable([x, y, z]: [f32; 3]) -> bool {
    let round = |cx: f32, cz: f32, r: f32| (x - cx).hypot(z - cz) > r;
    let within = |low: f32, high: f32| z > low && z < high;
    // Over the altar is allowed at the height the homepage passes it.
    let altar = y < OVER_THE_ALTAR
        && x.abs() < house::ALTAR_HALF + 0.55
        && (z - house::ALTAR_Z).abs() < house::ALTAR_HALF + 0.55;
    let golden = x.abs() < sanctuary::ALTAR_HALF + 0.27
        && (z - sanctuary::ALTAR[2]).abs() < sanctuary::ALTAR_HALF + 0.27;
    let door = house::HALF_WIDTH - 0.2;
    let facade = within(-house::REVEAL - 0.1, 0.1) && x.abs() > door;
    let inner = within(sanctuary::FRONT - 0.1, -house::HALL_DEPTH + 0.1) && x.abs() > door;
    let hall = z < 0.0 && x.abs() > house::HALL_HALF - 0.4;
    let lampstands = z < sanctuary::FRONT && x.abs() > 2.1;
    let [g0, g1] = sanctuary::LISHKAH_GATE;
    let chamber = x > sanctuary::LISHKAH[0] - 0.5
        && x < sanctuary::LISHKAH[0] + 0.1
        && (z < g0 + 0.2 || z > g1 - 0.2);
    !(altar || golden || facade || inner || hall || lampstands || chamber)
        && round(house::PILLAR_X, house::PILLAR_Z, 0.78)
        && round(-house::PILLAR_X, house::PILLAR_Z, 0.78)
        && round(house::SEA[0], house::SEA[1], 2.1)
}

/// The height from which the altar is passed over, through its flames, and
/// not walked round.
const OVER_THE_ALTAR: f32 = house::ALTAR_TOP + 0.45;

/// Whether one can go straight from `a` to `b`. What stands against either
/// end is forgiven: a page may rest close to what it shows.
fn clear(a: [f32; 3], b: [f32; 3]) -> bool {
    let steps = (distance(a, b) / 0.05).ceil().max(1.0) as usize;
    let blocked: Vec<bool> = (0..=steps)
        .map(|i| !standable(mix(a, b, i as f32 / steps as f32)))
        .collect();
    let first = blocked.iter().position(|b| !b).unwrap_or(steps);
    let last = blocked.iter().rposition(|b| !b).unwrap_or(0);
    let forgiven = 0.6 / 0.05;
    first as f32 <= forgiven
        && (steps - last) as f32 <= forgiven
        && !blocked[first..=last.max(first)].iter().any(|b| *b)
}

/// The shortest clear way on foot from `a` to `b`, both ends included.
fn on_foot(a: [f32; 3], b: [f32; 3]) -> Vec<[f32; 3]> {
    let mut places = vec![a];
    places.extend_from_slice(&WAYPOINTS);
    places.push(b);
    let n = places.len();
    // One keeps to the right of what stands on the axis; short hops are
    // cheaper than one long one, so the aisles' waypoints are not skipped.
    let inward = b[2] < a[2];
    let cost = |i: usize, j: usize| {
        let d = distance(places[i], places[j]);
        let [x, _, z] = places[j];
        let wrong_side = z < sanctuary::FRONT && x != 0.0 && (x > 0.0) != inward;
        d + 0.01 * d * d + if wrong_side { 0.3 } else { 0.0 }
    };
    let mut best = vec![f32::INFINITY; n];
    let mut before = vec![0usize; n];
    let mut done = vec![false; n];
    best[0] = 0.0;
    while let Some(i) = (0..n)
        .filter(|&i| !done[i] && best[i].is_finite())
        .min_by(|&i, &j| best[i].total_cmp(&best[j]))
    {
        done[i] = true;
        if i == n - 1 {
            break;
        }
        for j in 1..n {
            if done[j] || best[i] + cost(i, j) >= best[j] || !clear(places[i], places[j]) {
                continue;
            }
            best[j] = best[i] + cost(i, j);
            before[j] = i;
        }
    }
    let mut way = vec![b];
    let mut at = n - 1;
    // Out of reach — a pose no page gives: straight there, as a last resort.
    while at != 0 && best[n - 1].is_finite() {
        at = before[at];
        way.push(places[at]);
    }
    if way.len() == 1 {
        way.push(a);
    }
    way.reverse();
    way
}

/// How far off the axis one walks indoors: to the right of the way, so going
/// in and coming out are two different walks.
const KEEP_RIGHT: f32 = 0.5;

fn keep_right(way: &mut [[f32; 3]]) {
    let n = way.len();
    for k in 1..n.saturating_sub(1) {
        let [x, _, z] = way[k];
        // The aisles' waypoints; and not the one between the altar of gold and
        // the veil, where there is no room to choose a side.
        if x == 0.0 && z < 1.0 && z > sanctuary::ALTAR[2] {
            let inward = way[k + 1][2] < way[k - 1][2];
            // Less of it where that would brush a door-post.
            for part in [1.0, 0.6, 0.3, 0.0] {
                way[k][0] = part * if inward { KEEP_RIGHT } else { -KEEP_RIGHT };
                if clear(way[k - 1], way[k]) && clear(way[k], way[k + 1]) {
                    break;
                }
            }
        }
    }
}

/// Whether a pose stands above the court — the homepage's view, or on its way
/// down from it.
fn aloft(p: [f32; 3]) -> bool {
    p[2] > 0.9 && p[1] > eye_level(p[2]) + 0.12
}

/// From the homepage's view down to the court, the way « Entrer » goes: over
/// the steps, through the altar's flames, to the threshold — or, for a place
/// on this side of the altar, only down to the steps.
fn coming_down(from: [f32; 3], to: [f32; 3]) -> Vec<[f32; 3]> {
    let this_side = to[2] > house::ALTAR_Z + 0.5 || to[0] < -2.0;
    let course: &[[f32; 3]] = if this_side && from[2] > 9.5 {
        &[[0.0, 3.6, 14.0], [0.0, 2.3, 10.5], [0.0, 1.62, 7.4]]
    } else {
        &[
            [0.0, 3.6, 14.0],
            [0.0, 2.35, 8.6],
            [0.0, 2.06, 5.0],
            [0.0, 2.0, 3.2],
            [0.0, 1.75, 1.6],
        ]
    };
    let mut way = vec![from];
    // Not past a place that lies on the way down.
    let short_of = if this_side { to[2] + 1.0 } else { f32::MIN };
    way.extend(
        course
            .iter()
            .filter(|p| p[2] < from[2] - 0.8 && (p[2] > short_of || to[2] < 7.0)),
    );
    way
}

/// From the foot of the steps up to the homepage's view: out over the plain,
/// climbing, and round until the house stands ahead again. One flight, always
/// forwards — nobody walks backwards here.
fn going_up(view: [f32; 3]) -> Vec<[f32; 3]> {
    let [x, y, z] = view;
    let foot = 8.8;
    let reach = (z - foot) / 13.2;
    [
        [0.9, 0.05, 2.4],
        [3.4, 0.18, 5.6],
        [6.9, 0.4, 9.6],
        [9.4, 0.62, 13.6],
        [10.1, 0.82, 17.4],
        [8.9, 0.94, 21.0],
        [6.2, 1.0, 23.2],
        [3.2, 1.02, 22.8],
        [1.1, 1.0, 20.2],
        [0.2, 1.0, 17.0],
    ]
    .iter()
    .map(|[dx, rise, dz]| {
        let low = eye_level(foot);
        [x + dx, low + (y - low) * rise, foot + dz * reach]
    })
    .chain([view])
    .collect()
}

/// Metres a second, on foot: someone walking, not a camera on rails (Gloire,
/// 24 December 2026: « marche beaucoup moins vite, une vitesse normale »).
const PACE: f32 = 1.4;
/// And aloft, between the homepage's view and the court: the pace of
/// « Entrer », which covers the same ground.
const FLIGHT: f32 = 6.2;
const SHORTEST: f64 = 1.8;
const LONGEST: f64 = 45.0;
/// Seconds to reach the walking pace, and to come to a stop.
const STRIDE: f64 = 1.1;
/// Seconds to turn round on the spot, before setting off or once arrived.
const TURNING: f64 = 1.2;
/// Seconds over which the eye's lift under a lintel comes and goes.
const LIFTING: f32 = 1.0;
/// Metres between two points of a path.
const GRAIN: f32 = 0.1;
/// Metres over which a corner is rounded.
const ROUNDING: f32 = 1.1;

fn pace_at(p: [f32; 3]) -> f32 {
    let up = p[1] - eye_level(p[2]);
    let outside = smoothstep(0.0, 1.5, p[2]);
    PACE + (FLIGHT - PACE) * smoothstep(0.0, 1.5, up) * outside
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

/// A line of steps `GRAIN` apart through `points`, its corners rounded. An
/// average of the points around never leaves the corner's inside, where a
/// spline would swing wide — into the altar.
fn rounded(points: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let mut line = vec![points[0]];
    for pair in points.windows(2) {
        let steps = (distance(pair[0], pair[1]) / GRAIN).ceil().max(1.0) as usize;
        line.extend((1..=steps).map(|i| mix(pair[0], pair[1], i as f32 / steps as f32)));
    }
    let n = line.len();
    // Wider aloft, where the turns are taken faster.
    let radius: Vec<usize> = line
        .iter()
        .enumerate()
        .map(|(i, p)| {
            // Tighter round the altar of gold, which leaves little room.
            let tight = 1.0 - 0.5 * smoothstep(24.6, 25.6, -p[2]);
            let r = ROUNDING * tight * pace_at(*p) / PACE;
            ((r / GRAIN) as usize).min(i).min(n - 1 - i)
        })
        .collect();
    for _ in 0..3 {
        let mut sums = vec![[0.0f64; 3]; n + 1];
        for i in 0..n {
            for k in 0..3 {
                sums[i + 1][k] = sums[i][k] + line[i][k] as f64;
            }
        }
        line = (0..n)
            .map(|i| {
                let (a, b) = (i - radius[i], i + radius[i] + 1);
                std::array::from_fn(|k| ((sums[b][k] - sums[a][k]) / (b - a) as f64) as f32)
            })
            .collect();
    }
    line
}

/// The share of the walk done at `t` of `total` seconds: a first step, then
/// a steady pace, then the last steps — not a glide that never settles into
/// a pace.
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

/// The horizontal part of a direction, normalised; ahead when there is none.
fn flat(d: [f32; 3]) -> [f32; 3] {
    let f = [d[0], 0.0, d[2]];
    if dot(f, f) < 1e-8 {
        [0.0, 0.0, -1.0]
    } else {
        normalize(f)
    }
}

/// The heading of a direction, in radians round the vertical.
fn heading(d: [f32; 3]) -> f32 {
    d[0].atan2(-d[2])
}

/// From one direction to another, turning round the vertical and never through
/// the ground or the sky — the way a head turns. `side` settles a half turn.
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

/// A walk from one pose to another, one room to the next — or down from the
/// homepage's view, or up to it: one movement, with no cut anywhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    start: Pose,
    end: Pose,
    path: Vec<[f32; 3]>,
    /// The seconds it takes to reach each point of the path at its pace.
    clock: Vec<f32>,
    /// Whether one goes towards the holy: under a lintel, the eye goes up.
    inward: bool,
    /// The share of the walk spent turning on the spot before setting off, and
    /// which way round.
    turn: f32,
    turn_side: f32,
    /// The share spent, once there, turning round to face the room.
    end_turn: f32,
    /// Ends on the homepage's view.
    up: bool,
    /// When it began and how long it takes, in seconds.
    pub began: f64,
    pub duration: f64,
}

impl Walk {
    /// The walk from `start` to `end`, begun at `now`.
    pub fn new(start: Pose, end: Pose, now: f64) -> Walk {
        let up = aloft(end.eye) && end.eye[1] > 2.6;
        let mut points = vec![start.eye];
        if up {
            // Already out before the house, on foot or on the way up: straight on.
            if start.eye[2] < 8.6 {
                points = on_foot(start.eye, [0.0, eye_level(8.8), 8.8]);
                keep_right(&mut points);
            }
            let flight = going_up(end.eye);
            let nearest = (0..flight.len())
                .min_by(|&i, &j| {
                    distance(start.eye, flight[i]).total_cmp(&distance(start.eye, flight[j]))
                })
                .unwrap_or(0);
            let skip = if points.len() == 1 { nearest + 1 } else { 0 };
            points.extend(flight.into_iter().skip(skip));
            if points.len() == 1 {
                points.push(end.eye);
            }
        } else if aloft(start.eye) {
            points = coming_down(start.eye, end.eye);
            let landed = points.pop().unwrap_or(start.eye);
            let mut rest = on_foot(landed, end.eye);
            keep_right(&mut rest);
            points.extend(rest);
        } else {
            points = on_foot(start.eye, end.eye);
            keep_right(&mut points);
        }
        points.dedup_by(|a, b| distance(*a, *b) < 1e-3);
        if points.len() == 1 {
            points.push(end.eye);
        }
        let path = rounded(&points);
        let mut clock = Vec::with_capacity(path.len());
        let mut elapsed = 0.0;
        clock.push(0.0);
        for pair in path.windows(2) {
            elapsed += distance(pair[0], pair[1]) / ((pace_at(pair[0]) + pace_at(pair[1])) / 2.0);
            clock.push(elapsed);
        }
        // Setting off and stopping take their time; between them, the pace
        // is the pace.
        let walking = (elapsed as f64 + STRIDE).clamp(SHORTEST, LONGEST);

        let mut walk = Walk {
            start,
            end,
            path,
            clock,
            inward: end.eye[2] < start.eye[2],
            turn: 0.0,
            turn_side: 1.0,
            end_turn: 0.0,
            up,
            began: now,
            duration: walking,
        };
        let length = walk.path.len() as f32 * GRAIN;
        // Behind one's back: turn round on the spot first, then walk.
        let from = flat(sub(start.look, start.eye));
        let first = flat(walk.ahead(0.0));
        let turning = if length > 0.5 && dot(from, first) < 0.2 {
            TURNING
        } else {
            0.0
        };
        walk.turn_side = if from[0] * first[2] - from[2] * first[0] > 0.0 {
            -1.0
        } else {
            1.0
        };
        // Arriving with one's back to what the room shows: turn round there,
        // at the end, and never walk the last steps backwards.
        let arriving = flat(walk.ahead((walk.path.len() - 1) as f32));
        let facing = flat(sub(end.look, end.eye));
        let end_turning = if length > 0.5 && dot(arriving, facing) < 0.2 {
            TURNING
        } else {
            0.0
        };
        let whole = turning + walking + end_turning;
        walk.turn = (turning / whole) as f32;
        walk.end_turn = (end_turning / whole) as f32;
        walk.duration = whole;
        walk
    }

    /// How far through the walk, 0 → 1, at `now`.
    pub fn progress(&self, now: f64) -> f32 {
        // Over the turn and the walk together.
        (((now - self.began) / self.duration) as f32).clamp(0.0, 1.0)
    }

    /// The point `at` steps along the path; beyond its end, straight on.
    fn point(&self, at: f32) -> [f32; 3] {
        let last = self.path.len() - 1;
        if at >= last as f32 {
            let back = last.saturating_sub(5);
            let on = normalize_or(sub(self.path[last], self.path[back]), [0.0; 3]);
            let beyond = (at - last as f32) * GRAIN;
            return std::array::from_fn(|k| self.path[last][k] + on[k] * beyond);
        }
        let i = at.max(0.0) as usize;
        mix(self.path[i], self.path[i + 1], at.max(0.0) - i as f32)
    }

    /// Where one looks while walking: some way ahead, the farther the faster,
    /// the head kept nearly level.
    fn ahead(&self, at: f32) -> [f32; 3] {
        let here = self.point(at);
        let reach = 1.7 * pace_at(here).min(3.5) / PACE;
        let mut way = sub(self.point(at + reach / GRAIN), here);
        way[1] *= 0.35;
        normalize_or(way, flat(sub(self.end.look, self.end.eye)))
    }

    /// The step reached after `share` of the walking time.
    fn step(&self, share: f32) -> f32 {
        let last = self.clock.len() - 1;
        let goal = share * self.clock[last];
        let i = self.clock.partition_point(|t| *t <= goal);
        if i == 0 {
            return 0.0;
        }
        if i > last {
            return last as f32;
        }
        let (a, b) = (self.clock[i - 1], self.clock[i]);
        (i - 1) as f32 + (goal - a) / (b - a).max(1e-6)
    }

    /// The pose at `now`, the end being where it is now — the page under
    /// the room may still be settling as one walks.
    pub fn at(&self, now: f64, end: Pose) -> Pose {
        let whole = self.progress(now);
        // The turn on the spot, the walk, and the turn at the end.
        let share = 1.0 - self.turn - self.end_turn;
        let u = ((whole - self.turn) / share).clamp(0.0, 1.0);
        let walking = self.duration * share as f64;
        let step = self.step(stride(u as f64 * walking, walking));
        let settling = smoothstep(0.55, 1.0, u);
        let drift = sub(end.eye, self.end.eye);
        let here = self.point(step);
        let eye: [f32; 3] = std::array::from_fn(|k| here[k] + drift[k] * settling);
        let from = normalize(sub(self.start.look, self.start.eye));
        let to = normalize(sub(end.look, end.eye));
        let mut gaze = if self.turn > 0.0 && whole < self.turn {
            // Turning round where one stands, towards the way.
            let t = smoothstep(0.0, 1.0, whole / self.turn);
            turned(from, self.ahead(0.0), t, self.turn_side)
        } else if self.end_turn > 0.0 && whole > 1.0 - self.end_turn {
            // Arrived; turning round to face the room.
            let t = (whole - (1.0 - self.end_turn)) / self.end_turn;
            turned(
                self.ahead(step),
                to,
                smoothstep(0.0, 1.0, t),
                -self.turn_side,
            )
        } else {
            let seconds = u * walking as f32;
            let left = walking as f32 - seconds;
            let mut gaze = self.ahead(step);
            if self.turn == 0.0 {
                let settle = 1.8_f32.min(walking as f32 * 0.4);
                gaze = turned(from, gaze, smoothstep(0.0, settle, seconds), 1.0);
            }
            if self.end_turn == 0.0 {
                let settle = 2.6_f32.min(walking as f32 * 0.6);
                gaze = turned(gaze, to, 1.0 - smoothstep(0.0, settle, left), 1.0);
            }
            gaze
        };
        if self.inward {
            // Under each lintel, the eye goes up a little — not to the sky.
            // It rises with the first steps and settles with the last: a page
            // may stand close to a door, and switched on or off at once the
            // lift was a jump of eight degrees (Gloire, 25 December 2026).
            let seconds = u * walking as f32;
            let underway = smoothstep(0.0, LIFTING, seconds)
                * smoothstep(0.0, LIFTING, walking as f32 - seconds);
            let lintel =
                opening_near(eye[2], house::LEAF_PLANE).max(opening_near(eye[2], INNER_PLANE));
            gaze[1] += 0.14 * lintel * underway;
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

    /// Whether the page now leads somewhere this walk does not: scrolled far
    /// down meanwhile, or restored where it was left. Another walk is needed.
    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn strays(&self, end: Pose) -> bool {
        distance(end.eye, self.end.eye) > 2.5
    }

    /// How much the walk itself lights the way, 0 at both ends: what it
    /// changes comes and goes within a step or two, never on one frame.
    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn under_way(&self, now: f64) -> f32 {
        let t = (now - self.began) as f32;
        let left = (self.began + self.duration - now) as f32;
        smoothstep(0.0, 1.4, t) * smoothstep(0.0, 1.4, left)
    }

    /// When the page may come back over the scene: some seconds before the
    /// end, or — when it ends on the homepage's view — once the house is
    /// ahead again, so the text never stands over the flight.
    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn reveal(&self) -> f32 {
        let before = if self.up { 1.4 } else { 2.4 };
        (1.0 - (before / self.duration) as f32).max(0.5)
    }

    #[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
    pub fn done(&self, now: f64) -> bool {
        now - self.began >= self.duration
    }
}

fn normalize_or(d: [f32; 3], otherwise: [f32; 3]) -> [f32; 3] {
    if dot(d, d) < 1e-8 {
        otherwise
    } else {
        normalize(d)
    }
}

/// How the fire sounds from where one stands: how loud, on which side, and how
/// much a wall takes off it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hearing {
    /// 0 → 1.
    pub loud: f32,
    /// −1 on the left, 1 on the right.
    pub side: f32,
    /// 0 in the open, 1 behind the house's walls.
    pub muffled: f32,
}

/// The altar's fire, and the small flames near by. It carries over the whole
/// court, dies away behind the house's walls, and the lampstands take over
/// from it in the Heikhal, the scribe's lamp in the chamber — a page is never
/// quite silent (Gloire, 25 December 2026: « le son du feu doit être
/// contextuel, son niveau aussi »).
pub fn hearing(pose: Pose) -> Hearing {
    let eye = pose.eye;
    let altar = [0.0, house::ALTAR_TOP + 0.5, house::ALTAR_Z];
    let indoors = smoothstep(0.0, 9.0, -eye[2]);
    let chamber = smoothstep(8.8, 10.0, eye[0]);
    let muffled = indoors.max(0.75 * chamber);
    let fire = (1.0 - 0.42 * smoothstep(2.5, 20.0, distance(eye, altar)))
        * (1.0 - 0.88 * indoors)
        * (1.0 - 0.6 * chamber);
    let nearest = sanctuary::lamps()
        .iter()
        .map(|[x, y, z, _]| distance(eye, [*x, *y, *z]))
        .fold(f32::INFINITY, f32::min);
    let lamps = 0.32 * (1.0 - smoothstep(0.8, 8.0, nearest));
    let ahead = flat(sub(pose.look, eye));
    let towards = flat(sub(altar, eye));
    // Full to one side only at a distance: over the coals, it is all round.
    let aside = smoothstep(0.8, 3.0, distance(eye, altar)) * (1.0 - 0.7 * muffled);
    Hearing {
        loud: (1.0 - (1.0 - fire) * (1.0 - lamps)).max(0.14),
        side: (towards[2] * -ahead[0] + towards[0] * ahead[2]) * -aside,
        muffled,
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

    const PAGES: [(&str, Room); 8] = [
        ("", Room::Court),
        ("why", Room::Heikhal),
        ("what-ont-is-not", Room::Ulam),
        ("app", Room::Lishkah),
        ("privacy", Room::Veil),
        ("terms", Room::Pillar),
        ("support", Room::Sea),
        ("accessibility", Room::Steps),
    ];

    fn homepage(aspect: f32, approach: f32, travel: f32, stop: f32) -> Pose {
        house::pose_at(
            aspect,
            house::Shot {
                approach,
                travel,
                stop,
                sway: [0.0; 2],
            },
        )
    }

    /// Everywhere a walk may start from or lead to: each page at its top and
    /// at its foot, the homepage from its view to its last stop, the inside
    /// « Entrer » leads to, and the Devir.
    fn places() -> Vec<(String, Pose)> {
        let mut all = Vec::new();
        for (page, room) in PAGES.into_iter().skip(1) {
            for p in [0.0, 0.5, 1.0] {
                all.push((format!("{page} at {p}"), rest(room, p)));
            }
        }
        for aspect in [0.46, 0.75, 1.6, 2.2] {
            all.push((format!("home {aspect}"), homepage(aspect, 0.0, 0.0, -1.0)));
        }
        all.push(("inside".into(), homepage(1.6, 1.0, 1.0, -1.0)));
        for stop in [0.0, 3.0, 6.0] {
            all.push((format!("stop {stop}"), homepage(1.6, 1.0, 1.0, stop)));
        }
        all.push(("devir".into(), devir(1.6)));
        all.push(("devir, phone".into(), devir(0.46)));
        all
    }

    #[test]
    fn every_page_has_its_own_place() {
        for (i, (page, room)) in PAGES.into_iter().enumerate() {
            assert_eq!(Room::of(&format!("/fr/{page}")), room);
            assert_eq!(Room::of(&format!("/he/{page}/")), room);
            for (_, other) in PAGES.into_iter().skip(i + 1) {
                assert_ne!(room, other);
            }
        }
    }

    #[test]
    fn every_page_is_a_walk_away_from_every_other() {
        for (from, a) in PAGES {
            for (to, b) in PAGES {
                if a == b {
                    continue;
                }
                let pose = |room| match room {
                    Room::Court => homepage(1.6, 0.0, 0.0, -1.0),
                    room => rest(room, 0.0),
                };
                let walk = Walk::new(pose(a), pose(b), 0.0);
                let length = walk.path.len() as f32 * GRAIN;
                assert!(length > 2.5, "/{from} → /{to}: {length} m");
                assert!(
                    walk.duration <= LONGEST + 2.0 * TURNING,
                    "/{from} → /{to}: {} s",
                    walk.duration
                );
            }
        }
    }

    #[test]
    fn no_walk_crosses_a_wall_an_altar_a_pillar_or_the_sea() {
        for (from, a) in places() {
            for (to, b) in places() {
                let walk = Walk::new(a, b, 0.0);
                let mut last = walk.at(0.0, b).eye;
                for i in 1..=400 {
                    let eye = walk.at(walk.duration * i as f64 / 400.0, b).eye;
                    let here = format!("{from} → {to} at {eye:?}");
                    assert!(eye.iter().all(|v| v.is_finite()), "{here}");
                    assert!(!walls_between(last, eye), "a wall: {here}");
                    let near = |x: f32, z: f32| (eye[0] - x).hypot(eye[2] - z);
                    let altar = eye[1] < house::ALTAR_TOP + 0.35
                        && eye[0].abs() < house::ALTAR_HALF + 0.3
                        && (eye[2] - house::ALTAR_Z).abs() < house::ALTAR_HALF + 0.3;
                    assert!(!altar, "the altar: {here}");
                    let golden = eye[0].abs() < sanctuary::ALTAR_HALF + 0.2
                        && (eye[2] - sanctuary::ALTAR[2]).abs() < sanctuary::ALTAR_HALF + 0.2;
                    assert!(!golden, "the altar of gold: {here}");
                    for side in [-1.0_f32, 1.0] {
                        let pillar = near(side * house::PILLAR_X, house::PILLAR_Z);
                        assert!(pillar > house::PILLAR_RADIUS + 0.3, "a pillar: {here}");
                    }
                    let sea = near(house::SEA[0], house::SEA[1]);
                    assert!(sea > 1.9, "the sea: {here}");
                    // Into the scribe's chamber by its gate only.
                    let [g0, g1] = sanctuary::LISHKAH_GATE;
                    let wall = sanctuary::LISHKAH[0];
                    if (last[0] - wall) * (eye[0] - wall) < 0.0 && eye[2] < 6.0 {
                        assert!(eye[2] > g0 + 0.15 && eye[2] < g1 - 0.15, "the gate: {here}");
                    }
                    last = eye;
                }
                let end = walk.at(walk.duration, b);
                assert!(distance(end.eye, b.eye) < 1e-3, "{from} → {to}");
                let facing = dot(
                    normalize(sub(end.look, end.eye)),
                    normalize(sub(b.look, b.eye)),
                );
                assert!(facing > 0.98, "{from} → {to} ends looking elsewhere");
            }
        }
    }

    #[test]
    fn no_walk_cuts_nor_goes_backwards_nor_spins() {
        for (from, a) in places() {
            for (to, b) in places() {
                // Within one page the camera follows the scroll, not a walk.
                if from.split(' ').next() == to.split(' ').next() {
                    continue;
                }
                let walk = Walk::new(a, b, 0.0);
                let dt = 1.0 / 30.0;
                let frames = (walk.duration / dt) as usize;
                let mut last = walk.at(0.0, b);
                assert!(distance(last.eye, a.eye) < 1e-2, "{from} → {to} jumps");
                for i in 1..=frames {
                    let pose = walk.at(i as f64 * dt, b);
                    let here = format!("{from} → {to} at {:.1} s, {:?}", i as f64 * dt, pose.eye);
                    let moved = sub(pose.eye, last.eye);
                    let speed = dot(moved, moved).sqrt() / dt as f32;
                    assert!(speed < FLIGHT * 1.15, "a cut ({speed} m/s): {here}");
                    let gaze = flat(sub(pose.look, pose.eye));
                    if speed > 0.3 {
                        let forwards = dot(flat(moved), gaze);
                        assert!(forwards > -0.35, "backwards ({forwards}): {here}");
                    }
                    let before = flat(sub(last.look, last.eye));
                    let turn = dot(before, gaze).clamp(-1.0, 1.0).acos().to_degrees() / dt as f32;
                    assert!(turn < 260.0, "it spins ({turn}°/s): {here}");
                    last = pose;
                }
            }
        }
    }

    #[test]
    fn leaving_the_homepage_goes_the_way_of_entrer() {
        let view = homepage(1.6, 0.0, 0.0, -1.0);
        for room in [Room::Heikhal, Room::Ulam, Room::Lishkah, Room::Veil] {
            let end = rest(room, 0.0);
            let walk = Walk::new(view, end, 0.0);
            let through_the_fire = (0..=600)
                .map(|i| walk.at(walk.duration * i as f64 / 600.0, end).eye)
                .any(|eye| house::burn_at(eye) > 0.3);
            assert!(through_the_fire, "{room:?} is reached round the altar");
        }
    }

    #[test]
    fn coming_back_to_the_homepage_ends_on_its_view() {
        for (page, room) in PAGES.into_iter().skip(1) {
            for aspect in [0.46, 1.6] {
                let view = homepage(aspect, 0.0, 0.0, -1.0);
                let walk = Walk::new(rest(room, 1.0), view, 0.0);
                assert!(walk.up, "{page}");
                // The house is ahead before the text comes back over it.
                let shown = walk.at(walk.duration * walk.reveal() as f64, view);
                assert!(shown.look[2] < shown.eye[2], "{page}: text over the flight");
            }
        }
    }

    #[test]
    fn a_walk_interrupted_anywhere_goes_on_from_there() {
        let places = places();
        for (from, a) in &places {
            for (to, b) in &places {
                let first = Walk::new(*a, *b, 0.0);
                for part in [0.3, 0.7] {
                    let here = first.at(first.duration * part, *b);
                    for (third, c) in places.iter().step_by(6) {
                        let next = Walk::new(here, *c, 0.0);
                        let set_off = next.at(0.0, *c).eye;
                        let arrived = next.at(next.duration, *c).eye;
                        assert!(
                            distance(set_off, here.eye) < 1e-2 && distance(arrived, c.eye) < 1e-2,
                            "{from} → {to}, turned to {third} at {part}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_page_that_settles_elsewhere_is_told() {
        let walk = Walk::new(rest(Room::Ulam, 0.0), rest(Room::Heikhal, 0.0), 0.0);
        assert!(!walk.strays(rest(Room::Heikhal, 0.1)));
        assert!(walk.strays(rest(Room::Heikhal, 1.0)));
    }

    #[test]
    fn the_fire_is_heard_from_everywhere_and_loudest_over_the_altar() {
        let over = hearing(Pose {
            eye: [0.0, 2.05, 4.0],
            look: [0.0, 2.0, -4.0],
        });
        assert!(over.loud > 0.97 && over.muffled == 0.0);
        for (place, pose) in places() {
            let h = hearing(pose);
            assert!(h.loud >= 0.14 && h.loud < over.loud, "{place}: {h:?}");
            assert!(h.side.abs() <= 1.0, "{place}: {h:?}");
        }
        // The court hears the altar; the chamber less; the Ulam less still.
        let loud = |room| hearing(rest(room, 0.0)).loud;
        assert!(loud(Room::Pillar) > loud(Room::Lishkah));
        assert!(loud(Room::Lishkah) > loud(Room::Ulam));
        // The Heikhal has its own lamps.
        assert!(loud(Room::Heikhal) > loud(Room::Ulam));
        // The altar stands to the right of whoever faces the sea from it, and
        // the walls take the edge off.
        let sea = hearing(Pose {
            eye: [-2.4, 1.75, 4.0],
            look: [-2.4, 1.7, -4.0],
        });
        assert!(sea.side > 0.3, "{sea:?}");
        assert!(hearing(rest(Room::Heikhal, 0.0)).muffled > 0.9);
    }

    #[test]
    fn a_walk_keeps_a_walker_s_pace() {
        // At a walking pace: some fifteen seconds across the court, not three.
        let long = Walk::new(rest(Room::Lishkah, 0.0), rest(Room::Heikhal, 1.0), 0.0);
        assert!(long.duration > 15.0, "{}", long.duration);
        let indoors = Walk::new(rest(Room::Heikhal, 0.0), rest(Room::Veil, 0.0), 0.0);
        let pace = indoors.path.len() as f32 * GRAIN / indoors.duration as f32;
        assert!(pace < PACE * 1.05, "{pace}");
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
        assert!(inward.inward && !outward.inward);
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
        assert!(outward.turn > 0.0);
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

    /// Every walk, from every page to every other, drawn at 120 frames a
    /// second: no frame turns the gaze much more than the frames around it.
    /// The lift under a lintel, switched on and off at once, was a jump of
    /// eight degrees out of the scribe's chamber and into « Entrer »
    /// (Gloire, 25 December 2026: « il y a un saut »).
    #[test]
    fn no_walk_jumps_from_one_frame_to_the_next() {
        let court = |aspect: f32, inside: bool| {
            let through = if inside { 1.0 } else { 0.0 };
            house::pose_at(
                aspect,
                house::Shot {
                    approach: through,
                    travel: through,
                    stop: -1.0,
                    sway: [0.0, 0.0],
                },
            )
        };
        let gaze = |p: Pose| normalize(sub(p.look, p.eye));
        let degrees = |a: [f32; 3], b: [f32; 3]| dot(a, b).clamp(-1.0, 1.0).acos().to_degrees();
        let rooms = [
            Room::Lishkah,
            Room::Heikhal,
            Room::Ulam,
            Room::Veil,
            Room::Pillar,
            Room::Sea,
            Room::Steps,
        ];
        let frame = 1.0 / 120.0;
        for aspect in [0.46, 1.6] {
            let mut places = vec![court(aspect, false), court(aspect, true), devir(aspect)];
            places.extend(rooms.iter().map(|room| rest(*room, 0.0)));
            for (i, a) in places.iter().enumerate() {
                for (j, b) in places.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    let walk = Walk::new(*a, *b, 0.0);
                    let frames = (walk.duration / frame).ceil() as usize + 2;
                    let mut poses = vec![*a];
                    poses.extend((0..=frames).map(|k| walk.at(k as f64 * frame, *b)));
                    poses.extend([*b, *b]);
                    let turns: Vec<f32> = poses
                        .windows(2)
                        .map(|p| degrees(gaze(p[0]), gaze(p[1])))
                        .collect();
                    for k in 1..turns.len() - 1 {
                        let kink = turns[k] - 0.5 * (turns[k - 1] + turns[k + 1]);
                        assert!(
                            kink.abs() < 0.25,
                            "aspect {aspect}, place {i} → {j}: {kink:.2}° at frame {k} of {}",
                            turns.len()
                        );
                    }
                }
            }
        }
    }
}
