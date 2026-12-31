shader_type spatial;
render_mode cull_disabled, depth_draw_never;
// The windows of the player's car: tinted, mirroring the world the flatter
// they are looked at, and nearly clear from the driver's seat.
#include "res://shaders/car.gdshaderinc"

uniform float cracked = 0.0;
uniform sampler2D cracks : source_color, filter_linear_mipmap;

varying vec3 place;

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	float facing = clamp(abs(dot(normalize(NORMAL), normalize(VIEW))), 0.0, 1.0);
	float gloss = pow(1.0 - facing, 5.0);
	vec3 crack = texture(cracks, UV).rgb;
	float line = smoothstep(0.12, 0.5, crack.g) * cracked;
	ALBEDO = mix(vec3(0.012, 0.015, 0.018), crack, line);
	ROUGHNESS = mix(0.05, 0.5, line);
	if (FRONT_FACING) {
		vec3 normal = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
		vec3 eye = normalize((INV_VIEW_MATRIX * vec4(VIEW, 0.0)).xyz);
		vec3 seen = surroundings(reflect(-eye, normal), place, 0.0) * (0.08 + 0.9 * gloss);
		ALPHA = max(mix(0.42, 0.95, gloss), line);
		EMISSION = seen * (1.0 - line) / ALPHA;
	} else {
		SPECULAR = 0.0;
		ALPHA = max(0.04, line * 0.75);
	}
}
