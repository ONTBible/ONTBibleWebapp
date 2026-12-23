//! The threshold's door, drawn in WebGL — a door with thickness, stone with
//! relief, and a light behind it that comes through the seam and lays itself
//! on the flagstones as the leaves open (Gloire, 23 December 2026: « une vraie
//! porte en 3D qui s'ouvre »).
//!
//! **It replaces the CSS door only where the CSS door runs**: the stage must
//! be pinned (`position: sticky`, i.e. scroll-driven animations supported and
//! no request for reduced motion), and WebGL2 must answer. Anywhere else this
//! does nothing, and the page is the one it was — the CSS portal, or no door.
//!
//! No library: a few hundred lines of raw WebGL2 weigh a few kilobytes in the
//! wasm the site already loads, where `three.js` would have been a second
//! download for one scene. The geometry is built — and tested — in
//! `door_scene`; this module only uploads it and draws it at the scroll's
//! position.

use std::cell::Cell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlProgram, WebGlUniformLocation,
    WebGlVertexArrayObject,
};

use super::door_scene::{self as scene, Mesh};

const VERTEX: &str = r#"#version 300 es
in vec3 aPos;
in vec3 aNormal;
in float aMat;
uniform mat4 uModel;
uniform mat4 uViewProj;
out vec3 vWorld;
out vec3 vLocal;
out vec3 vNormal;
flat out int vMat;
void main() {
  vec4 world = uModel * vec4(aPos, 1.0);
  vWorld = world.xyz;
  vLocal = aPos;
  vNormal = mat3(uModel) * aNormal;
  vMat = int(aMat + 0.5);
  // The dazzle is drawn over the whole screen, in clip space already.
  gl_Position = vMat == 7 ? vec4(aPos.xy, 0.0, 1.0) : uViewProj * world;
}
"#;

// Lighting is done in linear light, and written back in sRGB. Colours are the
// site's ramp (hue 343°), taken to stone and wood: nothing grey, nothing black.
const FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec3 vWorld;
in vec3 vLocal;
in vec3 vNormal;
flat in int vMat;
uniform vec3 uCam;
uniform float uAperture;
uniform float uLight;
uniform float uGlow;
uniform float uShaft;
uniform float uDazzle;
uniform float uFade;
uniform float uTime;
out vec4 outColor;

const float LEAF_PLANE = -0.45;
const vec3 LIGHT = vec3(0.0, 3.9, -2.4);
const vec3 WARM = vec3(1.0, 0.76, 0.42);

vec3 lin(vec3 c) { return pow(c, vec3(2.2)); }

float hash(vec3 p) {
  p = fract(p * 0.3183099 + 0.1);
  p *= 17.0;
  return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
}
float noise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(mix(hash(i), hash(i + vec3(1, 0, 0)), f.x),
        mix(hash(i + vec3(0, 1, 0)), hash(i + vec3(1, 1, 0)), f.x), f.y),
    mix(mix(hash(i + vec3(0, 0, 1)), hash(i + vec3(1, 0, 1)), f.x),
        mix(hash(i + vec3(0, 1, 1)), hash(i + vec3(1, 1, 1)), f.x), f.y),
    f.z);
}
float fbm(vec3 p) {
  float a = 0.5, s = 0.0;
  for (int i = 0; i < 4; i++) { s += a * noise(p); p *= 2.03; a *= 0.5; }
  return s;
}

// Coursed stone: blocks in staggered rows, mortar between, each block its own
// shade. Two periods so the eye finds no grid.
vec3 coursed(vec2 q, vec3 base, float course, float len) {
  float row = floor(q.y / course);
  float x = q.x / len + 0.5 * mod(row, 2.0);
  vec2 f = vec2(fract(x) * len, fract(q.y / course) * course);
  float edge = min(min(f.x, len - f.x), min(f.y, course - f.y));
  float mortar = smoothstep(0.01, 0.035, edge);
  float shade = 0.78 + 0.44 * hash(vec3(floor(x), row, 3.1));
  float grit = 0.7 + 0.6 * fbm(vec3(q * 6.0, row));
  return base * mix(0.3, 1.0, mortar) * shade * grit;
}

void main() {
  // Normals are written by the geometry, face by face. Not flipped by
  // `gl_FrontFacing`: the right leaf is a mirror of the left, so its winding
  // is reversed, and a flip there lit its front from behind.
  vec3 n = normalize(vNormal);

  if (vMat == 5) {
    // The light behind the door: brightest down the middle, where the seam is.
    // As the leaves open, it widens into the light of a whole room.
    float column = mix(exp(-abs(vWorld.x) * 1.6), 0.24, uAperture);
    float height = smoothstep(0.0, 0.4, vWorld.y) * (1.0 - smoothstep(2.6, 3.0, vWorld.y));
    vec3 e = lin(vec3(0.80, 0.745, 0.51)) * uGlow * column * height * uFade;
    // Premultiplied, alpha 0: pure light added over the page.
    outColor = vec4(pow(e, vec3(1.0 / 2.2)), 0.0);
    return;
  }

  if (vMat == 6) {
    // A shaft is only visible where something in the air catches it — the
    // Tyndall effect. A slow haze drifts through it, so it is never a solid
    // wedge, and it thins as it leaves the door and near the eye.
    float t = (LEAF_PLANE - LIGHT.z) / (vWorld.z - LIGHT.z);
    vec2 hit = LIGHT.xy + (vWorld.xy - LIGHT.xy) * t;
    float through = 1.0 - smoothstep(uAperture - 0.02, uAperture + 0.1, abs(hit.x));
    float haze = 0.55 + 0.9 * fbm(vWorld * 1.3 + vec3(0.0, -uTime * 0.06, uTime * 0.02));
    float reach = exp(-max(vWorld.z - LEAF_PLANE, 0.0) * 0.3);
    float eye = smoothstep(0.3, 1.8, distance(vWorld, uCam));
    float i = 0.11 * uShaft * through * haze * reach * eye * uFade;
    outColor = vec4(pow(WARM * i, vec3(1.0 / 2.2)) * step(0.0005, i), 0.0);
    return;
  }

  if (vMat == 7) {
    // Crossing into the light: the eye is dazzled, then adjusts. A golden
    // veil, never white — the page is a night, and a white flash on it is a
    // glare, not a light.
    outColor = vec4(vec3(0.80, 0.62, 0.36) * uDazzle, 0.0);
    return;
  }

  vec3 albedo;
  float shine = 0.0;
  float gloss = 16.0;
  if (vMat == 0) {
    albedo = coursed(vWorld.xy, lin(vec3(0.34, 0.15, 0.20)), 0.52, 1.07);
  } else if (vMat == 1) {
    albedo = lin(vec3(0.44, 0.22, 0.27)) * (0.82 + 0.36 * fbm(vWorld * 7.0));
    // Voussoirs on the archivolt, courses on the jambs.
    vec2 c = vWorld.xy - vec2(0.0, 3.4);
    float r = length(c);
    if (vWorld.y > 3.4 && r > 1.14 && r < 1.46) {
      float joint = abs(fract(atan(c.y, c.x) / (3.14159265 / 11.0)) - 0.5);
      albedo *= mix(0.35, 1.0, 1.0 - smoothstep(0.455, 0.48, joint));
    } else if (abs(vWorld.x) > 0.99 && vWorld.y < 3.0) {
      float joint = abs(fract(vWorld.y / 0.6) - 0.5);
      albedo *= mix(0.4, 1.0, 1.0 - smoothstep(0.47, 0.49, joint));
    }
    shine = 0.12;
  } else if (vMat == 2) {
    // Boards, not a sheet: four planks per leaf, each its own shade, a dark
    // joint between them, and a fine grain running up — in the leaf's own
    // frame, so it turns with it. Broad stripes read as a curtain.
    float across = abs(vLocal.x) / 0.25;
    float board = floor(across);
    float joint = smoothstep(0.0, 0.035, min(fract(across), 1.0 - fract(across)));
    float g = fbm(vec3(vLocal.x * 40.0, vLocal.y * 2.2, vLocal.z * 40.0 + board * 7.0));
    float streak = sin(vLocal.x * 160.0 + g * 14.0) * 0.5 + 0.5;
    vec3 wood = mix(lin(vec3(0.24, 0.11, 0.13)), lin(vec3(0.36, 0.18, 0.21)), 0.55 * g + 0.15 * streak);
    albedo = wood * (0.82 + 0.3 * hash(vec3(board, 1.7, 9.1))) * mix(0.35, 1.0, joint);
    shine = 0.08;
    gloss = 24.0;
  } else if (vMat == 3) {
    albedo = lin(vec3(0.60, 0.53, 0.34)) * (0.85 + 0.3 * fbm(vLocal * 30.0));
    shine = 0.9;
    gloss = 48.0;
  } else {
    albedo = coursed(vWorld.xz, lin(vec3(0.30, 0.13, 0.17)), 1.2, 1.2);
  }

  vec3 view = normalize(uCam - vWorld);

  // Key: a dim, cool light from above and in front — enough to read the door
  // in the dark, never enough to make it day.
  vec3 key = normalize(vec3(-0.35, 0.8, 0.6));
  float k = max(dot(n, key), 0.0);

  // The light inside the temple. For anything in front of the leaves, it only
  // arrives through the gap they leave: the ray from the light to the point
  // must cross the leaves' plane inside the aperture. That one test is what
  // lays the light on the floor, in the shape of the opening.
  vec3 toLight = LIGHT - vWorld;
  float dist = length(toLight);
  vec3 l = toLight / dist;
  float through = 1.0;
  if (vWorld.z > LEAF_PLANE) {
    float t = (LEAF_PLANE - LIGHT.z) / (vWorld.z - LIGHT.z);
    vec2 hit = LIGHT.xy + (vWorld.xy - LIGHT.xy) * t;
    through = (1.0 - smoothstep(uAperture - 0.01, uAperture + 0.05, abs(hit.x)))
            * smoothstep(-0.05, 0.03, hit.y) * (1.0 - smoothstep(2.95, 3.03, hit.y));
  }
  float fall = uLight / (1.0 + 0.07 * dist * dist);
  float facing = max(dot(n, l), 0.0);
  float b = facing * through * fall;
  float spec = facing > 0.0
    ? pow(max(dot(n, normalize(l + view)), 0.0), gloss) * shine * through * fall
    : 0.0;

  vec3 lit = albedo * (vec3(0.06, 0.035, 0.05) + vec3(0.42, 0.34, 0.48) * 0.6 * k + WARM * b)
           + WARM * spec;

  // Far from the door, everything sinks into the night of the page, so the
  // canvas has no edge — the seam with the opening above is the page's own.
  float r = length(vec3(vWorld.x, (vWorld.y - 1.8) * 1.1, vWorld.z));
  float near = exp(-pow(r / 6.2, 2.0));
  vec3 night = lin(vec3(0.094, 0.035, 0.051));
  lit = mix(night, lit, near);

  outColor = vec4(pow(lit, vec3(1.0 / 2.2)) * uFade, uFade);
}
"#;

// Dust. Each mote is a seed; the shader turns it into a point that falls and
// drifts through a box around the door, wrapping at the floor. It is almost
// invisible in the dark and lights up inside the shafts — dust in a dark room,
// seen only where a beam crosses it.
const DUST_VERTEX: &str = r#"#version 300 es
in vec4 aSeed;
uniform mat4 uViewProj;
uniform vec3 uCam;
uniform float uTime;
uniform float uAperture;
uniform float uShaft;
uniform float uLight;
uniform float uPixels;
out float vBright;

const float LEAF_PLANE = -0.45;
const vec3 LIGHT = vec3(0.0, 3.9, -2.4);

void main() {
  vec3 size = vec3(7.0, 5.0, 8.5);
  vec3 low = vec3(-3.5, 0.0, -3.5);
  float phase = aSeed.w * 6.2831853;
  float fall = 0.05 + 0.09 * aSeed.w;
  vec3 drift = vec3(
    0.35 * sin(uTime * 0.21 + phase) + 0.12 * sin(uTime * 0.63 + phase * 3.0),
    -fall * uTime + 0.05 * sin(uTime * 0.9 + phase),
    0.25 * cos(uTime * 0.17 + phase * 2.0)
  );
  vec3 p = low + mod(aSeed.xyz * size + drift, size);

  float beam;
  if (p.z > LEAF_PLANE) {
    float t = (LEAF_PLANE - LIGHT.z) / (p.z - LIGHT.z);
    vec2 hit = LIGHT.xy + (p.xy - LIGHT.xy) * t;
    beam = (1.0 - smoothstep(uAperture - 0.02, uAperture + 0.1, abs(hit.x)))
         * smoothstep(-0.05, 0.05, hit.y) * (1.0 - smoothstep(2.95, 3.05, hit.y))
         * uShaft;
  } else {
    // Inside the room everything is lit; the wall hides what the doorway
    // does not frame.
    beam = 0.45 * smoothstep(0.5, 2.0, uLight);
  }
  // A glint: each mote turns, and catches the light only some of the time.
  float glint = 0.6 + 0.4 * sin(uTime * (1.5 + 2.0 * aSeed.w) + phase * 5.0);

  float d = max(distance(p, uCam), 0.05);
  vBright = (0.02 + 3.0 * beam * glint) * smoothstep(0.25, 0.9, d);
  gl_Position = uViewProj * vec4(p, 1.0);
  gl_PointSize = clamp(uPixels * (0.007 + 0.01 * fract(aSeed.w * 7.31)) / d, 1.0, 22.0);
}
"#;

const DUST_FRAGMENT: &str = r#"#version 300 es
precision mediump float;
in float vBright;
uniform float uFade;
out vec4 outColor;
void main() {
  vec2 c = gl_PointCoord * 2.0 - 1.0;
  float r = dot(c, c);
  if (r > 1.0) discard;
  float soft = (1.0 - r) * (1.0 - r);
  outColor = vec4(vec3(1.0, 0.86, 0.6) * vBright * soft * uFade, 0.0);
}
"#;

type Listener = Closure<dyn Fn()>;

/// How many motes of dust. Enough that a shaft always holds some; few enough
/// to cost nothing on a phone.
const DUST: usize = 1400;

struct Part {
    vao: WebGlVertexArrayObject,
    count: i32,
}

struct Uniforms {
    model: WebGlUniformLocation,
    view_projection: WebGlUniformLocation,
    camera: WebGlUniformLocation,
    aperture: WebGlUniformLocation,
    light: WebGlUniformLocation,
    glow: WebGlUniformLocation,
    shaft: WebGlUniformLocation,
    dazzle: WebGlUniformLocation,
    fade: WebGlUniformLocation,
    time: WebGlUniformLocation,
}

struct DustUniforms {
    view_projection: WebGlUniformLocation,
    camera: WebGlUniformLocation,
    time: WebGlUniformLocation,
    aperture: WebGlUniformLocation,
    shaft: WebGlUniformLocation,
    light: WebGlUniformLocation,
    pixels: WebGlUniformLocation,
    fade: WebGlUniformLocation,
}

struct Renderer {
    gl: Gl,
    canvas: HtmlCanvasElement,
    threshold: web_sys::Element,
    scene: WebGlProgram,
    dust: WebGlProgram,
    building: Part,
    left: Part,
    right: Part,
    glow: Part,
    shaft: Part,
    screen: Part,
    motes: WebGlVertexArrayObject,
    uniforms: Uniforms,
    dust_uniforms: DustUniforms,
    running: Cell<bool>,
}

/// Installs the WebGL door on the threshold whose id is `anchor`, if the
/// browser can run it. Silently does nothing otherwise.
pub fn install(anchor: &str) {
    let Some(renderer) = Renderer::new(anchor) else {
        return;
    };
    let renderer = Rc::new(renderer);
    let _ = renderer.threshold.class_list().add_1("threshold--gl");
    renderer.run();

    let Some(window) = web_sys::window() else {
        return;
    };
    // Scrolling back to the door restarts the loop, which stops itself once
    // the door is off screen. The listener drops itself the day the door
    // leaves the document — a navigation away.
    let slot: Rc<Cell<Option<Listener>>> = Rc::new(Cell::new(None));
    let weak = Rc::downgrade(&slot);
    let on_change = Closure::<dyn Fn()>::new(move || {
        if !renderer.canvas.is_connected() {
            if let (Some(slot), Some(window)) = (weak.upgrade(), web_sys::window()) {
                if let Some(listener) = slot.take() {
                    let f = listener.as_ref().unchecked_ref();
                    let _ = window.remove_event_listener_with_callback("scroll", f);
                    let _ = window.remove_event_listener_with_callback("resize", f);
                    // Not dropped: this is the closure running right now, and
                    // freeing it mid-call is what wasm-bindgen forbids.
                    std::mem::forget(listener);
                }
            }
            return;
        }
        renderer.run();
    });
    let f = on_change.as_ref().unchecked_ref();
    let _ = window.add_event_listener_with_callback("scroll", f);
    let _ = window.add_event_listener_with_callback("resize", f);
    slot.set(Some(on_change));
    // The slot holds the closure; the closure only holds a weak link back to
    // the slot. Leaking the slot keeps the listener alive until it removes
    // itself.
    std::mem::forget(slot);
}

impl Renderer {
    fn new(anchor: &str) -> Option<Self> {
        let window = web_sys::window()?;
        let document = window.document()?;
        let threshold = document.get_element_by_id(anchor)?;
        let stage = threshold.query_selector(".threshold-stage").ok()??;
        // The same gate as the CSS: only where the stage is pinned.
        let position = window
            .get_computed_style(&stage)
            .ok()??
            .get_property_value("position")
            .ok()?;
        if position != "sticky" {
            return None;
        }
        let canvas: HtmlCanvasElement = threshold
            .query_selector(".threshold-gl")
            .ok()??
            .dyn_into()
            .ok()?;
        let gl: Gl = canvas.get_context("webgl2").ok()??.dyn_into().ok()?;

        let scene = link(&gl, VERTEX, FRAGMENT)?;
        let dust = link(&gl, DUST_VERTEX, DUST_FRAGMENT)?;
        let at = |program: &WebGlProgram, name: &str| gl.get_uniform_location(program, name);
        let uniforms = Uniforms {
            model: at(&scene, "uModel")?,
            view_projection: at(&scene, "uViewProj")?,
            camera: at(&scene, "uCam")?,
            aperture: at(&scene, "uAperture")?,
            light: at(&scene, "uLight")?,
            glow: at(&scene, "uGlow")?,
            shaft: at(&scene, "uShaft")?,
            dazzle: at(&scene, "uDazzle")?,
            fade: at(&scene, "uFade")?,
            time: at(&scene, "uTime")?,
        };
        let dust_uniforms = DustUniforms {
            view_projection: at(&dust, "uViewProj")?,
            camera: at(&dust, "uCam")?,
            time: at(&dust, "uTime")?,
            aperture: at(&dust, "uAperture")?,
            shaft: at(&dust, "uShaft")?,
            light: at(&dust, "uLight")?,
            pixels: at(&dust, "uPixels")?,
            fade: at(&dust, "uFade")?,
        };

        Some(Self {
            building: upload(&gl, &scene, &scene::building())?,
            left: upload(&gl, &scene, &scene::leaf(1.0))?,
            right: upload(&gl, &scene, &scene::leaf(-1.0))?,
            glow: upload(&gl, &scene, &scene::glow())?,
            shaft: upload(&gl, &scene, &scene::shaft())?,
            screen: upload(&gl, &scene, &scene::screen())?,
            motes: upload_dust(&gl, &dust)?,
            gl,
            canvas,
            threshold,
            scene,
            dust,
            uniforms,
            dust_uniforms,
            running: Cell::new(false),
        })
    }

    /// The dust moves on its own, so the scene is drawn every frame while the
    /// door is on screen — and not one frame longer.
    fn run(self: &Rc<Self>) {
        if self.running.replace(true) {
            return;
        }
        self.frame();
    }

    fn frame(self: &Rc<Self>) {
        let visible = self.canvas.is_connected() && self.draw();
        if !visible {
            self.running.set(false);
            return;
        }
        let this = Rc::clone(self);
        request_animation_frame(move || this.frame());
    }

    /// Progress through the pinned stretch, as the CSS timeline measures it:
    /// `contain 0%` when the stage pins, `contain 100%` when it lets go.
    fn progress(&self, viewport: f64) -> Option<f32> {
        let bounds = self.threshold.get_bounding_client_rect();
        if bounds.bottom() < 0.0 || bounds.top() > viewport {
            return None;
        }
        let travel = bounds.height() - viewport;
        Some(if travel > 1.0 {
            (-bounds.top() / travel).clamp(0.0, 1.0) as f32
        } else {
            0.0
        })
    }

    /// Draws one frame. Returns whether the door is on screen.
    fn draw(&self) -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let viewport = window
            .inner_height()
            .ok()
            .and_then(|h| h.as_f64())
            .unwrap_or(0.0);
        let Some(progress) = self.progress(viewport) else {
            return false;
        };
        let moment = scene::moment(progress);
        let time = window
            .performance()
            .map(|clock| (clock.now() / 1000.0) as f32)
            .unwrap_or(0.0);

        // Sharp, but bounded: a phone at 3× would shade nine times the pixels
        // of 1× for a difference nobody sees on a door in the dark.
        let ratio = window.device_pixel_ratio().min(1.75);
        let (css_w, css_h) = (
            self.canvas.client_width() as f64,
            self.canvas.client_height() as f64,
        );
        let (w, h) = (
            (css_w * ratio).round() as u32,
            (css_h * ratio).round() as u32,
        );
        if w == 0 || h == 0 {
            return true;
        }
        if self.canvas.width() != w || self.canvas.height() != h {
            self.canvas.set_width(w);
            self.canvas.set_height(h);
        }

        let gl = &self.gl;
        gl.viewport(0, 0, w as i32, h as i32);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        if moment.fade <= 0.0 && moment.dazzle <= 0.0 {
            return true;
        }

        let (eye, view_projection) = scene::camera(w as f32 / h as f32, moment.travel);
        let aperture = scene::aperture(moment.angle);

        gl.use_program(Some(&self.scene));
        let u = &self.uniforms;
        gl.uniform_matrix4fv_with_f32_array(Some(&u.view_projection), false, &view_projection);
        gl.uniform3f(Some(&u.camera), eye[0], eye[1], eye[2]);
        gl.uniform1f(Some(&u.aperture), aperture);
        gl.uniform1f(Some(&u.light), moment.light);
        gl.uniform1f(Some(&u.glow), moment.glow);
        gl.uniform1f(Some(&u.shaft), moment.shaft);
        gl.uniform1f(Some(&u.dazzle), moment.dazzle);
        gl.uniform1f(Some(&u.fade), moment.fade);
        gl.uniform1f(Some(&u.time), time);

        // The building, solid. Premultiplied by `fade`, so it dissolves into
        // the page once the camera is through.
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_mask(true);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        let solids = [
            (&self.building, scene::IDENTITY),
            (&self.left, scene::leaf_model(1.0, moment.angle)),
            (&self.right, scene::leaf_model(-1.0, moment.angle)),
        ];
        for (part, model) in solids {
            gl.uniform_matrix4fv_with_f32_array(Some(&u.model), false, &model);
            self.draw_part(part);
        }

        // Light, after: tested against the building so the wall hides it,
        // never writing depth, and added to whatever is behind — the verse.
        gl.depth_mask(false);
        gl.uniform_matrix4fv_with_f32_array(Some(&u.model), false, &scene::IDENTITY);
        self.draw_part(&self.glow);
        if moment.shaft > 0.0 {
            self.draw_part(&self.shaft);
        }

        gl.use_program(Some(&self.dust));
        let d = &self.dust_uniforms;
        gl.uniform_matrix4fv_with_f32_array(Some(&d.view_projection), false, &view_projection);
        gl.uniform3f(Some(&d.camera), eye[0], eye[1], eye[2]);
        gl.uniform1f(Some(&d.time), time);
        gl.uniform1f(Some(&d.aperture), aperture);
        gl.uniform1f(Some(&d.shaft), moment.shaft);
        gl.uniform1f(Some(&d.light), moment.light);
        gl.uniform1f(Some(&d.pixels), h as f32);
        gl.uniform1f(Some(&d.fade), moment.fade);
        gl.bind_vertex_array(Some(&self.motes));
        gl.draw_arrays(Gl::POINTS, 0, DUST as i32);

        if moment.dazzle > 0.0 {
            gl.use_program(Some(&self.scene));
            gl.disable(Gl::DEPTH_TEST);
            self.draw_part(&self.screen);
        }
        gl.bind_vertex_array(None);
        true
    }

    fn draw_part(&self, part: &Part) {
        self.gl.bind_vertex_array(Some(&part.vao));
        self.gl.draw_arrays(Gl::TRIANGLES, 0, part.count);
    }
}

fn upload_dust(gl: &Gl, program: &WebGlProgram) -> Option<WebGlVertexArrayObject> {
    let vao = gl.create_vertex_array()?;
    gl.bind_vertex_array(Some(&vao));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let seeds = js_sys::Float32Array::from(scene::motes(DUST).as_slice());
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &seeds, Gl::STATIC_DRAW);
    let location = gl.get_attrib_location(program, "aSeed");
    if location < 0 {
        return None;
    }
    gl.enable_vertex_attrib_array(location as u32);
    gl.vertex_attrib_pointer_with_i32(location as u32, 4, Gl::FLOAT, false, 0, 0);
    gl.bind_vertex_array(None);
    Some(vao)
}

fn compile(gl: &Gl, kind: u32, source: &str) -> Option<web_sys::WebGlShader> {
    let shader = gl.create_shader(kind)?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
        .as_bool()
        == Some(true)
    {
        Some(shader)
    } else {
        leptos::logging::warn!(
            "door: shader: {}",
            gl.get_shader_info_log(&shader).unwrap_or_default()
        );
        None
    }
}

fn link(gl: &Gl, vertex: &str, fragment: &str) -> Option<WebGlProgram> {
    let vertex = compile(gl, Gl::VERTEX_SHADER, vertex)?;
    let fragment = compile(gl, Gl::FRAGMENT_SHADER, fragment)?;
    let program = gl.create_program()?;
    gl.attach_shader(&program, &vertex);
    gl.attach_shader(&program, &fragment);
    gl.link_program(&program);
    if gl
        .get_program_parameter(&program, Gl::LINK_STATUS)
        .as_bool()
        == Some(true)
    {
        Some(program)
    } else {
        leptos::logging::warn!(
            "door: link: {}",
            gl.get_program_info_log(&program).unwrap_or_default()
        );
        None
    }
}

fn upload(gl: &Gl, program: &WebGlProgram, mesh: &Mesh) -> Option<Part> {
    let vao = gl.create_vertex_array()?;
    gl.bind_vertex_array(Some(&vao));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let array = js_sys::Float32Array::from(mesh.data.as_slice());
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &array, Gl::STATIC_DRAW);

    let stride = (scene::STRIDE * 4) as i32;
    for (name, size, offset) in [("aPos", 3, 0), ("aNormal", 3, 12), ("aMat", 1, 24)] {
        let location = gl.get_attrib_location(program, name);
        if location < 0 {
            return None;
        }
        gl.enable_vertex_attrib_array(location as u32);
        gl.vertex_attrib_pointer_with_i32(location as u32, size, Gl::FLOAT, false, stride, offset);
    }
    gl.bind_vertex_array(None);
    Some(Part {
        vao,
        count: mesh.vertex_count(),
    })
}
