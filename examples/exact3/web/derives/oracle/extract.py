def function(source, name):
    start = source.index('fn '+name+'(')
    return source[source.rfind('\n', 0, start)+1:source.index('\n}', start)+2]


def leaf(src, work):
    from pathlib import Path
    for name in ['mutation.js', 'leaf-updates.js']:
        (work/name).write_bytes((src/name).read_bytes())
    shapes = (src/'shapes.rs').read_text()
    bindings = (src/'bindings.rs').read_text()
    leaf = (src/'leaf_updates.rs').read_text()
    return '\n'.join([
        Path('oracle/leaf.rs').read_text(),
        'mod shapes { use super::Plan;',
        'fn selected(p: &Plan) -> bool { p.flags & 16 != 0 }',
        shapes[shapes.index('pub(crate) const LEAF'):shapes.index('pub(crate) const HOST')],
        function(shapes, 'arguments'), function(shapes, 'hooks'), '}',
        'mod bindings { use super::Plan;',
        function(bindings, 'region_store'), function(bindings, 'cache_declarations'), '}',
        'mod leaf { use super::Plan;',
        'fn enabled(p: &Plan) -> bool { !p.selected.is_empty() }',
        'fn slots(p: &Plan) -> &[u32] { &p.selected }',
        leaf[leaf.index('const HOOKS:'):leaf.index('#[cfg(test)]')],
        Path('oracle/hooks.rs').read_text(), '}',
    ])
