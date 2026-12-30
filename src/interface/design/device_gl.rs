//! The visitor's device, drawn in WebGL2 — the 3D half of `DeviceModel`.
//!
//! One program, one pass: a small physically based shading — GGX for a warm
//! key light, a procedural studio for reflections — over the meshes of
//! `device_scene`. The screen is the capture itself, lit by nothing: a
//! display emits its light, so it is drawn as it is, then the glass over it
//! catches the room.
//!
//! The device turns slowly, follows the pointer a little, and can be spun by
//! hand; a laptop opens its lid as the section scrolls in. Under « reduce
//! motion » it rests, open, and moves only when dragged.
//!
//! It draws only what would change the picture: nothing out of sight, and
//! under « reduce motion » nothing once it has come back to rest. A drag, a
//! resize or coming into sight wakes the loop.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, HtmlImageElement, IntersectionObserver, IntersectionObserverInit,
    PointerEvent, ResizeObserver, WebGl2RenderingContext as Gl, WebGlProgram, WebGlTexture,
    WebGlUniformLocation, WebGlVertexArrayObject,
};

use super::device_scene::{self as scene, lid_turn, Model, Place};
use super::image;
use crate::domain::device::Device;

const VERTEX: &str = r#"#version 300 es
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec2 aUv;
layout(location = 3) in float aFinish;
uniform mat4 uModel;
uniform mat4 uViewProj;
out vec3 vWorld;
out vec3 vNormal;
out vec2 vUv;
out vec3 vLocal;
flat out int vFinish;
void main() {
    vec4 world = uModel * vec4(aPos, 1.0);
    vWorld = world.xyz;
    vNormal = mat3(uModel) * aNormal;
    vUv = aUv;
    vLocal = aPos;
    vFinish = int(aFinish + 0.5);
    gl_Position = uViewProj * world;
}
"#;

const FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec3 vWorld;
in vec3 vNormal;
in vec2 vUv;
in vec3 vLocal;
flat in int vFinish;
uniform vec3 uEye;
uniform vec3 uFrame;
uniform vec2 uFrameFinish;
uniform vec3 uBack;
uniform vec2 uBackFinish;
uniform vec3 uKey;
uniform sampler2D uScreen;
uniform float uLoaded;
uniform vec2 uScreenSize;
uniform vec4 uCutout;
out vec4 outColor;

const vec3 KEY_DIR = vec3(-0.52, 0.70, 0.49);
const vec3 KEY_COLOR = vec3(1.0, 0.87, 0.70);

// The studio the device stands in: an aubergine room, a warm softbox up
// and to the left, a cool strip to the right, a warm bounce from below.
float lobe(vec3 r, vec3 d, float size, float rough) {
    float w = size + rough * rough * 0.9;
    return smoothstep(1.0 - w, 1.0 - w * 0.3, dot(r, normalize(d))) * (size / w);
}
vec3 env(vec3 r, float rough) {
    // The walls stay close to neutral: metal shows the room it reflects, and
    // an aubergine room would turn silver aubergine.
    vec3 c = mix(vec3(0.035, 0.028, 0.031), vec3(0.26, 0.24, 0.24), smoothstep(-0.35, 0.85, r.y));
    c += vec3(1.0, 0.90, 0.76) * lobe(r, vec3(-0.45, 0.75, 0.55), 0.16, rough) * 3.2;
    c += vec3(0.86, 0.84, 0.90) * lobe(r, vec3(0.90, 0.30, 0.30), 0.12, rough) * 2.2;
    // A wide, dim panel behind the viewer: the band of a phone turned towards
    // us catches it instead of falling into the dark.
    c += vec3(0.60, 0.52, 0.48) * lobe(r, vec3(0.25, 0.1, 1.0), 0.5, rough) * 0.45;
    c += vec3(0.42, 0.30, 0.22) * lobe(r, vec3(0.0, -0.35, 1.0), 0.35, rough) * 0.5;
    return c;
}

vec3 shade(vec3 base, float rough, float metal, vec3 n, vec3 v) {
    rough = clamp(rough, 0.04, 1.0);
    vec3 f0 = mix(vec3(0.04), base, metal);
    float nv = max(dot(n, v), 1e-3);
    vec3 r = reflect(-v, n);
    vec3 fe = f0 + (max(vec3(1.0 - rough), f0) - f0) * pow(1.0 - nv, 5.0);
    vec3 ambient = mix(vec3(0.030, 0.014, 0.020), vec3(0.15, 0.11, 0.10), n.y * 0.5 + 0.5);
    vec3 color = base * (1.0 - metal) * ambient + env(r, rough) * fe;

    vec3 l = normalize(KEY_DIR);
    vec3 h = normalize(l + v);
    float nl = max(dot(n, l), 0.0);
    float nh = max(dot(n, h), 0.0);
    float a2 = pow(rough, 4.0);
    float d = nh * nh * (a2 - 1.0) + 1.0;
    float ndf = a2 / (3.14159 * d * d);
    float k = (rough + 1.0) * (rough + 1.0) / 8.0;
    float g = nl / (nl * (1.0 - k) + k) * nv / (nv * (1.0 - k) + k);
    vec3 fh = f0 + (1.0 - f0) * pow(1.0 - max(dot(h, v), 0.0), 5.0);
    vec3 spec = ndf * g * fh / (4.0 * nv * max(nl, 1e-3) + 1e-4);
    vec3 diffuse = (1.0 - fh) * (1.0 - metal) * base / 3.14159;
    return color + (diffuse + spec) * nl * KEY_COLOR * 2.4;
}

vec3 aces(vec3 x) {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}
vec3 encode(vec3 c) { return pow(c, vec3(1.0 / 2.2)); }

float box(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
// What is cut out of the display: island, punch hole or notch, in mm.
float cutout(vec2 mm) {
    float top = -uScreenSize.y * 0.5;
    float d = 1e3;
    if (uCutout.x > 0.5 && uCutout.x < 1.5) {
        d = box(mm - vec2(0.0, top + uCutout.w + uCutout.z * 0.5), uCutout.yz * 0.5, uCutout.z * 0.5);
    } else if (uCutout.x > 1.5 && uCutout.x < 2.5) {
        d = length(mm - vec2(0.0, top + uCutout.z)) - uCutout.y;
    } else if (uCutout.x > 2.5) {
        d = box(mm - vec2(0.0, top), vec2(uCutout.y * 0.5, uCutout.z), uCutout.w);
    }
    float w = fwidth(d);
    return 1.0 - smoothstep(-w, w, d);
}

void main() {
    vec3 n = normalize(vNormal);
    if (!gl_FrontFacing) n = -n;
    vec3 v = normalize(uEye - vWorld);

    if (vFinish == 10) {
        vec2 q = (vUv - 0.5) * 2.0;
        float a = exp(-dot(q * vec2(1.0, 1.25), q * vec2(1.0, 1.25)) * 3.2) * 0.6;
        outColor = vec4(0.0, 0.0, 0.0, a);
        return;
    }
    if (vFinish == 3) {
        vec2 mm = (vUv - 0.5) * uScreenSize;
        vec3 picture = uLoaded > 0.5 ? texture(uScreen, vUv).rgb : vec3(0.012, 0.006, 0.008);
        picture = mix(picture * 0.94, vec3(0.0), cutout(mm));
        float nv = max(dot(n, v), 0.0);
        float f = 0.04 + 0.96 * pow(1.0 - nv, 5.0);
        vec3 glass = aces(env(reflect(-v, n), 0.03) * f);
        outColor = vec4(encode(clamp(picture + glass * 0.8, 0.0, 1.0)), 1.0);
        return;
    }

    vec3 base;
    float rough;
    float metal;
    if (vFinish == 0) { base = uFrame; rough = uFrameFinish.x; metal = uFrameFinish.y; }
    else if (vFinish == 1) { base = uBack; rough = uBackFinish.x; metal = uBackFinish.y; }
    else if (vFinish == 2) { base = vec3(0.005); rough = 0.05; metal = 0.0; }
    else if (vFinish == 4) { base = vec3(0.008, 0.010, 0.018); rough = 0.06; metal = 0.0; }
    else if (vFinish == 5) { base = uKey; rough = 0.5; metal = 0.0; }
    else if (vFinish == 6) { base = uFrame * 0.82; rough = 0.42; metal = 0.35; }
    else if (vFinish == 7) {
        vec2 c = fract(vLocal.xz / 1.15) - 0.5;
        float hole = 1.0 - smoothstep(0.22, 0.3, length(c));
        base = mix(uFrame, vec3(0.01), hole);
        rough = uFrameFinish.x;
        metal = uFrameFinish.y * (1.0 - hole);
    }
    else if (vFinish == 8) { base = vec3(0.006); rough = 0.9; metal = 0.0; }
    else { base = vec3(0.008); rough = 0.6; metal = 0.0; }

    outColor = vec4(encode(aces(shade(base, rough, metal, n, v))), 1.0);
}
"#;

/// Below this, in radians, a turn left over from a drag no longer shows.
const AT_REST: f32 = 1e-3;

/// What tells the loop there is something to draw again.
struct Watch {
    size: ResizeObserver,
    sight: IntersectionObserver,
    /// Held for as long as the observers may call it.
    _changed: Closure<dyn Fn()>,
}

struct Part {
    vao: WebGlVertexArrayObject,
    count: i32,
}

#[derive(Default)]
struct Motion {
    /// The turn the hand gave, and its speed.
    spin: f32,
    spin_speed: f32,
    tilt: f32,
    dragging: bool,
    last: (f32, f32),
    last_drag: f64,
    /// The pointer, from -1 to 1 across the window.
    pointer: (f32, f32),
}

impl Motion {
    /// Brings what is left of a drag back to exactly nothing, once it is too
    /// small to show: the last frame drawn is then the resting one.
    fn settle(&mut self) {
        let left = [self.spin, self.spin_speed, self.tilt];
        if !self.dragging && left.iter().all(|v| v.abs() <= AT_REST) {
            (self.spin, self.spin_speed, self.tilt) = (0.0, 0.0, 0.0);
        }
    }

    fn at_rest(&self) -> bool {
        !self.dragging && [self.spin, self.spin_speed, self.tilt] == [0.0; 3]
    }
}

pub struct Renderer {
    canvas: HtmlCanvasElement,
    gl: Gl,
    program: WebGlProgram,
    uniforms: RefCell<std::collections::HashMap<&'static str, Option<WebGlUniformLocation>>>,
    body: Part,
    lid: Option<Part>,
    model: Model,
    texture: WebGlTexture,
    loaded: Rc<Cell<bool>>,
    motion: Rc<RefCell<Motion>>,
    still: bool,
    started: f64,
    /// The animation frame callback, and the frame asked for and not yet drawn.
    frame: RefCell<Option<Closure<dyn FnMut(f64)>>>,
    pending: Cell<Option<i32>>,
    watch: RefCell<Option<Watch>>,
    /// Turns true once the first frame with its screen is on the page, which
    /// lets the flat picture fade out.
    live: RwSignal<bool>,
}

/// Mounts the device on `canvas`. The handle returned is the only strong one:
/// dropping it stops the loop and the observers.
pub fn install(
    canvas: HtmlCanvasElement,
    device: Device,
    live: RwSignal<bool>,
) -> Option<Rc<Renderer>> {
    let renderer = Rc::new(Renderer::new(canvas, device, live)?);
    renderer.listen();
    renderer.watch();

    let weak = Rc::downgrade(&renderer);
    *renderer.frame.borrow_mut() = Some(Closure::new(move |now: f64| {
        if let Some(renderer) = weak.upgrade() {
            renderer.tick(now);
        }
    }));
    renderer.wake();
    Some(renderer)
}

impl Renderer {
    fn new(canvas: HtmlCanvasElement, device: Device, live: RwSignal<bool>) -> Option<Self> {
        let options = js_sys::Object::new();
        for (key, value) in [
            ("antialias", true),
            ("alpha", true),
            ("premultipliedAlpha", true),
        ] {
            let _ = js_sys::Reflect::set(&options, &key.into(), &value.into());
        }
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &options)
            .ok()??
            .dyn_into()
            .ok()?;
        let program = super::door_gl::link(&gl, VERTEX, FRAGMENT)?;
        let model = scene::model(device);
        let body = upload(&gl, &model.body)?;
        let lid = match &model.lid {
            Some(lid) => Some(upload(&gl, &lid.mesh)?),
            None => None,
        };
        let loaded = Rc::new(Cell::new(false));
        let texture = screen_texture(&gl, device.screen(), loaded.clone())?;
        let window = web_sys::window()?;
        let still = window
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten()
            .is_some_and(|q| q.matches());
        let started = window.performance().map(|p| p.now()).unwrap_or(0.0);
        Some(Self {
            canvas,
            gl,
            program,
            uniforms: RefCell::default(),
            body,
            lid,
            model,
            texture,
            loaded,
            motion: Rc::default(),
            still,
            started,
            frame: RefCell::default(),
            pending: Cell::new(None),
            watch: RefCell::default(),
            live,
        })
    }

    /// Asks for one frame, unless one is already on its way.
    fn wake(&self) {
        if self.pending.get().is_some() {
            return;
        }
        if let (Some(window), Some(frame)) = (web_sys::window(), self.frame.borrow().as_ref()) {
            let id = window.request_animation_frame(frame.as_ref().unchecked_ref());
            self.pending.set(id.ok());
        }
    }

    fn tick(&self, now: f64) {
        self.pending.set(None);
        // Out of sight, the loop ends here: the observers wake it.
        if !self.draw(now) {
            return;
        }
        if self.loaded.get() && self.live.try_get_untracked() == Some(false) {
            let _ = self.live.try_set(true);
        }
        if self.restless() {
            self.wake();
        }
    }

    /// Whether the next frame would differ from this one.
    fn restless(&self) -> bool {
        !self.still || !self.loaded.get() || !self.motion.borrow().at_rest()
    }

    /// Wakes the loop when the canvas comes into sight or changes size.
    fn watch(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        let changed = Closure::<dyn Fn()>::new(move || {
            if let Some(renderer) = weak.upgrade() {
                renderer.wake();
            }
        });
        let call = changed.as_ref().unchecked_ref();
        // The margin `draw` allows itself around the window.
        let options = IntersectionObserverInit::new();
        options.set_root_margin("40px");
        let (Ok(size), Ok(sight)) = (
            ResizeObserver::new(call),
            IntersectionObserver::new_with_options(call, &options),
        ) else {
            return;
        };
        size.observe(&self.canvas);
        sight.observe(&self.canvas);
        *self.watch.borrow_mut() = Some(Watch {
            size,
            sight,
            _changed: changed,
        });
    }

    /// Drag to spin; the pointer anywhere leans the device a little.
    fn listen(self: &Rc<Self>) {
        let renderer = Rc::downgrade(self);
        let canvas = self.canvas.clone();
        let motion = self.motion.clone();
        let target = canvas.clone();
        let down = Closure::<dyn Fn(PointerEvent)>::new(move |e: PointerEvent| {
            let mut m = motion.borrow_mut();
            m.dragging = true;
            m.last = (e.client_x() as f32, e.client_y() as f32);
            m.spin_speed = 0.0;
            let _ = target.set_pointer_capture(e.pointer_id());
            if let Some(renderer) = renderer.upgrade() {
                renderer.wake();
            }
        });
        let motion = self.motion.clone();
        let moved = Closure::<dyn Fn(PointerEvent)>::new(move |e: PointerEvent| {
            let mut m = motion.borrow_mut();
            let (x, y) = (e.client_x() as f32, e.client_y() as f32);
            if let Some(window) = web_sys::window() {
                let w = window
                    .inner_width()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0) as f32;
                let h = window
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0) as f32;
                m.pointer = (x / w * 2.0 - 1.0, y / h * 2.0 - 1.0);
            }
            if m.dragging {
                let (dx, dy) = (x - m.last.0, y - m.last.1);
                m.spin += dx * 0.012;
                m.spin_speed = dx * 0.012 * 60.0;
                m.tilt = (m.tilt + dy * 0.006).clamp(-0.45, 0.45);
                m.last = (x, y);
                m.last_drag = web_sys::window()
                    .and_then(|w| w.performance())
                    .map(|p| p.now())
                    .unwrap_or(0.0);
            }
        });
        let motion = self.motion.clone();
        let up = Closure::<dyn Fn(PointerEvent)>::new(move |_: PointerEvent| {
            motion.borrow_mut().dragging = false;
        });
        let _ =
            canvas.add_event_listener_with_callback("pointerdown", down.as_ref().unchecked_ref());
        for kind in ["pointerup", "pointercancel"] {
            let _ = canvas.add_event_listener_with_callback(kind, up.as_ref().unchecked_ref());
        }
        if let Some(window) = web_sys::window() {
            let _ = window
                .add_event_listener_with_callback("pointermove", moved.as_ref().unchecked_ref());
        }
        // One set per mounted device, for the life of the page.
        down.forget();
        moved.forget();
        up.forget();
    }

    fn at(&self, name: &'static str) -> Option<WebGlUniformLocation> {
        self.uniforms
            .borrow_mut()
            .entry(name)
            .or_insert_with(|| self.gl.get_uniform_location(&self.program, name))
            .clone()
    }

    /// Draws a frame if the device is on screen; says whether it drew.
    fn draw(&self, now: f64) -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let rect = self.canvas.get_bounding_client_rect();
        let view = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(800.0);
        if rect.bottom() < -40.0 || rect.top() > view + 40.0 || rect.width() < 1.0 {
            return false;
        }
        let ratio = window.device_pixel_ratio().min(2.0);
        let (w, h) = (
            (rect.width() * ratio).round() as u32,
            (rect.height() * ratio).round() as u32,
        );
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }

        let t = ((now - self.started) / 1000.0) as f32;
        // How far the section has come in: 0 entering at the bottom, 1 well in.
        let arrival = if self.still {
            1.0
        } else {
            ((view - rect.top()) / (view * 0.75)).clamp(0.0, 1.0) as f32
        };
        let eased = 1.0 - (1.0 - arrival).powi(3);

        let (spin, tilt, pointer) = {
            let mut m = self.motion.borrow_mut();
            let dt = 1.0 / 60.0;
            if !m.dragging {
                m.spin += m.spin_speed * dt;
                m.spin_speed *= (-3.0 * dt).exp();
                // A while after the hand lets go, the device comes back.
                if now - m.last_drag > 1400.0 {
                    let wrapped = (m.spin + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                        - std::f32::consts::PI;
                    m.spin = wrapped * (1.0 - 2.2 * dt);
                    m.tilt *= 1.0 - 2.2 * dt;
                }
            }
            m.settle();
            let pointer = if self.still { (0.0, 0.0) } else { m.pointer };
            (m.spin, m.tilt, pointer)
        };
        let laptop = self.model.lid.is_some();
        let (rest_yaw, rest_pitch) = match self.model.device {
            Device::MacBook | Device::Pc => (-0.42, 0.36),
            Device::Browser => (-0.34, 0.2),
            Device::IPad => (-0.26, 0.05),
            _ => (-0.3, 0.04),
        };
        let sway = if self.still {
            0.0
        } else {
            (t * 0.45).sin() * 0.07
        };
        let yaw = rest_yaw - 0.5 * (1.0 - eased) + sway + pointer.0 * 0.16 + spin;
        let pitch = rest_pitch
            + pointer.1 * 0.08
            + tilt
            + if laptop { 0.0 } else { (t * 0.3).cos() * 0.02 };

        let gl = &self.gl;
        gl.viewport(0, 0, w as i32, h as i32);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::CULL_FACE);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        gl.use_program(Some(&self.program));

        let (centre, radius) = self.model.frame;
        let aspect = w as f32 / h as f32;
        // Narrow, as a product photograph is: a wide lens bends a phone held
        // close into a wedge.
        let fovy = 20f32.to_radians();
        let half_min = (fovy / 2.0).tan().min((fovy / 2.0).tan() * aspect);
        let fit = match self.model.device {
            Device::MacBook | Device::Pc => 0.74,
            Device::Browser => 0.8,
            Device::IPad => 0.76,
            _ => 0.6,
        };
        let distance = radius * fit / half_min;
        let projection = perspective(
            fovy,
            aspect,
            (distance - radius * 1.5).max(1.0),
            distance + radius * 1.5,
        );
        // Tilted towards the viewer, a laptop's front corner swings down:
        // lift the whole a little so it stays in its box.
        let lift = if laptop { radius * 0.1 } else { 0.0 };
        let view_matrix = translate(0.0, lift, -distance);
        gl.uniform_matrix4fv_with_f32_array(
            self.at("uViewProj").as_ref(),
            false,
            &mul(&projection, &view_matrix),
        );
        gl.uniform3f(self.at("uEye").as_ref(), 0.0, 0.0, distance);

        let p = &self.model.palette;
        let lin = |c: [f32; 3]| c.map(|x| x.powf(2.2));
        let set3 = |name, c: [f32; 3]| gl.uniform3f(self.at(name).as_ref(), c[0], c[1], c[2]);
        set3("uFrame", lin(p.frame));
        set3("uBack", lin(p.back));
        set3("uKey", p.key);
        gl.uniform2f(
            self.at("uFrameFinish").as_ref(),
            p.frame_finish[0],
            p.frame_finish[1],
        );
        gl.uniform2f(
            self.at("uBackFinish").as_ref(),
            p.back_finish[0],
            p.back_finish[1],
        );
        let s = &self.model.screen;
        gl.uniform2f(self.at("uScreenSize").as_ref(), s.size[0], s.size[1]);
        gl.uniform4f(
            self.at("uCutout").as_ref(),
            s.cutout[0],
            s.cutout[1],
            s.cutout[2],
            s.cutout[3],
        );
        gl.uniform1f(
            self.at("uLoaded").as_ref(),
            if self.loaded.get() { 1.0 } else { 0.0 },
        );
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.texture));
        gl.uniform1i(self.at("uScreen").as_ref(), 0);

        let device = mul(
            &rotate_x(pitch),
            &mul(
                &rotate_y(yaw),
                &translate(-centre[0], -centre[1], -centre[2]),
            ),
        );
        self.part(&self.body, &device);
        if let (Some(part), Some(lid)) = (&self.lid, &self.model.lid) {
            let opening = if self.still {
                1.0
            } else {
                ((arrival - 0.1) / 0.75).clamp(0.0, 1.0)
            };
            let opening = opening * opening * (3.0 - 2.0 * opening);
            let angle = 12.0 + (lid.open - 12.0) * opening;
            let h = lid.hinge;
            let place = lid_turn(angle).then(Place::at(h[0], h[1], h[2]));
            self.part(part, &mul(&device, &matrix(&place)));
        }
        true
    }

    fn part(&self, part: &Part, model: &[f32; 16]) {
        self.gl
            .uniform_matrix4fv_with_f32_array(self.at("uModel").as_ref(), false, model);
        self.gl.bind_vertex_array(Some(&part.vao));
        self.gl.draw_arrays(Gl::TRIANGLES, 0, part.count);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        if let Some(watch) = self.watch.get_mut().take() {
            watch.size.disconnect();
            watch.sight.disconnect();
        }
        // A frame still asked for would call a callback that is gone.
        if let (Some(window), Some(id)) = (web_sys::window(), self.pending.take()) {
            let _ = window.cancel_animation_frame(id);
        }
    }
}

fn upload(gl: &Gl, mesh: &scene::Mesh) -> Option<Part> {
    let vao = gl.create_vertex_array()?;
    gl.bind_vertex_array(Some(&vao));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let array = js_sys::Float32Array::from(mesh.data.as_slice());
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &array, Gl::STATIC_DRAW);
    let stride = (scene::STRIDE * 4) as i32;
    for (location, size, offset) in [(0u32, 3, 0), (1, 3, 12), (2, 2, 24), (3, 1, 32)] {
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(location, size, Gl::FLOAT, false, stride, offset);
    }
    gl.bind_vertex_array(None);
    Some(Part {
        vao,
        count: mesh.vertex_count(),
    })
}

/// The capture, in sRGB so the shader reads it linear, mipmapped so it
/// stays sharp at a slant.
fn screen_texture(gl: &Gl, name: &str, loaded: Rc<Cell<bool>>) -> Option<WebGlTexture> {
    let texture = gl.create_texture()?;
    gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        Gl::TEXTURE_2D,
        0,
        Gl::SRGB8_ALPHA8 as i32,
        1,
        1,
        0,
        Gl::RGBA,
        Gl::UNSIGNED_BYTE,
        Some(&[3, 1, 2, 255]),
    )
    .ok()?;
    let anisotropy = gl
        .get_extension("EXT_texture_filter_anisotropic")
        .ok()
        .flatten()
        .is_some();
    let element = HtmlImageElement::new().ok()?;
    let (gl_later, texture_later, element_later) = (gl.clone(), texture.clone(), element.clone());
    let on_load = Closure::<dyn Fn()>::new(move || {
        let gl = &gl_later;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture_later));
        if gl
            .tex_image_2d_with_u32_and_u32_and_html_image_element(
                Gl::TEXTURE_2D,
                0,
                Gl::SRGB8_ALPHA8 as i32,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                &element_later,
            )
            .is_err()
        {
            return;
        }
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(
            Gl::TEXTURE_2D,
            Gl::TEXTURE_MIN_FILTER,
            Gl::LINEAR_MIPMAP_LINEAR as i32,
        );
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::LINEAR as i32);
        if anisotropy {
            // EXT_texture_filter_anisotropic's TEXTURE_MAX_ANISOTROPY_EXT.
            gl.tex_parameterf(Gl::TEXTURE_2D, 0x84FE, 8.0);
        }
        loaded.set(true);
    });
    element.set_onload(Some(on_load.as_ref().unchecked_ref()));
    on_load.forget();
    element.set_src(&image(name));
    Some(texture)
}

// Column-major 4×4 matrices, as `uniformMatrix4fv` reads them.

fn mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    std::array::from_fn(|i| {
        let (col, row) = (i / 4, i % 4);
        (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum()
    })
}

fn translate(x: f32, y: f32, z: f32) -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
    ]
}

fn rotate_x(a: f32) -> [f32; 16] {
    let (s, c) = a.sin_cos();
    [
        1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn rotate_y(a: f32) -> [f32; 16] {
    let (s, c) = a.sin_cos();
    [
        c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn perspective(fovy: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
    let f = 1.0 / (fovy / 2.0).tan();
    let nf = 1.0 / (near - far);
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
        (far + near) * nf,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * nf,
        0.0,
    ]
}

/// A scene placement as a matrix.
fn matrix(place: &Place) -> [f32; 16] {
    let x = place.vector([1.0, 0.0, 0.0]);
    let y = place.vector([0.0, 1.0, 0.0]);
    let z = place.vector([0.0, 0.0, 1.0]);
    let t = place.point([0.0; 3]);
    [
        x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, z[0], z[1], z[2], 0.0, t[0], t[1], t[2], 1.0,
    ]
}
