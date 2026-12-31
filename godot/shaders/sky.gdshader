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
// Above 0 the light in the sky is the moon.
uniform float stars = 0.0;

// Specks spread evenly over the sky: one at most in each cell of a grid on
// each side of a cube.
float star_field(vec3 way) {
	vec3 size = abs(way);
	float most = max(size.x, max(size.y, size.z));
	vec2 side = most == size.y ? way.xz / size.y : (most == size.x ? way.yz / size.x + 7.0 : way.xy / size.z + 19.0);
	vec2 cell = floor(side * 42.0);
	vec2 luck = fract(sin(vec2(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)))) * 43758.5);
	vec2 off = fract(side * 42.0) - 0.2 - luck * 0.6;
	float bright = fract(luck.x * 57.0 + luck.y * 31.0);
	return smoothstep(0.075, 0.0, length(off)) * step(0.45, bright) * (0.15 + 0.85 * pow(bright, 9.0));
}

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

	if (stars > 0.0 && !AT_CUBEMAP_PASS) {
		colour += vec3(0.85, 0.92, 1.0) * star_field(EYEDIR) * stars * smoothstep(0.02, 0.25, height);
	}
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
		if (stars > 0.0) {
			// Its seas are darker.
			float face = 0.7 + 0.5 * texture(noise_map, EYEDIR.xy * 5.0).r;
			COLOR += vec3(0.92, 0.95, 1.0) * smoothstep(0.99925, 0.99935, towards_sun) * face * 1.6;
		} else {
			COLOR += vec3(1.0, 0.92, 0.78) * smoothstep(0.99955, 0.9998, towards_sun) * 4.0;
		}
	}
}
