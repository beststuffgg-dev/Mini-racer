shader_type spatial;
render_mode blend_mix, depth_draw_always, unshaded, shadows_disabled, fog_disabled;
// The best drive so far: a car of gold light, brightest at its outline.

uniform vec3 glow : source_color = vec3(1.0, 0.72, 0.3);

void fragment() {
	// It fades when it is close to the camera, where it would be in the way.
	float near = smoothstep(5.0, 13.0, -VERTEX.z);
	float edge = pow(1.0 - abs(dot(NORMAL, VIEW)), 1.6);
	ALBEDO = mix(glow, vec3(1.0, 0.95, 0.85), edge * 0.6);
	ALPHA = mix(0.2, 0.8, edge) * mix(0.12, 1.0, near);
}
