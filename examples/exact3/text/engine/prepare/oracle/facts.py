"""Lift private expressions verbatim, replacing typed reads with vector fields."""
def lift(source):
    def part(a,b):
        at=source.index(a)
        return ' '.join(source[at:source.index(b,at)].split())

    def project(text, keys):
        for i,key in enumerate(keys):
            assert key in text, key
            text=text.replace(key, f'flag({i})')
        return text

    header=part('let simple_header =','let safe_at_byte').replace('let style = &owned_styles[0];','')
    header=project(header,[
        'flow.cells.is_empty()', 'shaper_caps.unsafe_to_break', 'shaper_caps.unsafe_to_concat',
        'all_text_no_shy', '(0..cells).all(|i| merged.level(i) == Some(1))',
        'bases.is_empty()', 'itemization.boxes.is_empty()', 'tabs.is_empty()', 'edge_prefix.is_empty()',
        'spaced_hyphens.is_empty()', 'flow.has_place', 'flow.has_paint_positions',
        'shape_failure.is_none()', 'runs_contiguous_same_level', 'style.vertical_align == VerticalAlign::Baseline',
        'style.white_space != WhiteSpace::BreakSpaces',
        'whitespace::phase_two(style.white_space) != whitespace::Trailing::Hang',
        'style.letter_spacing == LayoutUnit::ZERO', 'style.word_spacing == LayoutUnit::ZERO',
        'style.text_align != TextAlign::Justify']).replace('owned_styles.len()', 'styles')
    inline=project(part('let inline_trims =','let mut trim_end ='),
                   ['has_edges','flow.has_place','flow.has_paint_positions'])
    rare=project(part('let rare = if bases','{\n            None\n        } else'),
        [name+'.is_empty()' for name in ['bases','break_space_items','spaced_hyphens','tabs','edge_width',
          'removed_edge_prefix','edge_prefix','box_fonts','word_segmentations','vertical_calc']])
    exact=part('let start_safe =','let mut breaks = Vec::with_capacity(raw_breaks')
    exact+=part('if !flow.cells.is_empty() {\n                    if b.kind', 'breaks.push(BreakPoint')
    exact=exact.replace('check_break_safe(0, &trim_end, &trim_start)','flag(1)').replace(
        'check_break_safe(b.byte, &trim_end, &trim_start)','{ checked = true; flag(4) }').replace(
        'flow.cells.is_empty()', 'flag(3)').replace('b.kind != BreakKind::Emergency','kind != 2')
    tab=part('let interval = match style.', 'tabs.push((').replace(
        'style.properties.as_deref().and_then(|p| p.tab_size)','size').replace('settings.tab_size','fallback')
    minimum=part('minimum: width *','},').split(':')[1].strip(' ,')
    return '''
#[cfg(test)]
fn te_fact(mask:u32, styles:u32, resolved_default_base:u32, cells:u32, kind:u32)->[u32;5] {
    let flag=|i:u32| mask & (1u32<<i) != 0;
    '''+header+inline+rare+''' {false} else {true};
    let header=simple_header;
    let simple_header=flag(0);
    let has_joining_runs=flag(2);
    let mut checked=false;
    '''+exact+'''
    [header as u32,inline_trims as u32,rare as u32,checked as u32,
        soft_breaks_prefix_exact as u32 + 2*all_breaks_prefix_exact as u32]
}
#[cfg(test)]
fn te_tab(width:f64,size:Option<TabSize>,fallback:f64)->(f64,f64) {
    '''+tab+'(interval,'+minimum+')}\n'
