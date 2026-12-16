"""Compile independent mutant call paths together. Every named test must fail."""
import re
import faults

DEFINITION=re.compile(r'^(?:pub )?fn (\w+)\([^\n]+\n(?:\t[^\n]*\n|\n)*',re.M)
CALL=re.compile(r'\b(\w+)(?=\()')


def functions(text):
    return {m[1]:m[0] for m in DEFINITION.finditer(text+'\n')}


def variant(index, original, changed, test):
    # Start at the changed functions and copy only their callers which the
    # selected test reaches. No runtime fault switch or shared mutable data.
    modified=functions(changed)
    assert modified.keys()==original.keys()
    delta={name for name in modified if modified[name]!=original[name]}
    assert delta
    controls=functions(test)
    assert sum(name.startswith('test_') for name in controls)==1
    graph={**modified,**controls}
    todo=list(controls)
    edges={}
    while todo:
        name=todo.pop()
        if name in edges:
            continue
        edges[name]=set(CALL.findall(graph[name])) & graph.keys() - {name}
        todo.extend(edges[name])
    assert delta & edges.keys(), (index, delta)
    selected=set(delta)
    while True:
        callers={name for name, calls in edges.items() if calls & selected}
        if callers<=selected:
            break
        selected.update(callers)
    selected.update(controls)
    copies={name:f'xcli_catalog_mut_{index}_{name}' for name in selected}
    for name in controls:
        if name.startswith('test_'):
            copies[name]=f'test_xcli_catalog_mut_{index}'
    return '\n'.join(CALL.sub(lambda m:copies.get(m[1],m[1]),graph[key])
                     for key in graph if key in selected)


def generate(body,tests,oracle):
    original=functions(body)
    labels=[]
    blocks=[]
    for family in (faults.mutations,faults.schema_mutations,faults.ops_mutations,
                   faults.explain_mutations,faults.build_mutations,
                   faults.revision_mutations,faults.error_mutations,faults.depth_mutations):
        for label,changed,test in family(body,tests if family==faults.mutations else oracle):
            blocks.append(variant(len(labels),original,changed,test))
            labels.append(label)
    assert len(labels)==len(set(labels))
    return labels,'\n'.join(blocks)


def verify(run,body,tests,oracle):
    labels,blocks=generate(body,tests,oracle)
    result=run.replay(body,blocks,True)
    rows=result['entries'][0]['tests']
    expected={f'test_xcli_catalog_mut_{i}' for i in range(len(labels))}
    assert {r['name'] for r in rows}==expected and len(rows)==len(labels)
    survivors=[labels[int(r['name'].split('_')[-1])] for r in rows if r['status']!='failed']
    assert not survivors and result['failed']==len(rows),survivors
    return labels
