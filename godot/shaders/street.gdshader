shader_type spatial;
// Tarmac and paving stones of a city, wet from the rain. What stands beside
// the road is mirrored in the water that lies on it.
//
// UV: distance from the middle of the street, and from there to the kerb.
// COLOR.a: how much lies under puddles or leaves.

#include "res://shaders/road.gdshaderinc"

uniform sampler2D tarmac_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tarmac_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D paving_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D paving_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform sampler2D fallen : source_color, filter_linear_mipmap, repeat_enable;
uniform float rain = 0.0;
uniform float snow = 0.0;
uniform float leafy = 0.0;

// Square root of the lamps' light on the ground of the whole city.
uniform sampler2D lamp_map : filter_linear, repeat_disable;
uniform vec4 lamp_area;
uniform float lamp_scale = 1.6;

uniform sampler2D mirror : filter_linear, repeat_disable, hint_default_black;
uniform mat4 mirror_view;
uniform float mirrored = 0.0;

varying vec3 place;

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 spot = place.xz;
	float far = -VERTEX.z;
	vec4 broad = texture(noise_map, spot * 0.013);
	vec4 local = texture(noise_map, spot * 0.085);
	float kerb = UV.x - UV.y;
	float soft = max(fwidth(kerb), 0.02);
	float paved = smoothstep(0.12 - soft, 0.12 + soft, kerb);

	vec4 seal = texture(tarmac_colour, spot * 0.5);
	vec4 slab = texture(paving_colour, spot * 0.3);
	// Patches where the road was dug up and filled again.
	float patched = smoothstep(0.62, 0.64, broad.b + (local.g - 0.5) * 0.05);
	vec3 colour = mix(seal.rgb * mix(1.15, 1.6, broad.a) * mix(1.0, 0.7, patched), slab.rgb * 1.5, paved);
	vec2 slope = mix((texture(tarmac_normal, spot * 0.5).xy - 0.5) * 0.5, (texture(paving_normal, spot * 0.3).xy - 0.5) * 0.8, paved);
	// Seams round the patches, cracks, and holes in the oldest stretches.
	vec4 fine = texture(noise_map, spot * 0.31);
	float old = (1.0 - paved) * (1.0 - patched);
	float seam = smoothstep(0.02, 0.006, abs(broad.b + (local.g - 0.5) * 0.05 - 0.63)) * (1.0 - paved);
	float crack = cracks_in(fine.g, 0.013, far) * smoothstep(0.48, 0.6, local.a) * old;
	float hole = smoothstep(0.7, 0.735, fine.r) * old;
	colour *= 1.0 - 0.75 * max(max(crack, seam * 0.7), hole * 0.6);
	slope -= steepness(patched * 0.012 * (1.0 - paved) - crack * 0.012 - hole * 0.05, spot) * smoothstep(60.0, 25.0, far);
	// The kerb: a lighter stone edge with a gutter beside it.
	float stone = smoothstep(-0.18 - soft, -0.18 + soft, kerb) * (1.0 - paved);
	colour = mix(colour, vec3(0.42, 0.41, 0.39), stone);
	float gutter = smoothstep(-0.9, -0.2, kerb) * (1.0 - paved) * (1.0 - stone);
	colour *= 1.0 - 0.4 * gutter;

	// A film of water everywhere, and puddles where it gathers.
	float height = mix(seal.a, slab.a, paved);
	float low = local.r * 0.6 + broad.g * 0.5 + 0.12 * gutter - 0.1 * paved + 0.35 * COLOR.a * (1.0 - leafy) + 0.3 * hole;
	float puddle = smoothstep(0.65, 0.76, low - 0.1 * height);
	float wet = mix(0.55, 0.9, smoothstep(0.35, 0.6, low));
	colour *= mix(1.0, 0.62, max(wet, puddle));
	float roughness = mix(0.42, 0.24, wet);
	vec2 rings = vec2(0.0);
	if (rain > 0.5) {
		rings = texture(noise_map, spot * 1.9 + vec2(TIME * 0.31, 0.0)).xy
			- texture(noise_map, spot * 2.3 - vec2(0.0, TIME * 0.27)).yx;
		rings *= 0.08 * smoothstep(30.0, 6.0, far);
	}
	slope = mix(slope, rings, puddle);
	roughness = mix(roughness, 0.03, puddle);

	float dry = 0.0;
	if (snow > 0.5) {
		// Ploughed off the road, and trodden down on the pavement.
		float lying = smoothstep(-0.7, 0.5, kerb + (local.g - 0.5) * 1.6);
		lying *= mix(1.0, smoothstep(0.35, 0.6, local.b + 0.3 * broad.r), smoothstep(0.6, 2.2, kerb));
		colour = mix(colour, vec3(0.62, 0.66, 0.72) * (0.8 + 0.3 * local.a), lying);
		slope = mix(slope, (local.xy - 0.5) * 0.25, lying);
		dry = lying;
	}
	if (leafy > 0.5) {
		vec4 leaf = texture(fallen, spot * 0.42);
		float bare = 1.0 - COLOR.a;
		float shown = smoothstep(bare, bare + 0.08, leaf.a) * step(0.02, COLOR.a);
		shown = mix(shown, COLOR.a * 0.75, smoothstep(18.0, 50.0, far));
		colour = mix(colour, leaf.rgb * 0.8, shown);
		dry = shown * 0.85;
	}
	roughness = mix(roughness, 0.75, dry);

	vec3 light = texture(lamp_map, (spot - lamp_area.xy) * lamp_area.zw).rgb;
	light *= light * lamp_scale;

	vec3 normal = normalize(vec3(slope.x, 1.0, slope.y));
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - place);
	float facing = clamp(to_eye.y, 0.0, 1.0);
	float shine = 0.035 + 0.965 * pow(1.0 - facing, 5.0);
	// The rougher, the more of the light goes elsewhere.
	shine *= mix(mix(0.75, 0.45, clamp(roughness * 2.5, 0.0, 1.0)), 1.0, puddle) * (1.0 - dry);

	ALBEDO = colour;
	EMISSION = colour * light * 2.4 * (1.0 - shine);
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ROUGHNESS = roughness;
	SPECULAR = 0.5 * (1.0 - dry);
	if (mirrored > 0.5) {
		vec4 clip = mirror_view * vec4(place, 1.0);
		vec2 at = clip.xy / clip.w * vec2(0.5, -0.5) + 0.5;
		at += slope * mix(0.05, 0.25, puddle);
		// Rough water draws every light out into a streak towards the eye.
		float long = mix(0.11, 0.0, smoothstep(0.24, 0.05, roughness)) * (0.7 + 0.6 * local.a);
		float grain = fract(52.9829 * fract(dot(FRAGCOORD.xy, vec2(0.06711, 0.00584)))) - 0.5;
		vec3 seen = vec3(0.0);
		for (int i = 0; i < 5; i++) {
			float step_out = (float(i) - 2.0 + grain * 0.7) * 0.4;
			vec2 there = at + vec2(slope.x * 0.03 * float(i - 2), long * step_out);
			seen += textureLod(mirror, clamp(there, 0.002, 0.998), 0.0).rgb;
		}
		EMISSION += seen * 0.2 * shine;
		SPECULAR *= 0.5;
	} else {
		// Without a mirror at least the lamps shine in the wet.
		EMISSION += light * shine * 0.5;
	}
}
