"""Observer for the three tests that stop inside exact-plan before origin."""
from pathlib import Path


names=['the_ordinary_core_refuses_a_collection_envelope',
       'a_marker_inside_a_callback_body_is_refused_at_decode',
       'a_put_whose_argument_builds_a_scalar_is_refused_at_decode']

def install(stage,tree):
    # Serialize a *copy* of the candidate at check_decoded, even on refusal.
    # Keep Rust's actual returned Result and unmodified test assertions.
    source=Path('plan/src/collection.rs')
    data=(tree/source).read_text()
    check='        first.check_decoded::<true>(plan, sets)?;'
    start=data.index(check,data.index('    fn encode_with('))
    writer=data[start+len(check):data.index('        Ok(envelope.into_vec())',start)]
    tap='''        let result=first.check_decoded::<true>(plan, sets);
        let thread=std::thread::current();
        if let (Some(dir),Some(name))=(std::env::var_os("EO_CANDIDATES"),thread.name()) {
            let file=match name {
                "'''+names[0]+'''" if result.is_ok()=>Some("ordinary"),
                "'''+names[1]+'''" if result.is_err()=>Some("marker"),
                "'''+names[2]+'''" if result.is_err()=>Some("scalar"),
                _=>None,
            };
            if let Some(key)=file {
                let mut body=body.clone();
'''+writer+'''
                let path=std::path::Path::new(&dir);
                let mut index=0;
                while path.join(format!("{key}-{index}")).exists(){index+=1}
                std::fs::write(path.join(format!("{key}-{index}")),envelope.into_vec()).unwrap();
                std::fs::write(path.join(format!("{key}-{index}.result")),format!("{result:?}")).unwrap();
            }
        }
        result?;'''
    (stage/source).write_text(data[:start]+tap+data[start+len(check):])

def observe(work,tree,stage):
    out=work/'candidates'
    out.mkdir(exist_ok=True)
    for f in out.glob('*'): f.unlink()
    install(stage,tree)
    return out

def snapshots(folder):
    data={}
    for key in ['ordinary-0','marker-0','scalar-0','scalar-1']:
        result=(folder/(key+'.result')).read_text()
        expected='Ok(())' if key.startswith('ordinary') else ('Statement' if key.startswith('marker') else 'Argument')
        assert expected in result,(key,result)
        data[key]=(folder/key).read_bytes().hex()
    assert set(data)=={p.name for p in folder.glob('*') if not p.suffix}
    return data

def program(data):
    import sys
    from vectors import literal
    sys.path.insert(0,str(Path('vendor/plan/codec/oracle').resolve()))
    from source import source
    tests=[]
    for key,value in sorted(data.items()):
        raw=bytes.fromhex(value)
        call='eo_bad_magic(data)' if key.startswith('ordinary') else 'eo_plan_reason(data)=='+('PLAN_REFUSE_STATEMENT' if key.startswith('marker') else 'PLAN_REFUSE_ARGUMENT')
        tests.append(f'''
@export_abi
pub fn test_eo_plan_{key.replace('-','_')}() -> bool:
	let data={literal(raw)}
	return {call}
''')
    return source(Path('oracle/plan_cases.lsrk').read_text()+''.join(tests))
