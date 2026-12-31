shader_type spatial;
render_mode blend_mix, depth_draw_never, shadows_disabled;
// Tyre tracks pressed into the ground.
//
// UV: across the track (0 to 1), metres along it. COLOR.a: how deep.

uniform vec3 pressed : source_color = vec3(0.6, 0.66, 0.74);
uniform float strength = 0.8;
uniform float roughness = 0.6;

varying vec3 up;
varying vec3 along;

void vertex() {
	up = NORMAL;
	along = TANGENT;
	// Towards the camera a little, because the ground mesh is coarser than
	// the real ground.
	vec4 view = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	view.xyz *= 0.985;
	POSITION = PROJECTION_MATRIX * view;
}

// Blocks of a rally tyre: height at a point of the tread.
float tread(vec2 at) {
	float row = floor(at.y * 9.0);
	float shift = mod(row, 2.0) * 0.5;
	vec2 block = abs(fract(vec2(at.x * 3.0 + shift, at.y * 9.0)) - 0.5);
	return smoothstep(0.46, 0.34, max(block.x, block.y));
}

void fragment() {
	float side = abs(UV.x - 0.5) * 2.0;
	// Two walls pushed up beside a flat bottom printed with the tread.
	float near = smoothstep(26.0, 7.0, -VERTEX.z);
	float walls = smoothstep(0.55, 0.8, side) * smoothstep(1.0, 0.85, side) * sign(UV.x - 0.5);

	const float GAP = 0.03;
	float here = tread(UV);
	vec2 print = vec2(here - tread(UV + vec2(GAP, 0.0)), here - tread(UV + vec2(0.0, GAP))) * near * step(side, 0.7);
	vec3 across = normalize(cross(along, up));
	vec3 normal = normalize(up - across * (walls * 0.5 + print.x * 0.35) + along * print.y * 0.35);
	NORMAL = normalize((VIEW_MATRIX * vec4(normal, 0.0)).xyz);
	ALBEDO = pressed * mix(1.0, mix(0.86, 1.08, here), near) * mix(1.0, 1.25, abs(walls));
	ROUGHNESS = roughness;
	SPECULAR = 0.3;
	ALPHA = COLOR.a * strength * smoothstep(1.0, 0.72, side);
}
