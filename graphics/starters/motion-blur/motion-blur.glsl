// Motion blur: the old scene smears and slides out along a direction while
// the new scene comes in sharp under it. Written for GodwinMix in the
// gl-transitions form.
//
// A template. Copy this file to a name that starts with motion-blur, such
// as motion-blur-up.glsl, change the two defaults below, and import it with
// fx.import. The software version the mixer runs without a GPU reads the
// same two lines, so the copy looks the same on every machine.
//
// angle: the way the old scene leaves, in degrees. 0 is right, 90 up,
//        180 left, 270 down.
// strength: how long the smear is, 0 (none) to 1 (a third of the picture).
// License: Apache-2.0

uniform float angle; // = 0.0
uniform float strength; // = 0.6

vec4 transition(vec2 uv) {
  float a = radians(angle);
  vec2 dir = vec2(cos(a), sin(a));
  float travel = progress * progress * 1.4;
  float smear = strength * 0.35 * sin(progress * 3.14159);
  vec4 old = vec4(0.0);
  float hit = 0.0;
  for (int i = 0; i < 16; i++) {
    vec2 at = uv - dir * (travel + smear * (float(i) / 15.0 - 0.5));
    float inside = step(0.0, at.x) * step(at.x, 1.0) * step(0.0, at.y) * step(at.y, 1.0);
    old += getFromColor(at) * inside;
    hit += inside;
  }
  vec4 to = getToColor(uv);
  if (hit < 0.5) {
    return to;
  }
  float cover = hit / 16.0 * (1.0 - smoothstep(0.9, 1.0, progress));
  return mix(to, old / hit, cover);
}
