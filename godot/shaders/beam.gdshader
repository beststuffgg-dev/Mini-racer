shader_type spatial;
render_mode blend_add, unshaded, cull_disabled, depth_draw_never, shadows_disabled, fog_disabled;
// A headlight beam hanging in cold air, for devices without volumetric fog.
//
// UV.y: 0 at the lamp, 1 at the far end.

uniform vec3 colour : source_color = vec3(1.0, 0.92, 0.75);
uniform float strength = 0.16;

void fragment() {
	// Strongest where the view passes through the middle of the cone.
	float middle = pow(abs(dot(normalize(NORMAL), normalize(VIEW))), 2.2);
	float fade = pow(1.0 - UV.y, 2.2) * smoothstep(0.0, 0.04, UV.y);
	ALBEDO = colour * strength * middle * fade * smoothstep(0.4, 3.0, -VERTEX.z);
}
