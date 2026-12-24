//! The renderer behind `TempleAir`: two draws a frame, both additive.
//!
//! 1. **The shafts** — a full-screen pass. Light enters from a high window
//!    above and to the left, out of frame, and fans across the page in a few
//!    soft bands. Their bearing drifts with time and sweeps with the scroll,
//!    so walking down the page is walking through the temple.
//! 2. **The dust** — points at three depths. The near ones move faster than
//!    the page when it scrolls (they hang between the reader and the text),
//!    the far ones slower, and each is lit by the shaft it stands in: outside
//!    a shaft a mote is all but invisible, as in a dark room.
//!
//! It costs one cheap fragment pass and a few hundred points, stops itself
//! when there is nothing to show, and the browser pauses it with the tab.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlProgram, WebGlUniformLocation,
    WebGlVertexArrayObject,
};

use super::door_gl::link;

const MOTES: usize = 320;

const COMMON: &str = r#"#version 300 es
precision highp float;
uniform vec2 uSize;
uniform float uRatio;
uniform float uTime;
uniform float uScroll;
uniform float uStir;
uniform float uColumn;
uniform float uStrength;
uniform vec3 uPointer;

// The cursor's lamp, in device pixels with y down: a warm pool of light.
float lamp(vec2 px) {
  vec2 d = (px - uPointer.xy) / (0.22 * min(uSize.x, uSize.y) + 0.05 * uSize.y);
  return uPointer.z * exp(-dot(d, d));
}

float hash13(vec3 p) {
  p = fract(p * 0.1031);
  p += dot(p, p.zyx + 31.32);
  return fract((p.x + p.y) * p.z);
}

float valueNoise(vec3 p) {
  vec3 i = floor(p);
  vec3 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(mix(hash13(i), hash13(i + vec3(1, 0, 0)), f.x),
        mix(hash13(i + vec3(0, 1, 0)), hash13(i + vec3(1, 1, 0)), f.x), f.y),
    mix(mix(hash13(i + vec3(0, 0, 1)), hash13(i + vec3(1, 0, 1)), f.x),
        mix(hash13(i + vec3(0, 1, 1)), hash13(i + vec3(1, 1, 1)), f.x), f.y),
    f.z);
}

// The window, above and to the left of the frame, in device pixels with y
// pointing down. It wanders a little as the page scrolls: the sun moves.
vec2 source() {
  return vec2(-0.22 * uSize.y + 0.05 * uSize.x * sin(uScroll * 0.6),
              -0.38 * uSize.y);
}

float bearing(vec2 d) { return atan(d.x, d.y); }

// How much shaft light stands at this pixel, 0 to about 1.
float shafts(vec2 px) {
  vec2 s = source();
  vec2 d = px - s;
  float r = length(d) / uSize.y;
  float a = bearing(d);
  // The fan spans the screen whatever its shape: from the bottom-left corner
  // to the top-right one, as seen from the window.
  float low = bearing(vec2(0.0, uSize.y) - s);
  float high = bearing(vec2(uSize.x, 0.0) - s);
  float span = high - low;
  float t = uTime * 0.025 + uScroll * 0.3;
  float beams = 0.0;
  for (int i = 0; i < 4; i++) {
    float fi = float(i);
    float centre = low + span * ((fi + 0.5) / 4.0 + 0.06 * sin(t * 1.3 + fi * 2.1));
    float width = span * (0.045 + 0.02 * sin(fi * 1.7 + t));
    // A soft edge, never a line: the penumbra of a window seen from afar.
    float band = 1.0 - smoothstep(width * 0.15, width, abs(a - centre));
    beams += band * (0.6 + 0.4 * sin(fi * 3.1 + t * 0.8));
  }
  // The air is not even: it thickens and thins along each shaft.
  float grain = valueNoise(vec3(a * 22.0, r * 2.2 - uTime * 0.04, t * 2.0));
  float breath = 0.8 + 0.2 * sin(uScroll * 1.1 + 0.6);
  return beams * (0.5 + 0.5 * grain) * smoothstep(0.15, 0.6, r) * exp(-r * 0.45) * breath;
}

// Less light over the text than beside it.
float column(vec2 px) {
  float x = abs(px.x - 0.5 * uSize.x);
  return mix(0.4, 1.0, smoothstep(uColumn * 0.85, uColumn * 1.3, x));
}

const vec3 WARM = vec3(0.93, 0.80, 0.58);
"#;

const FULLSCREEN_VERTEX: &str = r#"
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

const SHAFT_FRAGMENT: &str = r#"
out vec4 outColor;
void main() {
  vec2 px = vec2(gl_FragCoord.x, uSize.y - gl_FragCoord.y);
  vec3 c = WARM * shafts(px) * column(px) * 0.075;
  // Where the light comes in, a rose glow — the aubergine of the site, lit.
  float g = exp(-2.4 * length(px - source()) / uSize.y);
  c += vec3(0.50, 0.26, 0.34) * g * 0.09;
  c += WARM * lamp(px) * 0.05;
  c += (hash13(vec3(gl_FragCoord.xy, uTime)) - 0.5) / 255.0;
  outColor = vec4(max(c, 0.0) * uStrength, 0.0);
}
"#;

const DUST_VERTEX: &str = r#"
layout(location = 0) in vec4 aSeed;
out vec3 vColor;
out float vSoft;
void main() {
  float depth = aSeed.z;
  float near = depth * depth;
  float parallax = 0.3 + 1.2 * near;
  float phase = aSeed.w * 6.2831853;
  float swing = (1.0 + 2.5 * uStir) * (0.010 + 0.022 * depth);
  float sway = swing * sin(uTime * 0.23 + phase) + 0.005 * sin(uTime * 0.71 + phase * 3.0);
  vec2 q = vec2(
    fract(aSeed.x + sway + 0.003 * uTime * (aSeed.w - 0.5)),
    fract(aSeed.y - uScroll * parallax + uTime * (0.006 + 0.012 * aSeed.w)));
  vec2 px = q * uSize;
  float glint = 0.55 + 0.45 * sin(uTime * (1.2 + 2.0 * aSeed.w) + phase * 5.0);
  float lit = 0.05 + 1.6 * shafts(px) + 2.4 * lamp(px);
  float size = uRatio * (1.0 + 7.0 * near * depth);
  // A big blurred mote spreads its light: per pixel it is fainter.
  vColor = WARM * lit * glint * column(px) * (0.55 / (1.0 + 0.08 * size * size / (uRatio * uRatio)));
  vSoft = depth;
  gl_Position = vec4(q.x * 2.0 - 1.0, 1.0 - 2.0 * q.y, 0.0, 1.0);
  gl_PointSize = size;
}
"#;

const DUST_FRAGMENT: &str = r#"
in vec3 vColor;
in float vSoft;
out vec4 outColor;
void main() {
  vec2 c = gl_PointCoord * 2.0 - 1.0;
  float r = dot(c, c);
  if (r > 1.0) discard;
  // Far motes are sharp specks; near ones are out of focus.
  float edge = mix(0.15, 0.95, vSoft);
  float a = 1.0 - smoothstep(1.0 - edge, 1.0, r);
  outColor = vec4(vColor * a * uStrength, 0.0);
}
"#;

/// The animation-frame callback, kept so it can be asked for again.
type Frame = Closure<dyn FnMut(f64)>;

pub struct Air {
    canvas: HtmlCanvasElement,
    gl: Gl,
    shaft: Program,
    dust: Program,
    motes: WebGlVertexArrayObject,
    empty: WebGlVertexArrayObject,
    active: Rc<Cell<bool>>,
    running: Cell<bool>,
    strength: Cell<f32>,
    scroll: Cell<f32>,
    stir: Cell<f32>,
    /// The cursor, in CSS pixels, and whether a mouse has been seen; and the
    /// lamp that follows it.
    pointer: Rc<Cell<[f32; 3]>>,
    lamp: Cell<[f32; 3]>,
    frame: RefCell<Option<Frame>>,
}

struct Program {
    program: WebGlProgram,
    uniforms: RefCell<std::collections::HashMap<&'static str, Option<WebGlUniformLocation>>>,
}

impl Program {
    fn new(gl: &Gl, vertex: &str, fragment: &str) -> Option<Self> {
        Some(Self {
            program: link(
                gl,
                &format!("{COMMON}{vertex}"),
                &format!("{COMMON}{fragment}"),
            )?,
            uniforms: RefCell::default(),
        })
    }

    fn f1(&self, gl: &Gl, name: &'static str, v: f32) {
        let mut cache = self.uniforms.borrow_mut();
        let at = cache
            .entry(name)
            .or_insert_with(|| gl.get_uniform_location(&self.program, name));
        gl.uniform1f(at.as_ref(), v);
    }

    fn v3(&self, gl: &Gl, name: &'static str, v: [f32; 3]) {
        let mut cache = self.uniforms.borrow_mut();
        let at = cache
            .entry(name)
            .or_insert_with(|| gl.get_uniform_location(&self.program, name));
        gl.uniform3f(at.as_ref(), v[0], v[1], v[2]);
    }

    fn v2(&self, gl: &Gl, name: &'static str, x: f32, y: f32) {
        let mut cache = self.uniforms.borrow_mut();
        let at = cache
            .entry(name)
            .or_insert_with(|| gl.get_uniform_location(&self.program, name));
        gl.uniform2f(at.as_ref(), x, y);
    }
}

/// Sets the renderer up on the canvas, or returns `None` — no WebGL2, or a
/// reader who asked for less motion — and the page stays as it was.
pub fn install(canvas: HtmlCanvasElement, active: Rc<Cell<bool>>) -> Option<Rc<Air>> {
    let window = web_sys::window()?;
    let reduced = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    if reduced {
        return None;
    }
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"premultipliedAlpha".into(), &true.into());
    let _ = js_sys::Reflect::set(&options, &"antialias".into(), &false.into());
    let gl: Gl = canvas
        .get_context_with_context_options("webgl2", &options)
        .ok()??
        .dyn_into()
        .ok()?;

    let motes = {
        let vao = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(&vao));
        let buffer = gl.create_buffer()?;
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
        let seeds = js_sys::Float32Array::from(seeds(MOTES).as_slice());
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &seeds, Gl::STATIC_DRAW);
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, 0, 0);
        gl.bind_vertex_array(None);
        vao
    };

    let air = Rc::new(Air {
        shaft: Program::new(&gl, FULLSCREEN_VERTEX, SHAFT_FRAGMENT)?,
        dust: Program::new(&gl, DUST_VERTEX, DUST_FRAGMENT)?,
        empty: gl.create_vertex_array()?,
        motes,
        canvas,
        gl,
        active,
        running: Cell::new(false),
        strength: Cell::new(0.0),
        scroll: Cell::new(window.scroll_y().unwrap_or(0.0) as f32),
        stir: Cell::new(0.0),
        pointer: Rc::new(Cell::new([0.0, 0.0, 0.0])),
        lamp: Cell::new([0.0, 0.0, 0.0]),
        frame: RefCell::new(None),
    });

    {
        let weak = Rc::downgrade(&air);
        let on_move =
            Closure::<dyn Fn(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
                if e.pointer_type() != "mouse" {
                    return;
                }
                if let Some(air) = weak.upgrade() {
                    air.pointer
                        .set([e.client_x() as f32, e.client_y() as f32, 1.0]);
                    air.wake();
                }
            });
        let _ = window
            .add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
        on_move.forget();
    }

    let on_change = {
        let air = Rc::downgrade(&air);
        Closure::<dyn Fn()>::new(move || {
            if let Some(air) = air.upgrade() {
                air.wake();
            }
        })
    };
    let f = on_change.as_ref().unchecked_ref();
    let _ = window.add_event_listener_with_callback("scroll", f);
    let _ = window.add_event_listener_with_callback("resize", f);
    // The canvas lives as long as the app: so does its listener.
    on_change.forget();

    air.wake();
    Some(air)
}

impl Air {
    /// Starts the loop if it is not running. It stops itself once the light
    /// has faded to nothing on a page that should not carry it.
    pub fn wake(self: &Rc<Self>) {
        if self.running.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        let mut last = None::<f64>;
        let tick = Closure::<dyn FnMut(f64)>::new(move |now: f64| {
            let Some(air) = weak.upgrade() else {
                return;
            };
            let dt = last.map_or(1.0 / 60.0, |then| ((now - then) / 1000.0).clamp(0.0, 0.1));
            last = Some(now);
            if air.frame_at(now / 1000.0, dt as f32) {
                air.request();
            } else {
                air.running.set(false);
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

    /// Draws one frame; returns whether another is needed.
    fn frame_at(&self, time: f64, dt: f32) -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        // Where the temple itself is drawn, this air is its stand-in no more.
        let temple = window
            .document()
            .and_then(|d| d.document_element())
            .is_some_and(|root| root.class_list().contains("temple"));
        if temple {
            return false;
        }
        let height = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0) as f32;
        let width = window
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(400.0) as f32;
        let scroll = window.scroll_y().unwrap_or(0.0) as f32;

        // Scrolling stirs the air, and it settles again.
        let speed = ((scroll - self.scroll.replace(scroll)).abs() / height / dt.max(1e-3)).min(4.0);
        let settle = 1.0 - (-dt * 3.0).exp();
        self.stir
            .set(self.stir.get() + (speed - self.stir.get()) * settle);

        let target = if self.active.get() {
            door_clearance(&window)
        } else {
            0.0
        };
        let ease = 1.0 - (-dt * 2.2).exp();
        let strength = self.strength.get() + (target - self.strength.get()) * ease;
        self.strength.set(strength);

        let gl = &self.gl;
        let ratio = window.device_pixel_ratio().min(1.5) as f32;
        let (w, h) = ((width * ratio) as u32, (height * ratio) as u32);
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }
        gl.viewport(0, 0, w as i32, h as i32);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        if strength < 0.002 && target == 0.0 {
            self.strength.set(0.0);
            return false;
        }

        let [px, py, seen] = self.pointer.get();
        let mut lamp = self.lamp.get();
        let quick = 1.0 - (-dt * 14.0).exp();
        lamp[0] += (px - lamp[0]) * quick;
        lamp[1] += (py - lamp[1]) * quick;
        lamp[2] += (seen - lamp[2]) * (1.0 - (-dt * 1.5).exp());
        self.lamp.set(lamp);

        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE);
        // The text column: the widest measure of the site, 52rem.
        let column = (26.0 * 16.0_f32).min(0.42 * width) * ratio;
        let time = (time % 10_000.0) as f32;
        for program in [&self.shaft, &self.dust] {
            gl.use_program(Some(&program.program));
            program.v2(gl, "uSize", w as f32, h as f32);
            program.f1(gl, "uRatio", ratio);
            program.f1(gl, "uTime", time);
            program.f1(gl, "uScroll", scroll / height);
            program.f1(gl, "uStir", self.stir.get());
            program.f1(gl, "uColumn", column);
            program.f1(gl, "uStrength", strength);
            program.v3(gl, "uPointer", [lamp[0] * ratio, lamp[1] * ratio, lamp[2]]);
            if std::ptr::eq(program, &self.shaft) {
                gl.bind_vertex_array(Some(&self.empty));
                gl.draw_arrays(Gl::TRIANGLES, 0, 3);
            } else {
                gl.bind_vertex_array(Some(&self.motes));
                gl.draw_arrays(Gl::POINTS, 0, MOTES as i32);
            }
        }
        gl.bind_vertex_array(None);
        true
    }
}

/// 0 on the homepage, which stands in the temple itself (`door_gl`): its own
/// light and its own dust, and two lights on one picture fight. 1 elsewhere.
fn door_clearance(window: &web_sys::Window) -> f32 {
    let temple = window
        .document()
        .and_then(|d| d.document_element())
        .is_some_and(|root| root.class_list().contains("temple"));
    if temple {
        0.0
    } else {
        1.0
    }
}

/// Four numbers a mote: where across, where down, how near, and a phase.
fn seeds(count: usize) -> Vec<f32> {
    let mut state: u32 = 0x9E37_79B9;
    let mut next = move || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) as f32 / (1u32 << 24) as f32
    };
    (0..count)
        .flat_map(|_| {
            let (x, y, w) = (next(), next(), next());
            // Most dust is far: depth is skewed toward the back.
            let depth = next().powf(1.6);
            [x, y, depth, w]
        })
        .collect()
}
