"""Project input generation names, sites and type provider responses."""
from pathlib import Path
here=Path(__file__).resolve().parent
def admission(replace):
    code=(here.parent/'inputs.rs').read_text()
    code=replace(code,'    let folding=','    let mut rows=',(here/'design.rs').read_text())
    code=replace(code,'                families.get_or_init(', '            };',
                 '                folded();\n                families.get().unwrap()\n')
    code=replace(code,'        if own && ct.props.iter()', ' {flags|=4;}',
                 '        if own && display_only(c,ct,classes)')
    code=code.replace('Node::walk(&expanded.root.view)','view_projection(&expanded.root,false).0')
    code=replace(code,'    let mut counts=', '    let reachable=', '''
    let mut counts=Occurrences::default();
    for c in &file.components{counts.add(c.name.as_bytes());}
    for inst in expanded.instances.iter().skip(1){counts.add(inst.component.as_bytes());}
    let (ids,starts,_)=counts.groups(file.components.len());
''').replace('let count=counts.get(c.name.as_str()).copied().unwrap_or(0);','let id=ids[ci] as usize; let count=starts[id+1]-starts[id];')
    code=code.replace('let mut span_ids=BTreeMap::new();','let mut span_ids=Occurrences::default();')
    code=replace(code,'                    let next=span_ids.', '                }\n                candidates', '''
                    spans.extend([ci as u32-1,span_ids.span(span)]);
''').replace('attrs.extend([span_ids[&a.span],','attrs.extend([span_ids.span(a.span),')
    code=replace(code,'        let scope=types.component_scope(', '    }\n    (rows,spans,attrs,visits)',
                 (here/'scope_style.rs').read_text())
    return code.replace('    (rows,spans,attrs,visits)','''    let ids=span_ids.resolve(false).0;
    for word in spans.iter_mut().skip(1).step_by(2).chain(attrs.iter_mut().step_by(2)){
        *word=ids[*word as usize];
    }
    (rows,spans,attrs,visits)''')
