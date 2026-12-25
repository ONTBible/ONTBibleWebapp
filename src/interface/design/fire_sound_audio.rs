//! The voice of the altar's fire, synthesised in the browser.
//!
//! No recording: a recording loops, and a loop of a few seconds is heard as a
//! loop within a minute. Here every sound is drawn from noise as it plays — a
//! low roar whose breath never repeats, a faint hiss, and crackles scheduled
//! at random, each one its own short burst through its own filter. Nothing to
//! download, nothing to license.
//!
//! The sound follows the eye through the temple, on every page and along
//! every walk (`temple_path::hearing`): loudest over the altar, on the side
//! the altar is on, far off and dulled behind the house's walls, where the
//! lamps near by take over.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    AudioBuffer, AudioContext, AudioContextState, BiquadFilterNode, BiquadFilterType, GainNode,
    StereoPannerNode,
};

/// What passes in the open, and what is left behind the house's walls, in
/// hertz.
const OPEN_AIR: f32 = 18_000.0;
const BEHIND_WALLS: f32 = 1_100.0;
/// The master level at its loudest. A fire heard, not a fire that covers the
/// page: the visitor came to read.
const LOUDEST: f32 = 0.5;
/// Crackles per second at full presence.
const CRACKLES: f64 = 9.0;
/// How far ahead crackles are scheduled, in seconds.
const AHEAD: f64 = 0.12;

/// The per-frame callback, kept so it can ask for the next frame.
type Tick = Closure<dyn FnMut(f64)>;

struct Fire {
    context: AudioContext,
    master: GainNode,
    /// The wall between the fire and the ear, and the side it burns on.
    wall: BiquadFilterNode,
    side: StereoPannerNode,
    roar: GainNode,
    crackles: Vec<AudioBuffer>,
    on: Cell<bool>,
    scheduled_until: Cell<f64>,
    seed: Cell<u32>,
    frame: RefCell<Option<Tick>>,
    running: Cell<bool>,
}

thread_local! {
    static FIRE: RefCell<Option<Rc<Fire>>> = const { RefCell::new(None) };
}

/// Turns the fire's voice on or off. The first call builds the graph; a
/// browser lets it sound only once the page has had a gesture, which turning
/// it on is.
pub fn set(on: bool) {
    let fire = FIRE.with(|cell| {
        if cell.borrow().is_none() && on {
            *cell.borrow_mut() = Fire::build().map(Rc::new);
            if let Some(fire) = cell.borrow().as_ref() {
                fire.listen();
            }
        }
        cell.borrow().clone()
    });
    let Some(fire) = fire else {
        return;
    };
    fire.on.set(on);
    if on {
        if fire.context.state() != AudioContextState::Running {
            let _ = fire.context.resume();
        }
        fire.wake();
    } else {
        let now = fire.context.current_time();
        let _ = fire.master.gain().set_target_at_time(0.0, now, 0.15);
        let context = fire.context.clone();
        // Let the level fall before the clock stops, or the sound is cut.
        let close = Closure::once_into_js(move || {
            let _ = context.suspend();
        });
        if let Some(window) = web_sys::window() {
            let _ = window
                .set_timeout_with_callback_and_timeout_and_arguments_0(close.unchecked_ref(), 600);
        }
    }
}

/// Asks the phone to play the fire as one plays music: by default the silent
/// switch mutes a page's sound, which is right for a sound nobody asked for —
/// and wrong for one the reader has just turned on. Safari alone has this
/// (`navigator.audioSession`); elsewhere nothing happens.
pub fn insist() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let session = js_sys::Reflect::get(&window.navigator(), &"audioSession".into());
    if let Ok(session) = session {
        if session.is_object() {
            let _ = js_sys::Reflect::set(&session, &"type".into(), &"playback".into());
        }
    }
}

impl Fire {
    fn build() -> Option<Self> {
        let context = AudioContext::new().ok()?;
        let rate = context.sample_rate();
        let master = context.create_gain().ok()?;
        master.gain().set_value(0.0);
        let wall = context.create_biquad_filter().ok()?;
        wall.set_type(BiquadFilterType::Lowpass);
        wall.frequency().set_value(OPEN_AIR);
        wall.q().set_value(0.5);
        let side = context.create_stereo_panner().ok()?;
        master.connect_with_audio_node(&wall).ok()?;
        wall.connect_with_audio_node(&side).ok()?;
        side.connect_with_audio_node(&context.destination()).ok()?;

        let mut seed = 0x0F1E_5EEDu32;
        let mut random = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };

        // Four seconds of noise, looped under two filters: long enough that
        // the filters' colour, not the loop, is what the ear follows.
        let length = (rate * 4.0) as u32;
        let noise = context.create_buffer(1, length, rate).ok()?;
        let samples: Vec<f32> = (0..length).map(|_| random() * 2.0 - 1.0).collect();
        noise.copy_to_channel(&samples, 0).ok()?;

        // The roar: brown-ish, below 500 Hz, and breathing.
        let roar = context.create_gain().ok()?;
        roar.gain().set_value(0.55);
        let low = context.create_biquad_filter().ok()?;
        low.set_type(BiquadFilterType::Lowpass);
        low.frequency().set_value(420.0);
        low.q().set_value(0.6);
        // The hiss: air through the flames, barely there.
        let hiss = context.create_gain().ok()?;
        hiss.gain().set_value(0.035);
        let high = context.create_biquad_filter().ok()?;
        high.set_type(BiquadFilterType::Highpass);
        high.frequency().set_value(3200.0);

        for (filter, gain) in [(&low, &roar), (&high, &hiss)] {
            let source = context.create_buffer_source().ok()?;
            source.set_buffer(Some(&noise));
            source.set_loop(true);
            // The two voices start at different points of the same noise, so
            // they do not move together.
            let offset = (random() * 3.5) as f64;
            source.connect_with_audio_node(filter).ok()?;
            filter.connect_with_audio_node(gain).ok()?;
            gain.connect_with_audio_node(&master).ok()?;
            source.start_with_when_and_grain_offset(0.0, offset).ok()?;
        }

        // A dozen crackles of different lengths: a sharp click that decays
        // into a short rustle, as wood splits and settles.
        let crackles = (0..12)
            .filter_map(|k| {
                let seconds = 0.006 + 0.004 * k as f32 + 0.02 * random();
                let n = (rate * seconds) as u32;
                let buffer = context.create_buffer(1, n, rate).ok()?;
                let decay = 4.0 + 6.0 * random();
                let data: Vec<f32> = (0..n)
                    .map(|i| {
                        let t = i as f32 / n as f32;
                        (random() * 2.0 - 1.0) * (-decay * t).exp()
                    })
                    .collect();
                buffer.copy_to_channel(&data, 0).ok()?;
                Some(buffer)
            })
            .collect();

        Some(Self {
            context,
            master,
            wall,
            side,
            roar,
            crackles,
            on: Cell::new(false),
            scheduled_until: Cell::new(0.0),
            seed: Cell::new(0x5EED_F1E5),
            frame: RefCell::new(None),
            running: Cell::new(false),
        })
    }

    /// Silence while the tab is hidden: a fire nobody watches need not burn.
    fn listen(self: &Rc<Self>) {
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let weak = Rc::downgrade(self);
        let on_visibility = Closure::<dyn Fn()>::new(move || {
            let (Some(fire), Some(document)) =
                (weak.upgrade(), web_sys::window().and_then(|w| w.document()))
            else {
                return;
            };
            if document.hidden() {
                let _ = fire.context.suspend();
            } else if fire.on.get() {
                let _ = fire.context.resume();
                fire.wake();
            }
        });
        let _ = document.add_event_listener_with_callback(
            "visibilitychange",
            on_visibility.as_ref().unchecked_ref(),
        );
        on_visibility.forget();
    }

    fn random(&self) -> f64 {
        let s = self
            .seed
            .get()
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.seed.set(s);
        (s >> 8) as f64 / (1u32 << 24) as f64
    }

    fn wake(self: &Rc<Self>) {
        if self.running.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        let tick = Closure::<dyn FnMut(f64)>::new(move |_now: f64| {
            let Some(fire) = weak.upgrade() else {
                return;
            };
            if fire.on.get() && fire.context.state() == AudioContextState::Running {
                fire.frame();
                fire.request();
            } else if fire.on.get() {
                // Waiting for the clock to start: keep asking.
                fire.request();
            } else {
                fire.running.set(false);
            }
        });
        *self.frame.borrow_mut() = Some(tick);
        self.request();
    }

    fn request(&self) {
        if let (Some(window), Some(tick)) = (web_sys::window(), self.frame.borrow().as_ref()) {
            let _ = window.request_animation_frame(tick.as_ref().unchecked_ref());
        }
    }

    fn frame(&self) {
        let now = self.context.current_time();
        // No temple drawn, no fire to hear.
        let heard = super::door_gl::standing().map(super::temple_path::hearing);
        let presence = heard.map_or(0.0, |h| h.loud);
        if let Some(h) = heard {
            let _ = self.side.pan().set_target_at_time(0.7 * h.side, now, 0.2);
            // By ear, evenly: halfway through the wall is halfway in octaves.
            let cut = OPEN_AIR * (BEHIND_WALLS / OPEN_AIR).powf(h.muffled);
            let _ = self.wall.frequency().set_target_at_time(cut, now, 0.25);
        }
        let _ = self
            .master
            .gain()
            .set_target_at_time(LOUDEST * presence, now, 0.25);
        // The roar breathes: a slow wander of its level, never periodic.
        let breath = 0.45 + 0.2 * self.random() + 0.1 * (now * 0.7).sin();
        let _ = self.roar.gain().set_target_at_time(breath as f32, now, 0.3);

        // Crackles, as a Poisson process over the window not yet scheduled:
        // their rate rises with presence, and sometimes they come in bursts.
        let mut t = self.scheduled_until.get().max(now);
        let until = now + AHEAD;
        let rate = CRACKLES * (0.3 + 0.7 * presence as f64);
        while t < until {
            t += -(1.0 - self.random()).ln() / rate;
            if t < until {
                self.crackle(t);
                if self.random() < 0.18 {
                    self.crackle(t + 0.012 + 0.03 * self.random());
                }
            }
        }
        self.scheduled_until.set(until);
    }

    fn crackle(&self, at: f64) {
        let Some(buffer) = self
            .crackles
            .get((self.random() * self.crackles.len() as f64) as usize)
        else {
            return;
        };
        let context = &self.context;
        let (Ok(source), Ok(band), Ok(gain)) = (
            context.create_buffer_source(),
            context.create_biquad_filter(),
            context.create_gain(),
        ) else {
            return;
        };
        source.set_buffer(Some(buffer));
        source
            .playback_rate()
            .set_value(0.7 + 0.6 * self.random() as f32);
        band.set_type(BiquadFilterType::Bandpass);
        band.frequency()
            .set_value(900.0 + 4200.0 * (self.random() * self.random()) as f32);
        band.q().set_value(0.8 + 1.5 * self.random() as f32);
        // Most crackles are small; a few pop.
        let loud = self.random();
        gain.gain()
            .set_value((0.15 + 0.9 * loud * loud * loud) as f32);
        if source.connect_with_audio_node(&band).is_err()
            || band.connect_with_audio_node(&gain).is_err()
            || gain.connect_with_audio_node(&self.master).is_err()
        {
            return;
        }
        let _ = source.start_with_when(at);
    }
}
