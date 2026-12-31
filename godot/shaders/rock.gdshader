shader_type spatial;
// Boulders and stones, with moss or snow on top.
//
// COLOR.r: brightness of a facet.

uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;

// Rocks grow out of the ground as they come this close.
uniform float reach = 100.0;
uniform vec3 stone = vec3(0.21, 0.2, 0.185);
uniform vec3 growth = vec3(0.07, 0.1, 0.025);
// How much of the top is overgrown.
uniform float grown = 0.5;
uniform float wet = 0.0;

varying vec3 place;
varying vec3 facet;
varying float shade;

void vertex() {
	vec3 root = MODEL_MATRIX[3].xyz;
	VERTEX *= smoothstep(reach, reach * 0.75, distance(root, MAIN_CAM_INV_VIEW_MATRIX[3].xyz));
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	facet = normalize(mat3(MODEL_MATRIX) * NORMAL);
	shade = COLOR.r * (0.82 + 0.36 * fract(sin(dot(floor(root.xz * 7.0), vec2(12.9898, 78.233))) * 43758.5453));
}

void fragment() {
	// Seen from the side it faces most.
	vec3 side = abs(facet);
	vec2 at = place.xz;
	if (side.x > max(side.y, side.z)) {
		at = place.zy;
	} else if (side.z > side.y) {
		at = place.xy;
	}
	vec4 rough = texture(noise_map, at * 0.55);
	vec4 fine = texture(noise_map, at * 2.1);
	// Layers and splits in the stone.
	float split = smoothstep(0.035, 0.008, abs(rough.g - 0.5));
	vec3 colour = stone * shade * mix(0.62, 1.4, rough.r) * mix(0.75, 1.25, fine.g);
	colour = mix(colour, stone * vec3(1.35, 1.15, 0.85), smoothstep(0.55, 0.7, rough.b) * 0.45);
	// Lichen in pale spots.
	colour = mix(colour, stone * vec3(1.9, 2.0, 1.6), smoothstep(0.62, 0.68, fine.b) * 0.5);
	colour *= 1.0 - 0.6 * split;
	float top = smoothstep(0.35, 0.8, facet.y + (rough.a - 0.5) * 1.1) * grown;
	colour = mix(colour, growth * mix(0.6, 1.5, fine.r), top);
	ALBEDO = colour * mix(1.0, 0.65, wet * (1.0 - top));
	vec3 bumpy = facet + (vec3(fine.r, fine.b, fine.a) - 0.5) * 0.7;
	NORMAL = normalize((VIEW_MATRIX * vec4(bumpy, 0.0)).xyz);
	ROUGHNESS = mix(0.9, 0.45, wet * (1.0 - top));
	SPECULAR = 0.3;
}
