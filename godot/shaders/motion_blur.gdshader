shader_type spatial;
render_mode unshaded, depth_test_disabled, depth_draw_never, cull_disabled, shadows_disabled, fog_disabled;
// Motion blur for the big screen. Works out where each pixel was a frame ago;
// pixels on the car follow the car instead of the ground.

uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform sampler2D depths : hint_depth_texture, filter_nearest, repeat_disable;
uniform mat4 view_now;
uniform mat4 view_before;
uniform mat4 to_car;
// Takes a point on the car from where it is to where it was.
uniform mat4 car_before;
uniform vec3 car_size = vec3(1.15, 1.0, 2.35);
uniform float strength = 0.5;

const int SAMPLES = 9;

void vertex() {
	POSITION = vec4(VERTEX.xy, 1.0, 1.0);
}

void fragment() {
	float depth = texture(depths, SCREEN_UV).x;
	vec4 view = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, depth, 1.0);
	vec4 place = INV_VIEW_MATRIX * vec4(view.xyz / view.w, 1.0);
	vec3 on_car = abs((to_car * place).xyz);
	bool is_car = all(lessThan(on_car, car_size));
	vec4 now = view_now * place;
	vec4 before = view_before * (is_car ? car_before * place : place);
	vec2 moved = (now.xy / now.w - before.xy / before.w) * vec2(0.5, -0.5) * strength;
	moved *= min(1.0, 0.045 / max(length(moved), 1e-5));

	vec3 sum = textureLod(screen, SCREEN_UV, 0.0).rgb;
	float total = 1.0;
	float jitter = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715)))) - 0.5;
	for (int i = 0; i < SAMPLES; i++) {
		vec2 at = SCREEN_UV + moved * ((float(i) + 0.5 + jitter) / float(SAMPLES) - 0.5);
		// Nearer things, such as the car, must not smear into what is behind.
		float nearer = texture(depths, at).x;
		float weight = !is_car && nearer > depth * 1.6 && nearer > 0.01 ? 0.0 : 1.0;
		sum += textureLod(screen, at, 0.0).rgb * weight;
		total += weight;
	}
	ALBEDO = sum / total;
}
