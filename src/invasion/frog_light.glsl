// Shared response for the sculpt, expression patch and hands.
vec3 shade_frog(vec3 base, vec3 n, vec3 v, vec3 l, float gloss, float enrage, float hit_flash) {
    float nl = dot(n, l);
    float up = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 fill = mix(vec3(0.52, 0.418, 0.355), vec3(0.665, 0.726, 0.805), up);
    float diffuse = smoothstep(-0.48, 1.0, nl);
    vec3 lit = base * (fill + vec3(0.484, 0.402, 0.308) * diffuse);
    // Tinted bounce, with a small broad highlight on skin and a tighter
    // reflection on glossy details. Keep the shadow side free of white rims.
    vec3 halfVec = l + v;
    float nh = clamp(dot(n, halfVec) / max(length(halfVec), 0.001), 0.0, 1.0);
    float grazing = 1.0 - clamp(dot(n, v), 0.0, 1.0);
    float sheen = pow(nh, 12.0 * gloss) * 0.025 * gloss;
    lit += diffuse * (sheen + base * 0.056 * grazing * grazing);
    lit += vec3(1.0, 0.29, 0.06) * enrage * grazing * grazing * 0.24;
    return mix(lit, vec3(1.0, 0.93, 0.74), clamp(hit_flash * 4.2, 0.0, 0.54));
}
