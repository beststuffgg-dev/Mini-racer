shader_type sky;
// Summer sky: gradient, sun and drifting-looking but still clouds. Nothing
// moves, so the light it casts only has to be worked out once.

uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform vec3 zenith : source_color = vec3(0.16, 0.36, 0.72);
uniform vec3 horizon : source_color = vec3(0.68, 0.79, 0.88);
uniform vec3 ground : source_color = vec3(0.2, 0.23, 0.15);

void sky() {
	float height = EYEDIR.y;
	vec3 colour = mix(horizon, zenith, pow(clamp(height, 0.0, 1.0), 0.5));
	float towards_sun = max(dot(EYEDIR, LIGHT0_DIRECTION), 0.0);
	colour += vec3(1.0, 0.78, 0.5) * (pow(towards_sun, 10.0) * 0.18 + pow(towards_sun, 220.0) * 0.6);

	if (height > 0.015) {
		vec2 at = EYEDIR.xz / (height + 0.12);
		float shape = texture(noise_map, at * 0.075).r * 0.7 + texture(noise_map, at * 0.23).g * 0.3;
		shape += (texture(noise_map, at * 0.7).b - 0.5) * 0.14;
		float cover = smoothstep(0.5, 0.7, shape) * smoothstep(0.015, 0.16, height);
		float thick = smoothstep(0.55, 0.85, shape);
		vec3 cloud = mix(vec3(1.0, 0.98, 0.95), vec3(0.66, 0.71, 0.79), thick * 0.75);
		cloud += vec3(0.3, 0.24, 0.15) * pow(towards_sun, 6.0) * (1.0 - thick);
		colour = mix(colour, cloud, cover * 0.88);
	}
	colour = mix(colour, ground, smoothstep(0.0, -0.08, height));
	COLOR = colour;
	if (!AT_CUBEMAP_PASS) {
		COLOR += vec3(1.0, 0.92, 0.78) * smoothstep(0.99955, 0.9998, towards_sun) * 4.0;
	}
}
