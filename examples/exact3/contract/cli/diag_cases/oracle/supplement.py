"""Issue later diagnostics inputs independently from stock failures."""
import re
def probes(src,group):
    tests=[]
    def case(prefix):
        return src.split('fn '+prefix,1)[1].split('\n}',1)[0].split('{',1)[1]
    if group=='it/diagnostics/authored':
        b=case('authored_refusals')
        body='let says=|src:&str,_id:&str,_message:&str|{let _=crate::entry::compile(src);};\n'
        body+=b[b.index('let reads ='):b.index('let (id, message) = idiom(')].replace('refused(&format!', 'crate::entry::compile(&format!')
        tests.append(('probe_authored',body+'let _=idiom(call);}'))
    if group=='it/diagnostics':
        b=case('unknown_types_list')
        body=b[:b.index('let expected =')]+'''
            let _=app.run(&[root.to_str().unwrap(), "--json"]);
            let _=app.run(&[root.to_str().unwrap()]);
            app.write("lib/model.contract",&source.replace("Contcat","Contact"));
            let _=app.run(&[root.to_str().unwrap(),"--json"]);
        '''
        tests.append(('probe_import',body))
        b=case('type_choices_follow')
        body=b[:b.index('let error =')]+'let _=crate::entry::compile_path(&root);}\n'
        for line in b[b.index('let error ='):].splitlines():
            if 'let root = app.write(' in line:
                body+=line+'\n let _=crate::entry::compile_path(&root);\n'
        tests.append(('probe_types',body))
        b=case('path_guidance_keeps')
        literal=b.split('assert!(crate::entry::compile(')[1].split(')\n')[0]
        tests.append(('probe_local_path','let _=crate::entry::compile('+literal+');'))
    if group=='it/lint':
        tests.append(('probe_app_list','''
            let apps=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps");
            let mut paths=std::fs::read_dir(apps).unwrap().map(|e|e.unwrap().path().join("app.contract")).collect::<Vec<_>>();
            paths.sort();
            for p in paths {
                if let Ok(src)=std::fs::read_to_string(&p) {let _=crate::entry::parse(&src);}
            }'''))
        b=case('a_refused_member')
        tests.append(('probe_first_component',b[b.index('let first ='):b.index('let first =')+b[b.index('let first ='):].index('let ids:')]+'''
            let _=compile_all("first",first);'''))
    if group=='it/spelling':
        b=case('review_cases_values')
        body=b[:b.index('// A reference')].replace('let e = refusal(&src);','let _=crate::entry::compile(&src);')
        body='\n'.join(l for l in body.splitlines() if 'assert!(e.contains' not in l)
        tests.append(('probe_spellings',body))
    for name,body in tests:
        src+='\nfn '+name+'(){\n'+body+'\n}\n'
    return [name for name,_ in tests],src
