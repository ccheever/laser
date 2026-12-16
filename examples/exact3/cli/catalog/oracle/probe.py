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


def build_answers(oracle, run):
    """Replace each K return channel separately in a private host executable."""
    import os
    import subprocess
    from tables import fixtures
    work=run.work
    src=(oracle/'adapter/build.rs').read_text()
    calls=re.findall(r'k::(xcli_\w+)\(',src)
    assert sorted(calls)==['xcli_build_table','xcli_git_text','xcli_metadata']
    probe=work/'build_probe.rs'
    case=work/'probe-table'
    (case/'tables').mkdir(parents=True)
    (case/'.git/refs/heads').mkdir(parents=True)
    (case/'.git/objects').mkdir()
    (case/'.git/HEAD').write_text(os.environ['EXACT3_PIN']+'\n')
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(case),OUT_DIR=str(case),GIT_CEILING_DIRECTORIES=str(work))
    for key in ('GIT_DIR','GIT_WORK_TREE'):
        env.pop(key,None)
    os.environ['XCLI_BINDINGS']=str(work/'abi/manual.rs')
    # Every probe changes just one byte of a successful reply. The metadata
    # packet starts with the action, which must still reach the terminal arm.
    for fn in calls:
        start=src.index('k::'+fn+'(')
        end=src.index('.unwrap()',start)+len('.unwrap()')
        change={'xcli_metadata':'if n>4 && dst[..4]==[0;4] { dst[4]^=1; }',
                'xcli_git_text':'if n>0 { dst[0]^=1; }',
                'xcli_build_table':'if n>4 { dst[4]^=1; }'}[fn]
        probe.write_text(src[:start]+'{ let n='+src[start:end]+'; '+change+' n }'+src[end:])
        run.run('rustc','--edition=2021','-Awarnings','-O',probe,'-L','.',
                '-lstatic=manual','-o','changed')
        for name,raw,_ in fixtures(b''):
            if name not in ('minimum','syntax','negative'): continue
            (case/'tables/operations.toml').write_bytes(raw)
            def observe(binary):
                out=case/'table.rs'
                out.unlink(missing_ok=True)
                proc=subprocess.run([binary],cwd=case,env=env,capture_output=True)
                assert proc.returncode==(0 if name=='minimum' else 1),proc.stderr
                return proc.stdout,proc.stderr,out.read_bytes() if out.exists() else None
            expected=observe(Path((work/'rust-builder').read_text()))
            assert observe(work/'compile-table')==expected,(name,fn)
            assert observe(work/'changed')!=expected,(name,fn)
    return calls


def schema_panics(oracle,run):
    # The original binary uses panic=abort. Run both bridges with the same
    # exit hook as invalid.rs so the process returns the exact panic payload.
    import refusals
    trial=(oracle/'trial.rs').read_text()
    head=trial[:trial.index('mod catalog {')].replace('"../../','"'+str(oracle.parents[1])+'/')
    tail=(oracle/'invalid.rs').read_text().replace('operation, schema, spec::OpSpec','operation, spec::OpSpec')
    src=(oracle/'adapter/schema.rs').read_text()
    original=(oracle/'invalid.json').read_text()
    count=0
    for mutate in [False,True]:
        if mutate:
            i=src.index('k::xcli_schema_error(')
            j=src.index('.unwrap()',i)+len('.unwrap()')
            src=src[:i]+'{ let n='+src[i:j]+'; if n>0 { dst[n as usize - 1]^=1; } n }'+src[j:]
        path=run.work/'failure_probe.rs'
        path.write_text(head+'\nmod schema {\n'+src+'\n}\n'+tail)
        run.link(path,'failure_probe','-L','.','-lstatic=manual')
        actual=refusals.capture_invalid(run.work/'failure_probe')
        if not mutate:
            assert actual==original
        else:
            assert len(json.loads(actual))==len(json.loads(original))
            for changed,rust in zip(json.loads(actual),json.loads(original)):
                assert changed[:3]==rust[:3] and changed[3]!=rust[3]
                count+=1
    return count
