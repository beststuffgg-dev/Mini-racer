shader_type spatial;
// Road and hillside in one surface. The mesh carries the distance from the
// road's centre, so the road edge is worked out per pixel.
//
// UV: distance from the centre line, half width of the road.
// COLOR: tarmac share, dirt share, how wooded it is.

uniform sampler2D gravel_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D gravel_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D tarmac_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tarmac_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D meadow_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D meadow_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;

varying vec2 spot;
varying vec3 up;

void vertex() {
	spot = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz;
	up = NORMAL;
}

void fragment() {
	vec4 broad = texture(noise_map, spot * 0.011);
	vec4 local = texture(noise_map, spot * 0.09);
	float distance_out = UV.x;
	float edge = UV.y;

	// Hillside: meadow turning to brown forest floor under the trees.
	vec4 meadow = texture(meadow_colour, spot * 0.36);
	vec3 grass = meadow.rgb * mix(0.85, 1.45, broad.r);
	grass = mix(grass, grass * vec3(1.45, 1.2, 0.75), smoothstep(0.45, 0.8, broad.g) * 0.6);
	float litter = COLOR.b * smoothstep(edge + 2.5, edge + 9.0, distance_out + local.r * 4.0);
	grass = mix(grass, vec3(0.115, 0.075, 0.04) * (0.5 + meadow.a * 1.1), litter * 0.8);
	vec2 bumps = (texture(meadow_normal, spot * 0.36).xy - 0.5) * 1.1;

	// Loose road.
	vec4 stones = texture(gravel_colour, spot * 0.62);
	vec3 loose = stones.rgb * mix(0.8, 1.2, broad.b);
	vec2 stone_bumps = (texture(gravel_normal, spot * 0.62).xy - 0.5) * 2.0;
	loose = mix(loose, loose * vec3(0.62, 0.5, 0.42), COLOR.g);
	stone_bumps *= mix(1.0, 0.6, COLOR.g);
	// Wheels sweep two lines clean and pile stones up between and beside them.
	float worn = smoothstep(0.75, 0.1, abs(distance_out - 1.05 - (local.g - 0.5) * 0.7));
	loose *= mix(1.1, 0.74, worn);
	stone_bumps *= mix(1.0, 0.45, worn);

	vec4 seal = texture(tarmac_colour, spot * 0.5);
	vec3 hard = seal.rgb * mix(0.85, 1.3, broad.a) * mix(1.0, 0.82, worn * 0.7);
	// Dust and stones collect at the edge of the tarmac.
	float dusty = smoothstep(edge - 1.3, edge, distance_out + local.b * 0.9);
	float sealed = clamp(COLOR.r * 1.6 - 0.3 + (local.r - 0.5) * 0.5, 0.0, 1.0);
	hard = mix(hard, loose, dusty * 0.7);

	vec3 road = mix(loose, hard, sealed);
	vec2 road_bumps = mix(stone_bumps, (texture(tarmac_normal, spot * 0.5).xy - 0.5) * 0.7, sealed);

	// Grass creeps in between the stones at the edge.
	float reach = edge + (local.g - 0.5) * 1.5 + (stones.a - meadow.a) * 0.7;
	float is_road = smoothstep(reach + 0.28, reach - 0.28, distance_out);

	ALBEDO = mix(grass, road, is_road);
	vec2 slope = mix(bumps, road_bumps, is_road);
	vec3 normal = normalize(up + vec3(slope.x, 0.0, slope.y));
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ROUGHNESS = mix(1.0, mix(0.95, 0.72, sealed), is_road);
	SPECULAR = mix(0.12, 0.35, is_road);
	AO = mix(1.0, 0.72, COLOR.b * (1.0 - is_road));
	AO_LIGHT_AFFECT = 0.4;
}
