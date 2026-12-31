shader_type spatial;
// Fronts of buildings at night. The mesh only has flat walls; bricks, glass and
// what is behind it are drawn here.
//
// UV: windows along the wall, and floors above the ground floor.
// COLOR: style, the building's luck, and how blank the wall is (1 has no
// windows, 0.5 has a shop on the ground floor).

uniform sampler2D brick_colour : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D brick_normal : filter_linear_mipmap, repeat_enable;
uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
// Square root of the lamps' light on the ground of the whole city.
uniform sampler2D lamp_map : filter_linear, repeat_disable;
uniform vec4 lamp_area;
uniform float lamp_scale = 1.6;
// How much of the light indoors shows: by day hardly any.
uniform float indoors = 1.0;

varying vec3 place;
varying vec3 out_way;
varying flat vec4 kind;

void vertex() {
	place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	out_way = NORMAL;
	kind = COLOR;
}

float chance(vec2 at) {
	at = fract(at * vec2(0.1031, 0.1137) + kind.g * 7.13);
	at += dot(at, at.yx + 19.19);
	return fract((at.x + at.y) * at.x * 7.7);
}

// 1 inside a rectangle around the middle of the cell, with soft edges.
float box(vec2 from_middle, vec2 half_size, vec2 soft) {
	vec2 inside = smoothstep(half_size + soft, half_size - soft, abs(from_middle));
	return inside.x * inside.y;
}

void fragment() {
	vec3 along = normalize(vec3(out_way.z, 0.0, -out_way.x));
	vec2 metres = vec2(dot(place, along), place.y);
	vec4 broad = texture(noise_map, metres * vec2(0.045, 0.03) + kind.g);
	float style = kind.r * 4.0;

	// The wall itself.
	vec4 brick = texture(brick_colour, metres * vec2(0.5, 0.56));
	vec2 slope = (texture(brick_normal, metres * vec2(0.5, 0.56)).xy - 0.5) * 1.6;
	vec3 clay = mix(vec3(0.62, 0.25, 0.16), vec3(0.72, 0.5, 0.33), fract(kind.g * 5.3));
	vec3 wall = brick.rgb * clay;
	if (style > 1.5) {
		// Plaster, or panels of concrete.
		vec3 plaster = mix(vec3(0.52, 0.47, 0.38), vec3(0.36, 0.42, 0.45), fract(kind.g * 9.1));
		wall = plaster * (0.75 + 0.35 * broad.g);
		slope *= 0.08;
		if (style > 2.5) {
			wall = vec3(0.3, 0.31, 0.33) * (0.75 + 0.4 * broad.g);
		}
	}
	// Rain has washed dirt down the wall in streaks.
	float streaks = texture(noise_map, metres * vec2(0.4, 0.018)).b;
	wall *= mix(1.0, 0.55, smoothstep(0.45, 0.75, streaks));
	float roughness = 0.8;
	float specular = 0.35;
	vec3 glow = vec3(0.0);

	vec2 cell = floor(UV);
	vec2 spot = fract(UV) - 0.5;
	vec2 soft = max(fwidth(UV), vec2(0.004));
	if (kind.b < 0.9 && UV.y > 0.0) {
		vec2 half_size = style > 2.5 ? vec2(0.46, 0.34) : vec2(0.24, 0.3);
		float glass = box(spot, half_size, soft);
		vec2 pane = spot / half_size;
		float bars = smoothstep(0.05 + soft.x * 3.0, 0.05, abs(pane.x))
			+ smoothstep(0.06 + soft.y * 3.0, 0.06, abs(pane.y - 0.3));
		glass *= 1.0 - clamp(bars, 0.0, 1.0) * 0.85;
		float roll = chance(cell);
		// Offices are lit a floor at a time.
		float awake = style > 2.5 ? step(chance(vec2(3.0, cell.y)), 0.35) * step(roll, 0.8) : step(roll, 0.3);
		float hue = chance(cell + 17.0);
		vec3 lamp = mix(vec3(1.0, 0.56, 0.22), vec3(1.0, 0.82, 0.56), hue);
		lamp = mix(lamp, vec3(0.62, 0.82, 1.0), step(0.86, hue));
		// Brighter towards the ceiling; some have curtains half drawn.
		float room = mix(0.35, 1.0, smoothstep(-1.0, 0.9, pane.y));
		float curtain = step(0.55, chance(cell + 31.0)) * smoothstep(0.35, 0.5, abs(pane.x) + 0.25 * chance(cell + 5.0));
		room *= mix(1.0, 0.45, curtain);
		room *= 0.7 + 0.6 * texture(noise_map, UV * 0.37 + kind.g).r;
		wall = mix(wall, vec3(0.012, 0.014, 0.018), glass);
		glow += lamp * room * awake * glass * mix(0.5, 1.5, chance(cell + 8.0));
		roughness = mix(roughness, 0.08, glass);
		specular = mix(specular, 0.6, glass);
		slope *= 1.0 - glass;
	} else if (kind.b < 0.9) {
		// Ground floor, from 0 at the pavement to 1.
		float up = 1.0 + UV.y / 1.2727;
		float roll = chance(cell + 3.0);
		if (kind.b > 0.25) {
			// A shop: a band for the sign with glass below it.
			float open = step(roll, 0.78);
			float glass = box(vec2(spot.x, up - 0.42), vec2(0.45, 0.31), soft);
			float board = smoothstep(0.79, 0.8, up) * smoothstep(0.985, 0.975, up);
			vec3 paint = mix(vec3(0.05, 0.09, 0.08), vec3(0.16, 0.04, 0.04), step(0.5, fract(kind.g * 3.7)));
			wall = mix(vec3(0.1, 0.1, 0.105), paint, board);
			// Shelves with things of all heights standing on them.
			float shelf_up = up * 5.5;
			vec2 thing = vec2(floor(UV.x * 13.0), floor(shelf_up));
			float tall = 0.35 + 0.5 * chance(thing);
			float stands = smoothstep(tall + 0.05, tall - 0.05, fract(shelf_up));
			float shelf = mix(0.62, 0.12 + 0.5 * chance(thing + 9.0), stands);
			shelf = mix(shelf, 0.42, smoothstep(0.02, 0.06, soft.x));
			vec3 shop = mix(vec3(1.0, 0.75, 0.45), vec3(0.8, 0.95, 1.0), step(0.6, fract(kind.g * 6.1)));
			float inside = mix(shelf, 1.0, smoothstep(0.52, 0.7, up)) * smoothstep(0.08, 0.3, up);
			// Closed ones have a rusty shutter down.
			float slats = 0.6 + 0.4 * sin(up * 150.0);
			float rust = smoothstep(0.42, 0.68, texture(noise_map, metres * 0.35).r + 0.25 * (1.0 - up));
			vec3 shutter = mix(vec3(0.1, 0.105, 0.115), vec3(0.075, 0.03, 0.014), rust * 0.8) * mix(slats, 0.75, smoothstep(0.01, 0.05, soft.y));
			wall = mix(wall, mix(shutter, vec3(0.012), open), glass);
			glow += shop * inside * glass * open * 0.5;
			roughness = mix(0.6, mix(mix(0.45, 0.9, rust), 0.07, open), glass);
			METALLIC = glass * (1.0 - open) * (1.0 - rust) * 0.7;
			specular = 0.5;
			slope *= 0.0;
		} else {
			// A house: stone blocks, a door here and there and windows.
			float joint = smoothstep(0.47, 0.5, abs(fract(metres.y * 1.6) - 0.5));
			wall = vec3(0.27, 0.255, 0.23) * (0.7 + 0.5 * broad.r) * (1.0 - 0.6 * joint);
			slope *= 0.1;
			float door = step(0.72, roll);
			float hole = mix(box(vec2(spot.x, up - 0.5), vec2(0.24, 0.22), soft), box(vec2(spot.x, up - 0.3), vec2(0.2, 0.32), soft), door);
			vec3 paint = mix(vec3(0.02, 0.05, 0.04), vec3(0.1, 0.02, 0.015), step(0.5, chance(cell)));
			wall = mix(wall, mix(vec3(0.012), paint, door), hole);
			roughness = mix(roughness, mix(0.08, 0.4, door), hole);
			float home = (1.0 - door) * step(chance(cell + 40.0), 0.3);
			// A light above every door.
			home += door * smoothstep(0.52, 0.56, up);
			glow += vec3(1.0, 0.62, 0.3) * home * hole * 0.9;
		}
	}

	// Lamps light the lower floors, and fade out above their heads.
	vec2 at = (place.xz + out_way.xz * 2.5 - lamp_area.xy) * lamp_area.zw;
	vec3 light = texture(lamp_map, at).rgb;
	light *= light * lamp_scale;
	float bump = 1.0 + dot(slope, vec2(0.25, 0.9));
	light *= smoothstep(17.0, 4.0, place.y) * (0.75 + 0.25 * smoothstep(0.0, 3.0, place.y)) * bump;

	ALBEDO = wall;
	EMISSION = glow * 1.7 * indoors + wall * light * 1.5;
	ROUGHNESS = roughness;
	SPECULAR = specular;
	vec3 normal = normalize(out_way + along * slope.x + vec3(0.0, slope.y, 0.0));
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
}
