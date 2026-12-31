shader_type spatial;
// Road and hillside in one surface. The mesh carries the distance from the
// road's centre, so the road edge is worked out per pixel.
//
// UV: distance from the centre line, half width of the road.
// COLOR: tarmac (up to 1) or cobbles (down to 0) with half meaning neither,
// dirt or sand in the same way, how wooded it is, and how much lies under
// water (when wet) or fallen leaves (when leafy).

#include "res://shaders/road.gdshaderinc"

uniform sampler2D gravel_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D gravel_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D tarmac_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tarmac_normal : filter_linear_mipmap, repeat_enable;
// Slope in red and green, a random value per stone in blue, height in alpha.
uniform sampler2D cobbles : filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D meadow_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D meadow_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;

uniform sampler2D fallen : source_color, filter_linear_mipmap, repeat_enable;
uniform vec3 grass_tone = vec3(1.0);
// 0 is dry, 1 is just after rain, with drops still falling in the puddles.
uniform float wet = 0.0;
uniform float leafy = 0.0;

// Light on the ground in a map of the whole stage: its corner and one over its
// size, where real shadows hand over to it, and what is left in the shade.
uniform sampler2D shade_map : filter_linear_mipmap, repeat_disable, hint_default_white;
uniform vec4 shade_area = vec4(0.0, 0.0, 1.0, 1.0);
uniform vec2 shade_fade = vec2(40.0, 50.0);
uniform vec3 shade_tone = vec3(0.45);
// Colour of the woods from far away.
uniform vec3 canopy = vec3(0.05, 0.09, 0.03);

varying vec2 spot;
varying vec3 up;

void vertex() {
	spot = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz;
	up = NORMAL;
}

void fragment() {
	float far = -VERTEX.z;
	float shade = (1.0 - texture(shade_map, (spot - shade_area.xy) * shade_area.zw).r) * smoothstep(shade_fade.x, shade_fade.y, far);
	float woods = COLOR.b * smoothstep(230.0, 430.0, far) * 0.85;
	vec4 broad = texture(noise_map, spot * 0.011);
	vec4 local = texture(noise_map, spot * 0.09);
	vec4 fine = texture(noise_map, spot * 0.31);
	float distance_out = UV.x;
	float edge = UV.y;
	vec2 firm = clamp(vec2(COLOR.r, 1.0 - COLOR.r) * 2.0 - 1.0, 0.0, 1.0);
	vec2 soft = clamp(vec2(COLOR.g, 1.0 - COLOR.g) * 2.0 - 1.0, 0.0, 1.0);

	// Hillside: meadow turning to brown forest floor under the trees.
	vec4 meadow = texture(meadow_colour, spot * 0.36);
	vec3 grass = meadow.rgb * mix(0.85, 1.45, broad.r);
	grass *= grass_tone;
	grass = mix(grass, grass * vec3(1.45, 1.2, 0.75), smoothstep(0.45, 0.8, broad.g) * 0.6);
	float litter = COLOR.b * smoothstep(edge + 2.5, edge + 9.0, distance_out + local.r * 4.0);
	grass = mix(grass, vec3(0.115, 0.075, 0.04) * (0.5 + meadow.a * 1.1), litter * 0.8);
	vec2 bumps = (texture(meadow_normal, spot * 0.36).xy - 0.5) * 1.1;

	// Loose road.
	vec4 stones = texture(gravel_colour, spot * 0.62);
	vec3 loose = stones.rgb * mix(0.8, 1.2, broad.b);
	vec2 stone_bumps = (texture(gravel_normal, spot * 0.62).xy - 0.5) * 2.0;
	loose = mix(loose, loose * vec3(0.62, 0.5, 0.42), soft.x);
	stone_bumps *= mix(1.0, 0.6, soft.x);
	// Sand hides the stones, and the wind draws ripples in it.
	float ripple = sin((spot.x * 0.8 + spot.y * 0.6 + local.b * 1.6) * 11.0);
	float sandy = clamp(soft.y * 1.5 - 0.25 + (local.r - 0.5) * 0.6, 0.0, 1.0);
	loose = mix(loose, vec3(0.5, 0.38, 0.225) * (0.86 + stones.a * 0.2 + ripple * 0.035) * mix(0.88, 1.12, broad.b), sandy);
	stone_bumps = mix(stone_bumps, stone_bumps * 0.25 + vec2(0.8, 0.6) * ripple * 0.12 * smoothstep(40.0, 12.0, far), sandy);
	// Wheels sweep two lines clean and pile stones up between and beside them.
	float worn = smoothstep(0.75, 0.1, abs(distance_out - 1.05 - (local.g - 0.5) * 0.7));
	loose *= mix(1.12, mix(0.66, 0.76, sandy), worn);
	// Larger stones lie where no wheel pushes them down.
	vec4 lumps = texture(gravel_colour, spot * 0.19 + 0.37);
	float lump = smoothstep(0.62, 0.78, lumps.a) * (1.0 - worn) * (1.0 - sandy);
	loose = mix(loose, lumps.rgb * 1.15, lump);
	// Holes, more of them where the wheels go. Damp earth shows in them.
	float hole = smoothstep(0.6, 0.7, fine.r + 0.05 * worn) * (1.0 - 0.45 * sandy);
	loose = mix(loose, vec3(0.2, 0.155, 0.115) * (0.6 + stones.a * 0.7), hole * 0.75);
	loose *= mix(mix(0.8, 0.72, sandy), 1.14, smoothstep(0.35, 0.65, fine.b));
	// In metres, for the light to tell.
	float loose_relief = lump * 0.03 - worn * mix(0.1, 0.12, soft.x) - hole * 0.09;
	stone_bumps *= mix(1.0, 0.45, worn);

	vec4 seal = texture(tarmac_colour, spot * 0.5);
	vec3 hard = seal.rgb * mix(0.85, 1.3, broad.a) * mix(1.0, 0.82, worn * 0.7);
	// Dug up and filled again: darker, with a seam round it.
	float filled = smoothstep(0.6, 0.612, local.b + (fine.g - 0.5) * 0.02);
	float seam = filled * smoothstep(0.632, 0.618, local.b + (fine.g - 0.5) * 0.02);
	hard = mix(hard, seal.rgb * 0.72, filled * 0.8);
	// Cracks where the ground gave way, some of them sealed with tar.
	float broken = smoothstep(0.54, 0.64, local.a) * (1.0 - filled);
	float crack = cracks_in(fine.g, 0.013, far) * broken;
	float tarred = cracks_in(fine.a, 0.03, far) * smoothstep(0.52, 0.6, broad.g) * (1.0 - filled);
	// Potholes down to the stones underneath, and oil along the middle.
	float pothole = smoothstep(0.735, 0.765, fine.r + 0.05 * smoothstep(edge - 1.6, edge, distance_out));
	float oily = smoothstep(0.5, 0.75, fine.b) * smoothstep(0.9, 0.2, distance_out);
	hard *= 1.0 - 0.3 * oily;
	hard = mix(hard, vec3(0.016, 0.016, 0.018), max(max(crack * 0.85, tarred * 0.9), seam * 0.7));
	hard = mix(hard, loose * 0.62, pothole);
	float hard_relief = filled * 0.012 - crack * 0.012 + tarred * 0.004 - pothole * 0.05 - worn * 0.012;
	// Dust and stones collect at the edge of the tarmac.
	float dusty = smoothstep(edge - 1.3, edge, distance_out + local.b * 0.9);
	float sealed = clamp(firm.x * 1.6 - 0.3 + (local.r - 0.5) * 0.5, 0.0, 1.0);
	hard = mix(hard, loose, dusty * 0.7);
	vec2 hard_bumps = (texture(tarmac_normal, spot * 0.5).xy - 0.5) * 0.7;
	vec2 laid = spot * 0.6;
	vec2 laid_x = dFdx(laid);
	vec2 laid_y = dFdy(laid);
	if (firm.y > 0.0) {
		vec4 stone = textureGrad(cobbles, laid, laid_x, laid_y);
		vec3 rock = mix(vec3(0.2, 0.19, 0.19), vec3(0.43, 0.39, 0.34), stone.b) * mix(0.85, 1.2, broad.a);
		// Sand and moss lie in the joints.
		float joint = smoothstep(0.3, 0.08, stone.a);
		rock = mix(rock * (0.55 + 0.6 * stone.a), mix(vec3(0.17, 0.14, 0.1), vec3(0.13, 0.17, 0.07), broad.g), joint);
		hard = mix(rock, loose, dusty * 0.45);
		hard_bumps = (stone.xy - 0.5) * 1.5;
		sealed = clamp(firm.y * 1.6 - 0.3 + (stone.a - 0.5) * 0.5, 0.0, 1.0);
		// A few stones have sunk.
		hard_relief = -0.05 * smoothstep(0.55, 0.75, fine.r) - 0.03 * worn;
		tarred = 0.0;
	}

	vec3 road = mix(loose, hard, sealed);
	vec2 road_bumps = mix(stone_bumps, hard_bumps, sealed);

	// Grass creeps in between the stones at the edge.
	float reach = edge + (local.g - 0.5) * 1.5 + (stones.a - meadow.a) * 0.7;
	float is_road = smoothstep(reach + 0.28, reach - 0.28, distance_out);

	// Bare earth and thrown up stones between the road and the grass.
	float bared = smoothstep(reach + 1.5, reach + 0.3, distance_out + (fine.a - 0.5) * 1.8);
	vec3 earth = mix(vec3(0.19, 0.14, 0.09) * (0.5 + meadow.a), stones.rgb * 0.8, smoothstep(0.5, 0.66, stones.a));
	grass = mix(grass, earth, bared * 0.85);
	bumps = mix(bumps, stone_bumps, bared * 0.8);

	// Slopes of all the wear together, which no longer show from afar.
	float relief = mix(mix(0.05 * bared, loose_relief, is_road), hard_relief, sealed * is_road);
	vec2 dents = steepness(relief, spot) * smoothstep(60.0, 25.0, far);

	vec3 colour = mix(grass, road, is_road);
	vec2 slope = mix(bumps, road_bumps, is_road) - dents;
	float sunk = clamp(-relief * 9.0, 0.0, 0.6) * is_road;
	float roughness = mix(1.0, mix(0.95, 0.72, sealed), is_road);
	float specular = mix(0.12, 0.35, is_road);
	roughness = mix(roughness, 0.42, tarred * sealed * is_road);

	// Wet stones and tar are darker and shinier.
	float damp = wet * is_road * mix(0.75, 1.0, broad.g);
	colour *= mix(1.0, 0.58, damp);
	roughness = mix(roughness, mix(0.62, 0.34, sealed), damp);

	if (wet > 0.5) {
		// Water fills the low places first; stones stand out at its rim.
		float depth = COLOR.a * 1.15 + sunk * 0.35 + (local.r - 0.5) * 0.7 - (stones.a - 0.4) * 0.35 * (1.0 - sealed);
		float water = smoothstep(0.42, 0.56, depth) * is_road;
		float murk = smoothstep(0.45, 1.0, depth);
		vec2 rings = texture(noise_map, spot * 1.9 + vec2(TIME * 0.31, 0.0)).xy
			- texture(noise_map, spot * 2.3 - vec2(0.0, TIME * 0.27)).yx;
		rings *= 0.09 * smoothstep(30.0, 6.0, -VERTEX.z);
		colour = mix(colour, mix(colour * 0.55, vec3(0.06, 0.05, 0.038), murk), water);
		slope = mix(slope, rings, water);
		roughness = mix(roughness, 0.03, water);
		specular = mix(specular, 0.75, water);
	}

	if (leafy > 0.5) {
		vec4 leaf = texture(fallen, spot * 0.42);
		// Thicker under the trees than the drifts alone would be.
		float lying = max(COLOR.a, 0.85 * COLOR.b * (1.0 - is_road) * smoothstep(0.2, 0.6, local.b));
		float bare = 1.0 - lying;
		float shown = smoothstep(bare, bare + 0.08, leaf.a) * step(0.02, lying);
		// Single leaves are too small to tell apart further away.
		shown = mix(shown, lying * 0.75, smoothstep(18.0, 50.0, -VERTEX.z));
		colour = mix(colour, leaf.rgb * mix(0.8, 1.2, broad.b), shown);
		roughness = mix(roughness, 0.7, shown);
		slope = mix(slope, slope * 0.5 + (leaf.rg - 0.4) * 0.5, shown);
	}

	colour = mix(colour, canopy, woods);
	ALBEDO = colour * mix(vec3(1.0), shade_tone, shade);
	vec3 normal = normalize(up + vec3(slope.x, 0.0, slope.y));
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ROUGHNESS = roughness;
	SPECULAR = specular * (1.0 - 0.7 * shade);
	AO = mix(1.0, 0.72, COLOR.b * (1.0 - is_road)) * (1.0 - sunk * 0.6);
	AO_LIGHT_AFFECT = 0.4;
}
