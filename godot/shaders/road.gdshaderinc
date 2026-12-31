// Wear that every road has: a height is worked out for each pixel, and what
// that does to the light follows from how it changes across the screen.

// How steep `height` is towards x and z, for a surface at `spot`.
vec2 steepness(float height, vec2 spot) {
	vec2 along = dFdx(spot);
	vec2 down = dFdy(spot);
	float turn = along.x * down.y - along.y * down.x;
	vec2 change = vec2(dFdx(height), dFdy(height));
	vec2 slope = vec2(change.x * down.y - change.y * along.y, change.y * along.x - change.x * down.x);
	return clamp(slope / (abs(turn) < 1e-9 ? 1e-9 : turn), -0.7, 0.7);
}

// Thin winding lines where a noise passes its middle. Too thin to see further
// away, they fade there.
float cracks_in(float noise, float width, float far) {
	float soft = max(width, fwidth(noise));
	return smoothstep(soft, soft * 0.25, abs(noise - 0.5)) * min(1.0, width / soft * 1.4) * smoothstep(55.0, 20.0, far);
}
