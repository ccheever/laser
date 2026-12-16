"""Rebuild the public adapter in scratch with counters at the native symbols.
Each case gets an independent executable returning the unmodified Rust answer.
"""
from pathlib import Path
import json,re,shutil
from collections import Counter

def instrument(run,work,dst,numbers):
    effects={
        'fx_generation_edit':'g[0]^=1;', 'fx_emit':'g[0]^=1;',
        'fx_admission':'out_ret=0;', 'fx_entry':'out_ret=0;',
        'fx_query':'dst[14]^=1;', 'fx_particle':'dst[13]^=1;',
        'fx_request':'out_ret=0;', 'fx_at':'out_ret=32;',
        'fx_visible':'out_ret=0;', 'fx_records':'out_ret+=1;',
        'fx_words':'out_ret+=1;',
        'append_row':'arg_meta[5]^=1;', 'generation_deadline':'arg_dst[0]^=1;',
        'frame_runs':'arg_dst.fill(0);', 'publish':'arg_dst[0]^=1;',
        'change':'arg_image.copy_from_slice(&saved); return Ok(false);',
    }
    for name in ('fx_complete','fx_payload','fx_trail','fx_trail_of','fx_entry_payload',
                 'fx_look','fx_pack','fx_earlier','fx_compact'):
        effects[name]='dst[0]^=1;'
    for module,base in [('abi','native/fx'),('store','store/store')]:
        path=dst/(module+'.rs')
        body=path.read_text()
        c=(work/(base+'.c')).read_text()
        for name,index in numbers.items():
            owner=not name.startswith('fx_')
            if owner!=(module=='store'): continue
            pattern=r'(?ms)^([ ]*)pub fn (?:r#)?'+name+r'\([^\n]*?\) -> Result<(\w+), \w+> \{.*?^\1\}'
            m=re.search(pattern,body)
            assert m,name
            fn=m[0]
            symbol='laser_'+name
            if owner:
                method=re.search(r'unsafe \{ (method\d+)\(',fn)[1]
                symbol=re.search(r'link_name = "(\w+)"\] fn '+method+r'\(',body)[1]
            c,n=re.subn(r'(?m)^uint(?:32|64)_t '+symbol+r'\([^;\n]*\) \{',
                lambda hit:hit[0]+f' fx_observed({index});',c)
            assert n==1,(name,symbol)
            marker='status((pair >> 32) as u32)?;' if owner else 'LaserError::from_status(st)?;'
            assert fn.count(marker)==1,name
            change=effects.get(name)
            if name=='change':
                fn=fn.replace('let pair =','let saved=arg_image.to_vec(); let pair =')
            if change is None:
                if owner: change='return Ok(false);'
                elif m[2]=='f32': change='out_ret=f32::from_bits(out_ret.to_bits()^1);'
                elif m[2]=='bool': change='out_ret=!out_ret;'
                else: change='out_ret^=1;'
            fn=fn.replace(marker,marker+f' if crate::perturb({index}) {{ {change} }}')
            body=body[:m.start()]+fn+body[m.end():]
        path.write_text(body)
        (work/(module+'_guard.c')).write_text('#include <stddef.h>\nextern void fx_observed(size_t);\n'+c)
        run('clang','-O1','-ffp-contract=off','-std=c11','-I'+str(Path(base).parent),
            '-c',module+'_guard.c','-o',module+'_guard.o')

def bindings(dst):
    names=set()
    owner=set(re.findall(r'pub fn r#(\w+)\(', (dst/'store.rs').read_text()))
    for file in ('definition','effect','look','history','minify'):
        code=(dst/(file+'.rs')).read_text()
        names.update(re.findall(r'\b(?:text_)?abi::(fx_\w+)\(',code))
        names.update(n for n in re.findall(r'\.(\w+)\(',code) if n in owner)
    assert owner<=names
    return names

def flags(run,game):
    messages=run('cargo','build','--message-format=json','--offline','--locked','--release',
                 '-p','exact-game-fx','-p','exact-game-core','-p','exact-game-math','-p','exact-game-asset',cwd=game)
    dirs=set()
    libs={}
    for line in messages.splitlines():
        m=json.loads(line)
        if m['reason']!='compiler-artifact': continue
        for f in map(Path,m['filenames']):
            if f.suffix in ('.rlib','.so','.dylib'): dirs.add(f.parent)
            if f.suffix=='.rlib': libs[m['target']['name']]=f
    return ['rustc','--edition=2021','-Awarnings',
            *[s for d in sorted(dirs) for s in ('-L',f'dependency={d}')],
            *[s for n in ('core','math','asset') for s in ('--extern',f'exact_game_{n}={libs["exact_game_"+n]}')]]

def check_entries(run,root,game,work,section):
    dst=work/'guard'
    src=work/'overlay/game/fx/src'
    shutil.copytree(src,dst,dirs_exist_ok=True)
    (dst/'lib.rs').write_text((src/'lib.rs').read_text()+'\n'+(root/'oracle/watch.rs').read_text())
    for name in ('routes','guard'):
        shutil.copy(root/f'oracle/{name}.rs',work)
    routes={}
    for key,targets in re.findall(r'probe!\(\s*(\w+),\s*\[([^]]+)\]',(work/'routes.rs').read_text()):
        assert key not in routes
        routes[key]=re.findall(r'\w+',targets)
    # Enumerate every public runtime method, plus trait implementations,
    # private frame validation and both derived history Clone implementations.
    declared=Counter()
    for module in ('definition','effect','look','history','minify'):
        code=(dst/(module+'.rs')).read_text()
        declared.update(re.findall(r'(?m)^\s*pub fn (\w+)',code))
        declared.update(re.findall(r'(?m)^\s*fn (default|regions|compile|valid)\([^\n]*\{',code))
    declared['clone']=len(re.findall(r'#\[derive\(Clone, Debug\)\]\s*pub struct (?:Ring|TrailPoints)\b',
                                    (dst/'history.rs').read_text()))
    probes=Counter(next((n for n in sorted(declared,key=len,reverse=True)
                         if k==n or k.endswith('_'+n)),None) for k in routes)
    assert declared==probes,(declared-probes,probes-declared)
    names=bindings(dst)
    # This one export only runs in an unchecked-overflow build.
    covered=set(sum(routes.values(),[]))|{'fx_wrapped_tick'}
    assert covered==names,covered^names
    numbers={n:i for i,n in enumerate(sorted(names),1)}
    instrument(run,work,dst,numbers)
    base=flags(run,game)
    args=base+['-C','debug-assertions=yes','-C','overflow-checks=yes']
    for lib,path in [('fx_reference',game/'fx/src/lib.rs'),('fx_candidate',dst/'lib.rs')]:
        run('env','CARGO_PKG_NAME=exact-game-fx',*args,'--crate-type=rlib','--crate-name',lib,path)
    run(*args,'--crate-type=rlib','--crate-name','fx_guard','--extern','fx_reference=libfx_reference.rlib',
        '--extern','fx_candidate=libfx_candidate.rlib','guard.rs')
    driver=base+['-L','dependency=.','--extern','fx_guard=libfx_guard.rlib',
        '-C','link-arg=abi_guard.o','-C','link-arg=store_guard.o']
    tests={k:'"'+k+'",&'+str([numbers[n] for n in v]) for k,v in routes.items()}
    (work/'control.rs').write_text('fn main(){std::panic::set_hook(Box::new(|p|eprintln!("{p}")));\n'+
        ''.join(f'assert!(fx_guard::check({call},|_,x|x)); println!("{key}");\n' for key,call in tests.items())+'}')
    run(*driver,'control.rs','-o','control')
    passed=run('./control').splitlines()
    assert passed==list(tests)
    print('adapter control passed',len(passed),'entries',flush=True)
    section['overflow_modes']=modes(run,root,game,work,base,dst,numbers)
    section['audit_substitutions']=audited_fallbacks(run,game,work,dst,args,driver,tests)
    refused=[]
    for key,call in tests.items():
        # Force this entry to discard its result even after making the K call.
        # Link one small executable per fault against the same three rlibs.
        fault='fallback_'+key+'.rs'
        (work/fault).write_text('fn main(){'+
            f'if !fx_guard::check({call},|entry,_|fx_guard::rust_answer(entry))'+
            '{println!("refused");std::process::exit(1)}}')
        run(*driver,fault,'-o','fallback')
        assert run('./fallback',reject=True).strip()=='refused',key
        refused.append(key)
    section['entry_controls']=dict(routes=routes,entries=len(passed),refused=len(refused),
        bindings=sorted(names),changed_responses=sum(map(len,routes.values())))
    print('per-entry Rust answers refused',len(refused),'of',len(passed),flush=True)

def modes(run,root,game,work,base,dst,numbers):
    results={}
    for debug,overflow,expected in [('no','yes','panic'),('yes','no','wrap')]:
        flags=['-C','debug-assertions='+debug,'-C','overflow-checks='+overflow]
        for lib,path in [('fx_reference',game/'fx/src/lib.rs'),('fx_candidate',dst/'lib.rs')]:
            run('env','CARGO_PKG_NAME=exact-game-fx',*base,*flags,'--crate-type=rlib','--crate-name',lib,
                path,'-o',f'lib{lib}_mode.rlib')
        run(*base,*flags,'--extern','fx_reference=libfx_reference_mode.rlib',
            '--extern','fx_candidate=libfx_candidate_mode.rlib',root/'oracle/overflow.rs',
            '-C','link-arg=abi_guard.o','-C','link-arg=store_guard.o','-o','overflow')
        result,count=run('./overflow',str(numbers['fx_wrapped_tick'])).split()
        assert result==expected and int(count)>0
        results[overflow]=dict(debug_assertions=debug,deadline=result,cases=int(count))
    return results

def audited_fallbacks(run,game,work,dst,args,driver,tests):
    # Reproduce A1 and A2 inside the actual adapter, without changing its
    # consumers. Only the receiver spelling changes in the private A2 helper.
    sources=game/'fx/src'
    original=(sources/'history.rs').read_text()
    admit=original[original.index('pub fn admit('):].split('\n}',1)[0]+'\n}'
    frames=(sources/'frames.rs').read_text().split('fn regions_valid(self, cells: u32) -> bool {',1)[1].split('\n    }',1)[0]
    valid='fn valid(row: Named, cells: u32) -> bool {'+frames.replace('Self::Framed','Definition::Framed').replace('= self {','= row.definition {')+'\n}'
    rejected=[]
    for name,file,replacement in [('admit','history.rs',admit),('valid','effect.rs',valid)]:
        path=dst/file
        code=path.read_text()
        start=code.index(replacement.split('{')[0])
        end=code.index('\n}',start)+2
        try:
            path.write_text(code[:start]+replacement+code[end:])
            run('env','CARGO_PKG_NAME=exact-game-fx',*args,'--crate-type=rlib','--crate-name',
                'fx_candidate',dst/'lib.rs','-o','libfx_candidate_fault.rlib')
            run(*args,'--crate-type=rlib','--crate-name','fx_guard','--extern','fx_reference=libfx_reference.rlib',
                '--extern','fx_candidate=libfx_candidate_fault.rlib','guard.rs','-o','libfx_guard_fault.rlib')
            (work/'fault.rs').write_text('fn main(){'+f'fx_guard::skipped({tests[name]});'+'}')
            run(*[arg.replace('fx_guard=libfx_guard.rlib','fx_guard=libfx_guard_fault.rlib') for arg in driver],
                'fault.rs','-o','fault')
            assert run('./fault',reject=True).strip()==name+' matched without native calls'
            rejected.append(name)
        finally:
            path.write_text(code)
    return rejected
