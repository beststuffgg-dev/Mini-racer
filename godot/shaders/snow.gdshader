shader_type spatial;
render_mode depth_draw_opaque;
// Winter version of the ground: packed snow on the road, ice where traffic
// has polished it, and soft drifts beside it.
//
// UV: distance from the centre line, half width of the road.
// COLOR: icy share (0.5 is none, 0 and 1 are all), unused, how wooded it is, light reaching the ground.

#include "res://shaders/road.gdshaderinc"

uniform sampler2D snow_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D snow_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;

// Light on the ground in a map of the whole stage: its corner and one over its
// size, where real shadows hand over to it, and what is left in the shade.
uniform sampler2D shade_map : filter_linear_mipmap, repeat_disable, hint_default_white;
uniform vec4 shade_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec2 shade_fade = vec2(40.0, 50.0);
uniform vec3 shade_tone = vec3(0.45);
// Colour of the woods from far away.
uniform vec3 canopy = vec3(0.2, 0.24, 0.29);

varying vec2 spot;
varying vec3 up;

void vertex() {
	spot = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz;
	up = NORMAL;
}

// Height of the wind-blown drifts, from two sizes of noise.
float drift(vec2 at) {
	return texture(noise_map, at * 0.045).r + texture(noise_map, at * vec2(0.17, 0.11)).g * 0.4;
}

void fragment() {
	float far = -VERTEX.z;
	float shade = (1.0 - texture(shade_map, (spot - shade_area.xy) * shade_area.zw).r) * smoothstep(shade_fade.x, shade_fade.y, far);
	float woods = COLOR.b * smoothstep(230.0, 430.0, far) * 0.85;
	vec4 broad = texture(noise_map, spot * 0.013);
	vec4 local = texture(noise_map, spot * 0.09);
	float distance_out = UV.x;
	float edge = UV.y;

	// Untouched snow.
	vec3 deep = texture(snow_colour, spot * 0.21).rgb;
	const float GAP = 0.35;
	float here = drift(spot);
	vec2 slope = vec2(here - drift(spot + vec2(GAP, 0.0)), here - drift(spot + vec2(0.0, GAP))) * 1.6;
	slope += (texture(snow_normal, spot * 0.21).xy - 0.5) * 0.7;
	slope += (texture(snow_normal, spot * 1.3).xy - 0.5) * 0.45;
	// Needles and twigs under the trees.
	float litter = smoothstep(0.62, 0.8, texture(noise_map, spot * 0.9).b) * COLOR.b;
	deep = mix(deep, vec3(0.2, 0.17, 0.14), litter * 0.4 * smoothstep(edge + 2.0, edge + 7.0, distance_out));

	// Packed snow, dirtier and flatter, with two polished wheel lines.
	float worn = smoothstep(0.8, 0.15, abs(distance_out - 1.05 - (local.g - 0.5) * 0.8));
	vec3 packed = texture(snow_colour, spot * 0.5).rgb * mix(vec3(0.62, 0.61, 0.59), vec3(0.42, 0.44, 0.47), worn);
	packed *= mix(0.86, 1.06, broad.b);
	vec2 crumbs = (texture(snow_normal, spot * 1.7).xy - 0.5) * mix(1.9, 0.6, worn);
	crumbs += (texture(snow_normal, spot * 0.5).xy - 0.5) * 0.8;
	// Ice shows through in the wheel lines first.
	float ice = clamp(abs(COLOR.r * 2.0 - 1.0) * 1.25 + worn * 0.35 + (local.r - 0.5) * 1.5 - 0.62, 0.0, 1.0);
	ice = smoothstep(0.1, 0.55, ice);
	packed = mix(packed, vec3(0.2, 0.27, 0.34) * mix(0.8, 1.3, broad.g), ice * 0.82);
	crumbs *= mix(1.0, 0.18, ice);

	// Clods the plough left, holes, and grit in streaks.
	vec4 fine = texture(noise_map, spot * 0.31);
	float clod = smoothstep(0.58, 0.7, fine.g) * smoothstep(edge - 1.9, edge - 0.3, distance_out + local.b);
	float hole = smoothstep(0.64, 0.74, fine.r) * (1.0 - ice);
	float grit = smoothstep(0.52, 0.72, fine.b) * smoothstep(0.45, 0.6, texture(noise_map, spot * 1.7).g);
	packed = mix(packed, vec3(0.2, 0.18, 0.16), grit * 0.5 * (1.0 - ice));
	packed = mix(packed, deep * 0.92, clod);
	packed *= 1.0 - 0.3 * hole;

	float reach = edge + (local.g - 0.5) * 1.1;
	float is_road = smoothstep(reach + 0.5, reach - 0.3, distance_out);

	ALBEDO = mix(mix(deep, packed, is_road), canopy, woods) * mix(vec3(1.0), shade_tone, shade);
	slope = mix(slope, crumbs, is_road);
	float relief = (clod * 0.08 - worn * 0.1 - hole * 0.045) * is_road;
	slope -= steepness(relief, spot) * smoothstep(60.0, 25.0, far);
	vec3 normal = normalize(up + vec3(slope.x, 0.0, slope.y));
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ROUGHNESS = mix(0.88, mix(0.78, 0.16, ice), is_road);
	SPECULAR = mix(0.3, 0.5, is_road * ice) * (1.0 - 0.7 * shade);
	AO = COLOR.a;
	AO_LIGHT_AFFECT = 0.35;
	// Light enters snow and comes back out bluer.
	float loose = 1.0 - is_road * mix(0.4, 1.0, ice);
	BACKLIGHT = vec3(0.1, 0.13, 0.2) * loose;
#if CURRENT_RENDERER == RENDERER_FORWARD_PLUS
	SSS_STRENGTH = 0.3 * loose;
#endif
}
