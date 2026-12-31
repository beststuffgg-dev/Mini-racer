shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
// Light motion blur for phones: only the edges of the screen, streaming away
// from the middle.

uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform float strength = 0.05;

const int SAMPLES = 5;

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

void fragment() {
	vec2 out_from = SCREEN_UV - vec2(0.5, 0.46);
	vec2 moved = out_from * strength * smoothstep(0.24, 0.62, length(out_from));
	vec3 sum = vec3(0.0);
	for (int i = 0; i < SAMPLES; i++) {
		sum += textureLod(screen, SCREEN_UV - moved * float(i) / float(SAMPLES - 1), 0.0).rgb;
	}
	ALBEDO = sum / float(SAMPLES);
}
