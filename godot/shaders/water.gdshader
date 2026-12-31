shader_type spatial;
render_mode depth_draw_opaque;
// Lake water: moving ripples, a bent view of the lake bed that fades with
// depth, and a mirrored view of the scene from the reflection camera.

uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform sampler2D mirror : filter_linear, repeat_disable, hint_default_black;
uniform sampler2D screen : hint_screen_texture, filter_linear_mipmap, repeat_disable;
uniform sampler2D depths : hint_depth_texture, filter_nearest, repeat_disable;
uniform mat4 mirror_view;
uniform float mirrored = 0.0;
// 0 shows plain dark water instead of looking through it.
uniform float clear = 1.0;

varying vec3 place;

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

float ripple(vec2 at) {
	return texture(noise_map, at * 0.07 + TIME * vec2(0.011, 0.006)).r
		+ texture(noise_map, at * 0.19 - TIME * vec2(0.014, -0.017)).g * 0.45;
}

float behind(vec2 uv, mat4 unproject) {
	vec4 view = unproject * vec4(uv * 2.0 - 1.0, texture(depths, uv).x, 1.0);
	return -view.z / view.w;
}

void fragment() {
	vec3 to_eye = normalize(CAMERA_POSITION_WORLD - place);
	vec2 spot = place.xz;
	const float GAP = 0.25;
	float here = ripple(spot);
	vec2 slope = vec2(here - ripple(spot + vec2(GAP, 0.0)), here - ripple(spot + vec2(0.0, GAP))) * 0.55;
	// Ripples would only shimmer far away.
	slope *= smoothstep(140.0, 15.0, -VERTEX.z) * 0.8 + 0.2;
	vec3 normal = normalize(vec3(slope.x, 1.0, slope.y));

	vec3 body = vec3(0.02, 0.055, 0.05);
	vec3 below = body;
	if (clear > 0.5) {
		vec2 bent = SCREEN_UV + slope * 0.09;
		float depth = behind(bent, INV_PROJECTION_MATRIX) + VERTEX.z;
		// Do not bend things that stand in front of the water into it.
		if (depth < 0.0) {
			bent = SCREEN_UV;
			depth = behind(bent, INV_PROJECTION_MATRIX) + VERTEX.z;
		}
		vec3 kept = exp(-max(depth, 0.0) * vec3(0.75, 0.38, 0.42));
		below = mix(body, textureLod(screen, bent, 0.0).rgb, kept);
	}

	float facing = max(dot(to_eye, normal), 0.0);
	float shine = 0.03 + 0.97 * pow(1.0 - facing, 5.0);
	ALBEDO = vec3(0.0);
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ROUGHNESS = 0.06;
	SPECULAR = 0.5;
	EMISSION = below * (1.0 - shine);
	if (mirrored > 0.5) {
		vec4 clip = mirror_view * vec4(place, 1.0);
		vec2 at = clip.xy / clip.w * vec2(0.5, -0.5) + 0.5 + slope * 0.3;
		vec3 seen = textureLod(mirror, clamp(at, 0.002, 0.998), 0.0).rgb;
		EMISSION += seen * shine;
		SPECULAR = 0.15;
	}
}
