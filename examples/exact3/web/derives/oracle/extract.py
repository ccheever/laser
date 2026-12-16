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


def visit(root):
    import json
    from pathlib import Path
    src = root/'web/src'
    v = (src/'visit_writes.rs').read_text()
    schema = json.loads((root/'plan/tables/format.json').read_text())
    op = ','.join(row['name'] for row in schema['opcodes'])
    arities = ','.join(str(len(row['params'])+row.get('locale',False)) for row in schema['stdlib'])
    return '\n'.join([
        function(v, 'autofill'), Path('oracle/fields.rs').read_text(),
        'mod graph {',
        '#[derive(Clone, Copy, Eq, PartialEq)] #[repr(u8)] enum Opcode {'+op+'}',
        'const ARITIES: &[usize] = &['+arities+'];',
        Path('oracle/graph.rs').read_text(),
        v[v.index('struct Graph {'):v.index('impl Graph {')],
        'impl Graph {', v[v.index('    fn frame_at('):v.index('#[cfg(test)]')],
        '}',
    ])


def validation(s):
    from pathlib import Path
    return '\n'.join([
        'mod validators {',Path('oracle/derive.rs').read_text(),
        s[s.index('    if !boot_ranges'):s.index('pub(crate) fn dependencies')],
        function(s,'projected'), Path('oracle/derive_cases.rs').read_text(), '}'
    ])


def audit(src):
    from pathlib import Path
    visit=(src/'visit_writes.rs').read_text()
    derive=(src/'derive.rs').read_text()
    fields=derive[derive.index('Opcode::PendingResource =>'):derive.index('op => match crate::expr::page_read')]
    return '\n'.join([Path('oracle/audit.rs').read_text(),
        function(visit,'first_sensitive_field'),function(visit,'sensitive'),
        function(visit,'autofill'),function(derive,'resource_input'),
        'fn field(op:Opcode,id:u32)->String {match op {',fields,'}}'])
