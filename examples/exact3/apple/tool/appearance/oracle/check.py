from pathlib import Path
import json, os, platform, re, shutil, struct, subprocess, sys

import providers
root = Path.cwd()
work = Path(os.environ['AT_WORK']).resolve()
tree = work / 'exact3'
rust = Path(os.environ['RUST_TREE']).resolve() if 'RUST_TREE' in os.environ else None
laser = os.environ['LASER']
from host import native_environment
native = native_environment()

def run(args, cwd=work, env=None):
    r = subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f'{args} exit {r.returncode}\n{r.stdout[-2500:]}\n{r.stderr[-3000:]}')
    return r.stdout, r.stderr

def prepare():
    if rust is None or not (rust/'apple/tool/Cargo.toml').is_file(): raise ValueError('RUST_TREE must contain Exact3')
    if rust == tree or rust in tree.parents or tree in rust.parents:
        raise ValueError("scratch and Rust must be separate")
    # Keep published archives outside the copied source set. Refresh from
    # the supplied tree even when a previous run left a scratch checkout.
    shutil.copytree(rust,tree,dirs_exist_ok=True,ignore=lambda p,names:
                    {'.git','target'} if Path(p)==rust else set())
    if not (tree/'.git').exists(): run(['git','init','-q'],tree)
    from integrate import restore
    restore()
    examples = tree/'apple/tool/examples'
    examples.mkdir(exist_ok=True)
    tests = rust/'apple/tool/tests'
    for path in [work/'needles.in',Path('oracle/contract.rs')]:
        shutil.copyfile(path,examples/path.name)
    import prepare as inputs
    inputs.extract(tests,examples)
    style = (tests/'text_styles.rs').read_text()
    snippet = style[style.index('const TEXT:'):style.index('fn fixture(')].replace('#[test]','')
    for anchor, var in [('assert!(compare(&good)', 'good'), ('assert!(compare(&row)', 'row'),
                        ('assert_eq!(\n        style_mismatches(&missing)', 'missing')]:
        assert snippet.count(anchor)==1
        snippet=snippet.replace(anchor,'observe(&'+var+');\n    '+anchor)
    (examples/'style.in').write_text(snippet)
    shutil.copyfile('oracle/harvest.rs',examples/'appearance_oracle.rs')

def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s)+'"'

def bits(n):
    if type(n) not in (float,int): return 'f64_from_bits(0x7ff8000000000000)'
    return 'f64_from_bits(0x'+struct.pack('>d',n).hex()+')'

def assertion(row):
    op=row[0]
    if op=='clamp':
        return f'at_appearance_clamp(baseline: f64_from_bits({row[1]}), height_bits: {row[2]})=={row[3]}'
    if op=='radius':
        return f'at_appearance_radius(first: {row[1]}.0, bordered: {row[2]}.0, restored: {row[3]}.0, removed: {row[4]}.0, circular: {str(bool(row[5])).lower()})=={row[6]}'
    if op=='observe':
        _,mode,seed,comparisons,failures,message,expected,name=row
        return f'at_appearance_observe(mode: {mode}, seed: {seed}, comparisons: {comparisons}, failures: {failures}, failure: {literal(message.encode())})=={str(expected).lower()}'
    if op=='colour':
        return f'at_appearance_colour(stage: {row[1]}, system_dark: {str(row[2]).lower()}, field: {row[3]})=={row[4]}'
    if op=='reference':
        return f'at_appearance_reference(state: {row[1]}, slot: {row[2]})=={((row[4] or 0)<<8)|row[5]}'
    if op=='blur':
        return f'at_appearance_blur(attempt: {row[1]}, sharp: {row[2]}, gray: {row[3]}, blurred: {row[4]})=={row[5]}'
    if op=='raster':
        from pixel import raster_call
        return raster_call(row)
    if op=='corner':
        from pixel import corner_call
        return corner_call(row)
    if op=='plan':
        _,name,bindings,appearance,effects,refusals=row
        data=literal(bindings)
        return f'at_selection_appearance({data})=={str(appearance).lower()} and at_selection_appearance_effects({data})=={str(effects).lower()}'
    if op=='plain':
        _,rgb,width,height,channels,x,y,w,h,present=row
        return f'at_appearance_plain(rgb: {literal(rgb)}, width: {width}, height: {height}, channels: {channels}, x: {x}, y: {y}, w: {w}, h: {h})=={int(present)}'
    if op=='census':
        return f'at_appearance_census({literal(row[1])})=={row[2]}'
    if row[0]=='contract':
        return f'at_appearance_contract({literal(row[1].encode())})=={row[2]}'
    op,v,want,names=row
    assert op=='style'
    fields='weight expectedWeight alignment expectedAlignment kernelWidth labelWidth expectedWidth expectedFrameWidth'
    args = [bits(v.get(k)) for k in fields.split()]
    t,e=v.get('text'),v.get('expectedText')
    args += [str('expectedFrameWidth' in v).lower(), str(isinstance(t,str) and isinstance(e,str)).lower()]
    args += [literal(s.encode() if isinstance(s,str) else b'') for s in [t,e]]
    labels='weight wanted alignment align kernel label width frame has_frame has_text text expected'
    return 'at_appearance_style('+', '.join(k+': '+a for k,a in zip(labels.split(),args))+')=='+str(want)

def source():
    return providers.base()+providers.math()+providers.selection()+providers.devices()+'\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())

def replay(rows):
    from video import video_check
    tests=[]
    for i,row in enumerate(rows):
        body=video_check(row) if row[0]=='video' else '\tfacets fuel\n\treturn '+assertion(row)+'\n'
        tests.append(f'\n@export_abi\npub fn test_at_appearance_{i}() -> bool:\n'+body)
    return ''.join(tests)

def build(name, options):
    args=['build',name,'--release','--lean']+options
    a,b=run([laser]+args,env=native)
    m=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',a+b)
    if not m: raise RuntimeError(a+b)
    passed,total=[int(n) for n in m.groups() if n]
    return dict(command='laser '+' '.join(args),approved=passed,residual=total-passed)

def main():
    mode=sys.argv[1:]
    if mode not in ([],['build'],['record'],['bench'],['verify']):
        raise SystemExit('usage: ./check.sh [build|verify|bench|record]')
    import collections,hashlib
    pin=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    for local,src in [('base/text','text'),('vector/vendor/libm/roots','libm/roots'),('vector/vendor/libm/cube','libm/cube')]:
        newest=sorted(Path('../../../base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
        assert Path('../vendor/'+local+'.lsrk').read_bytes()==(newest/(src+'.lsrk')).read_bytes()
    print('Shared base providers match',newest.name,flush=True)
    vectors=Path('oracle/vectors.jsonl')
    version=run([laser,'--version'])[0].strip()
    compiler=re.search(r'git=([a-f0-9]+)',version)[1]
    if compiler!=os.environ['K_PIN']: raise RuntimeError(version)
    evidence=dict(compiler_pin=compiler,laser=version,rust_pin=os.environ['EXACT3_PIN'],host=platform.platform())
    if mode!=['build']:
        evidence['rustc']=run(['rustc','--version'])[0].strip()
        if not evidence['rustc'].startswith('rustc '+os.environ['RUSTUP_TOOLCHAIN']+' '):
            raise RuntimeError(evidence['rustc'])
    program=source()
    (work/'appearance.lsrk').write_text(program)
    evidence['native']=build('appearance.lsrk',['--static-lib','libappearance.a','--emit-abi','abi'])
    if mode==['bench']:
        from pixel import bench
        bench()
        return
    if mode!=['build']:
        from pixel import pixels
        corners,evidence['libm']=pixels()
        from video import video
        layouts=video()
        from apple import probes
        observations,evidence['apple']=probes()
        if observations is None:
            observations=[r for r in map(json.loads,vectors.read_text().splitlines()) if r[0] in ('clamp','radius')]
        prepare()
        cmd='cargo run --offline --locked -p exact-apple-tool --example appearance_oracle'
        data=run(cmd.split(),tree)[0]
        if layouts is None:
            layouts=[r for r in map(json.loads,vectors.read_text().splitlines()) if r[0]=='video']
            evidence['swift']='not run on this host, replaying committed Swift outputs'
        else:
            evidence['swift']=dict(command='xcrun swiftc video.swift -o video && ./video',rows=len(layouts))
        data+=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in layouts+corners+observations)
        if mode==['record']:
            vectors=work/'vectors.jsonl'
            vectors.write_text(data)
        if vectors.read_text()!=data: raise RuntimeError('oracle vectors differ')
        evidence['harvest']=cmd
    rows=list(map(json.loads,vectors.read_text().splitlines()))
    extra='\n'.join(p.read_text() for p in sorted(Path('oracle').glob('*.lsrk')))
    count=len(rows)+extra.count('pub fn test_')
    (work/'cases.lsrk').write_text(program+replay(rows)+extra)
    report=json.loads(run([laser,'test','cases.lsrk','--json'],env=native)[0])
    assert report['ok'] and report['passed']==count and len(report['entries'])==1
    entry=report['entries'][0]
    assert entry['status']=='complete' and entry['path']=='cases.lsrk'
    assert len(entry['tests'])==count and all(t['status']=='passed' for t in entry['tests'])
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    evidence['replay']=dict(command='laser test cases.lsrk --json',passed=report['passed'],arms=report['arms'])
    evidence['wasm']=build('cases.lsrk',['--target=wasm32','-o','cases.wasm'])
    run(['node',root/'../oracle/wasm.js','cases.wasm',str(count)])
    evidence['wasm']['passed']=count
    if mode!=['build']:
        for f in ['generated.rs','contract.rs']: shutil.copyfile('oracle/'+f,work/f)
        examples=tree/'apple/tool/examples'
        kinds=(examples/'paint.in').read_text().split('fn violations')[0]
        controls=(examples/'controls.in').read_text().split('let cases = ',1)[1].split('];',1)[0]
        (work/'expectations.in').write_text(kinds+'const CASES:&[(&str,&str)]=&'+controls+'];\n')
        run(['rustc','--edition=2021','-O','generated.rs','-L','.','-l','static=appearance'])
        evidence['generated_contract_valid_broken_non_utf8']=json.loads(run(['./generated'])[0])
        total=sum(evidence['generated_contract_valid_broken_non_utf8'])
        evidence['generated']=dict(command='rustc --edition=2021 -O generated.rs -L . -l static=appearance && ./generated',
                                   per_entry={k:total for k in ['contract','observe','style','census','plain','raster']})
    evidence['compiler_sha256']=pin
    evidence['vectors']=collections.Counter(r[0] for r in rows)
    evidence['source_sha256']=hashlib.sha256(program.encode()).hexdigest()
    evidence['vector_sha256']=hashlib.sha256(vectors.read_bytes()).hexdigest()
    evidence['base_snapshot']=newest.name
    evidence['wasm']['runtime']='node ../oracle/wasm.js cases.wasm '+str(count)
    if mode!=['build']:
        import surveys
        evidence['mutations']=surveys.verify(rows)
    print(evidence,flush=True)
    if not mode:
        import integrate
        if platform.system()=='Darwin':
            from apple import hit_probe
            evidence['hit_probe']=hit_probe()
        evidence['combined']=integrate.combined_graph()
        evidence['integration']=integrate.integrated()
    assert hashlib.sha256(Path(laser).read_bytes()).hexdigest()==pin
    output=work/('evidence.json' if not mode else mode[0]+'-evidence.json')
    output.write_text(json.dumps(evidence,indent=2)+'\n')
    print('Wrote',output,flush=True)
    if not mode and evidence['integration'].get('prebuild',{}).get('exit'):
        raise SystemExit('Simulator catalogue prebuild failed')

if __name__=='__main__': main()
