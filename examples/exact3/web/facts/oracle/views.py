"""Plan-view cases share the projection supplied by the original plan."""
def boolean(v):
    return 'true' if v else 'false'


def views(row, array, literal):
    want = row['want']
    tag = row['op']
    if tag == 'timers':
        ids = row['ids'] or []
        yield from array('ids',ids)
        args = f"count: {row['count']}, selected: {boolean(row['ids'] is not None)}, ids: ids.as_slice().take({len(ids)})"
        yield f"if web_timers_empty({args})!={boolean(row['empty'])}: return false"
        for i,k in enumerate(want):
            yield f'if web_timers_row({args}, index: {i})!={k}: return false'
        yield f'return web_timers_row({args}, index: {len(want)})==-1'
    elif tag == 'style':
        yield f"return web_facts_local_style_turn(choice: {boolean(row['choice'])}, length: {boolean(row['length'])})=={boolean(want)}"
    elif tag == 'constants':
        yield from array('rows',row['rows'])
        yield 'var dst: FixedArray[u8,32]=fixed_new()'
        yield f"if web_constants_hash(rows: rows.as_slice().take({len(row['rows'])}), text: {literal(row['data'])}, edit dst: dst.as_mut_slice())!=32: return false"
        yield f'return dst.as_slice().eq_at(0, {literal(want)})'
    elif tag == 'route':
        yield from array('pairs',[v for pair in row['pairs'] for v in pair])
        yield f"return web_plan_route_arm(region: {row['region']}, active: {boolean(row['active'])}, unmatched: false, pairs: pairs.as_slice())=={want if want is not None else -1}"
    elif tag in ('view','children'):
        for field in ('regions','arms'):
            yield from array(field,row[field])
        args = 'regions: regions.as_slice(), arms: arms.as_slice()'
        if tag == 'view':
            yield from array('nodes',row['nodes'])
            for i,live in enumerate(row['live']):
                yield f'if web_plan_baked_arm(arm: {i}, {args})!={boolean(live)}: return false'
            yield f'var dst: FixedArray[u32,{len(want)}]=fixed_new()'
            yield f'if web_plan_view_nodes(nodes: nodes.as_slice(), {args}, edit dst: dst.as_mut_slice())!={len(want)}: return false'
            for i,k in enumerate(want):
                yield f'if dst[{i}]!={k}: return false'
        else:
            for field in ('pairs','counts'):
                yield from array(field,row[field])
            n = 4*(sum(row['counts'])-sum(row['component']))
            yield f'var rows: FixedArray[u32,{n}]=fixed_new()'
            yield f"if web_plan_children_index(pairs: pairs.as_slice(), counts: counts.as_slice(), component: {literal(row['component'])}, edit rows: rows.as_mut_slice())!={n}: return false"
            yield f"var dst: FixedArray[u32,{max(row['counts'])}]=fixed_new()"
            for kind,values in enumerate(want):
                yield f"if web_plan_children(parent: {row['parent']}, arm: {row['arm']}, kind: {kind}, rows: rows.as_slice(), {args}, edit dst: dst.as_mut_slice())!={len(values)}: return false"
                for i,k in enumerate(values):
                    yield f'if dst[{i}]!={k}: return false'
        yield 'return true'
    else:
        raise ValueError(tag)
