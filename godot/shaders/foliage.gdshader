shader_type spatial;
render_mode cull_disabled;
// Leaf and grass cards. Normals come from the crown's shape, so a tree is lit
// as one soft form.
//
// COLOR: brightness; alpha is how far the wind moves the point.

uniform sampler2D leaves : source_color, filter_linear_mipmap, repeat_disable;
uniform vec3 glow : source_color = vec3(0.3, 0.4, 0.08);
uniform float wind = 0.25;
uniform float variety = 0.25;
// Snow lying on whatever faces up.
uniform float snow = 0.0;
// Tint, and how much of the picture's own colour is lost first.
uniform vec3 tone = vec3(1.0);
uniform float faded = 0.0;
// Number of pictures side by side; the one to show is INSTANCE_CUSTOM.x.
uniform float pictures = 1.0;

// Leaves closer to the camera than this fade out, so trees never hide the car.
uniform float clear_view = 8.0;
// Tufts grow out of the ground as they come this close; 0 leaves them be.
uniform float reach = 0.0;
// The simpler ones, seen from further away, shrink to nothing up to here.
uniform float starts = 0.0;

varying vec3 tint;
varying float to_camera;

float random(vec2 p) {
	return fract(sin(dot(floor(p * 10.0), vec2(12.9898, 78.233))) * 43758.5453);
}

void vertex() {
	vec3 root = MODEL_MATRIX[3].xyz;
	vec3 place = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float gust = sin(TIME * 1.1 + root.x * 0.07 + root.z * 0.05) * 0.6 + 0.4;
	float flutter = sin(TIME * 3.7 + place.x * 1.3 + place.y * 0.9 + place.z * 1.7);
	vec3 push = vec3(gust + flutter * 0.35, flutter * 0.15, gust * 0.5 - flutter * 0.25);
	// Trees are only turned and stretched, so undoing that takes no full inverse.
	mat3 turned = mat3(MODEL_MATRIX);
	vec3 stretch = vec3(dot(turned[0], turned[0]), dot(turned[1], turned[1]), dot(turned[2], turned[2]));
	if (reach > 0.0) {
		float away = distance(root, MAIN_CAM_INV_VIEW_MATRIX[3].xyz);
		VERTEX *= smoothstep(reach, reach * 0.7, away);
		if (starts > 0.0) {
			VERTEX *= smoothstep(starts * 0.7, starts, away);
		}
	}
	VERTEX += (push * wind * COLOR.a) * turned / stretch;
	NORMAL = normalize(NORMAL / stretch);

	to_camera = distance((MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz, MAIN_CAM_INV_VIEW_MATRIX[3].xyz);

	float a = random(root.xz);
	float b = random(root.zx + 7.0);
	tint = vec3(1.0 + (a - 0.5) * variety * 1.6, 1.0 + (b - 0.5) * variety, 1.0 - a * variety * 0.6);
	if (pictures > 1.0) {
		UV.x = (UV.x + floor(INSTANCE_CUSTOM.x + 0.5)) / pictures;
	}
}

void fragment() {
	vec4 leaf = texture(leaves, UV);
	// Scaled-down textures lose coverage; make up for it so crowns stay full.
	vec2 size = vec2(textureSize(leaves, 0));
	vec2 dx = dFdx(UV * size);
	vec2 dy = dFdy(UV * size);
	float level = max(0.0, 0.5 * log2(max(dot(dx, dx), dot(dy, dy))));
	if (leaf.a * (1.0 + level * 0.3) < 0.45) {
		discard;
	}
	float speckle = fract(52.9829 * fract(dot(FRAGCOORD.xy, vec2(0.0671, 0.00584))));
	if (!IN_SHADOW_PASS && smoothstep(clear_view * 0.6, clear_view, to_camera) < speckle) {
		discard;
	}
	vec3 facing = normalize((INV_VIEW_MATRIX * vec4(FRONT_FACING ? NORMAL : -NORMAL, 0.0)).xyz);
	float lying = snow * smoothstep(0.35, 0.95, facing.y) * smoothstep(0.6, 1.0, COLOR.r);
	leaf.rgb = mix(leaf.rgb, vec3(dot(leaf.rgb, vec3(0.3, 0.6, 0.1))), faded) * tone;
	ALBEDO = mix(leaf.rgb * COLOR.rgb * tint, vec3(0.82, 0.87, 0.93), lying);
	BACKLIGHT = glow * COLOR.rgb;
	// The engine flips normals on back faces; both sides should match here.
	NORMAL = normalize(FRONT_FACING ? NORMAL : -NORMAL);
	ROUGHNESS = 0.85;
	SPECULAR = 0.2;
	AO = mix(0.55, 1.0, COLOR.r);
}
