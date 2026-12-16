"""Seed a real Rust-answer bypass at each active call in the unit build.

The original expression always runs (with a corrupted binding result).
Only the negative-control build can then discard it and use stock Rust.
No production library, test input or assertion is patched by this pass.
"""
import re

def install(source,dest,work):
    entries=set((work/'probe_names').read_text().splitlines())
    seen=set()
    for file in ['snapshot.rs','snapshot/entry.rs','snapshot/activities.rs','snapshot/inline.rs',
                 'snapshot/paragraphs.rs','snapshot/values.rs','snapshot/refresh.rs',
                 'manifest/widgets.rs','manifest/activities.rs']:
        src=(source/file).read_text()
        path=dest/file
        text=path.read_text()
        def part(start,end=None):
            i=src.index(start)
            return src[i:src.index(end,i) if end else None]
        def function(name):
            i=src.index('fn '+name+'(')
            return src[i:src.index('\n}',i)+2]
        def seed(name,body):
            nonlocal text
            if not name.startswith('cli_'): name='cli_snapshot_'+name
            pattern=r'cli_k::'+name+r'\([^;]*?\)\.(?:unwrap\(\)|expect\("[^"]+"\))'
            def wrap(match):
                return ('{let observed='+match[0]+';\n#[cfg(test)]\n'
                        'let observed=if cli_k::rust_answer("'+name+'"){\n'+body+'\n} else {observed};\nobserved}')
            text,n=re.subn(pattern,wrap,text)
            assert n==1,(file,name,n)
            seen.add(name)
        if file=='snapshot.rs':
            for f in ['admits','admits_prop']:
                seed(f,'use std::sync::OnceLock;\n'+function(f)+'\nreturn '+f+'(row);')
            seed('local_image',function('local_image')+'\nreturn local_image(e);')
            seed('members','return crate::sources::standalone_members(file);')
            seed('styles',function('referenced_styles')+'''
let (set,errors)=referenced_styles(file);
return (file.styles.iter().map(|s|u8::from(set.contains(&s.name))).collect(),errors);''')
        elif file=='snapshot/entry.rs':
            seed('named_components',part('    let mut reached =','    file.components.retain')+'''
for (flag,c) in kept.iter_mut().zip(&file.components){*flag=u8::from(reached.contains(&c.name));}
true''')
        elif file=='snapshot/activities.rs':
            seed('cli_activity_placements',function('placements')+'\nreturn placements(plan);')
            seed('cli_state_schema',function('state_schema')+'\nreturn serde_json::to_vec(&state_schema(plan)).unwrap();')
            seed('cli_shape_digest','use sha2::{Digest,Sha256};\n'+function('shape_digest')+'\nreturn shape_digest(plan);')
            seed('cli_payload_bytes',part('fn number_size_bound','fn typescript(')+'\nreturn payload_bytes(kind,generation,shape,state);')
            ts=part('        let ts = format!','        std::fs::write(dir.join(format!("{kind}.d.ts"').replace('&entry.plan','plan')
            seed('cli_activity_declarations',function('typescript')+'\n'+ts+'\nreturn ts.into_bytes();')
        elif file=='snapshot/inline.rs':
            for f in ['gallery','preview']:
                seed(f,'use exact_kernel_style::NodeType;\n'+function('check')+'\nreturn check(plan,families,span);')
        elif file=='snapshot/paragraphs.rs':
            seed('tree',function('count')+'\nreturn count(nodes);')
            seed('live',function('live')+'\nreturn live(e);')
            seed('issues',part('    errors.sort_by_key','    if errors.is_empty()')+
                 'return if errors.is_empty(){Ok(())}else{Err(errors)};')
        elif file=='snapshot/values.rs':
            seed('tree',function('links')+'\nreturn links(nodes);')
            seed('increasing',function('increasing')+'\nreturn increasing(g);')
        elif file=='snapshot/refresh.rs':
            answer=part('        match data.answer(', '    }\n    Ok(())')
            seed('refresh_action',answer.replace('data.answer(&mut store, name, &[Value::Number(0.0)])','reply')+'\ncontinue;')
            # Recover the exact three stock messages with the already bound reason.
            errors=re.findall(r'return Err\(format!\((.*?)\)\)',answer,re.S)
            assert len(errors)==3
            seed('refresh_error','let mismatch=&why; return Err(match action{' +
                 ','.join(str(k)+'=>format!('+s+')' for k,s in zip([1,3,4],errors))+',_=>unreachable!()});')
            seed('order',part('            let mut remaining:', '            if reordered {')+'\nbreak reordered;')
        elif file=='manifest/widgets.rs':
            seed('identifier','return exact_plan::entry_identifier(s);')
            # Inside the filter closure the stock function would consume the
            # enclosing value. Apply the original predicate to the same str.
            seed('label','return '+part('            !s.trim()', '\n        })')+';')
            expr=part('if !watch_families.is_empty() && configuration.as_ref()', ' {\n                    return Err')[3:]
            seed('recommendations','!('+expr+')')
        elif file=='manifest/activities.rs':
            seed('identifier','return exact_plan::entry_identifier(v);')
            seed('label','return '+part('!s.trim()', '\n                .map(str::to_owned)')[:-1]+';')
        path.write_text(text)
    assert seen==entries,(entries-seen,seen-entries)
