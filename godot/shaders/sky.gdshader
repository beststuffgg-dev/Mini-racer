shader_type sky;
// Sky: gradient, sun and drifting-looking but still clouds. Nothing
// moves, so the light it casts only has to be worked out once.

uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform vec3 zenith : source_color = vec3(0.16, 0.36, 0.72);
uniform vec3 horizon : source_color = vec3(0.68, 0.79, 0.88);
uniform vec3 ground : source_color = vec3(0.2, 0.23, 0.15);
// Glow around the sun, and along the whole horizon below it at dusk.
uniform vec3 sun_glow : source_color = vec3(1.0, 0.78, 0.5);
uniform float dusk = 0.0;
// How far clouds have closed the sky.
uniform float clouds = 0.0;
uniform vec3 cloud_light : source_color = vec3(1.0, 0.98, 0.95);
uniform vec3 cloud_dark : source_color = vec3(0.66, 0.71, 0.79);

void sky() {
	float height = EYEDIR.y;
	vec3 colour = mix(horizon, zenith, pow(clamp(height, 0.0, 1.0), 0.5));
	float towards_sun = max(dot(EYEDIR, LIGHT0_DIRECTION), 0.0);
	float low = pow(1.0 - clamp(height, 0.0, 1.0), 6.0);
	vec2 flat_eye = normalize(EYEDIR.xz + 1e-5);
	// Rounding can take the dot product just past -1, and pow() of a negative
	// number would black out the light of the whole sky.
	float sunward = max(dot(flat_eye, normalize(LIGHT0_DIRECTION.xz + 1e-5)) * 0.5 + 0.5, 0.0);
	colour += sun_glow * dusk * low * pow(sunward, 2.5);
	colour += sun_glow * (pow(towards_sun, 10.0) * 0.18 + pow(towards_sun, 220.0) * 0.6);

	if (height > 0.015) {
		vec2 at = EYEDIR.xz / (height + 0.12);
		float shape = texture(noise_map, at * 0.075).r * 0.7 + texture(noise_map, at * 0.23).g * 0.3;
		shape += (texture(noise_map, at * 0.7).b - 0.5) * 0.14;
		float cover = smoothstep(0.5, 0.7, shape + clouds) * smoothstep(0.015, 0.16, height);
		float thick = smoothstep(0.55, 0.85, shape);
		vec3 cloud = mix(cloud_light, cloud_dark, thick * 0.75);
		cloud += sun_glow * (0.3 + dusk) * pow(towards_sun, 6.0) * (1.0 - thick);
		colour = mix(colour, cloud, cover * 0.88);
	}
	colour = mix(colour, ground, smoothstep(0.0, -0.08, height));
	COLOR = colour;
	if (!AT_CUBEMAP_PASS) {
		COLOR += vec3(1.0, 0.92, 0.78) * smoothstep(0.99955, 0.9998, towards_sun) * 4.0;
	}
}
