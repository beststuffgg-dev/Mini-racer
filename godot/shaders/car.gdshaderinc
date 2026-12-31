// What cars share: a cheap picture of the world for them to mirror.

uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform vec3 sky_high = vec3(0.2, 0.4, 0.8);
uniform vec3 sky_low = vec3(0.7, 0.8, 0.9);
uniform vec3 below = vec3(0.1, 0.1, 0.09);
// The woods or houses along the horizon.
uniform vec3 skyline = vec3(0.04, 0.06, 0.03);
// 1 in a city, where the houses have lit windows.
uniform float windows = 0.0;

vec3 from_screen(vec3 colour) {
	return mix(colour / 12.92, pow((colour + 0.055) / 1.055, vec3(2.4)), step(0.04045, colour));
}

// What lies in direction `way` from `place`. The rougher, the more blurred.
vec3 surroundings(vec3 way, vec3 place, float rough) {
	float soft = 0.03 + rough * 0.5;
	vec3 sky = mix(sky_low, sky_high, smoothstep(0.0, 0.7, way.y));
	// Slides past as the car moves.
	vec2 along = vec2(atan(way.x, -way.z) * 0.8 + dot(place.xz, vec2(0.021, 0.017)), way.y);
	vec4 shapes = textureLod(noise_map, along * vec2(0.9, 0.25), rough * 6.0);
	float top = mix(0.2, 0.5, windows) + (shapes.r - 0.5) * 0.35;
	vec3 band = skyline * (0.6 + 0.8 * shapes.g);
	if (windows > 0.5) {
		float lit = textureLod(noise_map, along * vec2(2.3, 1.6), rough * 7.0).b;
		float low = smoothstep(0.3, 0.05, way.y);
		vec3 tint = mix(vec3(1.0, 0.62, 0.3), vec3(0.5, 0.75, 1.0), smoothstep(0.45, 0.65, shapes.a));
		band += tint * smoothstep(0.52, 0.66, lit) * mix(0.5, 1.7, low);
	}
	vec3 seen = mix(sky, band, smoothstep(top + soft, top - soft, way.y));
	return mix(below, seen, smoothstep(-soft, soft, way.y));
}
