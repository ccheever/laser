fn exact_lerp (a : f32, b : f32, t : f32) -> f32
{
    let low = (a <= - 1.0e38f) | (b <= - 1.0e38f); let far = low |
    (a >= 1.0e38f) | (b >= 1.0e38f); let s = select(1.0f, 0.5f, far);
    let mixed = (a * s + (b * s - a * s) * t) * select(1.0f, 2.0f, far);
    return select(select(mixed, b, t == 1.0f), a, t == 0.0f);
}
fn exact_colour_weight (t : f32) -> u32
{ return u32(min(max(t, 0.0f), 1.0f) * 256.0f + 0.5f); }
fn exact_colour_channel (a : u32, b : u32, w : u32) -> u32
{ return (a * (256u - w) + b * w + 128u) >> 8u; }
fn exact_colour (a : u32, b : u32, t : f32) -> u32
{
    let w = exact_colour_weight(t); let red =
    exact_colour_channel(a & 255u, b & 255u, w); let green =
    exact_colour_channel((a >> 8u) & 255u, (b >> 8u) & 255u, w); let
    blue =
    exact_colour_channel((a >> 16u) & 255u, (b >> 16u) & 255u, w); let
    alpha = exact_colour_channel(a >> 24u, b >> 24u, w); return red |
    (green << 8u) | (blue << 16u) | (alpha << 24u);
}
fn exact_track_started
(tick_lo : u32, tick_hi : u32, start_lo : u32, start_hi : u32) -> bool
{ return tick_hi > start_hi || (tick_hi == start_hi && tick_lo >= start_lo); }
fn exact_track_past
(tick_lo : u32, tick_hi : u32, start_lo : u32, start_hi : u32) -> bool
{
    let high = tick_hi - start_hi; return high > 1u ||
    (high == 1u && tick_lo >= start_lo);
}
fn exact_track_ticks (tick_lo : u32, start_lo : u32) -> u32
{
    if tick_lo >= start_lo { return tick_lo - start_lo; } return 4294967295u
    - start_lo + tick_lo + 1u;
}
fn exact_track_ease (curve : u32, t : f32) -> f32
{
    if curve == 1u { return t * t; } if curve == 2u
    { return t * (2.0f - t); } if curve == 3u
    { return t * t * (3.0f - 2.0f * t); } if curve == 4u
    { if t >= 1.0f { return 1.0f; } return 0.0f; } return t;
}
fn exact_track_units (whole : u32, part : u32) -> f32
{
    return f32(whole & 4294967040u) * 65536.0f +
    (f32(whole & 255u) * 65536.0f + f32(part));
}
fn exact_track_fraction
(tick_lo : u32, tick_hi : u32, phase : f32, start_lo : u32, start_hi : u32,
start_phase : u32, ticks : u32, curve : u32, full : bool) -> f32
{
    if !exact_track_started(tick_lo, tick_hi, start_lo, start_hi)
    { return 0.0f; } if
    exact_track_past(tick_lo, tick_hi, start_lo, start_hi) { return 1.0f; }
    let whole = exact_track_ticks(tick_lo, start_lo); let units =
    u32(phase * 65536.0f); if whole > 4294967295u - (units >> 16u)
    { return 1.0f; } let moved = whole + (units >> 16u); let part = units
    & 65535u; if moved == 0u && part < start_phase { return 0.0f; } if
    ticks == 0u { return 1.0f; } let shifted = part + 65536u -
    start_phase; let elapsed = moved - (1u - (shifted >> 16u)); if elapsed
    >= ticks { return 1.0f; } let rest = shifted & 65535u; if
    (elapsed == 0u && rest == 0u) || curve == 4u { return 0.0f; } let
    units_t = exact_track_units(elapsed, rest) / (f32(ticks) * 65536.0f);
    let full_t = (f32(whole) + phase - f32(start_phase) / 65536.0f) /
    f32(ticks); let t = select(units_t, full_t, full); if t >= 1.0f
    { return 1.0f; } return t;
}
fn exact_track_f32 (value : f32, goal : f32, fraction : f32, curve : u32) ->
f32
{
    if fraction <= 0.0f { return value; } if fraction >= 1.0f
    { return goal; } return
    exact_lerp(value, goal, exact_track_ease(curve, fraction));
}
fn exact_track_colour (value : u32, goal : u32, fraction : f32, curve : u32)
-> u32
{
    if fraction <= 0.0f { return value; } if fraction >= 1.0f
    { return goal; } return
    exact_colour(value, goal, exact_track_ease(curve, fraction));
}
