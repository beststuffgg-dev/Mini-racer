shader_type spatial;
// Everything on a rival's car that is not painted, in one go.
//
// UV: roughness and metal. COLOR.a: 1 for plain parts, 0.5 for headlamps and 0
// for tail lamps.

uniform float head_glow = 0.2;
uniform float tail_glow = 0.35;

void fragment() {
	// Vertex colours are given as they look on screen.
	ALBEDO = mix(COLOR.rgb / 12.92, pow((COLOR.rgb + 0.055) / 1.055, vec3(2.4)), step(0.04045, COLOR.rgb));
	ROUGHNESS = UV.x;
	METALLIC = UV.y;
	float tail = step(COLOR.a, 0.25);
	float head = step(COLOR.a, 0.75) - tail;
	EMISSION = vec3(1.0, 0.89, 0.6) * head * head_glow + vec3(1.0, 0.005, 0.001) * tail * tail_glow;
}
