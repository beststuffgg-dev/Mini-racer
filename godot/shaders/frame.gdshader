shader_type spatial;
// Stone round the windows and paint on the road, lit by the lamps like what
// they are on.

uniform sampler2D noise_map : filter_linear_mipmap, repeat_enable;
uniform sampler2D lamp_map : filter_linear, repeat_disable;
uniform vec4 lamp_area;
uniform float lamp_scale = 1.6;
// How far in front of the stone the light on the ground counts.
uniform float ahead = 2.5;

varying vec3 light;

void vertex() {
	vec3 place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 out_way = MODEL_MATRIX[2].xyz;
	light = textureLod(lamp_map, (place.xz + out_way.xz * ahead - lamp_area.xy) * lamp_area.zw, 0.0).rgb;
	light *= light * lamp_scale * smoothstep(17.0, 4.0, place.y);
	// What faces up is in the dark above the lamps, and what faces down lit.
	light *= place.y > 7.0 ? 0.8 - 0.5 * NORMAL.y : 0.8 + 0.5 * NORMAL.y;
}

void fragment() {
	vec3 stone = COLOR.rgb * COLOR.rgb;
	ALBEDO = stone;
	EMISSION = stone * light * 1.5;
	ROUGHNESS = 0.8;
}
