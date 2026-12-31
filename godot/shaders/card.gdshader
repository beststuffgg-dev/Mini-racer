shader_type canvas_item;
// A picture to pick, with round corners, a rim when it is picked, and dark at
// the bottom for the words on it.

uniform sampler2D picture : source_color, filter_linear_mipmap, repeat_disable;
// Width of the picture compared to its height.
uniform float wide = 1.0;
uniform float chosen = 0.0;
uniform float locked = 0.0;

const float ROUND = 22.0;
const vec3 GOLD = vec3(1.0, 0.75, 0.3);

varying vec2 at;

void vertex() {
	at = VERTEX;
}

void fragment() {
	vec2 size = at / max(UV, vec2(1e-4));
	// Fills the card, and cuts off what does not fit.
	float card_wide = size.x / size.y;
	vec2 part = card_wide > wide ? vec2(1.0, wide / card_wide) : vec2(card_wide / wide, 1.0);
	vec3 colour = texture(picture, (UV - 0.5) * part + 0.5).rgb;
	colour = mix(colour, vec3(dot(colour, vec3(0.3, 0.55, 0.15))) * 0.4, locked);
	float below = size.y - at.y;
	colour = mix(colour, vec3(0.05, 0.04, 0.032), 0.88 * smoothstep(130.0, 35.0, below));
	vec2 past = abs(at - size * 0.5) - size * 0.5 + ROUND;
	float edge = length(max(past, 0.0)) + min(max(past.x, past.y), 0.0) - ROUND;
	float rim = smoothstep(-5.0, -4.0, edge);
	colour = mix(colour, GOLD, rim * chosen);
	colour += (1.0 - chosen) * smoothstep(-2.0, -1.0, edge) * 0.14;
	COLOR = vec4(colour, smoothstep(0.5, -0.5, edge));
}
