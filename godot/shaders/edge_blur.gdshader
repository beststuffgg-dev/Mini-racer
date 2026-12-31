shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
// Not on cars, which mark their own pixels.
stencil_mode read, compare_not_equal, 1;
// Light motion blur for phones: only the edges of the screen, streaming away
// from the middle.

uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform float strength = 0.05;
// Where the car is on the screen, and how far it reaches. The smear fades out
// towards it, so that its colours do not run into the road.
uniform vec2 car_at = vec2(0.5, 0.65);
uniform float car_reach = 0.0;

const int SAMPLES = 5;

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

void fragment() {
	vec2 out_from = SCREEN_UV - vec2(0.5, 0.46);
	vec2 moved = out_from * strength * smoothstep(0.24, 0.62, length(out_from));
	vec2 from_car = (SCREEN_UV - car_at) * vec2(VIEWPORT_SIZE.x / VIEWPORT_SIZE.y, 1.0);
	moved *= smoothstep(car_reach, car_reach * 1.8 + 0.001, length(from_car));
	vec3 sum = vec3(0.0);
	for (int i = 0; i < SAMPLES; i++) {
		sum += textureLod(screen, SCREEN_UV - moved * float(i) / float(SAMPLES - 1), 0.0).rgb;
	}
	ALBEDO = sum / float(SAMPLES);
}
