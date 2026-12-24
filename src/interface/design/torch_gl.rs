//! The renderer behind `Torch`: one quad around the torch, and its embers.
//!
//! Everything is drawn by one fragment shader over a small rectangle that
//! follows the pointer — the handle, the wrapped head that smoulders, and the
//! flame, a column of noise rising through a teardrop. The flame leans away
//! from the motion of the hand and stretches as it speeds; the embers live in
//! the page, not in the torch, so they trail behind it when it moves.
//!
//! The loop runs only while the torch is on screen.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{
    Element, HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlBuffer, WebGlProgram,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

use super::door_gl::link;

/// The most embers alive at once.
const EMBERS: usize = 220;
/// Floats per ember on the GPU: position (2, canvas pixels), life left (1),
/// size (1).
const EMBER_STRIDE: usize = 4;
/// The rectangle drawn around the hotspot, in CSS pixels: left, up, right,
/// down. Wide enough for a flame bent all the way, and the handle.
const REACH: [f32; 4] = [110.0, 190.0, 145.0, 165.0];

const COMMON: &str = r#"#version 300 es
precision highp float;
"#;

const TORCH_VERTEX: &str = r#"
uniform vec4 uRect;
uniform vec2 uSize;
out vec2 vPx;
void main() {
  vec2 corner = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1));
  vPx = mix(uRect.xy, uRect.zw, corner);
  vec2 ndc = vPx / uSize * 2.0 - 1.0;
  gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
}
"#;

const TORCH_FRAGMENT: &str = r#"
in vec2 vPx;
uniform vec2 uPoint;
uniform float uDpr;
uniform float uGrow;
uniform float uTime;
uniform vec2 uLean;
uniform float uTilt;
uniform float uHover;
out vec4 outColor;

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), u.x),
             mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), u.x), u.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 5; i++) { v += a * noise(p); p = p * 2.03 + 17.1; a *= 0.5; }
  return v;
}
// Distance to a capsule, and how far along it the closest point is.
float capsule(vec2 p, vec2 a, vec2 b, float r, out float along, out float across) {
  vec2 pa = p - a, ba = b - a;
  along = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  vec2 off = pa - ba * along;
  float len = length(off);
  across = sign(off.x * ba.y - off.y * ba.x) * len / max(r, 0.001);
  return len - r;
}

void main() {
  // CSS pixels, origin at the hotspot, y up.
  // Drawn at 1.35 × its design size: smaller, it read as a candle. And
  // larger still as the temple nears (`uGrow`).
  vec2 q = (vPx - uPoint) / uDpr / (1.35 * uGrow);
  q.y = -q.y;
  vec3 night = vec3(0.094, 0.035, 0.051);

  // The torch hangs below the fire, leaning off to the right like a torch
  // held in the hand.
  vec2 down = vec2(sin(uTilt), -cos(uTilt));
  vec4 body = vec4(0.0);

  float along, across;
  float dHandle = capsule(q, down * 16.0, down * 92.0, 4.6, along, across);
  if (dHandle < 1.8) {
    float grain = noise(vec2(along * 46.0, across * 2.2)) * 0.6 + noise(vec2(along * 140.0, across * 5.0)) * 0.4;
    vec3 wood = mix(vec3(0.17, 0.09, 0.05), vec3(0.42, 0.25, 0.13), grain);
    float round_ = sqrt(max(1.0 - across * across, 0.0));
    float lit = 0.25 + 0.75 * exp(-along * 2.6);
    wood *= (0.35 + 0.65 * round_) * lit * (1.0 + 0.4 * uHover);
    // Firelight on the upper flank.
    wood += vec3(0.5, 0.22, 0.06) * smoothstep(0.2, 1.0, -across) * exp(-along * 3.5) * 0.35;
    vec3 c = mix(wood, night, smoothstep(-1.2, 0.4, dHandle));
    float a = smoothstep(1.8, 0.6, dHandle);
    body = vec4(c * a, a);
  }

  float hAlong, hAcross;
  float dHead = capsule(q, down * 1.0, down * 20.0, 8.4, hAlong, hAcross);
  if (dHead < 1.8) {
    // Cloth wound round the head, soaked and charred, smouldering.
    float wrap = 0.5 + 0.5 * sin(hAlong * 30.0 + hAcross * 2.5);
    vec3 cloth = mix(vec3(0.07, 0.04, 0.035), vec3(0.24, 0.14, 0.09), wrap * 0.7 + 0.3 * noise(q * 0.6));
    float round_ = sqrt(max(1.0 - hAcross * hAcross, 0.0));
    cloth *= 0.45 + 0.55 * round_;
    float ember = smoothstep(0.55, 0.78, fbm(q * 0.32 + vec2(0.0, -uTime * 0.9)));
    ember *= 0.65 + 0.35 * sin(uTime * 6.0 + q.x * 0.7);
    cloth += vec3(1.0, 0.36, 0.08) * ember * (1.3 + uHover);
    // The top of the head, under the fire, glows.
    cloth += vec3(0.9, 0.38, 0.1) * exp(-hAlong * 5.0) * 0.55 * (1.0 + 0.5 * uHover);
    vec3 c = mix(cloth, night, smoothstep(-1.2, 0.4, dHead));
    float a = smoothstep(1.8, 0.6, dHead);
    body = vec4(c * a, a) + body * (1.0 - a);
  }

  // The fire. It rises straight up whatever the torch's lean, as fire does,
  // and bends away from the hand's motion — the more, the higher.
  vec2 base = vec2(0.0, -3.0);
  vec2 p = q - base;
  float height = (46.0 + 16.0 * uHover) * (1.0 + clamp(length(uLean) / 60.0, 0.0, 0.5));
  float width = 15.5 + 3.5 * uHover;
  float t = p.y / height;
  p.x -= uLean.x * pow(max(t, 0.0), 1.35);
  float rise = uTime * 2.7;
  float n1 = fbm(vec2(p.x / width * 1.2, t * 2.3 - rise));
  float n2 = fbm(vec2(p.x / width * 2.7 + 3.1, t * 4.4 - rise * 1.6));
  p.x += (n1 - 0.5) * width * 1.1 * clamp(t, 0.0, 1.0);
  float profile = width * pow(clamp(1.0 - t, 0.0, 1.0), 0.75) * smoothstep(-0.28, 0.12, t);
  float dist = abs(p.x) / max(profile, 0.001);
  float density = (1.0 - dist) * (0.55 + 0.9 * n2) - max(t, 0.0) * 0.45;
  density *= step(-0.3, t);
  float heat = clamp(density * 1.7, 0.0, 1.0);
  // The braziers' fire, as it reaches the screen once the scene's light has
  // been tone-mapped and bloomed: one colour for every fire of the site.
  vec3 fire = mix(vec3(0.92, 0.38, 0.1), vec3(1.0, 0.66, 0.3), smoothstep(0.04, 0.35, heat));
  fire = mix(fire, vec3(1.0, 0.88, 0.6), smoothstep(0.35, 0.7, heat));
  fire = mix(fire, vec3(1.0, 0.98, 0.9), smoothstep(0.7, 0.95, heat));
  float fa = smoothstep(0.0, 0.22, density);
  fire *= fa * (1.0 + 0.35 * uHover);

  // A glow around it, faint: it warms the page, it does not cover the text.
  vec2 g = (q - base - vec2(uLean.x * 0.3, height * 0.28)) / (36.0 + 10.0 * uHover);
  vec3 glow = vec3(1.0, 0.7, 0.36) * exp(-dot(g, g) * 1.6) * (0.2 + 0.1 * uHover);

  vec3 rgb = body.rgb * (1.0 - fa * 0.6) + fire + glow * (1.0 - body.a);
  float alpha = max(body.a, fa * 0.6);
  outColor = vec4(rgb, alpha);
}
"#;

const EMBER_VERTEX: &str = r#"
layout(location = 0) in vec4 aEmber;
uniform vec2 uSize;
uniform float uDpr;
out float vLife;
void main() {
  vLife = aEmber.z;
  vec2 ndc = aEmber.xy / uSize * 2.0 - 1.0;
  gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
  gl_PointSize = aEmber.w * uDpr * (0.5 + 0.5 * aEmber.z);
}
"#;

const EMBER_FRAGMENT: &str = r#"
in float vLife;
out vec4 outColor;
void main() {
  vec2 c = gl_PointCoord * 2.0 - 1.0;
  float r = dot(c, c);
  if (r > 1.0) discard;
  float a = (1.0 - r) * vLife;
  vec3 hot = mix(vec3(0.75, 0.16, 0.04), vec3(1.0, 0.85, 0.5), vLife);
  outColor = vec4(hot * a * 1.4, a * 0.4);
}
"#;

type Frame = Closure<dyn FnMut(f64)>;

#[derive(Clone, Copy, Default)]
struct Ember {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    size: f32,
    seed: f32,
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

    fn at(&self, gl: &Gl, name: &'static str) -> Option<WebGlUniformLocation> {
        self.uniforms
            .borrow_mut()
            .entry(name)
            .or_insert_with(|| gl.get_uniform_location(&self.program, name))
            .clone()
    }

    fn f1(&self, gl: &Gl, name: &'static str, v: f32) {
        gl.uniform1f(self.at(gl, name).as_ref(), v);
    }

    fn f2(&self, gl: &Gl, name: &'static str, x: f32, y: f32) {
        gl.uniform2f(self.at(gl, name).as_ref(), x, y);
    }

    fn f4(&self, gl: &Gl, name: &'static str, v: [f32; 4]) {
        gl.uniform4f(self.at(gl, name).as_ref(), v[0], v[1], v[2], v[3]);
    }
}

struct Torch {
    canvas: HtmlCanvasElement,
    gl: Gl,
    torch: Program,
    embers_program: Program,
    empty: WebGlVertexArrayObject,
    embers_vao: WebGlVertexArrayObject,
    embers_buffer: WebGlBuffer,
    /// Where the mouse is, in CSS pixels, and whether it is over the page.
    pointer: Cell<[f32; 2]>,
    present: Cell<bool>,
    /// Over something that clicks; over a text field.
    over_link: Cell<bool>,
    over_text: Cell<bool>,
    /// The hand's velocity, smoothed, in CSS pixels a second.
    velocity: Cell<[f32; 2]>,
    last_pointer: Cell<[f32; 2]>,
    hover: Cell<f32>,
    tilt: Cell<f32>,
    /// The bow of a click: an angle off the lean, its speed, and the
    /// flare of the flame, all fading back to rest.
    swing: Cell<[f32; 2]>,
    flare: Cell<f32>,
    /// Embers still owed to the last click.
    burst: Cell<u32>,
    /// The button held down: the torch stays bowed and burns brighter.
    held: Cell<bool>,
    raise: Cell<f32>,
    /// The torch's size over its rest: it grows as the temple nears.
    grow: Cell<f32>,
    spawn: Cell<f32>,
    seed: Cell<u32>,
    embers: RefCell<Vec<Ember>>,
    running: Cell<bool>,
    frame: RefCell<Option<Frame>>,
}

/// Sets the torch up, or does nothing — no WebGL2, or less motion asked for —
/// and the oil lamp of the stylesheet stays the cursor.
pub fn install(canvas: HtmlCanvasElement) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let query = |q: &str| {
        window
            .match_media(q)
            .ok()
            .flatten()
            .is_some_and(|m| m.matches())
    };
    if query("(prefers-reduced-motion: reduce)") || !query("(any-pointer: fine)") {
        return;
    }
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"premultipliedAlpha".into(), &true.into());
    let _ = js_sys::Reflect::set(&options, &"antialias".into(), &false.into());
    let Some(gl) = canvas
        .get_context_with_context_options("webgl2", &options)
        .ok()
        .flatten()
        .and_then(|c| c.dyn_into::<Gl>().ok())
    else {
        return;
    };
    let Some(torch) = build(canvas, gl) else {
        return;
    };
    let torch = Rc::new(torch);
    listen(&window, &torch);
    // The listeners hold the torch weakly; this is what keeps it. It lives as
    // long as the app, like the canvas it draws on.
    HELD.with(|held| *held.borrow_mut() = Some(torch));
}

thread_local! {
    static HELD: RefCell<Option<Rc<Torch>>> = const { RefCell::new(None) };
}

fn build(canvas: HtmlCanvasElement, gl: Gl) -> Option<Torch> {
    let embers_vao = gl.create_vertex_array()?;
    let embers_buffer = gl.create_buffer()?;
    gl.bind_vertex_array(Some(&embers_vao));
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&embers_buffer));
    gl.buffer_data_with_i32(
        Gl::ARRAY_BUFFER,
        (EMBERS * EMBER_STRIDE * 4) as i32,
        Gl::DYNAMIC_DRAW,
    );
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, 0, 0);
    gl.bind_vertex_array(None);
    Some(Torch {
        torch: Program::new(&gl, TORCH_VERTEX, TORCH_FRAGMENT)?,
        embers_program: Program::new(&gl, EMBER_VERTEX, EMBER_FRAGMENT)?,
        empty: gl.create_vertex_array()?,
        embers_vao,
        embers_buffer,
        canvas,
        gl,
        pointer: Cell::new([0.0, 0.0]),
        present: Cell::new(false),
        over_link: Cell::new(false),
        over_text: Cell::new(false),
        velocity: Cell::new([0.0, 0.0]),
        last_pointer: Cell::new([0.0, 0.0]),
        hover: Cell::new(0.0),
        tilt: Cell::new(TILT),
        swing: Cell::new([0.0, 0.0]),
        flare: Cell::new(0.0),
        burst: Cell::new(0),
        held: Cell::new(false),
        raise: Cell::new(0.0),
        grow: Cell::new(1.0),
        spawn: Cell::new(0.0),
        seed: Cell::new(0x7_0C4E),
        embers: RefCell::new(Vec::with_capacity(EMBERS)),
        running: Cell::new(false),
        frame: RefCell::new(None),
    })
}

/// The lean of the torch at rest, in radians off the vertical.
const TILT: f32 = 0.42;
/// The kick a click gives the torch, in radians a second; the spring that
/// brings it back (stiffness, damping) — a nod with one small rebound.
const BOW: f32 = 7.5;
const SPRING: [f32; 2] = [140.0, 11.0];
/// Sparks thrown by a click.
const BURST: u32 = 16;
/// How much larger the torch is at the altar, then inside the temple, than
/// on arrival — Gloire, 24 December 2026: grown on the way to the fire,
/// and twice its size once through the door.
const GROW: [f32; 2] = [0.5, 1.0];

/// The torch's size over its rest at `way`: grown while the camera walks up
/// to the altar — already at its full size when it stands before it — and
/// grown a little more once through the door.
fn grow_at(way: Way) -> f32 {
    let step = |x: f32, a: f32, b: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // The door is crossed where the eye passes the leaves' plane; without the
    // temple drawing, the end of the threshold stands in for it.
    let through = match way.eye {
        Some(z) => step(-z, -0.6, 0.6),
        None => step(way.through, 0.65, 1.0),
    };
    1.0 + GROW[0] * step(way.approach, 0.05, 0.9) + (GROW[1] - GROW[0]) * through
}

/// Where the page stands on the way in, read from the threshold's place in
/// it — the scroll that also moves the camera. `approach` runs from the top
/// of the page (0) to where the threshold begins (1), the walk up to the
/// altar; `through`, across the threshold itself, from the altar to the
/// nave.
#[derive(Clone, Copy)]
struct Way {
    approach: f32,
    through: f32,
    /// The eye's depth along the axis, when the temple is drawn.
    eye: Option<f32>,
}

fn way_in(window: &web_sys::Window) -> Way {
    let Some(threshold) = window
        .document()
        .and_then(|d| d.query_selector(".threshold").ok().flatten())
    else {
        return Way {
            approach: 0.0,
            through: 0.0,
            eye: None,
        };
    };
    let rect = threshold.get_bounding_client_rect();
    let view = window
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(800.0);
    let run = (rect.height() - view).max(1.0);
    Way {
        approach: (1.0 - rect.top() / view).clamp(0.0, 1.0) as f32,
        through: (-rect.top() / run).clamp(0.0, 1.0) as f32,
        eye: super::door_gl::eye_depth(),
    }
}

/// The bow held while the button stays down, in radians.
const HELD_BOW: f32 = 0.34;

thread_local! {
    /// How brightly the torch is raised, 0 to 1 — read by the temple
    /// (`door_gl.rs`), whose walls catch more of its light.
    static RAISED: Cell<f32> = const { Cell::new(0.0) };
}

/// How brightly the torch burns over its rest, from 0 to 1.
pub fn raised() -> f32 {
    RAISED.with(Cell::get)
}

fn listen(window: &web_sys::Window, torch: &Rc<Torch>) {
    let weak = Rc::downgrade(torch);
    let on_move = Closure::<dyn Fn(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
        let Some(torch) = weak.upgrade() else {
            return;
        };
        if e.pointer_type() != "mouse" {
            // A finger or a pen: the platform's own cursor, and no torch.
            torch.present.set(false);
            return;
        }
        let at = [e.client_x() as f32, e.client_y() as f32];
        if !torch.present.replace(true) {
            torch.last_pointer.set(at);
        }
        torch.pointer.set(at);
        let target = e.target().and_then(|t| t.dyn_into::<Element>().ok());
        let closest = |selector: &str| {
            target
                .as_ref()
                .and_then(|t| t.closest(selector).ok().flatten())
                .is_some()
        };
        torch
            .over_link
            .set(closest("a, button, summary, label, [role='button']"));
        torch
            .over_text
            .set(closest("input, textarea, select, [contenteditable='true']"));
        torch.wake();
    });
    let _ =
        window.add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
    on_move.forget();

    // A click: the torch bows, the flame flares, sparks fly. Only the mouse —
    // a finger has no torch.
    let weak = Rc::downgrade(torch);
    let on_down = Closure::<dyn Fn(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
        let Some(torch) = weak.upgrade() else {
            return;
        };
        if e.pointer_type() != "mouse" || e.button() != 0 {
            return;
        }
        let [angle, speed] = torch.swing.get();
        torch.swing.set([angle, speed + BOW]);
        torch.flare.set(1.0);
        torch.burst.set(BURST);
        torch.held.set(true);
        torch.wake();
    });
    let _ =
        window.add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref());
    on_down.forget();

    // Released — or lost, when the window loses the hand — it rises back.
    let weak = Rc::downgrade(torch);
    let on_up = Closure::<dyn Fn()>::new(move || {
        if let Some(torch) = weak.upgrade() {
            torch.held.set(false);
            torch.wake();
        }
    });
    for kind in ["pointerup", "pointercancel", "blur"] {
        let _ = window.add_event_listener_with_callback(kind, on_up.as_ref().unchecked_ref());
    }
    on_up.forget();

    // Out of the window, the torch goes with the hand.
    let weak = Rc::downgrade(torch);
    let on_out = Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |e: web_sys::MouseEvent| {
        if e.related_target().is_none() {
            if let Some(torch) = weak.upgrade() {
                torch.present.set(false);
            }
        }
    });
    if let Some(document) = window.document() {
        let _ =
            document.add_event_listener_with_callback("mouseout", on_out.as_ref().unchecked_ref());
    }
    on_out.forget();
}

impl Torch {
    fn wake(self: &Rc<Self>) {
        if self.running.replace(true) {
            return;
        }
        let weak = Rc::downgrade(self);
        let mut last = None::<f64>;
        let tick = Closure::<dyn FnMut(f64)>::new(move |now: f64| {
            let Some(torch) = weak.upgrade() else {
                return;
            };
            let dt = last.map_or(1.0 / 60.0, |then| ((now - then) / 1000.0).clamp(0.0, 0.05));
            last = Some(now);
            if torch.frame_at(now / 1000.0, dt as f32) {
                torch.request();
            } else {
                torch.running.set(false);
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

    fn random(&self) -> f32 {
        let s = self
            .seed
            .get()
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.seed.set(s);
        (s >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Whether the torch belongs on this page, under this hand, now.
    fn lit(&self) -> bool {
        let showcase = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .is_some_and(|root| {
                let classes = root.class_list();
                classes.contains("showcase") || classes.contains("temple")
            });
        showcase && self.present.get() && !self.over_text.get()
    }

    fn frame_at(&self, time: f64, dt: f32) -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let lit = self.lit();
        if let Some(root) = window.document().and_then(|d| d.document_element()) {
            let _ = root.class_list().toggle_with_force("torch-lit", lit);
        }
        let gl = &self.gl;
        if !lit {
            self.embers.borrow_mut().clear();
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(Gl::COLOR_BUFFER_BIT);
            return false;
        }

        let dpr = window.device_pixel_ratio() as f32;
        let (w, h) = (
            window
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32,
            window
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as f32,
        );
        let (cw, ch) = ((w * dpr).round() as u32, (h * dpr).round() as u32);
        if self.canvas.width() != cw || self.canvas.height() != ch {
            self.canvas.set_width(cw);
            self.canvas.set_height(ch);
        }

        // The hand: its velocity, smoothed, and what follows from it.
        let at = self.pointer.get();
        let before = self.last_pointer.replace(at);
        let raw = if dt > 0.0 {
            [(at[0] - before[0]) / dt, (at[1] - before[1]) / dt]
        } else {
            [0.0, 0.0]
        };
        let k = 1.0 - (-dt * 9.0).exp();
        let v = self.velocity.get();
        let v = [v[0] + (raw[0] - v[0]) * k, v[1] + (raw[1] - v[1]) * k];
        self.velocity.set(v);
        let hover_target = if self.over_link.get() { 1.0 } else { 0.0 };
        let hover =
            self.hover.get() + (hover_target - self.hover.get()) * (1.0 - (-dt * 10.0).exp());
        self.hover.set(hover);
        // The torch swings a little against the motion, then settles.
        let tilt_target = TILT - (v[0] * 0.0007).clamp(-0.35, 0.35);
        let tilt = self.tilt.get() + (tilt_target - self.tilt.get()) * (1.0 - (-dt * 6.0).exp());
        self.tilt.set(tilt);
        // The bow of a click: a damped spring, stepped in small slices so a
        // slow frame cannot make it blow up.
        let held = self.held.get();
        let rest = if held { HELD_BOW } else { 0.0 };
        let [mut angle, mut speed] = self.swing.get();
        let steps = (dt / 0.004).ceil().max(1.0);
        for _ in 0..steps as u32 {
            let h = dt / steps;
            speed += (-SPRING[0] * (angle - rest) - SPRING[1] * speed) * h;
            angle += speed * h;
        }
        // Held, the fire climbs; let go, it settles back more slowly.
        let rate = if held { 7.0 } else { 2.5 };
        let raise = self.raise.get()
            + ((held as u8 as f32) - self.raise.get()) * (1.0 - (-dt * rate).exp());
        self.raise.set(raise);
        RAISED.with(|r| r.set(raise));
        self.swing.set([angle, speed]);
        let flare = self.flare.get() * (-dt * 4.0).exp();
        self.flare.set(flare);
        // The flame bends away from the motion: left when the hand goes right,
        // and away from the bow as the torch dips. In the shader y is up; on
        // screen it is down.
        let lean = [
            (-v[0] * 0.03 - speed * 3.2).clamp(-34.0, 34.0),
            (v[1] * 0.03).clamp(-34.0, 34.0),
        ];
        let tilt = tilt + angle;
        let hover = (hover + 0.6 * flare + 0.9 * raise).min(1.8);

        // Nearer the temple, and inside it, the torch is held closer: larger.
        let grow_target = grow_at(way_in(&window));
        let grow = self.grow.get() + (grow_target - self.grow.get()) * (1.0 - (-dt * 3.0).exp());
        self.grow.set(grow);

        self.update_embers(at, v, hover, dt);

        gl.viewport(0, 0, cw as i32, ch as i32);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);

        // The embers first: the torch passes in front of the ones it sheds.
        let embers = self.embers.borrow();
        if !embers.is_empty() {
            let mut data = Vec::with_capacity(embers.len() * EMBER_STRIDE);
            for e in embers.iter() {
                data.extend_from_slice(&[
                    e.x * dpr,
                    e.y * dpr,
                    1.0 - e.age / e.life,
                    e.size * grow,
                ]);
            }
            let p = &self.embers_program;
            gl.use_program(Some(&p.program));
            p.f2(gl, "uSize", cw as f32, ch as f32);
            p.f1(gl, "uDpr", dpr);
            gl.bind_vertex_array(Some(&self.embers_vao));
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.embers_buffer));
            let view = js_sys::Float32Array::from(data.as_slice());
            gl.buffer_sub_data_with_i32_and_array_buffer_view(Gl::ARRAY_BUFFER, 0, &view);
            gl.draw_arrays(Gl::POINTS, 0, embers.len() as i32);
        }
        drop(embers);

        let p = &self.torch;
        gl.use_program(Some(&p.program));
        let rect = [
            (at[0] - REACH[0] * grow) * dpr,
            (at[1] - REACH[1] * grow) * dpr,
            (at[0] + REACH[2] * grow) * dpr,
            (at[1] + REACH[3] * grow) * dpr,
        ];
        p.f4(gl, "uRect", rect);
        p.f2(gl, "uSize", cw as f32, ch as f32);
        p.f2(gl, "uPoint", at[0] * dpr, at[1] * dpr);
        p.f1(gl, "uDpr", dpr);
        p.f1(gl, "uTime", (time % 1000.0) as f32);
        p.f2(gl, "uLean", lean[0], lean[1]);
        p.f1(gl, "uTilt", tilt);
        p.f1(gl, "uHover", hover);
        p.f1(gl, "uGrow", grow);
        gl.bind_vertex_array(Some(&self.empty));
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        gl.bind_vertex_array(None);
        gl.disable(Gl::BLEND);
        true
    }

    /// Sheds embers from the fire, and carries the living ones up: they rise
    /// on the heat, drift, cool and go out. They stay where they were shed, so
    /// a moving torch leaves a trail.
    fn update_embers(&self, at: [f32; 2], v: [f32; 2], hover: f32, dt: f32) {
        let speed = (v[0] * v[0] + v[1] * v[1]).sqrt();
        let mut embers = self.embers.borrow_mut();
        let rate = 10.0 + speed * 0.045 + hover * 10.0;
        let mut due = self.spawn.get() + rate * dt;
        // The sparks of a click leave at once, faster and wider.
        for _ in 0..self.burst.replace(0) {
            if embers.len() >= EMBERS {
                break;
            }
            let angle = -std::f32::consts::FRAC_PI_2 + (self.random() - 0.5) * 2.2;
            let speed = 90.0 + self.random() * 140.0;
            embers.push(Ember {
                x: at[0] + (self.random() - 0.5) * 10.0,
                y: at[1] - 10.0 - self.random() * 14.0,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                age: 0.0,
                life: 0.4 + self.random() * 0.7,
                size: 1.4 + self.random() * 2.0,
                seed: self.random() * std::f32::consts::TAU,
            });
        }
        while due >= 1.0 && embers.len() < EMBERS {
            due -= 1.0;
            let e = Ember {
                x: at[0] + (self.random() - 0.5) * 12.0,
                y: at[1] - 6.0 - self.random() * 22.0,
                vx: (self.random() - 0.5) * 34.0 - v[0] * 0.08,
                vy: -30.0 - self.random() * 50.0 - v[1] * 0.08,
                age: 0.0,
                life: 0.5 + self.random() * 0.9,
                size: 1.6 + self.random() * 2.2,
                seed: self.random() * std::f32::consts::TAU,
            };
            embers.push(e);
        }
        self.spawn.set(due.min(1.0));
        for e in embers.iter_mut() {
            e.age += dt;
            e.vy -= 26.0 * dt;
            e.vx += (e.age * 7.0 + e.seed).sin() * 40.0 * dt;
            let drag = (-dt * 1.4).exp();
            e.vx *= drag;
            e.vy *= drag;
            e.x += e.vx * dt;
            e.y += e.vy * dt;
        }
        embers.retain(|e| e.age < e.life);
    }
}
