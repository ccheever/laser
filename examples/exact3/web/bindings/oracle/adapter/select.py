from pathlib import Path

def apply(path):
    s=path.read_text()
    a=s.index('                let selected = match (')
    b=s.index('            }\n        }\n        dead',a)
    s=s[:a]+'''                let [kind,tag,value]=region_value(&constants,region);
                for (index,arm) in region.arms.iter().enumerate(){
                    if crate::web_k::web_bindings_dead_arm(kind,tag,value,index.try_into().unwrap()).unwrap(){
                        dead.insert(arm);
                    }
                }
'''+s[b:]
    s=s.replace('            let scope = Scope::default();\n            for region in &plan.regions {','            for region in &plan.regions {',1)
    a=s.index('    let mut values = BTreeSet::new();',s.index('fn version_inputs('))
    b=s.index('    let mut values: Vec<_> = values.into_iter().collect();',a)
    c=s.index('\n}',b)
    walk=s[a:b].replace('let mut values = BTreeSet::new();','let mut values = Vec::new();').replace('values.insert(', 'values.push(')
    s=s[:a]+walk+'    Ok(finish_versions(values, router))'+s[c:]
    s+='\n'+Path('oracle/adapter/versions.rs').read_text()
    a=s.index('    let mut excluded = BTreeMap')
    b=s.index('    Ok(deps)',a)
    s=s[:a]+'''    let mut loans=VisitLoans::default();
    loans.group(resources);
    let count=deps.values.len();
    loans.group(deps.values.drain(..));
    for (name,codes) in members::visit_codes(plan,node,visit) {
        let active=version_inputs(plan,codes,scope,Version::Resource,false)?.values;
        loans.group(std::iter::once(name.to_owned()).chain(active));
    }
    deps.values.resize_with(count,String::new);
    if loans.apply(&item,&mut deps.values) {plan.facts.visit_resource_inputs.set(true);}
'''+s[b:]
    s+='\n'+Path('oracle/adapter/exclusions.rs').read_text()
    path.write_text(s+'\n'+Path("oracle/adapter/selection.rs").read_text())
