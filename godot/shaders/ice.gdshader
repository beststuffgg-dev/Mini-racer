shader_type spatial;
// Lake ice: dark and glassy, with cracks at two depths, blown snow on top,
// and a mirrored view of the scene from the reflection camera.

uniform sampler2D marks : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform sampler2D snow_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D mirror : filter_linear, repeat_disable, hint_default_black;
uniform mat4 mirror_view;
// 0 when there is no reflection camera; then the sky alone is reflected.
uniform float mirrored = 0.0;

varying vec3 place;

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - place);
	vec2 spot = place.xz;
	vec4 top = texture(marks, spot * 0.06);
	// Deeper cracks shift against the surface as the view moves.
	vec2 sunk = to_eye.xz / max(to_eye.y, 0.12) * 0.28;
	vec4 below = texture(marks, (spot - sunk) * 0.043 + 0.37);
	vec4 broad = texture(noise_map, spot * 0.017);
	float fine = texture(noise_map, spot * 0.31).g;

	vec3 ice = mix(vec3(0.018, 0.05, 0.075), vec3(0.05, 0.12, 0.16), broad.r);
	ice += vec3(0.1, 0.17, 0.2) * below.g * 0.35;
	ice = mix(ice, vec3(0.62, 0.72, 0.8), top.r * 0.55);

	// UV.x: 0 in the middle of the lake, 1 at the shore.
	float cover = broad.b + (fine - 0.5) * 0.35 + (top.b - 0.5) * 0.3 + smoothstep(0.82, 1.0, UV.x) * 0.55;
	float snow = smoothstep(0.6, 0.78, cover);

	vec2 slope = (texture(snow_normal, spot * 0.3).xy - 0.5) * mix(0.035, 1.0, snow);
	vec3 normal = normalize(vec3(slope.x, 1.0, slope.y));

	float facing = max(dot(to_eye, normal), 0.0);
	float shine = (0.05 + 0.95 * pow(1.0 - facing, 4.0)) * (1.0 - snow) * (1.0 - top.r * 0.6);

	ALBEDO = mix(ice, vec3(0.8, 0.85, 0.9), snow);
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ROUGHNESS = mix(0.07, 0.88, snow);
	SPECULAR = mix(0.5, 0.3, snow);
	if (mirrored > 0.5) {
		vec4 clip = mirror_view * vec4(place, 1.0);
		vec2 at = clip.xy / clip.w * vec2(0.5, -0.5) + 0.5 + slope * 0.25;
		vec2 inside = smoothstep(vec2(0.0), vec2(0.03), at) * smoothstep(vec2(1.0), vec2(0.97), at);
		float share = clip.w > 0.0 ? inside.x * inside.y : 0.0;
		vec3 seen = textureLod(mirror, clamp(at, 0.002, 0.998), 0.0).rgb;
		EMISSION = seen * shine * share;
		ALBEDO *= 1.0 - shine * share;
		SPECULAR *= 1.0 - share * (1.0 - snow);
	}
	BACKLIGHT = vec3(0.08, 0.1, 0.16) * snow;
}
