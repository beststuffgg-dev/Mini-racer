shader_type spatial;
// Marks its pixels, so that motion blur leaves out exactly the car.
stencil_mode write, 1;
// Everything on a car that is not painted, in one go.
//
// COLOR.a tells what it is: 1 plastic, 0.8 glass, 0.6 metal, 0.4 a headlamp,
// 0.2 a tail lamp and 0 a dial. Lamps have their UV run from 0 to 1 across the glass.
// Indoors UV.x tells what plastic is covered in: 1 nothing, 2 cloth, 3 leather,
// 4 carpet.
#include "res://shaders/car.gdshaderinc"

uniform float head_glow = 0.2;
uniform float tail_glow = 0.35;
// Broken lamps are dark, and cracked windows white with cracks.
uniform float broken = 0.0;
uniform float cracked = 0.0;
// How much light finds its way into the cabin through all windows together.
uniform float indoors = 0.0;
uniform sampler2D cracks : source_color, filter_linear_mipmap;

varying vec3 place;
// On the car itself, so that covers stay where they are.
varying vec3 spot;

void vertex() {
	spot = VERTEX;
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

// How far across a lamp something `deep` metres behind its glass appears to
// shift, for the way it is looked at.
vec2 shift(vec3 at, vec2 uv, vec3 normal, vec3 view, float deep) {
	vec3 px = dFdx(at);
	vec3 py = dFdy(at);
	vec2 ux = dFdx(uv);
	vec2 uy = dFdy(uv);
	float turn = ux.x * uy.y - ux.y * uy.x;
	if (abs(turn) < 1e-9) {
		return vec2(0.0);
	}
	vec3 along = (px * uy.y - py * ux.y) / turn;
	vec3 down = (py * ux.x - px * uy.x) / turn;
	vec3 inward = -view / max(dot(view, normal), 0.35) * deep;
	return vec2(dot(inward, along) / max(dot(along, along), 1e-6), dot(inward, down) / max(dot(down, down), 1e-6));
}

// How light a cover is at a point of it, given in metres.
float cover(vec2 at, int kind) {
	// Threads and grain finer than a pixel are left out.
	float size = max(fwidth(at.x), fwidth(at.y));
	float near = smoothstep(0.0025, 0.0006, size);
	float mottled = texture(noise_map, at * 2.3).r - 0.5;
	float grain = texture(noise_map, at * 9.0).g - 0.5;
	if (kind == 1) {
		return 1.0 + mottled * 0.22 + grain * 0.35 * near;
	}
	if (kind == 4) {
		return 0.9 + mottled * 0.5 + grain * 1.1 * near;
	}
	// Sewn in channels, with a seam between them.
	float across = abs(fract(at.x / 0.062) - 0.5) * 2.0;
	float seam = smoothstep(0.8, 0.97, across) * smoothstep(0.02, 0.004, size);
	float swell = 1.08 - 0.22 * across * across;
	if (kind == 2) {
		vec2 thread = sin(at * 1500.0);
		return (swell + mottled * 0.2 + thread.x * thread.y * 0.2 * near) * (1.0 - 0.45 * seam);
	}
	float crease = texture(noise_map, at * 4.5).b - 0.5;
	return (swell + mottled * 0.3 + crease * 0.25 + grain * 0.2 * near) * (1.0 - 0.5 * seam);
}

void fragment() {
	int kind = int(round(COLOR.a * 5.0));
	vec3 tone = from_screen(COLOR.rgb);
	vec3 n = normalize(NORMAL);
	vec3 v = normalize(VIEW);
	float facing = clamp(dot(n, v), 0.0, 1.0);
	vec3 normal = normalize((INV_VIEW_MATRIX * vec4(n, 0.0)).xyz);
	vec3 eye = normalize((INV_VIEW_MATRIX * vec4(v, 0.0)).xyz);
	vec3 way = reflect(-eye, normal);
	float gloss = pow(1.0 - facing, 5.0);

	// Worked out for every kind, as slopes on screen cannot be inside an if.
	vec2 bowl = UV + shift(VERTEX, UV, n, v, 0.07);
	vec2 bulb = UV + shift(VERTEX, UV, n, v, 0.045);
	// For every metre behind the glass of a lamp.
	vec2 inward = shift(VERTEX, UV, n, v, 1.0);
	if (indoors > 0.0) {
		vec3 flat_on = abs(cross(dFdx(spot), dFdy(spot)));
		vec2 at = spot.xz;
		if (flat_on.x > max(flat_on.y, flat_on.z)) {
			at = spot.zy;
		} else if (flat_on.z > flat_on.y) {
			at = spot.xy;
		}
		tone *= kind == 5 ? cover(at, int(round(UV.x))) : 1.0;
	}

	ALBEDO = tone;
	ROUGHNESS = 0.7;
	METALLIC = 0.0;
	SPECULAR = 0.5;
	if (kind == 4) {
		// Dark glass, with the cabin only just to be seen.
		vec3 seen = surroundings(way, place, 0.0) * (0.08 + 0.9 * gloss);
		ALBEDO = mix(vec3(0.012, 0.015, 0.018), texture(cracks, UV).rgb, cracked);
		EMISSION = seen * (1.0 - 0.7 * cracked);
		ROUGHNESS = mix(0.05, 0.4, cracked);
	} else if (kind == 3) {
		// Polished: nearly all it shows is what it mirrors.
		vec3 world = surroundings(way, place, 0.08);
		ALBEDO = tone * 0.4;
		EMISSION = tone * world * mix(0.9, 1.15, gloss);
		METALLIC = 0.9;
		ROUGHNESS = 0.18;
	} else if (kind == 2) {
		// A chrome bowl with a bulb in it, behind ribbed glass.
		vec2 out_from = (bowl - 0.5) * 2.0;
		out_from.x += sin(UV.x * 44.0) * 0.045;
		float r = length(out_from);
		vec3 sides = normalize((INV_VIEW_MATRIX * vec4(n - vec3(out_from.x, -out_from.y, 0.0) * 0.9, 0.0)).xyz);
		vec3 chrome = surroundings(reflect(-eye, sides), place, 0.1);
		float wall = smoothstep(1.35, 0.9, r);
		float middle = length((bulb - 0.5) * vec2(2.0, 2.0));
		float hot = smoothstep(0.34, 0.12, middle);
		float ribs = 0.8 + 0.2 * cos(UV.x * 88.0);
		float lit = head_glow * (1.0 - broken);
		vec3 warm = vec3(1.0, 0.88, 0.62);
		ALBEDO = vec3(0.05);
		EMISSION = chrome * wall * ribs * mix(0.8, 0.12, broken);
		EMISSION = mix(EMISSION, vec3(0.5, 0.47, 0.4) * 0.6, hot * 0.5 * (1.0 - broken));
		EMISSION += warm * lit * (hot * 2.2 + 0.42 * wall * ribs * (1.2 - 0.55 * r));
		EMISSION += surroundings(way, place, 0.0) * (0.05 + 0.8 * gloss);
		ROUGHNESS = 0.06;
	} else if (kind == 1) {
		// Two boxes behind smooth red glass, each with a bulb in front of a
		// dished mirror. The line of sight is followed to what it meets there.
		const float DEEP = 0.105;
		const float WALL = 0.6;
		float outer = step(WALL, UV.x);
		vec2 low = vec2(outer * WALL, 0.0);
		vec2 high = vec2(mix(WALL, 1.0, outer), 1.0);
		vec2 to_side = (mix(low, high, step(0.0, inward)) - UV) / (inward + sign(inward + 1e-6) * 1e-4);
		float reach = min(min(to_side.x, to_side.y), DEEP);
		float back = step(DEEP - 1e-4, reach);
		vec2 at = (UV + inward * reach - low) / (high - low);
		// As round as the box allows.
		vec2 shape = vec2(mix(1.55, 1.05, outer), 1.0);
		vec2 out_from = (at - 0.5) * 2.0;
		float dish = length(out_from * shape);
		vec2 filament = ((UV + inward * 0.05 - low) / (high - low) - 0.5) * 2.0 * shape;
		float away = length(filament);
		float bulb_seen = smoothstep(0.42, 0.36, away) * step(0.05, reach);
		vec2 from_edge = min(UV - low, high - UV);
		float lit = tail_glow * (1.0 - broken) * mix(1.0, 0.35, outer);
		vec3 glass = mix(vec3(1.0, 0.03, 0.015), vec3(1.0, 0.33, 0.08), outer * 0.5);
		// The walls are chromed, and darker the further in.
		float rings = 0.7 + 0.3 * cos(dish * 26.0);
		vec3 bent = normalize((INV_VIEW_MATRIX * vec4(n - vec3(out_from.x, -out_from.y, 0.0) * 0.8, 0.0)).xyz);
		vec3 chrome = surroundings(reflect(-eye, bent), place, 0.15);
		float inside = mix(0.42 * (1.0 - 0.8 * reach / DEEP), rings * smoothstep(1.5, 0.5, dish), back);
		float shine = mix(0.3 * reach / DEEP, 0.12 + 0.75 * exp(-dish * dish * 2.2) * rings, back);
		vec3 seen = glass * (chrome * inside * 0.8 + vec3(0.03) + shine * lit * 1.5);
		vec3 bulb_tone = glass * (0.10 + 0.25 * smoothstep(0.2, 0.0, length(filament - vec2(-0.12, -0.14))));
		bulb_tone += mix(glass, vec3(1.0, 0.5, 0.3), 0.5 * smoothstep(0.3, 0.0, away)) * lit * 1.5;
		seen = mix(seen, bulb_tone, bulb_seen);
		// The rim of the glass is thicker, so darker.
		seen *= smoothstep(0.0, 0.035, min(from_edge.x, from_edge.y)) * 0.85 + 0.15;
		ALBEDO = vec3(0.02, 0.0, 0.0);
		EMISSION = seen + surroundings(way, place, 0.0) * (0.03 + 0.75 * gloss);
		ROUGHNESS = 0.05;
	} else if (kind == 0) {
		// Lit from within, enough to be read by day.
		ALBEDO = tone * 0.5;
		EMISSION = tone * 0.55;
	} else {
		EMISSION = (surroundings(way, place, 0.8) * 0.12 + sky_low * indoors) * tone;
	}
}
