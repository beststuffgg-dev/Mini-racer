shader_type spatial;
render_mode unshaded, shadows_disabled;
// Something bright enough to spill light into the lens.

uniform vec3 colour = vec3(1.0);

void fragment() {
	ALBEDO = colour;
}
