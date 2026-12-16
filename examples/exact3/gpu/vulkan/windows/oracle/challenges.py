"""Inject independent Rust-answer substitutions into the scratch adapter only."""
import re

def instrument(adapter):
    replacements = {
        'pre_transform': 'super::pre_transform(caps,color)',
        'from_transform': 'super::PresentRotation::from_transform(t).map(|r| [Self::Deg0,Self::Deg90,Self::Deg180,Self::Deg270][r as usize])',
        'chain_extent': '[super::PresentRotation::Deg0,super::PresentRotation::Deg90,super::PresentRotation::Deg180,super::PresentRotation::Deg270][self as usize].chain_extent(size)',
        'shader': 'if stage==0 {super::drawer::PRESENT_VS_SPV.to_vec()} else {super::drawer::PRESENT_FS_SPV.to_vec()}',
    }
    names = re.findall(r'(?m)^ +fn (\w+)\(',adapter)
    assert set(names)==set(replacements)|{'query'}
    for name, expr in replacements.items():
        m=re.search(r'(?m)^( +)fn '+name+r'\(.*?\{\n',adapter)
        end=adapter.index('\n'+m[1]+'}',m.end())
        body=adapter[m.end():end]
        code='let actual=(||{'+body+'\n})();\n'
        code+='if std::env::var("GV_REPLACE").as_deref()==Ok("'+name+'"){'+expr+'}else{actual}'
        adapter=adapter[:m.end()]+code+adapter[end:]
    return adapter,list(replacements)

def challenge(binding):
    for name,body in {
        'gv_windows_rotation': 'if q[1]==0{out_ret=1;}else{q[5]=1;q[7]+=1;}',
        'gv_windows_shader': 'if q.len()>3{q[3]^=1;}',
    }.items():
        pos=binding.index('Ok(out_ret)',binding.index('pub fn '+name+'('))
        binding=binding[:pos]+'if std::env::var_os("GV_CHALLENGE").is_some(){'+body+'}\n'+binding[pos:]
    return binding

def verify(g,scratch,entries):
    import json
    binary=next(m['executable'] for m in map(json.loads,(scratch/'cargo.log').read_text().split('\n\n')[0].splitlines()) if m.get('executable') and m['target']['name']=='gv_windows')
    args=[binary,'--ignored','--exact','windows::isolated::challenge']
    assert '1 passed' in g.run(args,'challenge',env={'GV_CHALLENGE':'1'})
    refused=[]
    for entry in entries:
        log=g.run(args,'replace-'+entry,(101,),{'GV_CHALLENGE':'1','GV_REPLACE':entry})
        assert 'replacement '+entry in log and '1 failed' in log
        refused.append(entry)
    return refused

def compare_source(source):
    # A binding probe toggles one status bit *after* K. The same call is
    # then repeated with the exact reference result substituted instead.
    call='let code = bridge::$call(&mut actual).unwrap();'
    assert source.count(call)==1
    return source.replace(call,call+'''
        if std::env::var("GV_PROBE").as_deref()==Ok(stringify!($call)) {
            let (result,words)=if std::env::var_os("GV_REFERENCE").is_some(){
                (status,&expected)
            }else{(code,&actual)};
            assert_eq!((result,words),(status^1,&expected),"substituted {}",stringify!($call));
            std::process::exit(86);
        }
    ''')

def verify_exports(g,scratch,entries):
    import json
    binary=next(m['executable'] for m in map(json.loads,(scratch/'cargo.log').read_text().split('\n\n')[0].splitlines()) if m.get('executable') and m['target']['name']=='gv_windows')
    cases={}
    for case,line in zip((scratch/'called').read_text().splitlines(),(scratch/'vectors').read_text().splitlines()):
        cases.setdefault(json.loads(line)[0],case)
    assert set(entries)==set(cases)
    for entry in entries:
        args=[binary,'--exact',cases[entry]]
        g.run(args,'probe-'+entry,(86,),{'GV_PROBE':entry})
        log=g.run(args,'substitute-'+entry,(101,),{'GV_PROBE':entry,'GV_REFERENCE':'1'})
        assert 'substituted '+entry in log
    return entries
