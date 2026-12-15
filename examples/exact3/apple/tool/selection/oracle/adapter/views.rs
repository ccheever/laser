// Copy only storage representations. No selection decisions cross this bridge.
use exact_plan::Plan;

pub struct Views {
    pub nodes: Vec<u8>,
    pub bindings: Vec<u8>,
    pub events: Vec<u8>,
    pub text: Vec<u8>,
    pub spans: Vec<u8>,
    pub derives: Vec<u32>,
}

pub fn project(p: &Plan) -> Views {
    let mut nodes = Vec::new();
    for n in p.nodes.iter() {
        nodes.push(n.node_type);
        for v in [n.parent.map(|i| i.0).unwrap_or(u32::MAX), n.arm.map(|i| i.0).unwrap_or(u32::MAX),
                  n.order, n.bindings.start, n.bindings.len, n.handlers.start, n.handlers.len,
                  n.surface.map(|i| i.0).unwrap_or(u32::MAX)] {
            nodes.extend(v.to_le_bytes());
        }
    }
    let mut bindings = Vec::new();
    for b in p.bindings.iter() {
        bindings.push(b.kind as u8);
        bindings.extend(b.id.to_le_bytes());
        bindings.extend(b.expr.offset.to_le_bytes());
        bindings.extend(b.expr.len.to_le_bytes());
        bindings.push(u8::from(b.written));
    }
    let events = p.handlers.iter().map(|h| h.event as u8).collect::<Vec<_>>();
    let mut text = Vec::new();
    let mut spans = Vec::new();
    for s in p.strings.iter() {
        spans.extend((text.len() as u32).to_le_bytes());
        spans.extend((s.len() as u32).to_le_bytes());
        text.extend_from_slice(s.as_bytes());
    }
    let derives = p.derives.iter().flat_map(|d| [d.body.offset, d.body.len,
        d.owner.map(|x| x.0).unwrap_or(u32::MAX), d.unsettled as u32, d.ty.0]).collect::<Vec<_>>();
    Views { nodes, bindings, events, text, spans, derives }
}

// cp_ancestor_nodes consumes these tables. Preserve the source plan's
// indices and row strides. Leave the unconsumed site columns at zero.
pub fn sites(p: &Plan) -> Vec<u32> {
    fn table(out: &mut Vec<u32>, at: usize, count: usize) {
        out[at] = count.try_into().unwrap();
        out[at + 1] = out.len().try_into().unwrap();
    }
    let mut out = vec![0; 26];
    let none = u32::MAX;
    table(&mut out, 0, p.nodes.len());
    for n in p.nodes.iter() {
        out.extend([n.parent.map_or(none, |i| i.0), n.arm.map_or(none, |i| i.0),
                    n.node_type as u32, 0, 0, 0, 0, 0, 0, 0]);
    }
    table(&mut out, 4, p.arms.len());
    out.extend(p.arms.iter().map(|a| a.region.0));
    table(&mut out, 6, p.regions.len());
    for r in &p.regions {
        out.extend([r.parent.map_or(none, |i| i.0), r.arm.map_or(none, |i| i.0), r.kind as u32]);
    }
    table(&mut out, 8, p.component_defs.len());
    out.extend(p.component_defs.iter().map(|d| d.arm.0));
    table(&mut out, 10, p.component_uses.len());
    for u in &p.component_uses {
        out.extend([u.parent.map_or(none, |i| i.0), u.arm.map_or(none, |i| i.0), u.def.0]);
    }
    table(&mut out, 12, p.component_use_frames.len());
    for f in &p.component_use_frames {
        out.extend([f.slot_arm.map_or(none, |i| i.0), f.use_id.0]);
    }
    table(&mut out, 14, p.component_slots.len());
    for s in &p.component_slots {
        out.extend([s.parent.map_or(none, |i| i.0), s.arm.map_or(none, |i| i.0), s.def.0]);
    }
    out
}

// exact-core-link's display projection. The pool contains UTF-8 strings
// followed by the original instructions. Keep all binding rows and their
// byte ranges, including rows hidden by later writes.
pub fn display(p: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut rows = vec![p.strings.len() as u32, p.nodes.len() as u32, 0];
    let mut pool = Vec::new();
    for word in p.strings.iter() {
        pool.extend_from_slice(word.as_bytes());
        rows.push(pool.len().try_into().unwrap());
    }
    let pc: u32 = pool.len().try_into().unwrap();
    pool.extend_from_slice(&p.code);
    for node in p.nodes.iter() {
        rows.extend([node.node_type as u32, 0, node.bindings.len]);
        for id in node.bindings.iter() {
            let b = p.binding(id);
            let start = pc.checked_add(b.expr.offset).unwrap();
            rows.extend([b.kind as u32, b.id as u32, start, start.checked_add(b.expr.len).unwrap()]);
        }
    }
    (rows, pool)
}

pub struct LinkView {
    pub meta: [u32; 12],
    pub sources: Vec<u32>,
    pub resources: Vec<u32>,
    pub slots: Vec<u32>,
    pub units: Vec<u32>,
}

pub fn links(p: &Plan, each_unit: impl FnOnce(&mut dyn FnMut(exact_plan::Code))) -> LinkView {
    let meta = [p.format.is_some() as u32, p.router.is_some() as u32,
                p.sequences.len() as u32, p.fetches.len() as u32, p.mutations.len() as u32,
                p.keyframes.len() as u32, p.component_defs.len() as u32, p.route_params.len() as u32,
                p.redirects.len() as u32, p.route_guards.len() as u32, p.route_splits.len() as u32,
                p.route_windows.len() as u32];
    let sources = p.sources.iter().map(|s| s.name.0).collect();
    let resources = p.resources.iter().map(|r| r.source.0).collect();
    let slots = p.slots.iter().flat_map(|s| [s.persist as u32, s.owner.map_or(u32::MAX, |a| a.0)]).collect();
    let mut units = Vec::new();
    each_unit(&mut |c| units.extend([c.offset, c.len]));
    LinkView { meta, sources, resources, slots, units }
}

// The projection keeps field names in plan order, including non-viewport
// types. Selection of resources, type kinds and individual names is in K.
pub fn resources(p: &Plan) -> (Vec<u32>, Vec<u32>) {
    let mut rows = Vec::new();
    let mut fields = Vec::new();
    for resource in p.resources.iter() {
        let ty = p.type_(resource.ty);
        rows.extend([resource.source.0, ty.kind as u32, fields.len().try_into().unwrap(), ty.fields.len]);
        fields.extend(ty.fields.iter().map(|id| p.field(id).name.0));
    }
    (rows, fields)
}

pub fn headers(p: &Plan) -> Vec<u32> {
    let mut out = Vec::new();
    for fetch in p.fetches.iter() {
        for index in fetch.headers.iter() {
            let pair = &p.fetch_parts[index.0 as usize];
            out.extend([pair.name.0, pair.value.0]);
        }
    }
    out
}

pub mod bytecode {
    extern crate alloc;
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/at_core_tables.in"));
}

// Preserve every edge, including absent ones. The stamp provider
// consumes a compact parent column and a separate boundary column.
pub fn vector_edges(plan: &Plan) -> (Vec<u32>, Vec<u32>) {
    let id = |p: Option<exact_plan::NodesId>| p.map_or(u32::MAX, |i| i.0);
    let parents = plan.nodes.iter().map(|n| id(n.parent)).collect();
    let edges = plan.regions.iter().map(|r| id(r.parent))
        .chain(plan.component_uses.iter().map(|u| id(u.parent)))
        .chain(plan.component_slots.iter().map(|s| id(s.parent))).collect();
    (parents, edges)
}

pub fn theme_rows(p:&Plan)->Vec<u32> {
    p.theme.iter().flat_map(|r|[r.name.0,r.value.0,r.role.0,r.kind as u32,r.slices.len]).collect()
}

// Only copy fields, in row order. A timer contributes gate then key
// before the next row. The plan provider visits all gates before keys.
pub fn code_columns(p: &Plan) -> (Vec<u32>, Vec<u32>) {
    let mut counts = Vec::new();
    let mut columns = Vec::new();
    macro_rules! rows {
        ($name:ident, $($field:ident),+) => {{
            counts.push(u32::try_from(p.$name.len()).unwrap());
            for row in p.$name.iter() {
                $(columns.extend([row.$field.offset, row.$field.len]);)+
            }
        }};
    }
    rows!(slots, init);
    rows!(derives, body);
    rows!(args, expr);
    rows!(actions, body);
    rows!(timers, gate, key);
    rows!(sequences, gate, key, tracks, bpm, from, count_in, clock, clock_out);
    rows!(regions, subject, key);
    rows!(surface_args, expr);
    rows!(bindings, expr);
    rows!(route_guards, predicate);
    rows!(resource_pages, query_key_expr, next_expr);
    (counts, columns)
}

// Used only by the stock diagnostic_labels Cargo example. The linked
// application calls style_catalogue, theme_words and presentation_flags
// in K. Never supply those application answers from the reference.
#[allow(dead_code)]
pub fn stamp_inputs(p:&Plan,jobs:&[u32])->(Vec<u8>,Vec<u8>) {
    use exact_schema::{metrics, MetricValue};
    let providers=jobs.chunks_exact(3).map(|j|{
        let b=p.bindings.get(j[1] as usize).unwrap();
        let id=b.id as u32;
        let (_,basic,heading,_)=exact_scene_images::uikit_style(id).unwrap();
        let scene=exact_scene::uikit_style(id).is_some_and(|r|r.1);
        u8::from(basic) | u8::from(heading)<<1 | u8::from(scene)<<2
    }).collect();
    let words=p.strings.iter().map(|s|{
        let fixed=exact_core_plan::theme_fixed_literal(p,s).is_some();
        let unset=metrics::named(s).is_some_and(|m|matches!(
            metrics::value(m,metrics::Column::Web),MetricValue::Text("unset")));
        u8::from(fixed) | u8::from(unset)<<1
    }).collect();
    (providers,words)
}

// Static field spellings in schema bit order. K returns the bit.
pub const STYLE_LABELS:[&str;256]=[
    "width","height","min_width","min_height","max_width","max_height",
    "padding_top","padding_right","padding_bottom","padding_left","margin_top","margin_right",
    "margin_bottom","margin_left","flex_direction","flex_wrap","justify_content","align_items",
    "align_self","align_content","flex_grow","flex_shrink","flex_basis","position_type",
    "top","right","bottom","left","row_gap","column_gap",
    "aspect_ratio","display","box_sizing","overflow_x","overflow_y","z_index",
    "grid_auto_flow","grid_template_columns","grid_template_rows","grid_column","grid_row","justify_items",
    "direction","border_width_top","border_width_right","border_width_bottom","border_width_left","background_color",
    "opacity","border_radius_top_left","border_radius_top_right","border_radius_bottom_right","border_radius_bottom_left","border_color_top",
    "border_color_right","border_color_bottom","border_color_left","box_shadow","caret_color","backdrop_filter",
    "translate","scale","rotate","object_fit","font_size","font_weight",
    "font_style","font_family","text_align","line_height","letter_spacing","text_decoration_line",
    "font_variant_numeric","line_clamp","text_overflow","text_color","transition","white_space",
    "overscroll_behavior_x","overscroll_behavior_y","field_sizing","scroll_snap_type","scroll_snap_align","touch_action",
    "clip_path","scrollbar_width","tint_color","overflow_wrap","border_style_top","border_style_right",
    "border_style_bottom","border_style_left","wrap_flow","shape_outside","shape_margin","interpolate_size",
    "scroll_behavior","fill","stroke","stroke_width","stroke_linecap","stroke_linejoin",
    "stroke_miterlimit","stroke_dasharray","stroke_dashoffset","fill_opacity","stroke_opacity","fill_rule",
    "cx","cy","r","animation","x","y",
    "rx","ry","transform","transform_origin","transform_box","vector_effect",
    "visibility","stop_color","stop_opacity","paint_order","clip_rule","text_anchor",
    "dominant_baseline","pointer_events","marker_start","marker_mid","marker_end","svg_mask",
    "mask_type","filter","flood_color","flood_opacity","lighting_color","color_interpolation_filters",
    "mix_blend_mode","isolation","text_transform","background_image","exit_animation","layout_transition",
    "press_scale","accent_color","appearance","drag_timeline","animation_timeline","animation_range",
    "timeline_scope","text_shadow","mask_image","corner_shape","text_stroke_width","text_stroke_color",
    "background_clip","rotate_axis","translate_z","perspective","perspective_origin","backface_visibility",
    "symbol_rendering","symbol_palette","symbol_value","symbol_effect","press_haptic","content_transition",
    "scroll_edge_effect","hover_effect","smart_invert","background_attachment","cursor","resize",
    "user_select","order","position_area","text_indent","hyphens","translate_percent",
    "column_count","column_width","column_fill","column_rule_width","column_rule_style","column_rule_color",
    "widows","orphans","break_before","break_after","break_inside","dynamic_range_limit",
    "color_scheme","animation_trigger","scroll_padding_top","scroll_padding_right","scroll_padding_bottom","scroll_padding_left",
    "control_size","control_corner_style","fit","text_box_trim","text_box_edge","outline_style",
    "text_wrap_style","placeholder_color","position_try_fallbacks","scroll_margin_top","scroll_margin_right","scroll_margin_bottom",
    "scroll_margin_left","mode","press_opacity","press_background_color","press_color","press_opacity_to",
    "font_stretch","font_variation_settings","font_optical_sizing","zoom","vertical_align","baseline_shift",
    "font_smoothing","border_spacing","font_variant_ligatures","outline_width","outline_color","outline_offset",
    "tint_adjustment","hit_slop_top","hit_slop_right","hit_slop_bottom","hit_slop_left","font_feature_settings",
    "glass_tint","translate_velocity","scroll_timeline_name","scroll_timeline_axis","view_timeline_name","view_timeline_axis",
    "view_timeline_inset","scroll_snap_stop","safe_area","local_inset_top","local_inset_right","local_inset_bottom",
    "local_inset_left","image_rendering","inset_block_start","inset_block_end","inset_inline_start","inset_inline_end",
    "content_visibility","contain_intrinsic_height","press_cursor","scroll_edge_effect_hidden",
];
