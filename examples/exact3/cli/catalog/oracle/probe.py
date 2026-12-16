"""Demand a changed native result at every typed catalog adapter entry."""
from pathlib import Path
import re
import json

# Change only the return channel. The real K call still executes. The
# alternate channel is a well-formed Outcome with a unique sentinel.
MARKER = b'"catalog-probe"'
PACKET = bytes(4)+len(MARKER).to_bytes(4,'little')+MARKER+bytes(4)


def typed(oracle,run):
    trial=(oracle/'trial.rs').read_text()
    # Rust module paths are relative to the temporary source.
    source=trial[:trial.index('mod catalog {')].replace('"../../', '"'+str(oracle.parents[1])+'/')
    controls=[]
    entries=[]
    for module in ['schema','catalog']:
        src=(oracle/'adapter'/(module+'.rs')).read_text()
        matches=list(re.finditer(r'(?m)^pub fn (\w+)\(([^\n]+?)\) -> ([^{]+)\{',src))
        for m in reversed(matches):
            name=m[1]
            response=m[3].strip()=='Outcome'
            entries.append(name)
            raw=list(PACKET if response else MARKER)
            call=src.index('k::xcli_'+name+'(',m.end())
            end=src.index('.unwrap();',call)+len('.unwrap()')
            src=src[:call]+'{ let size='+src[call:end]+f''';
                if size >= 0 {{
                    let bytes: &[u8]=&{raw};
                    dst[..bytes.len()].copy_from_slice(bytes);
                    bytes.len() as i64
                }} else {{ size }}
            }}'''+src[end:]
            if response:
                verb='ops' if name=='operations' else name
                control=f'''
            let (op,r)=exact_cli::parse::parse(&g,&["{verb}".to_string()],Path::new(".")).unwrap();
            assert_eq!(catalog::{name}(&r).result, marker);
            assert_ne!((op.handler)(&r).result, marker);'''
            else:
                if name=='row':
                    rust='(op.handler)(&req).result["operations"][0].clone()'
                else:
                    rust=f'exact_cli::schema::{name}(first)'
                control=f'''
            assert_eq!({module}::{name}(first),marker);
            assert_ne!({rust},marker);'''
            controls.append(control)
        source+='\nmod '+module+' {\n'+src+'\n}\n'
    assert sorted(entries)==['explain','help','input','operations','output','row','version']
    source+='''fn main(){
        let g=exact_cli::grammar();
        let first=&g.ops[0];
        let (op,req)=exact_cli::parse::parse(&g,&["ops".to_string()],Path::new(".")).unwrap();
        let marker=serde_json::json!("catalog-probe");
    '''+'\n'.join(controls)+'\n}\n'
    path=run.work/'probe.rs'
    path.write_text(source)
    run.link(path,'probe','-L','.','-lstatic=manual')
    run.run(run.work/'probe')
    return sorted(entries)
