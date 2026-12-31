shader_type spatial;
// Marks its pixels, so that motion blur leaves out exactly the car.
stencil_mode write, 1;
// Car paint: tinted metal with a fine grain and flakes in it, under clear
// lacquer that mirrors the world. It gets scratched where the car is hit.
//
// COLOR.a: 1 is untouched, 0 is scraped down to the metal.
#include "res://shaders/car.gdshaderinc"

uniform sampler2D livery : source_color, filter_linear_mipmap_anisotropic;

varying vec3 on_car;
varying vec3 place;
varying vec3 faces;

void vertex() {
	on_car = VERTEX;
	faces = abs(NORMAL);
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec3 paint = texture(livery, UV).rgb * from_screen(COLOR.rgb);
	float facing = clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0);
	vec3 normal = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz);
	vec3 way = reflect(-normalize((INV_VIEW_MATRIX * vec4(VIEW, 0.0)).xyz), normal);

	// Paint is deeper in colour where it turns away.
	paint *= mix(0.62, 1.08, smoothstep(0.0, 0.8, facing));
	// Less light gets to the sills.
	float open = smoothstep(0.1, 0.75, on_car.y);
	float near = smoothstep(14.0, 5.0, -VERTEX.z);
	float flake = texture(noise_map, on_car.zy * 9.0 + on_car.x * 5.0).b;
	paint *= 1.0 + (flake - 0.5) * 0.5 * near;
	// Rolled sheet has a faint grain along each panel.
	float along = faces.z > 0.7 ? on_car.x : on_car.z;
	float across = faces.y > 0.7 ? on_car.x : on_car.y;
	float grain = texture(noise_map, vec2(along * 0.35, across * 7.0)).g - 0.5;

	float bare = 0.0;
	float scuffed = 0.0;
	float harm = 1.0 - COLOR.a;
	if (harm > 0.01) {
		// Long thin lines along the car, over chips.
		vec2 side = vec2(on_car.z + on_car.x * 0.6, on_car.y + on_car.x * 0.35);
		float lines = texture(noise_map, side * vec2(0.22, 5.5)).r;
		float chips = texture(noise_map, side * 1.7).g;
		float left = lines * 0.65 + chips * 0.35 + 0.35 - 0.5 * harm;
		bare = smoothstep(0.48, 0.42, left);
		scuffed = smoothstep(0.66, 0.5, left);
	}
	// Grey primer shows round the bare metal.
	vec3 colour = mix(paint, vec3(0.13, 0.13, 0.135), scuffed * 0.75);
	colour = mix(colour, vec3(0.3, 0.29, 0.275), bare);

	float lacquer = 1.0 - scuffed;
	float shine = 0.06 + 0.65 * pow(1.0 - facing, 5.0);
	vec3 glossy = surroundings(way, place, 0.0) * shine * lacquer;
	// The flakes give back a blurred, coloured picture of the world.
	vec3 deep = surroundings(way + vec3(0.0, grain * 0.25, 0.0), place, 0.38) * colour * mix(0.65, 0.6, bare);
	// Single flakes flash as they face the sky.
	deep *= 1.0 + smoothstep(0.62, 0.78, flake) * 0.9 * near;

	ALBEDO = colour * (1.0 - shine * 0.6 * lacquer);
	EMISSION = (glossy + deep) * mix(0.45, 1.0, open);
	AO = mix(0.5, 1.0, open);
	AO_LIGHT_AFFECT = 0.5;
	METALLIC = mix(mix(0.5, 0.2, scuffed), 0.7, bare);
	ROUGHNESS = mix(mix(0.3 + grain * 0.12, 0.65, scuffed), 0.38, bare);
	CLEARCOAT = lacquer;
	CLEARCOAT_ROUGHNESS = 0.05;
}
