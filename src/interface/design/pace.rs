//! How sharp the temple is drawn, decided by how fast it comes out.
//!
//! The scene was shaded at one resolution for every device: right on a Mac,
//! too much for a phone, which then dropped frames all along the scroll
//! (Gloire, 25 December 2026). No list of devices can settle that — the same
//! phone slows down once warm. So the frames themselves decide: when they come
//! out slowly the scene is drawn smaller, and the last pass, always at full
//! size, stretches it back under the haze and the grain.
//!
//! Pure: it only ever sees the time between two frames, and the tests play
//! whole devices through it.

/// The sides of the scene, as parts of the canvas's own. Each step shades
/// about a third fewer pixels than the one above.
const SCALES: [f64; 5] = [1.0, 0.82, 0.67, 0.55, 0.45];

/// Frames judged together, in seconds and at least so many: counted in frames
/// alone, the slowest phones would be the last helped. Their median is what
/// counts: a single long frame — an image decoded, a page mounted — says
/// nothing about the scene.
const WINDOW: f64 = 0.6;
const ENOUGH: usize = 8;

/// Seconds let through after a change, while new render targets settle.
const SETTLE: f64 = 0.15;

/// And after the start, where hydration and the textures' upload weigh.
const WARM_UP: f64 = 1.5;

/// Slower than this between two frames, the eye sees the scroll catch.
const SLOW: f64 = 1.0 / 50.0;

/// A pause, not a slow frame: a hidden tab, a page left and come back to.
const PAUSE: f64 = 0.25;

/// A step down must gain at least this much to count as one that helped.
const GAIN: f64 = 0.92;

/// Steps in a row that change nothing before the pixels are cleared of blame.
/// Three, because a display only shows whole refreshes: the first steps can
/// save real work and still land on the same refresh.
const VAIN: usize = 3;

/// Smooth windows before trying one step sharper, once.
const PATIENCE: usize = 15;

#[derive(Debug, Clone)]
pub struct Pace {
    level: usize,
    frames: Vec<f64>,
    /// Seconds still let through before judging again.
    skip: f64,
    /// The median before the last step down, and the vain steps so far.
    before: Option<f64>,
    vain: usize,
    smooth: usize,
    /// A step up is being tried; and once one has failed, none is again.
    trying: bool,
    settled: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            level: 0,
            frames: Vec::new(),
            skip: WARM_UP,
            before: None,
            vain: 0,
            smooth: 0,
            trying: false,
            settled: false,
        }
    }
}

impl Pace {
    /// The side of the scene, as a part of the canvas's.
    pub fn scale(&self) -> f64 {
        SCALES[self.level]
    }

    /// Takes the seconds since the frame before.
    pub fn frame(&mut self, dt: f64) {
        if dt <= 0.0 || dt > PAUSE {
            self.frames.clear();
            self.skip = self.skip.max(SETTLE);
            return;
        }
        if self.skip > 0.0 {
            self.skip -= dt;
            return;
        }
        self.frames.push(dt);
        if self.frames.len() < ENOUGH || self.frames.iter().sum::<f64>() < WINDOW {
            return;
        }
        self.frames.sort_by(f64::total_cmp);
        let median = self.frames[self.frames.len() / 2];
        self.frames.clear();
        self.judge(median);
    }

    fn judge(&mut self, median: f64) {
        if median <= SLOW {
            self.before = None;
            self.vain = 0;
            self.trying = false;
            self.smooth += 1;
            if self.smooth >= PATIENCE && self.level > 0 && !self.settled {
                self.trying = true;
                self.go(self.level - 1);
            }
            return;
        }
        self.smooth = 0;
        if self.trying {
            // It was one step too many: back, for good.
            self.trying = false;
            self.settled = true;
            self.go(self.level + 1);
            return;
        }
        // Taken, so that only a step just made is judged: at the last level
        // nothing changes any more, and that is not a step in vain.
        match self.before.take() {
            Some(before) if median > before * GAIN => self.vain += 1,
            _ => self.vain = 0,
        }
        if self.vain >= VAIN {
            // Smaller changed nothing: a phone saving its battery shows thirty
            // frames a second whatever is drawn. Blurring it buys nothing.
            self.settled = true;
            self.vain = 0;
            self.go(self.level.saturating_sub(VAIN));
            self.skip = f64::INFINITY;
            return;
        }
        if self.level + 1 < SCALES.len() {
            self.before = Some(median);
            self.go(self.level + 1);
        }
    }

    fn go(&mut self, level: usize) {
        self.level = level;
        self.smooth = 0;
        self.skip = SETTLE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays `seconds` of a device whose frame costs `fixed` plus `pixels` at
    /// full size, on a display that shows whole refreshes of `refresh`.
    fn play(pace: &mut Pace, seconds: f64, refresh: f64, fixed: f64, pixels: f64) -> f64 {
        let (mut clock, mut last) = (0.0, refresh);
        while clock < seconds {
            let cost = fixed + pixels * pace.scale() * pace.scale();
            last = (cost / refresh).ceil().max(1.0) * refresh;
            clock += last;
            pace.frame(last);
        }
        last
    }

    const HZ60: f64 = 1.0 / 60.0;

    #[test]
    fn a_fast_machine_stays_sharp() {
        let mut pace = Pace::default();
        play(&mut pace, 60.0, 1.0 / 120.0, 0.001, 0.005);
        assert_eq!(pace.scale(), 1.0);
    }

    /// From barely too slow to more than twice, each is smooth within eight
    /// seconds, before a sharper size is ever tried — and none is
    /// drawn smaller than it needed to be.
    #[test]
    fn a_slow_phone_ends_smooth() {
        for pixels in [0.018, 0.022, 0.028, 0.036, 0.050] {
            let mut pace = Pace::default();
            let last = play(&mut pace, 8.0, HZ60, 0.003, pixels);
            assert!(last <= SLOW, "{pixels} : {last} à {}", pace.scale());
        }
        let mut pace = Pace::default();
        play(&mut pace, 8.0, HZ60, 0.003, 0.018);
        assert_eq!(pace.scale(), SCALES[1]);
    }

    /// Low Power Mode: thirty frames a second whatever is drawn.
    #[test]
    fn a_capped_display_is_not_blurred_for_nothing() {
        let mut pace = Pace::default();
        play(&mut pace, 30.0, 1.0 / 30.0, 0.002, 0.004);
        assert_eq!(pace.scale(), 1.0);
    }

    /// A load that passes: the scene comes back sharp, step by step.
    #[test]
    fn it_sharpens_again_once_the_load_has_passed() {
        let mut pace = Pace::default();
        play(&mut pace, 8.0, HZ60, 0.003, 0.028);
        assert!(pace.scale() < 1.0);
        play(&mut pace, 60.0, HZ60, 0.001, 0.005);
        assert_eq!(pace.scale(), 1.0);
    }

    /// Too slow even at the smallest size: it stays there, where it is fastest.
    #[test]
    fn a_very_slow_phone_keeps_the_smallest_size() {
        let mut pace = Pace::default();
        play(&mut pace, 40.0, HZ60, 0.010, 0.200);
        assert_eq!(pace.scale(), SCALES[SCALES.len() - 1]);
    }

    /// On a phone that needs the smaller size, the sharper one is tried once
    /// and never again: the picture must not breathe.
    #[test]
    fn it_does_not_hunt() {
        let mut pace = Pace::default();
        play(&mut pace, 40.0, HZ60, 0.003, 0.028);
        let held = pace.scale();
        for _ in 0..120 {
            play(&mut pace, 1.0, HZ60, 0.003, 0.028);
            assert_eq!(pace.scale(), held);
        }
    }

    /// Coming back to a tab is a pause, not a slow frame.
    #[test]
    fn a_pause_is_not_slowness() {
        let mut pace = Pace::default();
        for _ in 0..200 {
            pace.frame(30.0);
            for _ in 0..30 {
                pace.frame(HZ60);
            }
        }
        assert_eq!(pace.scale(), 1.0);
    }
}
