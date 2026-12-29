// liquid glass for the top bar: a frosted base, slow moving refraction
// bands, a bright outer rim and a faint inner glow. Hyprland's layer blur
// supplies the blur of the wallpaper behind it; this shader adds the glass.

// values, one row of four each, as glass.rs writes them:
// 0 the frosted fill (straight alpha), 1 the accent tint,
// 2 the specular highlight color (rgb, unused alpha),
// 3 bottom (0 or 1), highlight strength, tint strength, unused

fn hash(point: vec2<f32>) -> f32 {
    let first = fract(point * vec2<f32>(0.1031, 0.1030));
    let second = first + dot(first, first.yx + vec2<f32>(33.33, 33.33));
    return fract((second.x + second.y) * second.x);
}

@fragment
fn main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let fill = values[0];
    let tint = values[1];
    let highlight = values[2];
    let flags = values[3];

    let bottom = flags.x > 0.5;
    let highlight_strength = flags.y;
    let tint_strength = flags.z;

    let point = uv * size;
    let height = max(size.y, 1.0);

    // distance from the screen edge the bar is docked to, in pixels
    let outer = select(point.y, height - point.y, bottom);
    let inner = select(height - point.y, point.y, bottom);

    // two slow waves drifting in opposite directions make the liquid
    // surface, and one narrow swath carries a soft moving reflection
    let time_flow = time * 0.25;
    let wave_a = 0.5 + 0.5 * sin(uv.x * 5.4 + time_flow + uv.y * 2.2);
    let wave_b = 0.5 + 0.5 * sin(uv.x * 2.1 - time_flow * 0.65 - uv.y * 3.4);
    let liquid = smoothstep(0.38, 0.92, wave_a * 0.62 + wave_b * 0.38);
    let swath = 0.5 + 0.5 * sin(uv.x * 4.2 - time * 0.45 + uv.y * 1.1);
    let sweep = pow(swath, 12.0);

    // the outer side is a touch brighter, and the accent leaks in through
    // the liquid bands like coloured light bent through glass
    let vertical = mix(1.05, 0.94, select(uv.y, 1.0 - uv.y, bottom));
    let accent_mix = tint_strength * (0.25 + 0.35 * liquid);
    var color = mix(fill.rgb * vertical, tint.rgb, accent_mix);

    // one pixel rim on the outer edge, a softer one on the inner edge, and
    // a short bloom that fades into the glass below the rim
    let rim = 1.0 - smoothstep(0.0, 1.25, outer);
    let inner_rim = 1.0 - smoothstep(0.0, 1.5, inner);
    let bloom = exp(-outer / max(height * 0.48, 1.0));

    let sheen = highlight_strength * (
        rim * 0.85 +
        bloom * 0.18 +
        sweep * 0.20 +
        liquid * 0.05
    );

    color += highlight.rgb * sheen;

    // a trace of grain breaks up banding on the frosted fill
    let grain = (hash(point) - 0.5) * 0.014;
    color *= 1.0 + grain;

    let alpha = clamp(
        fill.a +
        highlight_strength * (
            rim * 0.25 +
            bloom * 0.06 +
            sweep * 0.05 +
            liquid * 0.025
        ) +
        inner_rim * 0.08,
        0.0,
        0.94
    );

    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), alpha);
}
