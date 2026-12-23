/**
 * The hall around the hero's screen, seen from the booth at the back: its
 * light on the wall and on the people, and its reflection down the aisle, all
 * in the colours of whatever is on it. The floor is still until the screen changes,
 * then rings run out from under it. Nothing is drawn in between.
 */

import { BLACK_SLIDE, paintSlide, type Slide } from "./slide";

const VERTEX = `#version 300 es
uniform sampler2D slide;
in vec2 corner;
flat out vec3 lamps[15];
void main() {
  gl_Position = vec4(corner, 0.0, 1.0);
  // The screen as 15 lamps, read once here rather than at every pixel.
  for (int i = 0; i < 15; i++) {
    vec2 uv = (vec2(i % 5, i / 5) + 0.5) / vec2(5.0, 3.0);
    lamps[i] = pow(textureLod(slide, uv, 7.5).rgb, vec3(2.2));
  }
}`;

const FRAGMENT = `#version 300 es
precision highp float;
uniform sampler2D slide;
uniform vec2 room;      // canvas size, CSS px
uniform vec4 screen;    // left, top, width, height
uniform float surface;  // where the floor starts
uniform float words;    // where the page's own words start
uniform float end;      // how far down the aisle's light runs
uniform float ratio;    // device pixels per CSS px
uniform float age;      // seconds since the screen last changed
flat in vec3 lamps[15];
out vec4 colour;

const vec3 DARK = vec3(0.00037, 0.00063, 0.00099);

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x),
             mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

vec3 light(vec2 uv, float blur) {
  return pow(textureLod(slide, uv, blur).rgb, vec3(2.2));
}

// Light arriving at a point from the whole screen, not just its edge.
vec3 arriving(vec2 at) {
  vec3 sum = vec3(0.0);
  for (int i = 0; i < 15; i++) {
    vec2 uv = (vec2(i % 5, i / 5) + 0.5) / vec2(5.0, 3.0);
    vec2 way = (at - screen.xy - uv * screen.zw) / screen.w;
    sum += lamps[i] / (0.10 + dot(way, way) * 2.6);
  }
  sum /= 15.0;
  // Eyes adjust: a dark slide still lights the room a little. Black never does.
  float bright = dot(sum, vec3(0.2126, 0.7152, 0.0722));
  return sum * min(pow(0.5 / (bright + 0.004), 0.45), 4.0);
}

float join(float a, float b, float k) {
  float h = max(k - abs(a - b), 0.0) / k;
  return min(a, b) - h * h * k * 0.25;
}

// One row of people seen from behind: distance to the nearest outline.
float people(vec2 p, float top, float size, float aisle, float seed) {
  float seat = size * 4.7;
  float side = p.x < 0.0 ? -1.0 : 1.0;
  float along = abs(p.x) - aisle;
  float nearest = 1e4;
  float middle = max(floor(along / seat), 0.0);
  for (float i = -1.0; i <= 1.0; i++) {
    float id = middle + i;
    if (id < 0.0) continue;
    vec2 who = vec2(id * side + 0.5 * side, seed);
    if (hash(who + 7.7) < 0.09) continue;
    float tall = hash(who) - 0.5;
    float lean = hash(who + 3.1) - 0.5;
    float big = size * (0.9 + 0.2 * hash(who + 5.3));
    vec2 at = vec2(along - (id + 0.5 + lean * 0.3) * seat, p.y - top - tall * size * 1.1);
    // Heads vary most in their hair: close, full, or down to the collar.
    float style = hash(who + 1.9);
    float full = style > 0.55 ? 0.93 : 0.8;
    float tilt = lean * big * 0.35;
    float head = (length((at - vec2(tilt, 0.0)) / vec2(full, 1.04)) - big) * 0.88;
    float fall = style > 0.72 ? 1.25 : 0.55;
    vec2 hair = abs(at - vec2(tilt, big * fall * 0.5)) - big * vec2(full - 0.45, fall * 0.5);
    head = min(head, length(max(hair, 0.0)) - big * 0.42);
    vec2 collar = abs(at - vec2(tilt * 0.5, big * 1.2)) - big * vec2(0.5, 0.8);
    head = join(head, max(collar.x, collar.y), big * 0.25);
    float broad = big * (1.95 + 0.4 * hash(who + 9.1));
    vec2 trunk = vec2(abs(at.x) - broad, big * 1.72 - at.y + abs(at.x) * 0.16) + big * 0.85;
    float body = length(max(trunk, 0.0)) + min(max(trunk.x, trunk.y), 0.0) - big * 0.85;
    nearest = min(nearest, join(head, body, big * 0.95));
  }
  return nearest;
}

void main() {
  vec2 p = vec2(gl_FragCoord.x, room.y * ratio - gl_FragCoord.y) / ratio;
  vec2 centre = screen.xy + screen.zw * 0.5;
  float unit = screen.w / 460.0;
  float hall = words - surface;
  vec3 falling = arriving(p);
  vec3 lit = DARK;

  if (p.y < surface) {
    // A slatted wall: each slat catches the light on the side facing it.
    float slat = fract((p.x - centre.x) / (46.0 * unit)) - 0.5;
    float facing = -slat * 2.0 * clamp((p.x - centre.x) / screen.z * 2.4, -1.0, 1.0);
    float groove = smoothstep(0.5, 0.44, abs(slat));
    float wall = (0.8 + 0.3 * facing) * mix(0.55, 1.0, groove);
    float up = smoothstep(-0.1, 0.5, p.y / surface);
    lit += falling * 0.082 * wall * mix(0.55, 1.0, up);
  } else {
    float depth = p.y - surface;
    float near = depth / screen.w;

    // The floor seen at an angle: rows further from the line are closer to us.
    vec2 ground = vec2(p.x - centre.x, depth * 3.2);
    float behind = age * 0.95 - length(ground) / screen.w;
    float ring = exp(-pow(behind * 3.4, 2.0)) * exp(-age * 1.15) * step(0.0, age);
    float wave = sin(behind * 34.0) * ring;

    float wet = noise(vec2(p.x * 0.006, depth * 0.06)) - 0.5;
    wet += 0.35 * (noise(vec2(p.x * 0.016, depth * 0.17)) - 0.5);
    vec2 bend = vec2(wet * (2.0 + near * 34.0), wet * near * 34.0);
    bend += wave * vec2(16.0, 24.0) * (0.35 + near);

    // Foreshortened, so the whole screen shows in the length of the hall.
    vec2 seen = vec2(p.x, surface - depth * max(1.0, screen.w * 0.98 / hall)) + bend;
    vec2 uv = (seen - screen.xy) / screen.zw;
    float soft = 0.004 + near * 0.06;
    float inside = smoothstep(-soft, soft, uv.x) * smoothstep(-soft, soft, 1.0 - uv.x)
                 * smoothstep(-0.12, 0.24, uv.y) * smoothstep(-soft, soft, 1.0 - uv.y);
    lit += light(clamp(uv, 0.002, 0.998), 0.8 + near * 3.4) * inside * 0.62 * exp(-near * 1.5);
    lit += falling * (0.022 + max(wave, 0.0) * 0.05);
  }

  // The congregation, furthest row first. An aisle keeps the reflection clear.
  vec2 stand = vec2(p.x - centre.x, p.y);
  vec2 toward = normalize(centre - p);
  for (float i = 0.0; i < 3.0; i++) {
    float close = i / 2.0;
    float size = unit * mix(10.5, 25.0, close * close * 0.5 + close * 0.5);
    float top = mix(surface + hall * 0.17, surface + hall * 0.62, close);
    float aisle = unit * mix(128.0, 104.0, close);
    if (p.y < top - size * 2.4) continue;
    float edge = people(stand, top, size, aisle, i * 13.0 + 1.0);
    float sharp = mix(0.8, 1.7, close);
    float cover = smoothstep(sharp, -sharp, edge);
    if (cover <= 0.0) continue;
    float away = people(stand + toward * 2.0, top, size, aisle, i * 13.0 + 1.0);
    float turned = clamp((away - edge) * 0.5, 0.0, 1.0);
    float rim = exp(min(edge, 0.0) / (size * 0.10)) * turned;
    float haze = mix(0.013, 0.001, close);
    vec3 person = DARK * 0.6 + falling * (haze + rim * mix(0.20, 0.26, close));
    lit = mix(lit, person, cover);
  }

  // Dark by the time the page's own words begin, but for the aisle between them.
  float dark = smoothstep(words - hall * 0.42, words - 8.0, p.y);
  if (end > words) {
    float across = abs(stand.x) / unit;
    float open = smoothstep(128.0, 84.0, across);
    float run = clamp((p.y - words + hall * 0.42) / (end - words + hall * 0.42), 0.0, 1.0);
    lit += lamps[2] * 0.10 * open * step(words - hall * 0.42, p.y) * smoothstep(0.0, 0.3, run) * (1.0 - run);
    dark = mix(dark, smoothstep(0.0, 1.0, run), open);
  }
  lit = mix(lit, DARK, dark);

  vec3 shown = pow(lit, vec3(1.0 / 2.2));
  shown += (hash(gl_FragCoord.xy) - 0.5) / 160.0 ;
  colour = vec4(shown, 1.0);
}`;

const FADE = 420;
const RIPPLE = 4200;

export interface Floor {
  show(slide: Slide): void;
}

export function startFloor(
  canvas: HTMLCanvasElement,
  screen: HTMLElement,
  surface: HTMLElement,
  words: HTMLElement,
  opening: Slide,
): Floor | null {
  const gl = canvas.getContext("webgl2", { antialias: false, alpha: false });
  const paint = document.createElement("canvas").getContext("2d");
  if (!gl || !paint) return null;
  paint.canvas.width = 1024;
  paint.canvas.height = 576;

  const still = matchMedia("(prefers-reduced-motion: reduce)");
  let from = BLACK_SLIDE;
  let to = opening;
  let changed = performance.now();
  let settled = false;
  let frame = 0;
  let last = 0;
  /** Frames that came late. Enough of them, and the room is drawn with less. */
  let late = 0;
  let uniforms: Record<string, WebGLUniformLocation | null> = {};

  const setUp = (): boolean => {
    const program = gl.createProgram();
    for (const [type, source] of [
      [gl.VERTEX_SHADER, VERTEX],
      [gl.FRAGMENT_SHADER, FRAGMENT],
    ] as const) {
      const shader = gl.createShader(type);
      if (!shader) return false;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return false;
    gl.useProgram(program);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const corner = gl.getAttribLocation(program, "corner");
    gl.enableVertexAttribArray(corner);
    gl.vertexAttribPointer(corner, 2, gl.FLOAT, false, 0, 0);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    uniforms = Object.fromEntries(
      ["room", "screen", "surface", "words", "end", "ratio", "age"].map((name) => [
        name,
        gl.getUniformLocation(program, name),
      ]),
    );
    settled = false;
    return true;
  };

  const draw = () => {
    frame = 0;
    if (gl.isContextLost()) return;
    const now = performance.now();
    if (last && now - last > 45) late += 1;
    const plain = still.matches || late > 8;
    const elapsed = still.matches ? Infinity : now - changed;
    if (!settled) {
      paintSlide(paint, from, 1);
      paintSlide(paint, to, Math.min(1, elapsed / FADE));
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, paint.canvas);
      gl.generateMipmap(gl.TEXTURE_2D);
      settled = elapsed >= FADE;
    }

    const room = canvas.getBoundingClientRect();
    const box = screen.getBoundingClientRect();
    const line = surface.getBoundingClientRect();
    const ratio = Math.min(devicePixelRatio || 1, late > 3 ? 0.75 : 1.5);
    const width = Math.round(room.width * ratio);
    const height = Math.round(room.height * ratio);
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    gl.viewport(0, 0, width, height);
    gl.uniform2f(uniforms.room, room.width, height / ratio);
    gl.uniform4f(
      uniforms.screen,
      box.left - room.left,
      box.top - room.top,
      box.width,
      box.height,
    );
    gl.uniform1f(uniforms.surface, line.top - room.top);
    const blocks = Array.from(words.children, (el) => el.getBoundingClientRect());
    const top = Math.min(...blocks.map((block) => block.top));
    // Side by side, the blocks leave the aisle open between them.
    const apart = blocks.every((block) => block.top - top < 40);
    gl.uniform1f(uniforms.words, top - room.top);
    gl.uniform1f(uniforms.end, apart ? room.height : 0);
    gl.uniform1f(uniforms.ratio, ratio);
    gl.uniform1f(uniforms.age, elapsed < RIPPLE && !plain ? elapsed / 1000 : -1);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const moving = elapsed < (plain ? FADE : RIPPLE);
    last = moving ? now : 0;
    if (moving || !settled) schedule();
  };

  const schedule = () => {
    frame ||= requestAnimationFrame(draw);
  };

  if (!setUp()) return null;
  canvas.addEventListener("webglcontextlost", (event) => event.preventDefault());
  canvas.addEventListener("webglcontextrestored", () => {
    if (setUp()) schedule();
  });
  new ResizeObserver(schedule).observe(canvas);
  new ResizeObserver(schedule).observe(screen);
  schedule();
  canvas.classList.add("is-lit");

  return {
    show(slide) {
      from = to;
      to = slide;
      changed = performance.now();
      settled = false;
      schedule();
    },
  };
}
