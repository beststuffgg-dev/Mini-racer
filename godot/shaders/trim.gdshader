shader_type spatial;
// Everything on a car that is not painted, in one go.
//
// COLOR.a tells what it is: 1 plastic, 0.8 glass, 0.6 metal, 0.4 a headlamp
// and 0.2 a tail lamp. Lamps have their UV run from 0 to 1 across the glass.
#include "res://shaders/car.gdshaderinc"

uniform float head_glow = 0.2;
uniform float tail_glow = 0.35;
// Broken lamps are dark, and cracked windows white with cracks.
uniform float broken = 0.0;
uniform float cracked = 0.0;
uniform sampler2D cracks : source_color, filter_linear_mipmap;

varying vec3 place;

void vertex() {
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
	vec2 prisms = UV + shift(VERTEX, UV, n, v, 0.018);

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
		vec3 world = surroundings(way, place, 0.12);
		ALBEDO = tone * 0.35;
		EMISSION = tone * world * mix(0.75, 1.0, gloss);
		METALLIC = 0.9;
		ROUGHNESS = 0.22;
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
		// Red plastic, moulded into rows of small prisms, over two bulbs.
		vec2 grid = fract(prisms * vec2(9.0, 5.0)) - 0.5;
		float edge = max(abs(grid.x), abs(grid.y));
		float prism = 0.55 + 0.9 * (0.5 - edge) + 0.35 * grid.y;
		float glow = exp(-dot((bulb - 0.5) * vec2(1.5, 2.2), (bulb - 0.5) * vec2(1.5, 2.2)) * 3.5);
		ALBEDO = vec3(0.3, 0.006, 0.004) * prism;
		EMISSION = vec3(1.0, 0.012, 0.004) * tail_glow * prism * (0.3 + 1.1 * glow);
		EMISSION += surroundings(way, place, 0.0) * (0.035 + 0.75 * gloss);
		ROUGHNESS = 0.1;
	} else {
		EMISSION = surroundings(way, place, 0.8) * tone * 0.12;
	}
}
