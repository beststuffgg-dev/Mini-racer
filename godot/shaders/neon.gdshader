shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
// Neon tubes on a dark board. The picture has the tubes in red and their glow
// in green.

// By day the tubes are lit but pale.
uniform float strength = 1.0;
uniform sampler2D lettering : filter_linear_mipmap_anisotropic, repeat_disable;

void fragment() {
	vec4 sign = texture(lettering, UV);
	vec3 tint = COLOR.rgb * COLOR.rgb;
	vec3 tube = mix(tint, vec3(1.0), 0.25) * 4.5;
	ALBEDO = vec3(0.012) + (tint * sign.g * 0.9 + tube * sign.r) * strength;
}
