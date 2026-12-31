shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
// Not on cars, which mark their own pixels.
stencil_mode read, compare_not_equal, 1;
// Motion blur for the big screen. Works out where each pixel was a frame ago.

uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform sampler2D depths : hint_depth_texture, filter_nearest, repeat_disable;
uniform mat4 view_now;
uniform mat4 view_before;
// Into the box round the car, which goes from -1 to 1 each way.
uniform mat4 to_car;
uniform float strength = 0.5;

const int SAMPLES = 9;

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

void fragment() {
	float depth = texture(depths, SCREEN_UV).x;
	vec4 view = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, depth, 1.0);
	vec4 place = INV_VIEW_MATRIX * vec4(view.xyz / view.w, 1.0);
	vec4 now = view_now * place;
	vec4 before = view_before * place;
	vec2 moved = (now.xy / now.w - before.xy / before.w) * vec2(0.5, -0.5) * strength;
	moved *= min(1.0, 0.045 / max(length(moved), 1e-5));

	vec3 sum = textureLod(screen, SCREEN_UV, 0.0).rgb;
	float total = 1.0;
	mat4 screen_to_car = to_car * INV_VIEW_MATRIX * INV_PROJECTION_MATRIX;
	float jitter = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715)))) - 0.5;
	for (int i = 0; i < SAMPLES; i++) {
		vec2 at = SCREEN_UV + moved * ((float(i) + 0.5 + jitter) / float(SAMPLES) - 0.5);
		// Nearer things, such as the car, must not smear into what is behind.
		float nearer = texture(depths, at).x;
		vec4 spot = screen_to_car * vec4(at * 2.0 - 1.0, nearer, 1.0);
		vec3 on_car = spot.xyz / spot.w;
		// The road just below it is not part of it.
		bool car = all(lessThan(abs(on_car), vec3(1.0))) && on_car.y > -0.88;
		float weight = car || nearer > depth * 1.6 && nearer > 0.01 ? 0.0 : 1.0;
		sum += textureLod(screen, at, 0.0).rgb * weight;
		total += weight;
	}
	ALBEDO = sum / total;
}
