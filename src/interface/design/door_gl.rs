//! The threshold's door, drawn in WebGL2 — a portal of scanned stone, oak
//! leaves that swing in, and behind them a dark hall that a beam of sun
//! crosses all at once (Gloire, 23 December 2026: « une vraie porte en 3D qui
//! s'ouvre », then « aussi qualy qu'un vrai jeu »).
//!
//! **It replaces the CSS door only where the CSS door runs**: the stage must
//! be pinned (`position: sticky`, i.e. scroll-driven animations supported and
//! no request for reduced motion), and WebGL2 must answer. Anywhere else this
//! does nothing, and the page is the one it was.
//!
//! What makes it look like a game is not polygons, it is how light is
//! handled. Five passes a frame:
//!
//! ```text
//! shadow    the sun's depth: the columns and the leaves, seen from the sun
//! scene     PBR in linear HDR — scanned textures, GGX, the oculus, the sun
//!           through the windows cut by the shadow map, dust motes
//! volume    half resolution: each pixel marches its ray through the air and
//!           gathers the light the haze scatters towards the eye — the beams
//! bloom     what burns bleeds: a chain of half-size blurs, added back up
//! composite exposure, a shoulder that keeps the darks exact, vignette, grain
//! ```
//!
//! No library: three.js would be a second download for one scene. The
//! geometry is built — and tested — in `door_scene`; this module uploads it
//! and lights it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, HtmlImageElement, WebGl2RenderingContext as Gl, WebGlFramebuffer,
    WebGlProgram, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
};

use super::devir_scene as devir;
use super::door_scene::{self as scene, Mesh, Pose};
use super::image;
use super::sanctuary_scene as sanctuary;
use super::temple_path::{self as walk, Room, Walk};

/// The constants of the scene, written once into every shader so the GLSL
/// and the tested Rust geometry cannot disagree.
fn prelude(hdr_scale: f32) -> String {
    let v = |p: [f32; 3]| format!("vec3({:.4}, {:.4}, {:.4})", p[0], p[1], p[2]);
    format!(
        "#version 300 es\n\
         precision highp float;\n\
         precision highp sampler2D;\n\
         #define HDR_SCALE {hdr_scale:.4}\n\
         const float LEAF_PLANE = {:.4};\n\
         const float REVEAL = {:.4};\n\
         const float HEIGHT = {:.4};\n\
         const float HALL_HALF = {:.4};\n\
         const float HALL_DEPTH = {:.4};\n\
         const float HALL_HEIGHT = {:.4};\n\
         const vec3 LIGHT = {};\n\
         const float OCULUS_RADIUS = {:.4};\n\
         const vec3 SUN_STEP = {};\n\
         const vec3 WINDOWS = {};\n\
         const float WINDOW_HALF = {:.4};\n\
         const float WINDOW_LOW = {:.4};\n\
         const float WINDOW_HIGH = {:.4};\n",
        scene::LEAF_PLANE,
        scene::REVEAL,
        scene::HEIGHT,
        scene::HALL_HALF,
        scene::HALL_DEPTH,
        scene::HALL_HEIGHT,
        v(scene::LIGHT),
        scene::OCULUS_RADIUS,
        v(scene::SUN_STEP),
        v(scene::WINDOWS),
        scene::WINDOW_HALF,
        scene::WINDOW_LOW,
        scene::WINDOW_HIGH,
    ) + &format!(
        "const float STELES = {:.1};\n\
         const float STELE_HALF = {:.4};\n\
         const float STELE_FACE = {:.4};\n\
         const float STELE_FIRST = {:.4};\n\
         const float STELE_STEP = {:.4};\n\
         const float ENGRAVE_LOW = {:.4};\n\
         const float ENGRAVE_HEIGHT = {:.4};\n\
         const float GROUND = {:.4};\n\
         const float ALTAR_Z = {:.4};\n\
         const float ALTAR_TOP = {:.4};\n\
         const float ALTAR_HALF = {:.4};\n\
         const int FLAME_TAG = {};\n\
         const vec4 FLAMES[7] = vec4[7]({});\n",
        scene::STELES as f32,
        scene::STELE_HALF,
        scene::HALL_HALF - 0.1,
        scene::stele(0).1,
        scene::stele(0).1 - scene::stele(1).1,
        ENGRAVE_LOW,
        ENGRAVE_HEIGHT,
        scene::GROUND,
        scene::ALTAR_Z,
        scene::ALTAR_TOP,
        scene::ALTAR_HALF,
        scene::FLAME_TAG,
        scene::FLAMES
            .iter()
            .map(|[x, z, h, t]| format!("vec4({x:.4}, {z:.4}, {h:.4}, {t:.4})"))
            .collect::<Vec<_>>()
            .join(", "),
    ) + &rooms_prelude()
}

/// The Heikhal's and the chamber's constants, for the same reason.
fn rooms_prelude() -> String {
    let v = |p: [f32; 3]| format!("vec3({:.4}, {:.4}, {:.4})", p[0], p[1], p[2]);
    let menorot = sanctuary::MENOROT
        .iter()
        .map(|[x, z]| v([*x, sanctuary::MENORAH_TOP + 0.12, *z]))
        .collect::<Vec<_>>()
        .join(", ");
    let lamps = sanctuary::lamps()
        .iter()
        .map(|[x, y, z, h]| format!("vec4({x:.4}, {y:.4}, {z:.4}, {h:.4})"))
        .collect::<Vec<_>>()
        .join(", ");
    let [lx0, lx1, lz0, lz1] = sanctuary::LISHKAH;
    format!(
        "const float VEIL_HIGH = {:.4};\n\
         const float DEVIR_BACK = {:.4};\n\
         const float HK_FRONT = {:.4};\n\
         const float HK_BACK = {:.4};\n\
         const float HK_HALF = {:.4};\n\
         const float HK_HIGH = {:.4};\n\
         const float VEIL_Z = {:.4};\n\
         const float VEIL_HALF = {:.4};\n\
         const vec2 DEVIR_DOOR = vec2({:.4}, {:.4});\n\
         const vec3 GLORY_AT = {};\n\
         const vec2 ARK_HALF = vec2({:.4}, {:.4});\n\
         const vec2 GREAT = vec2({:.4}, {:.4});\n\
         const vec3 GLORY = vec3(1.0, 0.76, 0.42);\n\
         const vec3 GOLD_ALTAR = {};\n\
         const float MENORAH_POWER = 2.6;\n\
         const vec3 MENOROT[10] = vec3[10]({menorot});\n\
         const int LAMP_TAG = {};\n\
         const vec4 LAMPS[{}] = vec4[{}]({lamps});\n\
         const vec4 LISHKAH = vec4({lx0:.4}, {lx1:.4}, {lz0:.4}, {lz1:.4});\n\
         const float LISHKAH_HIGH = {:.4};\n\
         const vec3 LISHKAH_LAMP = {};\n",
        sanctuary::VEIL_HIGH,
        sanctuary::DEVIR_BACK,
        sanctuary::FRONT,
        sanctuary::BACK,
        sanctuary::HALF,
        sanctuary::HIGH,
        sanctuary::VEIL_Z,
        sanctuary::VEIL_HALF,
        sanctuary::DEVIR_DOOR[0],
        sanctuary::DEVIR_DOOR[1],
        v(devir::BETWEEN),
        devir::ARK_HALF[0],
        devir::ARK_HALF[1],
        devir::GREAT_X,
        devir::GREAT_Z,
        v([
            sanctuary::ALTAR[0],
            sanctuary::ALTAR_TOP,
            sanctuary::ALTAR[2]
        ]),
        sanctuary::LAMP_TAG,
        sanctuary::LAMPS,
        sanctuary::LAMPS,
        sanctuary::LISHKAH_HIGH,
        v(sanctuary::LISHKAH_LAMP),
    )
}

/// The band of the stèle the numeral is cut into, near its head.
const ENGRAVE_LOW: f32 = 2.75;
const ENGRAVE_HEIGHT: f32 = 0.8;
/// The atlas of numerals: one square cell per stèle, stacked.
const ENGRAVE_CELL: u32 = 256;

/// The light of the scene, shared by the surfaces, the air and the dust.
/// Every light falls off through a soft edge — a penumbra that widens with
/// distance from what casts it — because a hard-edged light is a painted one
/// (Gloire, 24 December 2026: « en dégradé, comme une lumière »).
const COMMON: &str = r#"
const float PI = 3.14159265;
const vec3 WARM = vec3(1.0, 0.70, 0.40);
const vec3 SUN = vec3(1.0, 0.82, 0.58);
const float LAMP_POWER = 7.0;
const float SUN_POWER = 16.0;

uniform mat4 uSunVP;
uniform sampler2D uShadow;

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

// A box [-halfWidth, halfWidth] seen through a window of half width `pen`:
// 1 well inside, 0 well outside, a ramp across the edge. When the window is
// wider than the box — a seam seen from far — it dims instead of spreading.
float blurredBox(float x, float halfWidth, float pen) {
  float overlap = max(0.0, min(x + pen, halfWidth) - max(x - pen, -halfWidth));
  return overlap / (2.0 * pen);
}

// The oculus's light, at a point in front of the leaves: it reaches it only
// through the gap they leave.
float doorway(vec3 p, float aperture) {
  float t = (LEAF_PLANE - LIGHT.z) / (p.z - LIGHT.z);
  vec2 hit = LIGHT.xy + (p.xy - LIGHT.xy) * t;
  float pen = 0.012 + 0.11 * max(p.z - LEAF_PLANE, 0.0);
  return blurredBox(hit.x, aperture, pen) * blurredBox(hit.y - HEIGHT * 0.5, HEIGHT * 0.5, pen);
}

// The sun, at a point of the hall: it arrives only through the windows.
float windows(vec3 p) {
  if (p.z > -REVEAL || p.x > HALL_HALF) return 0.0;
  float s = (HALL_HALF - p.x) / (-SUN_STEP.x);
  vec3 w = p - SUN_STEP * s;
  float pen = 0.03 + 0.045 * s;
  float band = blurredBox(w.y - (WINDOW_LOW + WINDOW_HIGH) * 0.5, (WINDOW_HIGH - WINDOW_LOW) * 0.5, pen);
  float across = 0.0;
  for (int i = 0; i < 3; i++) across += blurredBox(w.z - WINDOWS[i], WINDOW_HALF, pen);
  return band * min(across, 1.0);
}

float lampFall(vec3 p) {
  float d = distance(p, LIGHT);
  return 1.0 / (1.0 + d * d * 0.012);
}

float phase(float c, float g) {
  float g2 = g * g;
  return (1.0 - g2) / (4.0 * PI * pow(1.0 + g2 - 2.0 * g * c, 1.5));
}

float sunShadow(vec3 p) {
  vec4 c = uSunVP * vec4(p, 1.0);
  vec3 q = c.xyz * 0.5 + 0.5;
  if (any(lessThan(q, vec3(0.0))) || any(greaterThan(q, vec3(1.0)))) return 1.0;
  return step(q.z - 0.004, texture(uShadow, q.xy).r);
}
"#;

const SCENE_VERTEX: &str = r#"
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in float aMat;
uniform mat4 uModel;
uniform mat4 uViewProj;
uniform float uVeil;
uniform float uTime;
out vec3 vWorld;
out vec3 vLocal;
out vec3 vLocalNormal;
flat out int vMat;
void main() {
  vec3 pos = aPos;
  if (int(aMat + 0.5) == 11) {
    // Drawn from its rings, the hem follows: the lower the cloth, the later
    // it moves. And it is never quite still.
    float low = 1.0 - aPos.y / VEIL_HIGH;
    float here = 1.0 - 0.82 * smoothstep(0.0, 1.0, clamp(uVeil * (1.0 + 0.45 * low) - 0.45 * low, 0.0, 1.0));
    float top = 1.0 - 0.82 * smoothstep(0.0, 1.0, uVeil);
    pos.x *= here / top;
    pos.z += low * (0.018 * sin(uTime * 0.9 + aPos.x * 5.0) + 0.16 * uVeil * (1.0 - uVeil) * sin(aPos.x * 3.0));
  }
  vec4 world = uModel * vec4(pos, 1.0);
  vWorld = world.xyz;
  vLocal = aPos;
  vLocalNormal = aNormal;
  vMat = int(aMat + 0.5);
  gl_Position = uViewProj * world;
}
"#;

const SCENE_FRAGMENT: &str = r#"
in vec3 vWorld;
in vec3 vLocal;
in vec3 vLocalNormal;
flat in int vMat;
uniform mat4 uModel;
uniform vec3 uCam;
uniform float uAperture;
uniform float uLamp;
uniform float uSun;
uniform vec3 uStele;
uniform float uSteleLight;
uniform float uTime;
uniform vec3 uPointer;
uniform float uPointerRadius;
uniform sampler2D uEngraving;
uniform float uVeil;
// The light between the keruvim (Exodus 25:22), 0 to 1.
uniform float uGlory;

// Which room a point is in: 0 out under the sky, 1 the Ulam, 2 the Heikhal,
// 3 the Devir, 4 the scribe's chamber. Each has its own light.
int region(vec3 p) {
  if (p.x > LISHKAH.x - 0.02 && p.x < LISHKAH.y + 0.02 && p.z > LISHKAH.z - 0.02
      && p.z < LISHKAH.w + 0.02 && p.y < LISHKAH_HIGH + 0.01) return 4;
  if (abs(p.x) < HK_HALF + 1.0 && p.z < -HALL_DEPTH - 0.001) return p.z < HK_BACK - 0.001 ? 3 : 2;
  if (p.z < -REVEAL + 0.001 && abs(p.x) < HALL_HALF + 1.0) return 1;
  return 0;
}

// The carving under the Heikhal's gold (1 Kings 6:29): panels in a raised
// frame, each holding an open flower, a palm or a keruv, in turn. A height,
// 0 to 1, at a point of the wall in metres.
float carving(vec2 q) {
  vec2 cell = vec2(1.2, 1.8);
  vec2 id = floor(q / cell);
  vec2 f = (fract(q / cell) - 0.5) * cell;
  vec2 e = abs(f) - (cell * 0.5 - 0.1);
  float frame = smoothstep(-0.05, -0.02, max(e.x, e.y));
  float k = mod(id.x + 2.0 * id.y, 3.0);
  float m = 0.0;
  if (k < 0.5) {
    float r = length(f);
    float a = atan(f.y, f.x);
    float petal = 0.3 * (0.62 + 0.38 * abs(cos(4.0 * a)));
    m = (1.0 - smoothstep(petal - 0.03, petal, r)) * 0.7 + (1.0 - smoothstep(0.06, 0.08, r)) * 0.3;
  } else if (k < 1.5) {
    float trunk = (1.0 - smoothstep(0.025, 0.04, abs(f.x))) * step(f.y, 0.3) * step(-0.72, f.y);
    vec2 c = f - vec2(0.0, 0.3);
    float fronds = 0.0;
    for (int i = 0; i < 6; i++) {
      float a = (float(i) - 2.5) * 0.55;
      vec2 dir = normalize(vec2(sin(a), cos(a) - 0.25));
      vec2 o = c - dir * 0.22;
      vec2 r = vec2(dot(o, dir), dot(o, vec2(-dir.y, dir.x)));
      fronds = max(fronds, 1.0 - smoothstep(0.8, 1.0, length(r / vec2(0.24, 0.04))));
    }
    m = max(trunk, fronds) * 0.8;
  } else {
    float body = 1.0 - smoothstep(0.85, 1.0, length((f - vec2(0.0, -0.22)) / vec2(0.1, 0.28)));
    float head = 1.0 - smoothstep(0.06, 0.075, length(f - vec2(0.0, 0.15)));
    float wings = 0.0;
    for (int s = -1; s <= 1; s += 2) {
      float sd = float(s);
      vec2 o = f - vec2(0.2 * sd, 0.2);
      float a = -0.45 * sd;
      vec2 r = vec2(cos(a) * o.x - sin(a) * o.y, sin(a) * o.x + cos(a) * o.y);
      wings = max(wings, 1.0 - smoothstep(0.85, 1.0, length(r / vec2(0.075, 0.36))));
    }
    m = max(max(body, head), wings) * 0.8;
  }
  return max(frame * 0.55, m);
}

// How deep the numeral of its section is cut at this point of a stèle's face:
// 0 off the letters, 1 in them. Read from the atlas the renderer draws with
// the page's own numerals, so a section renumbered is a stèle re-cut.
float engraving(vec3 p, vec3 n) {
  if (abs(abs(p.x) - STELE_FACE) > 0.01) return 0.0;
  float side = sign(p.x);
  if (n.x * side > -0.5) return 0.0;
  float k = floor((STELE_FIRST - p.z) / STELE_STEP + 0.5);
  if (k < 0.0 || k > STELES - 1.0) return 0.0;
  // Left wall for the even stèles, right for the odd.
  if ((mod(k, 2.0) < 0.5) != (side < 0.0)) return 0.0;
  float zk = STELE_FIRST - STELE_STEP * k;
  // Left to right as seen from the aisle.
  float u = (p.z - zk) * side / (2.0 * STELE_HALF) + 0.5;
  float v = (p.y - ENGRAVE_LOW) / ENGRAVE_HEIGHT;
  // The cell is square; the band is wider than tall: keep the letters' shape.
  u = (u - 0.5) * (2.0 * STELE_HALF) / ENGRAVE_HEIGHT + 0.5;
  if (u < 0.0 || u > 1.0 || v < 0.0 || v > 1.0) return 0.0;
  return texture(uEngraving, vec2(u, (k + 1.0 - v) / STELES)).r;
}
uniform sampler2D uWallColor;
uniform sampler2D uWallRelief;
uniform sampler2D uWoodColor;
uniform sampler2D uWoodRelief;
uniform sampler2D uFloorColor;
uniform sampler2D uFloorRelief;
out vec4 outColor;

vec3 lin(vec3 c) { return pow(c, vec3(2.2)); }

// The scanned stone is grey-brown; the site is an aubergine night. Keep the
// texture's light and shade, give it the palette's hue.
vec3 tint(vec3 albedo, vec3 hue) {
  float l = dot(albedo, vec3(0.2126, 0.7152, 0.0722));
  return mix(hue * l * 2.6, albedo, 0.1);
}

// Triplanar mapping: no UVs, the texture is projected along the three axes
// and blended by the normal. Normals are combined by Ben Golus's "whiteout"
// blend. `turn` rotates the projection a quarter turn — planks stand up.
vec3 triplanar(sampler2D colorMap, sampler2D reliefMap, vec3 p, vec3 n, float scale, bool turn,
               out vec3 albedo, out float rough) {
  vec3 w = pow(abs(n), vec3(4.0));
  w /= w.x + w.y + w.z;
  vec2 ux = p.zy * scale;
  vec2 uy = p.xz * scale;
  vec2 uz = p.xy * scale;
  if (turn) { ux = ux.yx; uz = uz.yx; }
  albedo = texture(colorMap, ux).rgb * w.x + texture(colorMap, uy).rgb * w.y + texture(colorMap, uz).rgb * w.z;
  vec3 rx = texture(reliefMap, ux).rgb;
  vec3 ry = texture(reliefMap, uy).rgb;
  vec3 rz = texture(reliefMap, uz).rgb;
  rough = rx.b * w.x + ry.b * w.y + rz.b * w.z;
  vec3 tx = vec3(rx.rg * 2.0 - 1.0, 0.0);
  vec3 ty = vec3(ry.rg * 2.0 - 1.0, 0.0);
  vec3 tz = vec3(rz.rg * 2.0 - 1.0, 0.0);
  if (turn) { tx.xy = tx.yx; tz.xy = tz.yx; }
  tx.z = sqrt(max(1.0 - dot(tx.xy, tx.xy), 0.0));
  ty.z = sqrt(max(1.0 - dot(ty.xy, ty.xy), 0.0));
  tz.z = sqrt(max(1.0 - dot(tz.xy, tz.xy), 0.0));
  tx = vec3(tx.xy + n.zy, abs(tx.z) * n.x);
  ty = vec3(ty.xy + n.xz, abs(ty.z) * n.y);
  tz = vec3(tz.xy + n.xy, abs(tz.z) * n.z);
  return normalize(tx.zyx * w.x + ty.xzy * w.y + tz.xyz * w.z);
}

// Cook-Torrance: GGX distribution, Smith geometry, Schlick Fresnel.
vec3 brdf(vec3 n, vec3 v, vec3 l, vec3 albedo, float rough, float metal) {
  vec3 h = normalize(v + l);
  float nl = max(dot(n, l), 0.0);
  if (nl <= 0.0) return vec3(0.0);
  float nv = max(dot(n, v), 1e-3);
  float nh = max(dot(n, h), 0.0);
  float a = rough * rough;
  float a2 = a * a;
  float dd = nh * nh * (a2 - 1.0) + 1.0;
  float d = a2 / (PI * dd * dd);
  float k = (rough + 1.0) * (rough + 1.0) / 8.0;
  float g = nv / (nv * (1.0 - k) + k) * nl / (nl * (1.0 - k) + k);
  vec3 f0 = mix(vec3(0.04), albedo, metal);
  vec3 f = f0 + (1.0 - f0) * pow(1.0 - max(dot(v, h), 0.0), 5.0);
  vec3 spec = d * g * f / (4.0 * nv * nl + 1e-4);
  vec3 kd = (1.0 - f) * (1.0 - metal);
  return (kd * albedo / PI + spec) * nl;
}

float shadowSoft(vec3 p) {
  vec4 c = uSunVP * vec4(p, 1.0);
  vec3 q = c.xyz * 0.5 + 0.5;
  if (any(lessThan(q, vec3(0.0))) || any(greaterThan(q, vec3(1.0)))) return 1.0;
  float texel = 1.0 / 1024.0;
  float lit = 0.0;
  for (int i = -1; i <= 1; i++)
    for (int j = -1; j <= 1; j++)
      lit += step(q.z - 0.004, texture(uShadow, q.xy + vec2(i, j) * texel * 1.5).r);
  return lit / 9.0;
}

void main() {
  vec3 nLocal = normalize(vLocalNormal);
  vec3 albedo;
  float rough;
  float metal = 0.0;
  vec3 n;
  if (vMat == 0) {
    n = triplanar(uWallColor, uWallRelief, vLocal, nLocal, 0.38, false, albedo, rough);
    albedo = tint(albedo, lin(vec3(0.52, 0.25, 0.36)));
  } else if (vMat == 1) {
    n = triplanar(uWallColor, uWallRelief, vLocal, nLocal, 0.62, false, albedo, rough);
    albedo = tint(albedo, lin(vec3(0.62, 0.36, 0.43)));
  } else if (vMat == 2) {
    n = triplanar(uWoodColor, uWoodRelief, vLocal, nLocal, 0.8, false, albedo, rough);
    albedo = tint(albedo, lin(vec3(0.46, 0.25, 0.20)));
  } else if (vMat == 3) {
    n = nLocal;
    albedo = lin(vec3(0.83, 0.68, 0.40));
    rough = 0.36 + 0.2 * valueNoise(vLocal * 40.0);
    metal = 1.0;
  } else if (vMat == 5) {
    // Beaten earth: the flagstones' grain, far larger, and dust over it.
    n = triplanar(uFloorColor, uFloorRelief, vLocal, nLocal, 0.11, false, albedo, rough);
    albedo = tint(albedo, lin(vec3(0.34, 0.22, 0.22))) * (0.75 + 0.5 * valueNoise(vLocal * 0.7));
    rough = 0.95;
  } else if (vMat == 8) {
    // Bronze: dark, warm, a little rough, with a green-brown patina in the
    // hollows the noise picks out.
    n = nLocal;
    float patina = smoothstep(0.45, 0.8, valueNoise(vLocal * 3.1));
    albedo = mix(lin(vec3(0.42, 0.27, 0.16)), lin(vec3(0.24, 0.26, 0.18)), patina * 0.7);
    albedo *= 0.8 + 0.3 * valueNoise(vLocal * 11.0);
    rough = 0.42 + 0.3 * patina;
    metal = 1.0 - 0.6 * patina;
  } else if (vMat == 7) {
    n = nLocal;
    albedo = vec3(0.0);
    rough = 1.0;
  } else if (vMat == 9) {
    // Beaten gold over carved cedar. The walls carry the carving; the floor
    // is boards overlaid; the furniture is plain, worked smooth.
    n = nLocal;
    bool wall = abs(nLocal.y) < 0.5 && (abs(abs(vLocal.x) - HK_HALF) < 0.02
      || abs(vLocal.z - HK_FRONT) < 0.02 || abs(vLocal.z - HK_BACK) < 0.02
      || abs(vLocal.z - DEVIR_BACK) < 0.02);
    float relief = 1.0;
    if (wall) {
      vec3 tu = abs(nLocal.x) > 0.5 ? vec3(0.0, 0.0, 1.0) : vec3(1.0, 0.0, 0.0);
      vec2 q = vec2(dot(vLocal, tu), vLocal.y);
      float h0 = carving(q);
      float hu = (carving(q + vec2(0.012, 0.0)) - h0) / 0.012;
      float hv = (carving(q + vec2(0.0, 0.012)) - h0) / 0.012;
      n = normalize(nLocal - (tu * hu + vec3(0.0, 1.0, 0.0) * hv) * 0.03);
      relief = 0.55 + 0.45 * h0;
    }
    float beat = valueNoise(vLocal * 9.0);
    albedo = lin(vec3(0.86, 0.64, 0.31)) * (0.82 + 0.18 * beat) * relief;
    bool floor_ = nLocal.y > 0.5 && vLocal.y < 0.01;
    if (floor_) albedo *= 0.9 + 0.1 * step(0.03, fract(vLocal.x / 0.48));
    rough = (wall ? mix(0.55, 0.28, relief) : floor_ ? 0.4 : 0.3) + 0.08 * beat;
    metal = 0.85;
  } else if (vMat == 10) {
    n = triplanar(uWoodColor, uWoodRelief, vLocal, nLocal, 1.1, true, albedo, rough);
    albedo = tint(albedo, lin(vec3(0.58, 0.32, 0.20)));
  } else if (vMat == 11) {
    // The veil (Exodus 26:31): blue, purple and scarlet on twined linen,
    // and keruvim, « the work of a skilled weaver ». One face is drawn, lit
    // from whichever side one stands on.
    vec3 scaled = vec3(uModel[0][0], 1.0, uModel[2][2]);
    n = nLocal / (scaled * scaled);
    if (dot(mat3(uModel) * n, uCam - vWorld) < 0.0) n = -n;
    vec2 q = vec2(vLocal.x * VEIL_HALF, vLocal.y);
    float band = fract(q.y / 0.96);
    vec3 blue = lin(vec3(0.10, 0.18, 0.50)), purple = lin(vec3(0.36, 0.11, 0.33));
    vec3 scarlet = lin(vec3(0.64, 0.08, 0.08)), linen = lin(vec3(0.80, 0.74, 0.62));
    vec3 thread = lin(vec3(0.93, 0.74, 0.36));
    albedo = band < 0.72 ? mix(blue, purple, smoothstep(0.30, 0.50, band)) : scarlet;
    // Borders of linen above and below the scarlet, with a running thread.
    float border = min(abs(band - 0.73), abs(band - 0.985)) * 0.96;
    albedo = mix(linen, albedo, smoothstep(0.010, 0.014, border));
    vec2 rosette = vec2(fract(q.x / 0.155) - 0.5, (band - 0.857) * 0.96 / 0.155);
    float petal = length(rosette) - 0.2 - 0.09 * cos(6.0 * atan(rosette.y, rosette.x));
    albedo = mix(thread, albedo, smoothstep(0.0, 0.05, petal));
    // Its hems, above and below.
    albedo = mix(linen, albedo, smoothstep(0.05, 0.055, min(q.y, VEIL_HIGH - q.y)));
    // A keruv in every span: head, robe, and two wings of four feathers.
    vec2 f = vec2((fract(q.x / 0.517) - 0.5) * 0.517, band * 0.96 - 0.35);
    vec2 g = vec2(abs(f.x), f.y);
    float robe = max(abs(f.x) - (0.028 + 0.16 * clamp(0.1 - f.y, 0.0, 0.33)), abs(f.y + 0.09) - 0.17);
    float keruv = min(robe, length((f - vec2(0.0, 0.135)) / vec2(1.0, 1.2)) - 0.036);
    for (int k = 0; k < 5; k++) {
      float a = 0.25 + 0.42 * float(k);
      vec2 dir = vec2(sin(a), cos(a));
      vec2 o = g - vec2(0.02, 0.05);
      float along = dot(o, dir), off = dot(o, vec2(dir.y, -dir.x));
      float reach = 0.235 - 0.012 * float(k);
      keruv = min(keruv, max(abs(off) - 0.021 * sqrt(max(1.0 - pow(along / reach, 4.0), 0.0)),
                             max(-along, along - reach)));
    }
    keruv = max(keruv, 0.06 - min(q.y, VEIL_HIGH - q.y));
    float figure = 1.0 - smoothstep(-0.002, 0.003, keruv);
    // An outline of night thread, so the gold stands off the ground.
    albedo *= 1.0 - 0.6 * (smoothstep(0.012, 0.004, keruv) - figure);
    albedo = mix(albedo, thread, figure * 0.92);
    albedo *= 0.84 + 0.16 * sin(q.x * 700.0) * sin(q.y * 700.0);
    rough = mix(0.8, 0.45, figure);
    metal = 0.5 * figure;
  } else if (vMat == 12) {
    n = nLocal;
    albedo = lin(vec3(0.80, 0.71, 0.55)) * (0.85 + 0.2 * valueNoise(vLocal * 30.0));
    rough = 0.8;
  } else if (vMat == 13) {
    // Fired clay: the wheel's rings round the body, a slip a little
    // lighter near the lip, the fire's blush here and there.
    n = nLocal;
    float rings = 0.5 + 0.5 * sin(vLocal.y * 260.0 + valueNoise(vLocal * 6.0) * 3.0);
    float blush = smoothstep(0.55, 0.85, valueNoise(vLocal * 2.2));
    albedo = mix(lin(vec3(0.58, 0.36, 0.22)), lin(vec3(0.36, 0.24, 0.18)), blush * 0.6);
    albedo *= (0.86 + 0.08 * rings) * (0.9 + 0.15 * valueNoise(vLocal * 18.0));
    rough = 0.82 - 0.1 * rings;
  } else if (vMat == 14) {
    // Lime plaster, trowelled: no joints — the stone's texture showed its
    // courses through it — only the hand's unevenness: broad clouds, a fine
    // grain, the damp that climbs from the floor.
    vec3 q = vLocal;
    float broad = 0.6 * valueNoise(q * 1.3) + 0.4 * valueNoise(q * 3.7);
    float grain = valueNoise(q * 41.0);
    float h0 = valueNoise(q * 2.3);
    vec3 grad = vec3(valueNoise(q * 2.3 + vec3(0.03, 0.0, 0.0)) - h0,
                     valueNoise(q * 2.3 + vec3(0.0, 0.03, 0.0)) - h0,
                     valueNoise(q * 2.3 + vec3(0.0, 0.0, 0.03)) - h0) / 0.03;
    n = normalize(nLocal - (grad - nLocal * dot(grad, nLocal)) * 0.025);
    float damp = 1.0 - smoothstep(0.0, 0.7, q.y);
    albedo = lin(vec3(0.62, 0.55, 0.47)) * (0.8 + 0.18 * broad + 0.06 * grain) * (1.0 - 0.28 * damp);
    rough = 0.93;
  } else {
    n = triplanar(uFloorColor, uFloorRelief, vLocal, nLocal, 0.42, false, albedo, rough);
    albedo = tint(albedo, lin(vec3(0.48, 0.27, 0.34)));
  }
  n = normalize(mat3(uModel) * n);
  rough = clamp(rough, 0.12, 1.0);

  // The numeral cut into the stèle: the groove holds shadow, and a trace of
  // old gilding at its bottom catches the lamp.
  if (vMat == 1) {
    float cut = engraving(vWorld, n);
    albedo = mix(albedo * (1.0 - 0.55 * cut), lin(vec3(0.80, 0.66, 0.40)) * 0.55, 0.6 * cut);
    rough = mix(rough, 0.35, cut);
  }

  vec3 p = vWorld;
  vec3 v = normalize(uCam - p);
  // Inside is the hall, not everything behind the façade's plane: the
  // platform beside the building and its flanks are out under the night.
  int reg = region(p);
  bool inside = reg == 1;
  vec3 c = vec3(0.0);

  // The oculus: through the door for what is in front of it, everywhere —
  // dimmer — in the hall. Never past the hall's own walls.
  float lampSeen = reg >= 2 ? 0.0 : p.z > LEAF_PLANE ? doorway(p, uAperture) : (inside ? 0.1 : 1.0);
  c += brdf(n, v, normalize(LIGHT - p), albedo, rough, metal) * WARM * uLamp * LAMP_POWER * lampSeen * lampFall(p);

  // The sun, through the windows, cut by the columns.
  if (inside && uSun > 0.0) {
    float m = windows(p);
    if (m > 0.0005)
      c += brdf(n, v, -normalize(SUN_STEP), albedo, rough, metal) * SUN * uSun * SUN_POWER * m * shadowSoft(p);
  }

  // The stèle being read: a lamp held up in front of it, warm and soft.
  if (uSteleLight > 0.0) {
    vec3 toLamp = uStele - p;
    float d = length(toLamp);
    float fall = uSteleLight * 9.0 / (1.0 + d * d * 1.2) * smoothstep(3.6, 1.0, d);
    c += brdf(n, v, toLamp / d, albedo, rough, metal) * WARM * fall;
  }

  // The pointer is a small lamp held up to the stone: where it passes, the
  // wall warms. In screen space, so it is always under the cursor; turned to
  // the eye, so a face seen square catches it best.
  if (uPointer.z > 0.0) {
    vec2 dp = (gl_FragCoord.xy - uPointer.xy) / uPointerRadius;
    float glow = uPointer.z * exp(-dot(dp, dp));
    c += albedo * WARM * glow * (0.35 + 0.65 * max(dot(n, v), 0.0)) * (reg > 0 ? 7.0 : 6.0);
  }

  if (reg == 2 || reg == 3) {
    // The Heikhal: its seventy lamps, gathered by lampstand, and the coals of
    // the altar of gold. No window lets in more than the night.
    float flick = 0.92 + 0.05 * sin(uTime * 7.0) + 0.03 * sin(uTime * 13.0 + 1.3);
    for (int k = 0; k < 10; k++) {
      vec3 l = MENOROT[k] - p;
      float d2 = dot(l, l);
      c += brdf(n, v, l * inversesqrt(d2), albedo, rough, metal) * WARM * MENORAH_POWER * flick / (1.0 + d2 * 0.9);
    }
    vec3 la = GOLD_ALTAR + vec3(0.0, 0.08, 0.0) - p;
    float da = dot(la, la);
    c += brdf(n, v, la * inversesqrt(da), albedo, rough, metal) * vec3(1.0, 0.4, 0.12) * 1.4 / (1.0 + da * 2.0);
    // Gold gives back the lamplit room around it.
    c += albedo * metal * WARM * 0.05 + albedo * vec3(0.006, 0.004, 0.004);
    // The coals of incense on the altar's top.
    if (vMat == 9 && abs(p.y - GOLD_ALTAR.y) < 0.004 && abs(p.x - GOLD_ALTAR.x) < 0.24
        && abs(p.z - GOLD_ALTAR.z) < 0.24) {
      vec2 q = p.xz - GOLD_ALTAR.xz;
      float crack = smoothstep(0.6, 0.8, valueNoise(vec3(q * 22.0, uTime * 0.3)));
      c = vec3(0.04, 0.02, 0.015) + vec3(1.0, 0.35, 0.08) * (0.05 + 0.9 * crack) * (0.8 + 0.2 * sin(uTime * 1.3));
    }
    // The narrow windows high in the walls (6:4): only the night.
    if (vMat == 9 && abs(abs(p.x) - HK_HALF) < 0.02 && p.y > 8.4 && p.y < 10.0
        && abs(mod(p.z - HK_FRONT + 0.6, 3.3) - 1.65) < 0.16) {
      c = lin(vec3(0.05, 0.06, 0.12));
    }
    // Behind the veil nothing is lit; what reaches it comes through the
    // doorway once the veil is drawn.
    if (reg == 3) c *= 0.04 + 0.2 * uVeil;

    // The light from between the keruvim, above the cover (Exodus 25:22).
    // In the Devir it falls on everything; in the Heikhal, only what sees it
    // through the doorway, as wide as the veil is drawn.
    if (uGlory > 0.0) {
      vec3 lg = GLORY_AT - p;
      float dg = dot(lg, lg);
      float seen = 1.0;
      if (reg == 2) {
        vec3 q = mix(p, GLORY_AT, (HK_BACK - p.z) / (GLORY_AT.z - p.z));
        seen = (1.0 - smoothstep(0.75, 1.0, abs(q.x) / (DEVIR_DOOR.x * max(uVeil, 0.02))))
             * (1.0 - smoothstep(DEVIR_DOOR.y - 0.3, DEVIR_DOOR.y, q.y));
      }
      c += brdf(n, v, lg * inversesqrt(dg), albedo, rough, metal)
         * GLORY * 9.0 * uGlory * seen / (1.1 + dg);
      if (reg == 3) {
        // Six walls of gold give the light back. What polished gold shows is
        // the room it stands in: the side the light is on bright, the lit
        // veil and doorway before it, the floor a shade under the walls.
        vec3 r = reflect(-v, n);
        float toward = smoothstep(-0.2, 1.0, dot(r, lg * inversesqrt(dg)));
        float before = smoothstep(-0.1, 0.9, r.z);
        float room = 0.09 + 0.36 * toward + 0.42 * before * smoothstep(-0.5, 0.35, r.y);
        room *= mix(0.45, 1.0, smoothstep(-0.12, 0.10, r.y));
        // What stands on the floor keeps the light from under it.
        if (n.y > 0.5 && p.y < 0.02) {
          vec2 ark = max(abs(p.xz - GLORY_AT.xz) - ARK_HALF, 0.0);
          room *= 1.0 - 0.75 * exp(-dot(ark, ark) * 28.0);
          vec2 feet = vec2(abs(p.x) - GREAT.x, p.z - GREAT.y);
          feet.x = abs(feet.x) - 0.19;
          room *= 1.0 - 0.8 * exp(-dot(feet, feet) * 26.0);
          c *= 1.0 - 0.6 * exp(-dot(feet, feet) * 40.0);
        }
        float near = 1.0 / (1.0 + 0.10 * dg);
        float rim = pow(1.0 - max(dot(n, v), 0.0), 4.0);
        c += (albedo * room + GLORY * rim * 0.10) * GLORY * uGlory * near * 1.3;
      }
    }
  } else if (reg == 4) {
    // The scribe's chamber: his lamp on the table, the night at the window.
    vec3 l = LISHKAH_LAMP + vec3(0.0, 0.07, 0.0) - p;
    float d2 = dot(l, l);
    float flick = 0.88 + 0.08 * sin(uTime * 9.0) + 0.04 * sin(uTime * 21.0 + 2.0);
    c += brdf(n, v, l * inversesqrt(d2), albedo, rough, metal) * WARM * 6.5 * flick / (1.0 + d2 * 1.5);
    c += brdf(n, v, normalize(vec3(-1.0, 0.35, 0.15)), albedo, rough, metal) * vec3(0.30, 0.30, 0.52) * 0.3;
    c += albedo * vec3(0.01, 0.008, 0.009);
  }

  // Outside, a cool night from above, just enough to read the stone.
  if (reg == 0) {
    c += brdf(n, v, normalize(vec3(-0.35, 0.8, 0.6)), albedo, rough, metal) * vec3(0.34, 0.26, 0.46) * 2.0;
    // Fires at the foot of the façade: the stone glows warm from below and
    // sinks into the night towards the top, where the parapet stands out
    // against the sky.
    float foot = exp(-max(p.y, 0.0) * 0.32) * (1.0 - smoothstep(3.0, 7.5, abs(p.x)));
    float facing = smoothstep(-0.8, 0.4, p.z);
    c += albedo * WARM * 0.7 * foot * facing * (0.5 + 0.5 * max(n.z, 0.0));
    // The fire on the altar: the one light of the court, flickering.
    {
      vec3 l = vec3(0.0, ALTAR_TOP + 0.55, ALTAR_Z) - p;
      float d2 = dot(l, l);
      float flicker = 0.82 + 0.1 * sin(uTime * 11.0) + 0.08 * sin(uTime * 23.0 + 4.1);
      c += brdf(n, v, normalize(l), albedo, rough, metal) * WARM * 46.0 * flicker / (1.0 + d2);
    }
    // The braziers of the great court: the nearest along the colonnade, its
    // light gone before the next one's begins — two unequal reflections
    // meeting drew an edge across the paving —, and the pair by the gate.
    if (p.z > 1.0) {
      float s = p.x < 0.0 ? -1.0 : 1.0;
      float at = 10.0 + 12.0 * clamp(floor((p.z - 4.0) / 12.0), 0.0, 2.0);
      float reach = (1.0 - smoothstep(2.5, 6.0, abs(p.z - at))) * smoothstep(0.0, 6.0, abs(p.x));
      for (int i = 0; i < 3; i++) {
        vec3 b = i == 0 ? vec3(s * 12.6, 1.25, at) : vec3(i == 1 ? -4.6 : 4.6, 1.25, 36.6);
        vec3 l = b - p;
        float d2 = dot(l, l);
        if (d2 > 400.0) continue;
        float beat = 0.84 + 0.1 * sin(uTime * 10.0 + b.z) + 0.06 * sin(uTime * 21.0 + b.x);
        float fall = (i == 0 ? reach : 1.0) * (1.0 - smoothstep(200.0, 400.0, d2)) / (1.0 + d2);
        c += brdf(n, v, l * inversesqrt(d2), albedo, rough, metal) * WARM * 62.0 * beat * fall;
      }
    }
  }
  c += albedo * (reg == 1 ? vec3(0.006, 0.004, 0.006) : reg == 0 ? vec3(0.05, 0.03, 0.045) : vec3(0.0));

  // The braziers' fire: white at the heart, red at the tips, alive.
  // The bed of coals on the altar's grating: the fire's foot, glowing and
  // breathing, so the flames rise out of something.
  if (vMat == 8 && abs(p.y - ALTAR_TOP) < 0.01 && abs(p.x) < ALTAR_HALF - 0.12
      && abs(p.z - ALTAR_Z) < ALTAR_HALF - 0.12) {
    // Dark charcoal, lit from within along its cracks; hotter towards the
    // middle, under the tallest tongue.
    vec2 q = vec2(p.x, p.z - ALTAR_Z);
    float coal = valueNoise(vec3(q * 4.0, uTime * 0.25)) * 0.6 + valueNoise(vec3(q * 9.0, 3.0)) * 0.4;
    float crack = smoothstep(0.62, 0.8, valueNoise(vec3(q * 15.0, uTime * 0.4)));
    float heart = 1.0 - smoothstep(0.2, ALTAR_HALF, length(q));
    float breathe = 0.8 + 0.2 * sin(uTime * 1.7 + coal * 9.0);
    vec3 char_ = vec3(0.035, 0.018, 0.014) * (0.6 + 0.8 * coal);
    vec3 ember = mix(vec3(0.55, 0.07, 0.02), vec3(1.0, 0.42, 0.1), crack * heart);
    c = char_ + ember * (0.08 + 1.3 * crack * coal) * (0.4 + 0.6 * heart) * breathe;
  }

  // The far mountains: a silhouette, lit at the ridge by the night sky, the
  // farther range paler — the way distance reads.
  if (vMat == 7) {
    float far = smoothstep(40.0, 60.0, abs(p.z));
    float up = smoothstep(GROUND, 16.0, p.y);
    c = mix(lin(vec3(0.07, 0.03, 0.045)), lin(vec3(0.22, 0.11, 0.16)), up * up * (0.5 + 0.5 * far));
    // Grain of rock and scree, so a range is not a cut-out.
    c *= 0.8 + 0.4 * valueNoise(vec3(p.x * 0.35, p.y * 0.6, p.z));
  }

  // What burns: the oculus, and the windows once the sun is up.
  if (vMat == 0 && inside && p.z < -HALL_DEPTH + 0.01) {
    float r = distance(p.xy, LIGHT.xy) / OCULUS_RADIUS;
    // Amber deepening to its rim, not a white disc: at its first strength the
    // tone curve burnt it flat, and it read as a bulb.
    vec3 ember = mix(vec3(1.0, 0.62, 0.26), vec3(0.9, 0.30, 0.08), smoothstep(0.0, 0.95, r));
    c += ember * uLamp * 0.55 * (1.0 - smoothstep(0.7, 1.0, r));
  }
  if (vMat == 0 && inside && p.x > HALL_HALF - 0.01) {
    float across = 0.0;
    for (int i = 0; i < 3; i++) across += step(abs(p.z - WINDOWS[i]), WINDOW_HALF);
    if (across > 0.0 && p.y > WINDOW_LOW && p.y < WINDOW_HIGH)
      c = mix(vec3(0.02, 0.025, 0.05), SUN * 14.0, uSun);
  }

  // Far from the door everything sinks into the night of the page, so the
  // canvas has no edge; inside, the hall darkens with depth.
  vec3 night = lin(vec3(0.094, 0.035, 0.051));
  if (reg == 4) {
    c = mix(night * 0.4, c, exp(-distance(p, uCam) * 0.05));
  } else if (reg >= 1) {
    c = mix(night * 0.5, c, exp(-distance(p, uCam) * 0.035));
  } else if (vMat != 7) {
    // Wide enough for the whole façade and its parapet, seen from the
    // forecourt on arrival; beyond, the night of the page.
    float r = length(vec3(p.x * 0.9, (p.y - 3.0) * 0.8, p.z * 0.7));
    float seen = exp(-pow(r / 10.5, 2.0));
    // The great court is lit by its own fires, and fades with the distance.
    float court = max(smoothstep(6.0, 9.0, p.z), smoothstep(9.2, 11.5, abs(p.x)))
                * exp(-distance(p, uCam) * 0.026);
    c = mix(night, c, max(seen, court));
  }

  // The air of the Devir, lit: the light gathered along the line of sight,
  // in closed form, over the part of it that lies behind the veil.
  if (uGlory > 0.0) {
    vec3 ray = p - uCam;
    float far_ = length(ray);
    vec3 dir = ray / far_;
    float near_ = 0.0;
    if (uCam.z > HK_BACK) near_ = dir.z < -1e-4 ? (HK_BACK - uCam.z) / dir.z : far_;
    if (near_ < far_) {
      vec3 to = GLORY_AT - uCam;
      float b = dot(dir, to);
      float d = sqrt(max(dot(to, to) - b * b, 0.0) + 0.035);
      // « I appear in the cloud over the cover » (Leviticus 16:2).
      vec3 q = uCam + dir * clamp(b, near_, far_);
      float cloud = 0.45 + 0.75 * valueNoise(q * 2.2 + vec3(0.0, -uTime * 0.10, uTime * 0.05))
                  + 0.35 * valueNoise(q * 5.0 + vec3(uTime * 0.07, -uTime * 0.16, 0.0));
      c += GLORY * uGlory * 0.014 * cloud * (atan((far_ - b) / d) - atan((near_ - b) / d)) / d;
    }
  }
  outColor = vec4(c * HDR_SCALE, 1.0);
}
"#;

const FIRE_FRAGMENT: &str = r#"
in vec3 vWorld;
in vec3 vLocalNormal;
flat in int vMat;
#define vTag vMat
uniform float uTime;
uniform vec3 uCam;
// 1 while the camera walks between rooms, 0 otherwise.
uniform float uWalk;
out vec4 outColor;
// A lamp's flame: small, upright, a blue foot, a white-gold heart, and a
// slow lean on the air.
vec4 lampFlame(vec3 p, vec3 nLocal) {
  vec4 lamp = LAMPS[clamp(vTag - LAMP_TAG, 0, LAMPS.length() - 1)];
  float half_ = lamp.w;
  float across = abs(nLocal.z) > 0.5 ? p.x - lamp.x : p.z - lamp.z;
  float t = (p.y - lamp.y) / (half_ * 3.4);
  float seed = lamp.x * 3.1 + lamp.z * 1.7;
  float x = across / half_ - (valueNoise(vec3(seed, uTime * 1.1, 0.0)) - 0.5) * 0.9 * max(t, 0.0);
  float profile = 1.5 * sqrt(clamp(t + 0.12, 0.0, 1.0)) * pow(clamp(1.0 - t, 0.0, 1.0), 0.7);
  float body = 1.0 - smoothstep(profile * 0.55, profile, abs(x));
  float heat = body * (1.0 - 0.55 * t);
  vec3 fire = mix(vec3(1.0, 0.45, 0.1), vec3(1.0, 0.86, 0.58), smoothstep(0.35, 0.85, heat));
  fire = mix(vec3(0.18, 0.28, 0.85) * 0.5, fire, smoothstep(-0.05, 0.16, t));
  vec3 view = normalize(uCam - p);
  float facing = smoothstep(0.08, 0.5, abs(dot(nLocal, view)));
  float flicker = 0.9 + 0.1 * sin(uTime * 13.0 + seed);
  if (half_ > 0.1) {
    // A brazier of the great court: a fire and not a lamp — torn by its own
    // rise, orange where it thins, in the altar's colours.
    float rise = uTime * 2.4;
    float torn = valueNoise(vec3(x * 1.7 + seed, t * 3.0 - rise, seed)) * 0.65
               + valueNoise(vec3(x * 4.0, t * 7.0 - rise * 1.8, seed + 4.0)) * 0.35;
    float edge = across / half_ + (torn - 0.5) * 1.3 * clamp(t, 0.0, 1.0);
    float shape = 0.95 * pow(clamp(1.0 - t, 0.0, 1.0), 0.7) * smoothstep(-0.2, 0.15, t);
    float d = (1.0 - abs(edge) / max(shape, 0.001)) * (0.5 + 0.9 * torn) - max(t, 0.0) * 0.4;
    float hot = clamp(d * 1.8, 0.0, 1.0);
    vec3 col = mix(vec3(0.75, 0.16, 0.04), vec3(1.0, 0.42, 0.08), smoothstep(0.04, 0.45, hot));
    col = mix(col, vec3(1.0, 0.74, 0.36), smoothstep(0.5, 0.95, hot));
    return vec4(col * 2.6 * flicker * smoothstep(0.0, 0.3, d) * facing * smoothstep(-0.05, 0.1, t), 0.0);
  }
  return vec4(fire * 7.0 * flicker * body * facing * smoothstep(-0.12, 0.02, t), 0.0);
}

void main() {
  vec3 p = vWorld;
  vec3 nLocal = normalize(vLocalNormal);
  if (vTag >= LAMP_TAG) {
    outColor = lampFlame(p, nLocal);
    return;
  }
  // A teardrop of rising noise, faded out at its edges so no pane shows,
  // and born out of the coals rather than cut at the grating. Its colour is
  // the one Gloire chose for every fire of the site, the torch's included
  // (`torch_gl.rs`): a white-gold heart that blooms, orange at the edges,
  // red only at the tips.
  vec4 f = FLAMES[clamp(vTag - FLAME_TAG, 0, 6)];
  vec2 centre = f.xy;
  float half_ = f.z;
  float across = abs(nLocal.z) > 0.5 ? p.x - centre.x : p.z - centre.y;
  float t = (p.y - ALTAR_TOP) / (half_ * f.w);
  float x = across / half_;
  float seed = centre.x * 3.1 + centre.y * 1.7;
  float rise = uTime * 2.7;
  float n1 = valueNoise(vec3(x * 1.2, t * 2.3 - rise, seed)) * 0.6
           + valueNoise(vec3(x * 2.5, t * 4.6 - rise * 1.5, seed)) * 0.4;
  float n2 = valueNoise(vec3(x * 2.7 + 3.1, t * 4.4 - rise * 1.6, seed + 5.0)) * 0.6
           + valueNoise(vec3(x * 5.4, t * 8.8 - rise * 2.2, seed + 9.0)) * 0.4;
  x += (n1 - 0.5) * 1.1 * clamp(t, 0.0, 1.0);
  float profile = pow(clamp(1.0 - t, 0.0, 1.0), 0.75) * smoothstep(-0.28, 0.12, t);
  float density = (1.0 - abs(x) / max(profile, 0.001)) * (0.55 + 0.9 * n2) - max(t, 0.0) * 0.45;
  float heat = clamp(density * 1.7, 0.0, 1.0);
  vec3 fire = mix(vec3(0.75, 0.16, 0.04), vec3(1.0, 0.42, 0.08), smoothstep(0.04, 0.4, heat));
  fire = mix(fire, vec3(1.0, 0.78, 0.42), smoothstep(0.4, 0.85, heat));
  float flicker = 0.88 + 0.12 * sin(uTime * 17.0 + seed) * sin(uTime * 9.0 + seed * 2.0);
  // Soft at the edge, and gone when a pane is seen edge-on: two crossed
  // panes must read as one flame from every side.
  vec3 view = normalize(uCam - p);
  float facing = abs(dot(normalize(vLocalNormal), view));
  float soft = smoothstep(0.0, 0.3, density) * smoothstep(0.08, 0.5, facing);
  // The foot of the flame sinks into the glow of the coals.
  soft *= smoothstep(-0.02, 0.1 + 0.08 * n1, t);
  // Walking past an altar, its fire is seen from a step away, not through
  // the homepage's flight: close to, it would bloom the whole screen white.
  // And right against the eye a tongue thins out: what is left is the heat
  // on the picture (`uBurn`), not a white screen.
  float off = distance(uCam, p);
  float near = mix(1.0, mix(0.35, 1.0, smoothstep(1.5, 7.0, off)) * smoothstep(0.3, 1.7, off), uWalk);
  outColor = vec4(fire * 4.2 * flicker * soft * near, 0.0);
}
"#;

const SHADOW_VERTEX: &str = r#"
layout(location = 0) in vec3 aPos;
uniform mat4 uModel;
uniform mat4 uSunVP;
void main() { gl_Position = uSunVP * uModel * vec4(aPos, 1.0); }
"#;

const SHADOW_FRAGMENT: &str = r#"
void main() {}
"#;

// Dust. Each mote is a seed the shader turns into a point that falls and
// drifts through the hall and the porch, wrapping at the floor. Nearly
// invisible in the dark, it catches fire where a beam crosses it — dust in a
// dark room, seen only in the light.
const DUST_VERTEX: &str = r#"
layout(location = 0) in vec4 aSeed;
uniform mat4 uViewProj;
uniform vec3 uCam;
uniform float uTime;
uniform float uAperture;
uniform float uLamp;
uniform float uSun;
uniform float uPixels;
out vec3 vColor;

void main() {
  vec3 low = vec3(-HALL_HALF, 0.0, -HALL_DEPTH);
  vec3 size = vec3(2.0 * HALL_HALF, HALL_HEIGHT, HALL_DEPTH + 7.0);
  float offset = aSeed.w * 6.2831853;
  float fall = 0.04 + 0.08 * aSeed.w;
  vec3 drift = vec3(
    0.35 * sin(uTime * 0.21 + offset) + 0.12 * sin(uTime * 0.63 + offset * 3.0),
    -fall * uTime + 0.05 * sin(uTime * 0.9 + offset),
    0.25 * cos(uTime * 0.17 + offset * 2.0));
  vec3 p = low + mod(aSeed.xyz * size + drift, size);

  vec3 light;
  if (p.z > LEAF_PLANE) {
    light = WARM * uLamp * LAMP_POWER * doorway(p, uAperture) * lampFall(p) * 0.3;
  } else {
    light = SUN * uSun * SUN_POWER * windows(p) * sunShadow(p) * 0.5
          + WARM * uLamp * LAMP_POWER * lampFall(p) * 0.004;
  }
  // Each mote turns, and catches the light only some of the time.
  float glint = 0.55 + 0.45 * sin(uTime * (1.5 + 2.0 * aSeed.w) + offset * 5.0);
  float d = max(distance(p, uCam), 0.05);
  vColor = light * glint * smoothstep(0.25, 0.9, d) + vec3(0.003, 0.002, 0.002);
  gl_Position = uViewProj * vec4(p, 1.0);
  gl_PointSize = clamp(uPixels * (0.006 + 0.009 * fract(aSeed.w * 7.31)) / d, 1.0, 22.0);
}
"#;

const STAR_VERTEX: &str = r#"
layout(location = 0) in vec4 aSeed;
uniform mat4 uViewProj;
uniform vec3 uCam;
uniform float uTime;
uniform float uPixels;
out vec3 vColor;

// Turns `v` by `angle` around the unit axis `k` (Rodrigues).
vec3 turn(vec3 v, vec3 k, float angle) {
  float c = cos(angle), s = sin(angle);
  return v * c + cross(k, v) * s + k * dot(k, v) * (1.0 - c);
}

void main() {
  // A point on the upper half of the sky, the whole sky wheeling slowly
  // round a tilted pole — a sky that turns, as a night does.
  float phi = aSeed.x * 6.2831853;
  float y = mix(-0.05, 1.0, aSeed.y);
  vec3 dir = vec3(sqrt(1.0 - y * y) * cos(phi), y, sqrt(1.0 - y * y) * sin(phi));
  dir = turn(dir, normalize(vec3(0.25, 0.92, -0.3)), uTime * 0.012);
  // Far away and following the eye: they move only when the gaze turns.
  vec3 p = uCam + dir * 70.0;
  float mag = pow(aSeed.z, 7.0);
  float phase = aSeed.w * 6.2831853;
  // Each twinkles on its own beat; the bright ones less, as in a real sky.
  float twinkle = 0.62 + 0.38 * sin(uTime * (1.3 + 3.1 * aSeed.w) + phase)
                * sin(uTime * (0.37 + 0.9 * fract(aSeed.w * 7.3)) + phase * 3.0);
  twinkle = mix(twinkle, 1.0, mag * 0.5);
  // Dimmed towards the horizon, where the air is thick.
  float clear = smoothstep(0.0, 0.3, dir.y);
  vec3 tint = mix(vec3(1.0, 0.86, 0.72), vec3(0.8, 0.86, 1.0), fract(aSeed.w * 13.7));
  vColor = tint * (0.07 + 0.1 * aSeed.z + 2.6 * mag) * twinkle * clear;
  gl_Position = uViewProj * vec4(p, 1.0);
  gl_PointSize = clamp(uPixels * (0.0016 + 0.0045 * mag), 1.0, 8.0);
}
"#;

const STAR_FRAGMENT: &str = r#"
in vec3 vColor;
out vec4 outColor;
void main() {
  vec2 c = gl_PointCoord * 2.0 - 1.0;
  float r = dot(c, c);
  if (r > 1.0) discard;
  // A sharp core and a faint halo, rather than a flat disc.
  float light = exp(-r * 9.0) + 0.15 * (1.0 - r);
  // The sky is where the scene is transparent: a star must carry its own
  // coverage, or the page would never show it.
  vec3 glow = vColor * light;
  outColor = vec4(glow * HDR_SCALE, clamp(max(glow.r, max(glow.g, glow.b)) * 2.5, 0.0, 1.0));
}
"#;

const DUST_FRAGMENT: &str = r#"
in vec3 vColor;
out vec4 outColor;
void main() {
  vec2 c = gl_PointCoord * 2.0 - 1.0;
  float r = dot(c, c);
  if (r > 1.0) discard;
  float soft = (1.0 - r) * (1.0 - r);
  outColor = vec4(vColor * soft * HDR_SCALE, 0.0);
}
"#;

const FULLSCREEN_VERTEX: &str = r#"
out vec2 vUv;
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  vUv = p;
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}
"#;

// The beams. Each pixel walks its ray from the eye to the first surface and
// adds up what the haze scatters towards it: the sun where the windows and
// the columns let it through, the oculus where the door does. A beam is not
// drawn — it is the air, lit.
const VOLUME_FRAGMENT: &str = r#"
in vec2 vUv;
uniform sampler2D uDepth;
uniform mat4 uInverse;
uniform vec3 uCam;
uniform float uTime;
uniform float uFrame;
uniform float uAperture;
uniform float uLamp;
uniform float uSun;
uniform float uHaze;
out vec4 outColor;

void main() {
  float depth = texture(uDepth, vUv).r;
  vec4 h = uInverse * vec4(vUv * 2.0 - 1.0, depth * 2.0 - 1.0, 1.0);
  vec3 end = h.xyz / h.w;
  vec3 ray = end - uCam;
  vec3 dir = normalize(ray);
  float len = depth >= 1.0 ? 40.0 : min(length(ray), 40.0);

  const int STEPS = 32;
  float stride = len / float(STEPS);
  // Interleaved gradient noise: each pixel starts its walk at a different
  // offset, which turns banding into a fine grain the eye averages away.
  float jitter = fract(52.9829189 * fract(dot(gl_FragCoord.xy + uFrame * 5.588, vec2(0.06711056, 0.00583715))));
  float towardsSun = dot(dir, normalize(SUN_STEP));
  vec3 gathered = vec3(0.0);
  for (int i = 0; i < STEPS; i++) {
    vec3 p = uCam + dir * ((float(i) + jitter) * stride);
    float wisp = valueNoise(p * 0.55 + vec3(0.0, -uTime * 0.08, uTime * 0.03));
    float density = uHaze * (0.12 + 0.88 * wisp * wisp);
    vec3 light = vec3(0.0);
    if (p.z > LEAF_PLANE) {
      float through = doorway(p, uAperture);
      if (through > 0.0)
        light = WARM * uLamp * LAMP_POWER * through * lampFall(p) * phase(dot(dir, normalize(p - LIGHT)), 0.55);
    } else if (p.z > -HALL_DEPTH && abs(p.x) < HALL_HALF && p.y > 0.0 && p.y < HALL_HEIGHT) {
      light = WARM * uLamp * LAMP_POWER * 0.012 * lampFall(p) / (4.0 * PI);
      if (uSun > 0.0) {
        float m = windows(p);
        if (m > 0.0) light += SUN * uSun * SUN_POWER * 2.2 * m * sunShadow(p) * (0.06 + phase(towardsSun, 0.6));
      }
    } else if (p.z < -HALL_DEPTH - REVEAL && p.z > HK_BACK && abs(p.x) < HK_HALF && p.y > 0.0 && p.y < HK_HIGH) {
      // The Heikhal's air, lamplit, and the incense rising from the altar
      // of gold before the veil.
      vec3 lit = vec3(0.0);
      for (int k = 0; k < 10; k++) {
        vec3 d = MENOROT[k] - p;
        lit += WARM / (1.0 + dot(d, d) * 0.9);
      }
      light = lit * MENORAH_POWER * 0.05 / (4.0 * PI);
      vec2 a = p.xz - GOLD_ALTAR.xz;
      float incense = exp(-dot(a, a) * 6.0) * smoothstep(GOLD_ALTAR.y, GOLD_ALTAR.y + 1.2, p.y)
                    * (1.0 - smoothstep(3.5, 8.0, p.y));
      density *= 1.0 + 6.0 * incense * (0.6 + 0.8 * wisp);
    }
    gathered += light * density * stride;
  }
  outColor = vec4(gathered * 0.26 * HDR_SCALE, 0.0);
}
"#;

const PREFILTER_FRAGMENT: &str = r#"
in vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uVolume;
uniform vec2 uTexel;
out vec4 outColor;
void main() {
  vec3 c = texture(uScene, vUv + uTexel * vec2(-0.5, -0.5)).rgb
         + texture(uScene, vUv + uTexel * vec2(0.5, -0.5)).rgb
         + texture(uScene, vUv + uTexel * vec2(-0.5, 0.5)).rgb
         + texture(uScene, vUv + uTexel * vec2(0.5, 0.5)).rgb;
  c = c * 0.25 / HDR_SCALE + texture(uVolume, vUv).rgb / HDR_SCALE;
  float bright = max(c.r, max(c.g, c.b));
  float threshold = 1.0;
  float knee = 0.4;
  float soft = clamp(bright - threshold + knee, 0.0, 2.0 * knee);
  soft = soft * soft / (4.0 * knee + 1e-4);
  float keep = max(soft, bright - threshold) / max(bright, 1e-4);
  outColor = vec4(c * keep * HDR_SCALE, 0.0);
}
"#;

// The dual-Kawase blur: four taps down, eight up, each level half the last.
const DOWN_FRAGMENT: &str = r#"
in vec2 vUv;
uniform sampler2D uSource;
uniform vec2 uTexel;
out vec4 outColor;
void main() {
  vec2 h = uTexel;
  vec3 c = texture(uSource, vUv).rgb * 4.0
         + texture(uSource, vUv - h).rgb
         + texture(uSource, vUv + h).rgb
         + texture(uSource, vUv + vec2(h.x, -h.y)).rgb
         + texture(uSource, vUv - vec2(h.x, -h.y)).rgb;
  outColor = vec4(c / 8.0, 0.0);
}
"#;

const UP_FRAGMENT: &str = r#"
in vec2 vUv;
uniform sampler2D uSource;
uniform vec2 uTexel;
out vec4 outColor;
void main() {
  vec2 h = uTexel;
  vec3 c = texture(uSource, vUv + vec2(-h.x * 2.0, 0.0)).rgb
         + texture(uSource, vUv + vec2(-h.x, h.y)).rgb * 2.0
         + texture(uSource, vUv + vec2(0.0, h.y * 2.0)).rgb
         + texture(uSource, vUv + vec2(h.x, h.y)).rgb * 2.0
         + texture(uSource, vUv + vec2(h.x * 2.0, 0.0)).rgb
         + texture(uSource, vUv + vec2(h.x, -h.y)).rgb * 2.0
         + texture(uSource, vUv + vec2(0.0, -h.y * 2.0)).rgb
         + texture(uSource, vUv + vec2(-h.x, -h.y)).rgb * 2.0;
  outColor = vec4(c / 12.0, 0.0);
}
"#;

// Into the page. The tone curve is linear in the darks and only bends above
// them: a film curve like ACES would darken the night of the page, and the
// canvas would show its edge against the HTML around it. Here the darks pass
// untouched, so the seam is exact, and only what burns is rolled off.
const COMPOSITE_FRAGMENT: &str = r#"
in vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uVolume;
uniform sampler2D uBloom;
uniform vec2 uVolumeTexel;
uniform float uFade;
uniform float uDazzle;
uniform float uBurn;
uniform float uTime;
out vec4 outColor;

vec3 shoulder(vec3 x) {
  const float k = 0.55;
  vec3 over = max(x - k, 0.0);
  return min(x, vec3(k)) + (1.0 - k) * (1.0 - exp(-over / (1.0 - k)));
}

float hash(vec3 p) {
  p = fract(p * 0.1031);
  p += dot(p, p.zyx + 31.32);
  return fract((p.x + p.y) * p.z);
}

void main() {
  // Inside the fire the air shimmers: the picture wavers with the heat,
  // slowly, never in a flash.
  vec2 uv = vUv + uBurn * 0.006 * vec2(
    sin(vUv.y * 38.0 + uTime * 5.0) + 0.5 * sin(vUv.y * 91.0 - uTime * 7.0),
    sin(vUv.x * 29.0 + uTime * 4.0));
  vec4 s = texture(uScene, uv);
  // The beams were marched at half resolution with a jittered start: a
  // tent over nine of their texels turns that grain back into air.
  vec3 air = vec3(0.0);
  for (int i = -1; i <= 1; i++)
    for (int j = -1; j <= 1; j++)
      air += texture(uVolume, vUv + vec2(i, j) * uVolumeTexel * 1.25).rgb * (float(2 - abs(i)) * float(2 - abs(j)));
  air /= 16.0;
  vec3 c = s.rgb / HDR_SCALE + air / HDR_SCALE + texture(uBloom, vUv).rgb / HDR_SCALE * 0.35;
  // Crossing into the light: the eye opens wide, then adjusts.
  c *= 1.0 + 1.3 * uDazzle;
  c += vec3(0.50, 0.36, 0.20) * uDazzle * 0.12;
  // Through the flames: everything takes their colour, and their light
  // closes in from the edges.
  float edgeBurn = length(vUv - 0.5);
  c = mix(c, c * vec3(1.35, 0.85, 0.5) + vec3(0.55, 0.2, 0.05) * (0.5 + edgeBurn), uBurn * 0.65);
  float edge = length((vUv - 0.5) * vec2(1.0, 1.2));
  c *= 1.0 - 0.3 * smoothstep(0.35, 0.85, edge);
  vec3 g = pow(shoulder(c), vec3(1.0 / 2.2));
  // Film grain, on the scene only, and a dither against banding.
  g += (hash(vec3(gl_FragCoord.xy, floor(uTime * 24.0))) - 0.5) * 0.03 * s.a;
  g += (hash(vec3(gl_FragCoord.yx, 7.0)) - 0.5) / 255.0;
  outColor = vec4(max(g, 0.0), s.a) * uFade;
}
"#;

/// How many motes of dust.
const DUST: usize = 2600;
/// Stars in the sky above the temple.
const STARS: usize = 4200;
/// The sun's shadow map, in texels a side.
const SHADOW: i32 = 1024;
/// Bloom levels at most, each half the last.
const BLOOM_LEVELS: usize = 6;

thread_local! {
    /// Where the eye stood at the last frame drawn — read by the torch
    /// (`torch_gl.rs`), which grows as it passes the door, and by the fire's
    /// sound (`fire_sound_audio.rs`), which comes from where the altar is.
    static EYE: std::cell::Cell<Option<Pose>> = const { std::cell::Cell::new(None) };
    /// Whether a change of page is a walk; the reader may do without
    /// (`temple_controls.rs`).
    static WALKS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Whether the reader takes the walks from room to room.
pub fn walks() -> bool {
    WALKS.with(std::cell::Cell::get)
}

/// The reader's choice. Turned off in the middle of a walk, the walk is over.
pub fn set_walks(on: bool) {
    WALKS.with(|w| w.set(on));
    if on {
        return;
    }
    if let Some(renderer) = STANDING.with_borrow(std::rc::Weak::upgrade) {
        renderer.arrive();
    }
}

/// « Entrer », pressed from farther in the house: back to its door on foot.
/// Whether the walk is taken.
pub fn walk_back_inside() -> bool {
    STANDING
        .with_borrow(std::rc::Weak::upgrade)
        .is_some_and(|renderer| renderer.walk_home(true))
}

/// Where the eye stands and looks, if the temple is drawing.
pub fn standing() -> Option<Pose> {
    EYE.with(std::cell::Cell::get)
}

/// Where the eye stands along the axis (the door at 0, the nave below it),
/// if the temple is drawing.
pub fn eye_depth() -> Option<f32> {
    standing().map(|pose| pose.eye[2])
}

struct Part {
    vao: WebGlVertexArrayObject,
    count: i32,
}

/// A program and its uniform locations, looked up once.
struct Program {
    handle: WebGlProgram,
    locations: RefCell<HashMap<&'static str, Option<WebGlUniformLocation>>>,
}

impl Program {
    fn at(&self, gl: &Gl, name: &'static str) -> Option<WebGlUniformLocation> {
        self.locations
            .borrow_mut()
            .entry(name)
            .or_insert_with(|| gl.get_uniform_location(&self.handle, name))
            .clone()
    }
    fn f1(&self, gl: &Gl, name: &'static str, v: f32) {
        gl.uniform1f(self.at(gl, name).as_ref(), v);
    }
    fn i1(&self, gl: &Gl, name: &'static str, v: i32) {
        gl.uniform1i(self.at(gl, name).as_ref(), v);
    }
    fn v2(&self, gl: &Gl, name: &'static str, x: f32, y: f32) {
        gl.uniform2f(self.at(gl, name).as_ref(), x, y);
    }
    fn v3(&self, gl: &Gl, name: &'static str, v: [f32; 3]) {
        gl.uniform3f(self.at(gl, name).as_ref(), v[0], v[1], v[2]);
    }
    fn m4(&self, gl: &Gl, name: &'static str, m: &scene::Mat4) {
        gl.uniform_matrix4fv_with_f32_array(self.at(gl, name).as_ref(), false, m);
    }
}

/// A render target: a framebuffer with a colour texture, and a depth
/// texture when the pass needs one read back later.
struct Target {
    framebuffer: WebGlFramebuffer,
    color: Option<WebGlTexture>,
    depth: Option<WebGlTexture>,
    width: i32,
    height: i32,
}

struct Targets {
    scene: Target,
    volume: Target,
    bloom: Vec<Target>,
    width: i32,
    height: i32,
}

/// The format light is stored in between passes. Half floats where the
/// browser can render to them; otherwise bytes, the light scaled down so it
/// has room to burn.
#[derive(Clone, Copy)]
struct Hdr {
    internal: u32,
    kind: u32,
    scale: f32,
}

struct Programs {
    scene: Program,
    shadow: Program,
    dust: Program,
    fire: Program,
    star: Program,
    volume: Program,
    prefilter: Program,
    down: Program,
    up: Program,
    composite: Program,
}

/// How the temple is lit at a moment: the homepage's beats, and what the
/// other rooms add — the doors of the Heikhal, the veil.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Light {
    /// The door of the house, and the doors between the Ulam and the
    /// Heikhal, in degrees.
    angle: f32,
    inner: f32,
    lamp: f32,
    sun: f32,
    haze: f32,
    dazzle: f32,
    fade: f32,
    /// The veil drawn aside, 0 → 1.
    veil: f32,
    /// The light between the keruvim, 0 → 1: only while one goes in or out.
    glory: f32,
}

impl Light {
    fn of(m: &scene::Moment) -> Light {
        Light {
            angle: m.angle,
            inner: 0.0,
            lamp: m.lamp,
            sun: m.sun,
            haze: m.haze,
            dazzle: m.dazzle,
            fade: m.fade,
            veil: 0.0,
            glory: 0.0,
        }
    }

    /// A room read in: its doors as one would find them, the light dimmed
    /// to `REST` so the words stand in front of it.
    fn resting(room: Room) -> Light {
        let open = scene::OPEN_ANGLE;
        let base = Light {
            angle: open,
            inner: 0.0,
            lamp: 2.0,
            sun: 1.0,
            haze: 0.6,
            dazzle: 0.0,
            fade: scene::REST,
            veil: 0.0,
            glory: 0.0,
        };
        match room {
            Room::Heikhal | Room::Veil => Light {
                inner: open,
                haze: 0.7,
                ..base
            },
            Room::Lishkah => Light {
                angle: 0.0,
                lamp: 0.6,
                sun: 0.0,
                haze: 0.25,
                ..base
            },
            // The porch reads through its door, not through a fog: the text
            // of the page stands over it, and a pale haze took its contrast
            // (filmed on 24 December 2026).
            Room::Ulam => Light {
                sun: 0.4,
                haze: 0.14,
                ..base
            },
            // In the open: the haze stays low, the words stand over it.
            Room::Pillar | Room::Sea | Room::Steps => Light {
                sun: 0.4,
                haze: 0.2,
                lamp: 0.9,
                ..base
            },
            Room::Court => base,
        }
    }

    fn mix(&self, to: &Light, t: f32) -> Light {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Light {
            angle: m(self.angle, to.angle),
            inner: m(self.inner, to.inner),
            lamp: m(self.lamp, to.lamp),
            sun: m(self.sun, to.sun),
            haze: m(self.haze, to.haze),
            dazzle: m(self.dazzle, to.dazzle),
            fade: m(self.fade, to.fade),
            veil: m(self.veil, to.veil),
            glory: m(self.glory, to.glory),
        }
    }
}

/// The page the temple stands behind: its room, and on the homepage the
/// threshold and the sections the walk halts at — looked for until found,
/// the page under a new path may still be rendering.
struct Page {
    path: String,
    room: Room,
    threshold: Option<web_sys::Element>,
    /// The sections the walk halts at: the one behind the door, then the
    /// ones that follow it on the page.
    sections: Vec<web_sys::Element>,
    /// What leans with the pointer: the hero's content, then each section's.
    leaning: Vec<web_sys::HtmlElement>,
    found: bool,
    /// Asked for from the inside of the house: « Entrer », from another page.
    inside: bool,
}

impl Page {
    fn new(path: &str, inside: bool) -> Page {
        Page {
            path: path.to_owned(),
            room: Room::of(path),
            threshold: None,
            sections: Vec::new(),
            leaning: Vec::new(),
            found: false,
            inside,
        }
    }
}

/// A walk from one room to another, under way; `exit` holds the address of
/// the webapp when the walk goes through the veil and out.
struct Moving {
    walk: Walk,
    from: Light,
    exit: Option<String>,
    shown: bool,
}

pub struct Renderer {
    gl: Gl,
    canvas: HtmlCanvasElement,
    page: RefCell<Page>,
    active: Cell<bool>,
    moving: RefCell<Option<Moving>>,
    /// The pose and light of the last frame drawn: where the next walk
    /// starts from.
    last: Cell<Option<(Pose, Light)>>,
    programs: Programs,
    heikhal: Part,
    /// The ark and the keruvim: drawn only once the veil is.
    devir: Part,
    lishkah: Part,
    lamp_flames: Part,
    parvis: Part,
    veil: Part,
    building: Part,
    fires: Part,
    hall: Part,
    columns: Part,
    left: Part,
    right: Part,
    motes: WebGlVertexArrayObject,
    stars: WebGlVertexArrayObject,
    empty: WebGlVertexArrayObject,
    /// Wall, wood and floor: colour then relief for each.
    textures: [WebGlTexture; 6],
    shadow: Target,
    targets: RefCell<Option<Targets>>,
    hdr: Hdr,
    running: Cell<bool>,
    frame: Cell<u32>,
    /// The pointer, −1 to 1 each way, as last seen; and the eye's lean, which
    /// follows it with some weight.
    pointer: Rc<Cell<[f32; 3]>>,
    sway: Cell<[f32; 2]>,
    /// The lamp under the cursor follows it quickly; its brightness rises
    /// the first time a mouse is seen, and never on a touch screen.
    lamp: Cell<[f32; 3]>,
    /// The numerals of the sections, and the atlas they are cut from.
    numerals: RefCell<Vec<String>>,
    engraving: WebGlTexture,
    clock: Cell<f64>,
    /// How large the scene is drawn, from how fast it comes out.
    pace: RefCell<super::pace::Pace>,
    /// When the scene last rose from the night, without a walk.
    risen: Cell<f64>,
    /// What the shadow map holds: the leaves' angle under the sun, `None`
    /// within when there was no sun.
    shadowed: Cell<Option<Option<f32>>>,
}

/// Installs the temple on its canvas, if the browser can run it — WebGL2,
/// scroll-driven animations (the homepage's threshold is pinned by them) and
/// no request for less motion. `None` otherwise, and the pages stay as they
/// were. Installed once: the canvas outlives the pages, and each page is a
/// room the camera walks to (`navigate`).
pub fn install(canvas: HtmlCanvasElement) -> Option<Rc<Renderer>> {
    let window = web_sys::window()?;
    let calm = window
        .match_media("(prefers-reduced-motion: no-preference)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let pinned = js_sys::Reflect::get(&window, &"CSS".into())
        .ok()
        .and_then(|css| {
            let supports = js_sys::Reflect::get(&css, &"supports".into()).ok()?;
            let supports: js_sys::Function = supports.dyn_into().ok()?;
            supports
                .call1(&css, &"animation-timeline: scroll()".into())
                .ok()?
                .as_bool()
        })
        .unwrap_or(false);
    if !calm || !pinned {
        return None;
    }
    let renderer = Rc::new(Renderer::new(canvas)?);
    STANDING.set(Rc::downgrade(&renderer));
    {
        // The numerals are set in Jost; once the page's fonts are in, cut
        // them again, so a first visit does not keep a fallback face.
        let weak = Rc::downgrade(&renderer);
        leptos::task::spawn_local(async move {
            let ready = js_sys::Reflect::get(&document(), &"fonts".into())
                .and_then(|fonts| js_sys::Reflect::get(&fonts, &"ready".into()))
                .ok()
                .and_then(|ready| ready.dyn_into::<js_sys::Promise>().ok());
            if let Some(ready) = ready {
                let _ = wasm_bindgen_futures::JsFuture::from(ready).await;
            }
            if let Some(renderer) = weak.upgrade() {
                renderer.engrave();
            }
        });
    }
    {
        let pointer = Rc::downgrade(&renderer.pointer);
        let on_move =
            Closure::<dyn Fn(web_sys::PointerEvent)>::new(move |e: web_sys::PointerEvent| {
                let (Some(pointer), Some(window)) = (pointer.upgrade(), web_sys::window()) else {
                    return;
                };
                // A finger dragging the page is scrolling, not looking around.
                if e.pointer_type() != "mouse" {
                    return;
                }
                let size = |v: Result<wasm_bindgen::JsValue, _>| {
                    v.ok().and_then(|v| v.as_f64()).unwrap_or(1.0)
                };
                let (w, h) = (size(window.inner_width()), size(window.inner_height()));
                pointer.set([
                    (e.client_x() as f64 / w * 2.0 - 1.0) as f32,
                    (1.0 - e.client_y() as f64 / h * 2.0) as f32,
                    1.0,
                ]);
            });
        let _ = window
            .add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
        // Lives with the page, like the canvas: never removed.
        on_move.forget();
    }
    {
        // A link into the webapp goes through the veil first: the walk to the
        // Devir, then the address. Taken before the router sees the click.
        let weak = Rc::downgrade(&renderer);
        let on_click =
            Closure::<dyn Fn(web_sys::MouseEvent)>::new(move |e: web_sys::MouseEvent| {
                if e.default_prevented()
                    || e.button() != 0
                    || e.meta_key()
                    || e.ctrl_key()
                    || e.shift_key()
                    || e.alt_key()
                {
                    return;
                }
                let Some(renderer) = weak.upgrade() else {
                    return;
                };
                let anchor = e
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .and_then(|t| t.closest("a[href]").ok().flatten())
                    .and_then(|a| a.dyn_into::<web_sys::HtmlAnchorElement>().ok());
                let Some(anchor) = anchor else {
                    return;
                };
                let target = anchor.target();
                if !(target.is_empty() || target == "_self") {
                    return;
                }
                // The homepage's own address, from inside the house: out and
                // up to its view, on foot — the page rolled back to its top
                // drew the eye backwards through the door.
                if leads_back_to_the_top(&anchor) && renderer.walk_home(false) {
                    e.prevent_default();
                    return;
                }
                if !leads_to_the_webapp(&anchor) {
                    return;
                }
                if renderer.leave_for(anchor.href()) {
                    e.prevent_default();
                }
            });
        let _ = window.add_event_listener_with_callback_and_bool(
            "click",
            on_click.as_ref().unchecked_ref(),
            true,
        );
        on_click.forget();
    }
    {
        // Back from the webapp, the browser may hand back this very page,
        // frozen at the veil: walk nowhere, and show the room again.
        let weak = Rc::downgrade(&renderer);
        let on_show = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| {
            let persisted = js_sys::Reflect::get(&e, &"persisted".into())
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if let (true, Some(renderer)) = (persisted, weak.upgrade()) {
                renderer.moving.borrow_mut().take();
                set_out(false);
                set_root_class("into-the-veil", false);
                // Leaving stopped the scene, so that it stays dark while the
                // browser goes. Handed back as it was, it must start again:
                // otherwise the page shows its fallback, the scene stopped
                // (Gloire's capture of 24 December 2026, after Back).
                renderer.page.borrow_mut().found = false;
                renderer.active.set(true);
                renderer.run();
            }
        });
        let _ =
            window.add_event_listener_with_callback("pageshow", on_show.as_ref().unchecked_ref());
        on_show.forget();
    }
    Some(renderer)
}

thread_local! {
    /// The temple on this page, for whoever holds a click that leaves it.
    static STANDING: std::cell::RefCell<std::rc::Weak<Renderer>> = const {
        std::cell::RefCell::new(std::rc::Weak::new())
    };
}

/// Walks out through the veil to `href`. `false` when no temple stands here —
/// less motion asked for, no WebGL — and the address is the caller's to open.
pub(crate) fn walk_out(href: String) -> bool {
    STANDING
        .with_borrow(std::rc::Weak::upgrade)
        .is_some_and(|renderer| renderer.leave_for(href))
}

/// Whether a link leads into the webapp: its own host, or a reader's path
/// on this one.
fn leads_to_the_webapp(anchor: &web_sys::HtmlAnchorElement) -> bool {
    let app = crate::domain::hosts::APP_ORIGIN.trim_start_matches("https://");
    if anchor.host() == app {
        return true;
    }
    let here = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    anchor.origin() == here && crate::domain::reading::is_reader(&anchor.pathname())
}

/// Where the page stands, in the homepage's three stretches: the approach to
/// the door while the hero scrolls away, the threshold's progress as the CSS
/// timeline measures it, and the stop in the nave — the section whose middle
/// is at the middle of the screen, with the fraction to the next.
fn placement(
    threshold: &web_sys::Element,
    sections: &[web_sys::Element],
    viewport: f64,
    scroll: f64,
) -> (f32, f32, f32) {
    let bounds = threshold.get_bounding_client_rect();
    let door = bounds.top() + scroll;
    let approach = if door > 1.0 {
        (scroll / door).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let travel = bounds.height() - viewport;
    let progress = if travel > 1.0 {
        (-bounds.top() / travel).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut stop = -1.0;
    if progress >= 1.0 {
        let middle = viewport / 2.0;
        let centres: Vec<f64> = sections
            .iter()
            .map(|s| {
                let r = s.get_bounding_client_rect();
                (r.top() + r.bottom()) / 2.0
            })
            .collect();
        for (i, pair) in centres.windows(2).enumerate() {
            if middle >= pair[0] && middle < pair[1] {
                stop = i as f64 - 1.0 + (middle - pair[0]) / (pair[1] - pair[0]);
            }
        }
        if centres.last().is_some_and(|last| middle >= *last) {
            stop = centres.len() as f64 - 2.0;
        }
    }
    (approach as f32, progress as f32, stop as f32)
}

/// Whether a link is to the page one is on, and to nothing in particular in it.
fn leads_back_to_the_top(anchor: &web_sys::HtmlAnchorElement) -> bool {
    let Some(here) = web_sys::window().map(|w| w.location()) else {
        return false;
    };
    anchor.hash().is_empty()
        && here.host().is_ok_and(|host| host == anchor.host())
        && here.pathname().is_ok_and(|path| path == anchor.pathname())
}

/// Whether this page was reached from the webapp.
fn came_from_the_webapp() -> bool {
    let referrer = document().referrer();
    if referrer.starts_with(crate::domain::hosts::APP_ORIGIN) {
        return true;
    }
    let here = web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default();
    referrer
        .strip_prefix(&here)
        .is_some_and(crate::domain::reading::is_reader)
}

/// Seconds the scene takes to rise from the night where no walk led there.
const RISING: f32 = 0.7;
/// Seconds the night takes to fall before the webapp — `into-the-veil`'s.
const NIGHTFALL: f64 = 0.9;

fn set_root_class(name: &str, on: bool) {
    if let Some(root) = document().document_element() {
        let _ = root.class_list().toggle_with_force(name, on);
    }
}

/// On a walk or arrived. `temple-transit` takes the page away and gives it back
/// a little before the end; `temple-walking` lasts to the last step, and keeps
/// the navigation away all along (`main.css`).
fn set_out(walking: bool) {
    set_root_class("temple-transit", walking);
    set_root_class("temple-walking", walking);
}

fn seconds() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|clock| clock.now() / 1000.0)
        .unwrap_or(0.0)
}

impl Renderer {
    fn new(canvas: HtmlCanvasElement) -> Option<Self> {
        let gl: Gl = canvas.get_context("webgl2").ok()??.dyn_into().ok()?;

        let can_render_floats = ["EXT_color_buffer_float", "EXT_color_buffer_half_float"]
            .into_iter()
            .any(|name| gl.get_extension(name).ok().flatten().is_some());
        let hdr = if can_render_floats {
            Hdr {
                internal: Gl::RGBA16F,
                kind: Gl::HALF_FLOAT,
                scale: 1.0,
            }
        } else {
            Hdr {
                internal: Gl::RGBA8,
                kind: Gl::UNSIGNED_BYTE,
                scale: 0.125,
            }
        };
        let head = prelude(hdr.scale);
        let with_light = format!("{head}{COMMON}");
        let program = |vertex: String, fragment: String| -> Option<Program> {
            Some(Program {
                handle: link(&gl, &vertex, &fragment)?,
                locations: RefCell::new(HashMap::new()),
            })
        };
        let fullscreen = format!("{head}{FULLSCREEN_VERTEX}");
        let programs = Programs {
            scene: program(
                format!("{head}{SCENE_VERTEX}"),
                format!("{with_light}{SCENE_FRAGMENT}"),
            )?,
            shadow: program(
                format!("{head}{SHADOW_VERTEX}"),
                format!("{head}{SHADOW_FRAGMENT}"),
            )?,
            dust: program(
                format!("{with_light}{DUST_VERTEX}"),
                format!("{head}{DUST_FRAGMENT}"),
            )?,
            fire: program(
                format!("{head}{SCENE_VERTEX}"),
                format!("{with_light}{FIRE_FRAGMENT}"),
            )?,
            star: program(
                format!("{head}{STAR_VERTEX}"),
                format!("{head}{STAR_FRAGMENT}"),
            )?,
            volume: program(fullscreen.clone(), format!("{with_light}{VOLUME_FRAGMENT}"))?,
            prefilter: program(fullscreen.clone(), format!("{head}{PREFILTER_FRAGMENT}"))?,
            down: program(fullscreen.clone(), format!("{head}{DOWN_FRAGMENT}"))?,
            up: program(fullscreen.clone(), format!("{head}{UP_FRAGMENT}"))?,
            composite: program(fullscreen, format!("{head}{COMPOSITE_FRAGMENT}"))?,
        };

        // Normal maps are data, not pictures: no colour management on them.
        gl.pixel_storei(Gl::UNPACK_COLORSPACE_CONVERSION_WEBGL, Gl::NONE as i32);
        let anisotropy = gl
            .get_extension("EXT_texture_filter_anisotropic")
            .ok()
            .flatten()
            .map(|_| 8.0_f32);
        // Colour maps are sRGB, relief maps are data: they alternate.
        let [a, b, c, d, e, f] = super::door::TEXTURES;
        let textures = [
            material(&gl, a, true, anisotropy)?,
            material(&gl, b, false, anisotropy)?,
            material(&gl, c, true, anisotropy)?,
            material(&gl, d, false, anisotropy)?,
            material(&gl, e, true, anisotropy)?,
            material(&gl, f, false, anisotropy)?,
        ];

        let shadow = depth_target(&gl, SHADOW, SHADOW)?;
        let empty = gl.create_vertex_array()?;

        let engraving = empty_texture(
            &gl,
            Gl::RGBA8,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            (1, 1),
            Gl::LINEAR,
        )?;
        Some(Self {
            heikhal: upload(&gl, &sanctuary::heikhal())?,
            devir: upload(&gl, &devir::holy_of_holies())?,
            lishkah: upload(&gl, &sanctuary::lishkah())?,
            lamp_flames: upload(&gl, &sanctuary::lamp_flames())?,
            parvis: upload(&gl, &super::parvis_scene::parvis())?,
            veil: upload(&gl, &sanctuary::veil_half())?,
            page: RefCell::new(Page::new("", false)),
            active: Cell::new(false),
            moving: RefCell::new(None),
            last: Cell::new(None),
            building: upload(&gl, &scene::building())?,
            fires: upload(&gl, &scene::fires())?,
            hall: upload(&gl, &scene::hall())?,
            columns: upload(&gl, &scene::columns())?,
            left: upload(&gl, &scene::leaf(1.0))?,
            right: upload(&gl, &scene::leaf(-1.0))?,
            motes: upload_dust(&gl)?,
            stars: upload_points(&gl, &scene::stars(STARS))?,
            empty,
            textures,
            shadow,
            targets: RefCell::new(None),
            hdr,
            gl,
            canvas,
            programs,
            running: Cell::new(false),
            frame: Cell::new(0),
            pointer: Rc::new(Cell::new([0.0, 0.0, 0.0])),
            sway: Cell::new([0.0, 0.0]),
            lamp: Cell::new([0.0, 0.0, 0.0]),
            engraving,
            numerals: RefCell::new(Vec::new()),
            clock: Cell::new(0.0),
            pace: RefCell::new(super::pace::Pace::default()),
            risen: Cell::new(-10.0),
            shadowed: Cell::new(None),
        })
    }

    /// The page has changed: walk to its room, or stand down if it has none
    /// (the webapp's pages, the administration). `inside` is « Entrer »: the
    /// homepage, but past its door.
    pub fn navigate(self: &Rc<Self>, path: &str, inside: bool) {
        let showcase = !crate::domain::reading::is_reader(path) && !path.starts_with("/admin");
        if !showcase {
            self.active.set(false);
            return;
        }
        let first = self.page.borrow().path.is_empty();
        let changed = !first && self.page.borrow().path != path;
        let room = Room::of(path);
        *self.page.borrow_mut() = Page::new(path, inside && changed);
        let start = if !walks() {
            if changed {
                self.risen.set(seconds());
            }
            None
        } else if first && came_from_the_webapp() {
            // Back from the webapp: out of the Devir, through the veil.
            Some((
                walk::devir(self.aspect()),
                Light {
                    veil: 1.0,
                    glory: 1.0,
                    fade: 1.0,
                    ..Light::resting(Room::Heikhal)
                },
            ))
        } else if changed && self.active.get() {
            self.last.get()
        } else {
            None
        };
        if let Some((pose, light)) = start {
            let end = self.rough_end(room, inside);
            *self.moving.borrow_mut() = Some(Moving {
                walk: Walk::new(pose, end, seconds()),
                from: light,
                exit: None,
                shown: false,
            });
            set_out(true);
        }
        self.active.set(true);
        self.run();
    }

    /// Goes through the veil to `href`. Whether the walk was taken — if not,
    /// the link should simply be followed.
    fn leave_for(self: &Rc<Self>, href: String) -> bool {
        if !self.active.get() || !walks() {
            return false;
        }
        if self
            .moving
            .borrow()
            .as_ref()
            .is_some_and(|m| m.exit.is_some())
        {
            return true;
        }
        let Some((pose, light)) = self.last.get() else {
            return false;
        };
        *self.moving.borrow_mut() = Some(Moving {
            walk: Walk::new(pose, walk::devir(self.aspect()), seconds()),
            from: light,
            exit: Some(href),
            shown: false,
        });
        set_out(true);
        true
    }

    /// On the homepage, back to its view — or, `inside`, to where « Entrer »
    /// leads — walking there instead of rolling the page back. Whether it is
    /// taken: only from past the door, and only if the reader takes the walks.
    fn walk_home(&self, inside: bool) -> bool {
        if !self.active.get() || !walks() || self.moving.borrow().is_some() {
            return false;
        }
        if self.page.borrow().threshold.is_none() {
            return false;
        }
        let Some((pose, light)) = self.last.get().filter(|(pose, _)| pose.eye[2] < 0.0) else {
            return false;
        };
        *self.moving.borrow_mut() = Some(Moving {
            walk: Walk::new(pose, self.rough_end(Room::Court, inside), seconds()),
            from: light,
            exit: None,
            shown: false,
        });
        self.page.borrow_mut().inside = inside;
        set_out(true);
        if !inside {
            if let Some(window) = web_sys::window() {
                let options = web_sys::ScrollToOptions::new();
                options.set_top(0.0);
                options.set_behavior(web_sys::ScrollBehavior::Instant);
                window.scroll_to_with_scroll_to_options(&options);
            }
        }
        true
    }

    /// The walk under way is over: one is there, out of a short night.
    fn arrive(&self) {
        if let Some(m) = self.moving.borrow_mut().as_mut() {
            m.walk.began = seconds() - m.walk.duration - walk::BEFORE_THE_ARK;
            self.risen.set(seconds());
        }
    }

    /// Where a room's walk will end, roughly — enough to choose the way.
    fn rough_end(&self, room: Room, inside: bool) -> Pose {
        match room {
            Room::Court => scene::pose_at(
                self.aspect(),
                scene::Shot {
                    approach: if inside { 1.0 } else { 0.0 },
                    travel: if inside { 1.0 } else { 0.0 },
                    stop: -1.0,
                    sway: [0.0, 0.0],
                },
            ),
            room => walk::rest(room, 0.0),
        }
    }

    fn aspect(&self) -> f32 {
        let (w, h) = (self.canvas.client_width(), self.canvas.client_height());
        if w > 0 && h > 0 {
            w as f32 / h as f32
        } else {
            1.6
        }
    }

    /// Looks for the page's parts once its markup is there.
    fn find_page(&self) {
        if self.page.borrow().found {
            return;
        }
        let Some(document) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let all = |selector: &str| -> Vec<web_sys::Element> {
            document
                .query_selector_all(selector)
                .map(|list| {
                    (0..list.length())
                        .filter_map(|i| list.item(i))
                        .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
                        .collect()
                })
                .unwrap_or_default()
        };
        let mut page = self.page.borrow_mut();
        page.leaning = all(".hero-content, main section:not(.hero) > div")
            .into_iter()
            .filter_map(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            .collect();
        if page.room != Room::Court {
            page.found = !page.leaning.is_empty();
            return;
        }
        let Some(threshold) = document.query_selector(".threshold").ok().flatten() else {
            return;
        };
        let _ = threshold.class_list().add_1("threshold--gl");
        page.sections = all(".threshold-backdrop > section, .threshold ~ section");
        // The stèles stand for the sections after the door, in order; each
        // carries its section's numeral, read off the page.
        let numerals: Vec<String> = page
            .sections
            .iter()
            .skip(1)
            .map(|s| {
                s.query_selector("div[aria-hidden='true'] > span:first-child")
                    .ok()
                    .flatten()
                    .and_then(|e| e.text_content())
                    .unwrap_or_default()
                    .trim()
                    .to_owned()
            })
            .collect();
        page.threshold = Some(threshold);
        page.found = true;
        drop(page);
        if *self.numerals.borrow() != numerals {
            *self.numerals.borrow_mut() = numerals;
            self.engrave();
        }
    }

    /// « Entrer » from another page: while one walks, the page under the scene
    /// is brought to where its door stands wide open — unseen, the text is
    /// out of the way until the walk ends. The scroll it is held at.
    fn hold_inside(&self, window: &web_sys::Window, viewport: f64) -> Option<f64> {
        let page = self.page.borrow();
        let threshold = page.threshold.as_ref().filter(|_| page.inside)?.clone();
        let scroll = window.scroll_y().unwrap_or(0.0);
        let arrival = scroll + threshold.get_bounding_client_rect().bottom() - viewport;
        if (arrival - scroll).abs() > 1.0 {
            let options = web_sys::ScrollToOptions::new();
            options.set_top(arrival);
            options.set_behavior(web_sys::ScrollBehavior::Instant);
            window.scroll_to_with_scroll_to_options(&options);
        }
        drop(page);
        // Without a walk nothing tells when it is over: once the page has
        // settled, the scroll is the reader's again.
        if self.moving.borrow().is_none() && seconds() - self.risen.get() > RISING as f64 {
            self.page.borrow_mut().inside = false;
        }
        window.scroll_y().ok()
    }

    /// The dust moves on its own, so the scene is drawn every frame while a
    /// page of the showcase is shown — and not one frame longer.
    fn run(self: &Rc<Self>) {
        if self.running.replace(true) {
            return;
        }
        set_root_class("temple", true);
        self.tick();
    }

    fn tick(self: &Rc<Self>) {
        if !self.active.get() || !self.canvas.is_connected() {
            set_root_class("temple", false);
            set_out(false);
            EYE.with(|e| e.set(None));
            self.running.set(false);
            return;
        }
        if !self.draw() {
            self.running.set(false);
            return;
        }
        let this = Rc::clone(self);
        request_animation_frame(move || this.tick());
    }

    /// Where the camera stands for the page as it is scrolled now, how the
    /// temple is lit, and the stop in the nave (−1 off it).
    fn target(
        &self,
        aspect: f32,
        viewport: f64,
        scroll: f64,
        sway: [f32; 2],
    ) -> (Pose, Light, f32) {
        let page = self.page.borrow();
        if page.room != Room::Court {
            let height = document()
                .document_element()
                .map(|e| e.scroll_height() as f64)
                .unwrap_or(viewport);
            let travel = height - viewport;
            let progress = if travel > 1.0 {
                (scroll / travel).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return (
                walk::lean(walk::rest(page.room, progress as f32), sway),
                Light::resting(page.room),
                -1.0,
            );
        }
        let (approach, progress, stop) = match &page.threshold {
            Some(threshold) => placement(threshold, &page.sections, viewport, scroll),
            None => (0.0, 0.0, -1.0),
        };
        let moment = scene::moment(progress);
        let pose = scene::pose_at(
            aspect,
            scene::Shot {
                approach,
                travel: moment.travel,
                stop,
                sway,
            },
        );
        (pose, Light::of(&moment), stop)
    }

    /// Draws the numerals into the atlas and uploads it.
    fn engrave(&self) {
        let Some(canvas) = document()
            .create_element("canvas")
            .ok()
            .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
        else {
            return;
        };
        let cells = scene::STELES as u32;
        canvas.set_width(ENGRAVE_CELL);
        canvas.set_height(ENGRAVE_CELL * cells);
        let Some(ctx) = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
        else {
            return;
        };
        ctx.set_fill_style_str("#000");
        ctx.fill_rect(0.0, 0.0, ENGRAVE_CELL as f64, (ENGRAVE_CELL * cells) as f64);
        ctx.set_fill_style_str("#fff");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        // Soft-edged: a chisel leaves a bevel, not a cut-out.
        ctx.set_shadow_color("#fff");
        ctx.set_shadow_blur(5.0);
        let cell = ENGRAVE_CELL as f64;
        for (k, numeral) in self
            .numerals
            .borrow()
            .iter()
            .take(cells as usize)
            .enumerate()
        {
            let size = if numeral.chars().count() > 3 {
                0.42
            } else {
                0.56
            };
            ctx.set_font(&format!(
                "500 {}px Jost, 'Futura', sans-serif",
                (cell * size) as u32
            ));
            let _ = ctx.fill_text(numeral, cell / 2.0, cell * (k as f64 + 0.52));
        }
        let gl = &self.gl;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.engraving));
        let _ = gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(
            Gl::TEXTURE_2D,
            0,
            Gl::RGBA as i32,
            Gl::RGBA,
            Gl::UNSIGNED_BYTE,
            &canvas,
        );
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.tex_parameteri(
            Gl::TEXTURE_2D,
            Gl::TEXTURE_MIN_FILTER,
            Gl::LINEAR_MIPMAP_LINEAR as i32,
        );
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::LINEAR as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);
    }

    /// The pointer, followed with some weight; and the text that leans with it,
    /// standing in front of the wall.
    fn lean(&self, dt: f32) -> [f32; 2] {
        let [x, y, seen] = self.pointer.get();
        let target = [x, y];
        let mut lamp = self.lamp.get();
        let quick = 1.0 - (-dt * 14.0).exp();
        let slow = 1.0 - (-dt * 1.5).exp();
        lamp[0] += (x - lamp[0]) * quick;
        lamp[1] += (y - lamp[1]) * quick;
        lamp[2] += (seen - lamp[2]) * slow;
        self.lamp.set(lamp);
        let mut sway = self.sway.get();
        let k = 1.0 - (-dt * 4.0).exp();
        let moved = (target[0] - sway[0]).abs() + (target[1] - sway[1]).abs() > 1e-4;
        sway[0] += (target[0] - sway[0]) * k;
        sway[1] += (target[1] - sway[1]) * k;
        self.sway.set(sway);
        // A few degrees move the far end of a tall block by hundreds of points:
        // past a screen and a half the text slants across the page, as
        // `/updates` did (31 December 2026). The height is read each frame,
        // for a block grows when its text arrives.
        let tallest = web_sys::window()
            .and_then(|w| w.inner_height().ok())
            .and_then(|h| h.as_f64())
            .unwrap_or(0.0)
            * 1.5;
        for element in &self.page.borrow().leaning {
            let style = element.style();
            if f64::from(element.offset_height()) > tallest {
                if !style
                    .get_property_value("--tilt-x")
                    .unwrap_or_default()
                    .is_empty()
                {
                    let _ = style.remove_property("--tilt-x");
                    let _ = style.remove_property("--tilt-y");
                }
            } else if moved {
                let _ = style.set_property("--tilt-x", &format!("{:.4}", sway[0]));
                let _ = style.set_property("--tilt-y", &format!("{:.4}", sway[1]));
            }
        }
        sway
    }

    /// Makes sure the render targets match the canvas.
    fn ensure_targets(&self, width: i32, height: i32) -> bool {
        let mut slot = self.targets.borrow_mut();
        if let Some(t) = slot.as_ref() {
            if t.width == width && t.height == height {
                return true;
            }
        }
        if let Some(old) = slot.take() {
            for target in [old.scene, old.volume].into_iter().chain(old.bloom) {
                self.release(target);
            }
        }
        let gl = &self.gl;
        let Some(scene) = color_target(gl, self.hdr, width, height, true) else {
            return false;
        };
        let (half_w, half_h) = ((width / 2).max(1), (height / 2).max(1));
        let Some(volume) = color_target(gl, self.hdr, half_w, half_h, false) else {
            return false;
        };
        let mut bloom = Vec::new();
        let (mut w, mut h) = (half_w, half_h);
        while bloom.len() < BLOOM_LEVELS && w >= 8 && h >= 8 {
            let Some(level) = color_target(gl, self.hdr, w, h, false) else {
                return false;
            };
            bloom.push(level);
            w /= 2;
            h /= 2;
        }
        if bloom.is_empty() {
            return false;
        }
        *slot = Some(Targets {
            scene,
            volume,
            bloom,
            width,
            height,
        });
        true
    }

    fn release(&self, target: Target) {
        let gl = &self.gl;
        gl.delete_framebuffer(Some(&target.framebuffer));
        gl.delete_texture(target.color.as_ref());
        gl.delete_texture(target.depth.as_ref());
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
        let scroll = window.scroll_y().unwrap_or(0.0);
        let now = window
            .performance()
            .map(|clock| clock.now() / 1000.0)
            .unwrap_or(0.0);
        let since = now - self.clock.replace(now);
        self.pace.borrow_mut().frame(since);
        let dt = since.clamp(0.0, 0.1) as f32;
        let sway = self.lean(dt);
        let time = now as f32;
        self.find_page();
        // Sharp, but bounded: a phone at 3× would shade nine times the pixels
        // of 1× for a difference nobody sees through haze and grain.
        let ratio = window.device_pixel_ratio().min(1.5);
        let (css_w, css_h) = (
            self.canvas.client_width() as f64,
            self.canvas.client_height() as f64,
        );
        let (w, h) = (
            (css_w * ratio).round() as i32,
            (css_h * ratio).round() as i32,
        );
        if w <= 0 || h <= 0 {
            return true;
        }
        if self.canvas.width() != w as u32 || self.canvas.height() != h as u32 {
            self.canvas.set_width(w as u32);
            self.canvas.set_height(h as u32);
        }
        let gl = &self.gl;
        let aspect = w as f32 / h as f32;
        let scroll = self.hold_inside(&window, viewport).unwrap_or(scroll);
        let (target, mut light, stop) = self.target(aspect, viewport, scroll, sway);
        let mut pose = target;
        let mut walking = false;
        let mut leave = None;
        {
            let mut moving = self.moving.borrow_mut();
            if let Some(m) = moving.as_mut() {
                walking = true;
                let u = m.walk.progress(now);
                if let Some(href) = &m.exit {
                    // Through the veil and in: it is drawn aside as one
                    // comes to it, the light from between the keruvim grows
                    // with every step, one stands before the ark a moment —
                    // and the scene sinks into the night the webapp rises
                    // from (`main.css`, `from-the-veil`).
                    pose = m.walk.at(now, walk::devir(aspect));
                    let (veil, glory) = walk::threshold(pose.eye[2]);
                    let end = Light {
                        fade: 1.0,
                        ..Light::resting(Room::Heikhal)
                    };
                    light = m.from.mix(&end, scene::smoothstep(0.0, 0.5, u));
                    light.veil = veil;
                    light.glory = glory;
                    let after = now - m.walk.began - m.walk.duration;
                    // The night is the page's own (`main.css`), the very one
                    // the webapp rises from: the scene fading by itself went
                    // to the page's aubergine, and the colour stepped between
                    // the two documents.
                    if after >= walk::BEFORE_THE_ARK - NIGHTFALL {
                        set_root_class("into-the-veil", true);
                    }
                    if after >= walk::BEFORE_THE_ARK {
                        leave = Some(href.clone());
                    }
                } else {
                    // The page has settled somewhere else than foreseen —
                    // scrolled, or restored where it was left: walk there
                    // from here, not through a wall to it.
                    if self.page.borrow().found
                        && now - m.walk.began > 0.8
                        && !m.walk.done(now)
                        && m.walk.strays(target)
                    {
                        if let Some((here, lit)) = self.last.get() {
                            m.walk = Walk::new(here, target, now);
                            m.from = lit;
                        }
                    }
                    let u = m.walk.progress(now);
                    pose = m.walk.at(now, target);
                    let settled = light;
                    light = m.from.mix(&settled, scene::smoothstep(0.15, 0.85, u));
                    let under_way = m.walk.under_way(now);
                    let ease = |from: f32, to: f32| from + (to - from) * under_way;
                    light.fade = ease(light.fade, 1.0);
                    // Walking, the air stays clear: a haze lit by the sun
                    // washed the whole screen pale as one went in.
                    light.haze = ease(light.haze, light.haze.min(0.35));
                    // And the oculus does not glare: at the porch's back,
                    // straight ahead of whoever goes in, it burned white.
                    light.lamp = ease(light.lamp, light.lamp.min(0.35));
                    // Coming out of the Devir, the veil falls back and the
                    // light goes down behind the one who leaves.
                    if m.from.veil > 0.0 {
                        (light.veil, light.glory) = walk::threshold(pose.eye[2]);
                    }
                    if u > m.walk.reveal() && !m.shown {
                        m.shown = true;
                        self.page.borrow_mut().inside = false;
                        set_root_class("temple-transit", false);
                    }
                    if m.walk.done(now) {
                        set_out(false);
                        *moving = None;
                        self.page.borrow_mut().found = false;
                    }
                }
            }
        }
        if let Some(href) = leave {
            if let Some(window) = web_sys::window() {
                let _ = window.location().assign(&href);
            }
            self.moving.borrow_mut().take();
            // Stays faded until the browser leaves.
            self.active.set(false);
        }
        if walking {
            // A pair of doors gives way as the eye comes to it.
            let open = scene::OPEN_ANGLE;
            light.angle = light
                .angle
                .max(open * walk::opening_near(pose.eye[2], scene::LEAF_PLANE));
            light.inner = light
                .inner
                .max(open * walk::opening_near(pose.eye[2], walk::INNER_PLANE));
        }
        self.last.set(Some((pose, light)));
        let eye = pose.eye;
        EYE.with(|e| e.set(Some(pose)));
        light.fade *= scene::smoothstep(0.0, RISING, (now - self.risen.get()) as f32);
        if light.fade <= 0.0 {
            gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
            gl.viewport(0, 0, w, h);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(Gl::COLOR_BUFFER_BIT);
            return true;
        }
        // The scene is drawn as large as this device keeps up with; only the
        // last pass is always at the canvas's own size.
        let scale = scale_in_address().unwrap_or_else(|| self.pace.borrow().scale());
        let (scene_w, scene_h) = (
            (w as f64 * scale).round().max(1.0) as i32,
            (h as f64 * scale).round().max(1.0) as i32,
        );
        if !self.ensure_targets(scene_w, scene_h) {
            return true;
        }
        let targets = self.targets.borrow();
        let Some(t) = targets.as_ref() else {
            return true;
        };

        let frame = self.frame.get().wrapping_add(1);
        self.frame.set(frame);
        let view_projection = pose.view_projection(aspect);
        // The stèle nearest the stop gets the lamp, full while the camera
        // rests in front of it, out between two.
        let (stele, stele_light) = if stop > -0.5 && !walking {
            let k = stop.round().clamp(0.0, scene::STELES as f32 - 1.0);
            let (side, z) = scene::stele(k as usize);
            let rest = 1.0 - ((stop - k).abs() * 2.2).min(1.0);
            (
                [side * (scene::HALL_HALF - 1.2), 2.6, z],
                rest * rest * (3.0 - 2.0 * rest),
            )
        } else {
            ([0.0, 0.0, 0.0], 0.0)
        };
        let inverse = scene::inverse(&view_projection).unwrap_or(scene::IDENTITY);
        let sun = scene::sun_view_projection();
        let aperture = scene::aperture(light.angle);
        let left = scene::leaf_model(1.0, light.angle);
        let right = scene::leaf_model(-1.0, light.angle);
        let inner_left = sanctuary::inner_leaf_model(1.0, light.inner);
        let inner_right = sanctuary::inner_leaf_model(-1.0, light.inner);
        let veil_left = sanctuary::veil_model(-1.0, light.veil);
        let veil_right = sanctuary::veil_model(1.0, light.veil);
        let p = &self.programs;

        // 1. The sun's shadow map: what stands in the beams. Only the leaves
        // move, so it is drawn again when they have, and kept otherwise.
        // The state is set either way: the scene below draws under it too.
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_mask(true);
        gl.disable(Gl::BLEND);
        let standing = (light.sun > 0.0).then_some(light.angle);
        if self.shadowed.replace(Some(standing)) != Some(standing) {
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.shadow.framebuffer));
            gl.viewport(0, 0, SHADOW, SHADOW);
            gl.clear(Gl::DEPTH_BUFFER_BIT);
            if light.sun > 0.0 {
                gl.use_program(Some(&p.shadow.handle));
                p.shadow.m4(gl, "uSunVP", &sun);
                for (part, model) in [
                    (&self.columns, scene::IDENTITY),
                    (&self.left, left),
                    (&self.right, right),
                ] {
                    p.shadow.m4(gl, "uModel", &model);
                    self.draw_part(part);
                }
            }
        }

        // 2. The scene, in linear HDR.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&t.scene.framebuffer));
        gl.viewport(0, 0, scene_w, scene_h);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.use_program(Some(&p.scene.handle));
        for (unit, texture) in self.textures.iter().enumerate() {
            gl.active_texture(Gl::TEXTURE0 + unit as u32);
            gl.bind_texture(Gl::TEXTURE_2D, Some(texture));
        }
        gl.active_texture(Gl::TEXTURE6);
        gl.bind_texture(Gl::TEXTURE_2D, self.shadow.depth.as_ref());
        gl.active_texture(Gl::TEXTURE7);
        gl.bind_texture(Gl::TEXTURE_2D, Some(&self.engraving));
        p.scene.i1(gl, "uEngraving", 7);
        for (unit, name) in [
            "uWallColor",
            "uWallRelief",
            "uWoodColor",
            "uWoodRelief",
            "uFloorColor",
            "uFloorRelief",
            "uShadow",
        ]
        .into_iter()
        .enumerate()
        {
            p.scene.i1(gl, name, unit as i32);
        }
        p.scene.m4(gl, "uViewProj", &view_projection);
        p.scene.m4(gl, "uSunVP", &sun);
        p.scene.v3(gl, "uCam", eye);
        p.scene.f1(gl, "uAperture", aperture);
        p.scene.f1(gl, "uLamp", light.lamp);
        p.scene.f1(gl, "uSun", light.sun);
        p.scene.v3(gl, "uStele", stele);
        let lamp = self.lamp.get();
        let raised = super::torch_gl::raised();
        p.scene.v3(
            gl,
            "uPointer",
            [
                (lamp[0] + 1.0) / 2.0 * scene_w as f32,
                (lamp[1] + 1.0) / 2.0 * scene_h as f32,
                lamp[2] * (1.0 + 1.2 * raised),
            ],
        );
        // A torch held raised (the mouse button down) throws its light wider
        // and stronger on the stone.
        p.scene.f1(
            gl,
            "uPointerRadius",
            (0.16 * scene_h.min(scene_w) as f32 + 0.04 * scene_h as f32) * (1.0 + 0.3 * raised),
        );
        p.scene.f1(gl, "uSteleLight", stele_light);
        p.scene.f1(gl, "uTime", time);
        p.scene.f1(gl, "uVeil", light.veil);
        p.scene.f1(gl, "uGlory", light.glory);
        for (part, model) in [
            (&self.building, scene::IDENTITY),
            (&self.parvis, scene::IDENTITY),
            (&self.hall, scene::IDENTITY),
            (&self.columns, scene::IDENTITY),
            (&self.left, left),
            (&self.right, right),
            (&self.left, inner_left),
            (&self.right, inner_right),
            (&self.heikhal, scene::IDENTITY),
            (&self.lishkah, scene::IDENTITY),
            (&self.veil, veil_left),
            (&self.veil, veil_right),
        ] {
            p.scene.m4(gl, "uModel", &model);
            self.draw_part(part);
        }
        if light.veil > 0.0 {
            p.scene.m4(gl, "uModel", &scene::IDENTITY);
            self.draw_part(&self.devir);
        }

        // The altar's fire, then the dust: both added into the light, both
        // hidden by what stands in front, neither hiding anything.
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE);
        gl.depth_mask(false);
        gl.use_program(Some(&p.fire.handle));
        p.fire.m4(gl, "uModel", &scene::IDENTITY);
        p.fire.m4(gl, "uViewProj", &view_projection);
        p.fire.v3(gl, "uCam", eye);
        p.fire.f1(gl, "uTime", time);
        p.fire.f1(gl, "uWalk", if walking { 1.0 } else { 0.0 });
        self.draw_part(&self.fires);
        self.draw_part(&self.lamp_flames);
        // The stars, behind everything, hidden by the temple and the hills.
        gl.use_program(Some(&p.star.handle));
        p.star.m4(gl, "uViewProj", &view_projection);
        p.star.v3(gl, "uCam", eye);
        p.star.f1(gl, "uTime", time);
        p.star.f1(gl, "uPixels", scene_h as f32);
        gl.bind_vertex_array(Some(&self.stars));
        gl.draw_arrays(Gl::POINTS, 0, STARS as i32);
        gl.use_program(Some(&p.dust.handle));
        p.dust.i1(gl, "uShadow", 6);
        p.dust.m4(gl, "uViewProj", &view_projection);
        p.dust.m4(gl, "uSunVP", &sun);
        p.dust.v3(gl, "uCam", eye);
        p.dust.f1(gl, "uTime", time);
        p.dust.f1(gl, "uAperture", aperture);
        p.dust.f1(gl, "uLamp", light.lamp);
        p.dust.f1(gl, "uSun", light.sun);
        p.dust.f1(gl, "uPixels", scene_h as f32);
        gl.bind_vertex_array(Some(&self.motes));
        gl.draw_arrays(Gl::POINTS, 0, DUST as i32);
        gl.disable(Gl::BLEND);
        gl.disable(Gl::DEPTH_TEST);

        // 3. The air: the beams, at half resolution.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&t.volume.framebuffer));
        gl.viewport(0, 0, t.volume.width, t.volume.height);
        gl.use_program(Some(&p.volume.handle));
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, t.scene.depth.as_ref());
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, self.shadow.depth.as_ref());
        p.volume.i1(gl, "uDepth", 0);
        p.volume.i1(gl, "uShadow", 1);
        p.volume.m4(gl, "uInverse", &inverse);
        p.volume.m4(gl, "uSunVP", &sun);
        p.volume.v3(gl, "uCam", eye);
        p.volume.f1(gl, "uTime", time);
        p.volume.f1(gl, "uFrame", (frame % 64) as f32);
        p.volume.f1(gl, "uAperture", aperture);
        p.volume.f1(gl, "uLamp", light.lamp);
        p.volume.f1(gl, "uSun", light.sun);
        p.volume.f1(gl, "uHaze", light.haze);
        self.fullscreen();

        // 4. Bloom: keep what burns, blur it down a chain, add it back up.
        let first = &t.bloom[0];
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&first.framebuffer));
        gl.viewport(0, 0, first.width, first.height);
        gl.use_program(Some(&p.prefilter.handle));
        gl.active_texture(Gl::TEXTURE0);
        gl.bind_texture(Gl::TEXTURE_2D, t.scene.color.as_ref());
        gl.active_texture(Gl::TEXTURE1);
        gl.bind_texture(Gl::TEXTURE_2D, t.volume.color.as_ref());
        p.prefilter.i1(gl, "uScene", 0);
        p.prefilter.i1(gl, "uVolume", 1);
        p.prefilter
            .v2(gl, "uTexel", 1.0 / scene_w as f32, 1.0 / scene_h as f32);
        self.fullscreen();

        gl.use_program(Some(&p.down.handle));
        p.down.i1(gl, "uSource", 0);
        gl.active_texture(Gl::TEXTURE0);
        for pair in t.bloom.windows(2) {
            let (source, dest) = (&pair[0], &pair[1]);
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&dest.framebuffer));
            gl.viewport(0, 0, dest.width, dest.height);
            gl.bind_texture(Gl::TEXTURE_2D, source.color.as_ref());
            p.down.v2(
                gl,
                "uTexel",
                1.0 / source.width as f32,
                1.0 / source.height as f32,
            );
            self.fullscreen();
        }
        gl.use_program(Some(&p.up.handle));
        p.up.i1(gl, "uSource", 0);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE);
        for pair in t.bloom.windows(2).rev() {
            let (dest, source) = (&pair[0], &pair[1]);
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&dest.framebuffer));
            gl.viewport(0, 0, dest.width, dest.height);
            gl.bind_texture(Gl::TEXTURE_2D, source.color.as_ref());
            p.up.v2(
                gl,
                "uTexel",
                0.5 / source.width as f32,
                0.5 / source.height as f32,
            );
            self.fullscreen();
        }
        gl.disable(Gl::BLEND);

        // 5. Into the page.
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, w, h);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT);
        gl.use_program(Some(&p.composite.handle));
        for (unit, texture) in [&t.scene.color, &t.volume.color, &first.color]
            .into_iter()
            .enumerate()
        {
            gl.active_texture(Gl::TEXTURE0 + unit as u32);
            gl.bind_texture(Gl::TEXTURE_2D, texture.as_ref());
        }
        p.composite.i1(gl, "uScene", 0);
        p.composite.i1(gl, "uVolume", 1);
        p.composite.i1(gl, "uBloom", 2);
        p.composite.f1(gl, "uFade", light.fade);
        p.composite.v2(
            gl,
            "uVolumeTexel",
            1.0 / t.volume.width as f32,
            1.0 / t.volume.height as f32,
        );
        p.composite.f1(gl, "uDazzle", light.dazzle);
        p.composite.f1(gl, "uBurn", scene::burn_at(eye));
        p.composite.f1(gl, "uTime", time);
        self.fullscreen();
        gl.bind_vertex_array(None);
        true
    }

    fn draw_part(&self, part: &Part) {
        self.gl.bind_vertex_array(Some(&part.vao));
        self.gl.draw_arrays(Gl::TRIANGLES, 0, part.count);
    }

    fn fullscreen(&self) {
        self.gl.bind_vertex_array(Some(&self.empty));
        self.gl.draw_arrays(Gl::TRIANGLES, 0, 3);
    }
}

/// `?pace=0.45`, in a development build only: a fast machine never leaves the
/// full size, and this is the only way to look at what a slow phone is shown.
#[cfg(debug_assertions)]
fn scale_in_address() -> Option<f64> {
    let query = web_sys::window()?.location().search().ok()?;
    let value = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|p| p.strip_prefix("pace="))?;
    value
        .parse()
        .ok()
        .filter(|scale| (0.1..=1.0).contains(scale))
}

#[cfg(not(debug_assertions))]
fn scale_in_address() -> Option<f64> {
    None
}

/// A texture of `public/images/`, grey and flat until the image arrives —
/// the door is drawn from the first frame and gains its matter when it lands.
fn material(gl: &Gl, name: &str, srgb: bool, anisotropy: Option<f32>) -> Option<WebGlTexture> {
    let texture = gl.create_texture()?;
    gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
    let placeholder: [u8; 4] = if srgb {
        [120, 96, 100, 255]
    } else {
        [128, 128, 200, 255]
    };
    let internal = if srgb { Gl::SRGB8_ALPHA8 } else { Gl::RGBA8 };
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        Gl::TEXTURE_2D,
        0,
        internal as i32,
        1,
        1,
        0,
        Gl::RGBA,
        Gl::UNSIGNED_BYTE,
        Some(&placeholder),
    )
    .ok()?;
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, Gl::LINEAR as i32);

    let element = HtmlImageElement::new().ok()?;
    let gl_later = gl.clone();
    let texture_later = texture.clone();
    let element_later = element.clone();
    let on_load = Closure::<dyn Fn()>::new(move || {
        let gl = &gl_later;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&texture_later));
        if gl
            .tex_image_2d_with_u32_and_u32_and_html_image_element(
                Gl::TEXTURE_2D,
                0,
                internal as i32,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                &element_later,
            )
            .is_err()
        {
            return;
        }
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::REPEAT as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::REPEAT as i32);
        gl.tex_parameteri(
            Gl::TEXTURE_2D,
            Gl::TEXTURE_MIN_FILTER,
            Gl::LINEAR_MIPMAP_LINEAR as i32,
        );
        if let Some(level) = anisotropy {
            // EXT_texture_filter_anisotropic's TEXTURE_MAX_ANISOTROPY_EXT:
            // stone seen at a raking angle stays stone, not smear.
            gl.tex_parameterf(Gl::TEXTURE_2D, 0x84FE, level);
        }
    });
    element.set_onload(Some(on_load.as_ref().unchecked_ref()));
    // One closure per texture, alive as long as the page: six in all.
    on_load.forget();
    element.set_src(&image(name));
    Some(texture)
}

fn empty_texture(
    gl: &Gl,
    internal: u32,
    format: u32,
    kind: u32,
    (w, h): (i32, i32),
    filter: u32,
) -> Option<WebGlTexture> {
    let texture = gl.create_texture()?;
    gl.bind_texture(Gl::TEXTURE_2D, Some(&texture));
    gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
        Gl::TEXTURE_2D,
        0,
        internal as i32,
        w,
        h,
        0,
        format,
        kind,
        None,
    )
    .ok()?;
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, filter as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MAG_FILTER, filter as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE as i32);
    gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE as i32);
    Some(texture)
}

fn depth_texture(gl: &Gl, size: (i32, i32)) -> Option<WebGlTexture> {
    empty_texture(
        gl,
        Gl::DEPTH_COMPONENT24,
        Gl::DEPTH_COMPONENT,
        Gl::UNSIGNED_INT,
        size,
        Gl::NEAREST,
    )
}

fn framebuffer(
    gl: &Gl,
    color: Option<&WebGlTexture>,
    depth: Option<&WebGlTexture>,
) -> Option<WebGlFramebuffer> {
    let framebuffer = gl.create_framebuffer()?;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&framebuffer));
    if let Some(color) = color {
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::COLOR_ATTACHMENT0,
            Gl::TEXTURE_2D,
            Some(color),
            0,
        );
    }
    if let Some(depth) = depth {
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::DEPTH_ATTACHMENT,
            Gl::TEXTURE_2D,
            Some(depth),
            0,
        );
    }
    let complete = gl.check_framebuffer_status(Gl::FRAMEBUFFER) == Gl::FRAMEBUFFER_COMPLETE;
    gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
    if complete {
        Some(framebuffer)
    } else {
        leptos::logging::warn!("door: framebuffer incomplete");
        None
    }
}

fn color_target(gl: &Gl, hdr: Hdr, w: i32, h: i32, with_depth: bool) -> Option<Target> {
    let color = empty_texture(gl, hdr.internal, Gl::RGBA, hdr.kind, (w, h), Gl::LINEAR)?;
    let depth = if with_depth {
        Some(depth_texture(gl, (w, h))?)
    } else {
        None
    };
    Some(Target {
        framebuffer: framebuffer(gl, Some(&color), depth.as_ref())?,
        color: Some(color),
        depth,
        width: w,
        height: h,
    })
}

fn depth_target(gl: &Gl, w: i32, h: i32) -> Option<Target> {
    let depth = depth_texture(gl, (w, h))?;
    Some(Target {
        framebuffer: framebuffer(gl, None, Some(&depth))?,
        color: None,
        depth: Some(depth),
        width: w,
        height: h,
    })
}

fn upload_points(gl: &Gl, seeds: &[f32]) -> Option<WebGlVertexArrayObject> {
    let vao = gl.create_vertex_array()?;
    gl.bind_vertex_array(Some(&vao));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let seeds = js_sys::Float32Array::from(seeds);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &seeds, Gl::STATIC_DRAW);
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, 0, 0);
    gl.bind_vertex_array(None);
    Some(vao)
}

fn upload_dust(gl: &Gl) -> Option<WebGlVertexArrayObject> {
    let vao = gl.create_vertex_array()?;
    gl.bind_vertex_array(Some(&vao));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let seeds = js_sys::Float32Array::from(scene::motes(DUST).as_slice());
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &seeds, Gl::STATIC_DRAW);
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 4, Gl::FLOAT, false, 0, 0);
    gl.bind_vertex_array(None);
    Some(vao)
}

pub(super) fn compile(gl: &Gl, kind: u32, source: &str) -> Option<web_sys::WebGlShader> {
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

pub(super) fn link(gl: &Gl, vertex: &str, fragment: &str) -> Option<WebGlProgram> {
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

/// Positions, normals and materials at fixed attribute locations 0, 1 and 2
/// — declared in the shaders — so one buffer serves every program.
fn upload(gl: &Gl, mesh: &Mesh) -> Option<Part> {
    let vao = gl.create_vertex_array()?;
    gl.bind_vertex_array(Some(&vao));
    let buffer = gl.create_buffer()?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    let array = js_sys::Float32Array::from(mesh.data.as_slice());
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &array, Gl::STATIC_DRAW);
    let stride = (scene::STRIDE * 4) as i32;
    for (location, size, offset) in [(0u32, 3, 0), (1, 3, 12), (2, 1, 24)] {
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(location, size, Gl::FLOAT, false, stride, offset);
    }
    gl.bind_vertex_array(None);
    Some(Part {
        vao,
        count: mesh.vertex_count(),
    })
}
