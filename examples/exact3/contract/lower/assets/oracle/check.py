from pathlib import Path
import collections, csv, hashlib, json, os, platform, re, shutil, subprocess, sys
oracle=Path(__file__).resolve().parent
src=oracle.parent
env=os.environ
tree=Path(env["RUST_TREE"]).resolve() if env.get("RUST_TREE") else None
lower=tree/"contract/lower/src" if tree else None
target=Path(env["CARGO_TARGET_DIR"]).resolve()
work=target/"lower-assets"
work.mkdir(parents=True,exist_ok=True)
env["TMPDIR"]=str(work)
laser=env["LASER"]
mode=sys.argv[1:]
commands=[]
def portable(arg):
    s=str(arg)
    for root,name in [(laser,"LASER"),(work,"WORK"),(target,"CARGO_TARGET_DIR"),(tree,"RUST_TREE"),(oracle,"ORACLE")]:
        if root: s=s.replace(str(root),"$"+name)
    return s

def run(*args,log="check",cwd=work,fail=False,stdin=None):
    p=subprocess.run(args,cwd=cwd,input=(work/stdin).read_text() if stdin else None,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    cmd=dict(log=log,cwd=portable(cwd),argv=list(map(portable,args)),exit=p.returncode)
    if stdin: cmd['stdin']=stdin
    if env.get('ASSET_SKIP'): cmd['ASSET_SKIP']=env['ASSET_SKIP']
    if env.get('ASSET_CORRUPT'): cmd['ASSET_CORRUPT']=env['ASSET_CORRUPT']
    if env.get('ASSET_TRACE'): cmd['ASSET_TRACE']=portable(env['ASSET_TRACE'])
    commands.append(cmd)
    (work/(log+".log")).write_text(p.stdout)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:])
        sys.exit(f"{log} exit {p.returncode}")
    return p.stdout

def ledger():
    def rows(path):
        with path.open() as f:
            return list(csv.DictReader(f))
    own=rows(src/'coverage.csv')
    counted=collections.Counter(row.get('rust_path') for file in src.parent.rglob('coverage.csv') for row in rows(file))
    lengths={}
    for row in own:
        path=row['rust_path']
        assert counted[path]==1,(path,counted[path])
        lengths[path]=(tree/path).read_bytes().count(b'\n')
        assert lengths[path]==int(row['rust_lines']),path
    return lengths

def inputs():
    s=(lower/"font_axes.rs").read_text()
    shutil.copy(lower/"font_axes.rs",work)
    cases=s[s.index("    fn font("):s.index("    #[test]")]
    tests=s[s.index("    #[test]"):]
    cases+='fn original() {\n'+tests[tests.index("let bytes"):tests.index("assert_eq!")]+ 'probe(&bytes);\n'
    for b in re.findall(r'assert_eq!\(read\((.+?)\), Axes::default',tests)[:2]:
        cases+=f'probe({b});\n'
    cases+=tests[tests.index("let mut truncated"):tests.index("assert_eq!(read(&truncated")]+ 'probe(&truncated);\n}\n'
    (work/"inputs.rs").write_text(cases)
    shutil.copy(oracle/"axes.rs",work)

def lit(x):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in bytes.fromhex(x))+'"'

def replay(raw):
    cases=collections.defaultdict(list)
    for line in raw.splitlines():
        tag,*a=line.split('\t')
        if tag=="axes":
            args=[lit(a[0]),*a[1:]]
            labels="s m a b c d"
        else:
            labels,binary={
                "confined":("missing dangling real expected size",[2]),
                "family":("s code result raw",[0,2,3]),"faces":("raw want",[0,1]),
                "missing_case":("target sf role others want",range(5)),
                "fontdecl":("s supplied format_error want",[0,3]),
                "sounddecl":("s supplied format_error want",[0,3]),
                "role":("s want",[0]),
                "draw":("name sf svg want step",[0,4]),"targets":("s text raw",range(3)),
                "form":("sf view path svg want",range(5)),
                "svg":("s view path odd why fix error",[0,1,2,4,5,6]),
                "wav":("s frames rate channels why digest",[0,4]),
                "path":("s outside path why portable",[0,3]),
                "raster":("s yes",[0]),"hint":("name id",[0]),
                "value":("prop allowed raw expr why",range(5)),
                "tag":("tag name why",range(3)),
                "color":("s raw want",range(3)),
                "colorerr":("attr missing why",[0,2]),
            }[tag]
            if tag=="wav": a[-1]=lit(a[-1].encode().hex())
            args=[lit(x) if i in binary else x for i,x in enumerate(a)]
        assert len(labels.split())==len(args)
        call=', '.join(f'{k}: {v}' for k,v in zip(labels.split(),args))
        cases[tag].append('  if not cl_assets_'+tag+'('+call+'): return false\n')
    body=(oracle/"window_cases.lsrk").read_text()+(oracle/"plan_cases.lsrk").read_text()+(oracle/"doc_cases.lsrk").read_text()+(oracle/"replay.lsrk").read_text()+(oracle/"limits.lsrk").read_text()
    for tag,group in cases.items():
        step=1 if tag=="svg" else 8
        for i in range(0,len(group),step):
            body+=f'\n@export_abi\npub fn test_cl_assets_{tag}_{i}() -> bool:\n  facets no_gc, fuel\n'
            body+=''.join(group[i:i+step])+'  return true\n'
    return body,{k:len(v) for k,v in cases.items()}

from join import join
from harvest import harvest
from faults import reject
from integrate import integrate,guard
from generate import generate

def main():
    if mode==['mutate']:
        import runpy
        sys.argv=sys.argv[:1]
        runpy.run_path(str(oracle/'mutate.py'))
        return
    assert mode in ([],['k-only'],['replay'],['harvest'],['bench']),mode
    source=join()
    (work/"assets.lsrk").write_text(source)
    rawfile=oracle/"vectors.tsv"
    if mode==["replay"]:
        (work/"suite.lsrk").write_text(source+replay(rawfile.read_text())[0])
        run(laser,'test','suite.lsrk',log='replay')
        return
    if not mode:
        guard(oracle)
        lengths=ledger()
    if mode!=['k-only']: inputs()
    if mode not in (['bench'],['k-only']):
        run('rustc','--edition=2024','-O','axes.rs',log='compile')
        raw=run('./axes',log='vectors')
        raw+=harvest(lower,work,oracle,target,run,tree)
        if mode==['harvest']:
            (work/'vectors.tsv').write_text(raw)
            print('Reference vectors written to',work/'vectors.tsv')
            return
        assert rawfile.read_text()==raw, "oracle drift"
    verify=run(laser,'verify','assets.lsrk','--lean',log='verify')
    n,m=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',verify).groups())
    print(n,'Lean approved,',m-n,'residual',flush=True)
    build=['build','assets.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libassets.a']
    run(laser,*build,log='native')
    if mode==['k-only']: return
    if mode==['bench']:
        shutil.copy(work/'abi/assets.rs',work/'ffi.rs')
        run('rustc','--edition=2024','-O','axes.rs','--cfg','bench','-L.','-lstatic=assets',log='bench_compile')
        # Locate the external time utility on PATH, with the native flags.
        timer=shutil.which('time')
        assert timer, 'missing time utility'
        flags=['-l'] if sys.platform=='darwin' else ['-f','max_rss_kib=%M']
        print(run(timer,*flags,'./axes',log='bench'))
        return
    tests,cases=replay(raw)
    (work/'suite.lsrk').write_text(source+tests)
    out=run(laser,'test','suite.lsrk',log='test')
    print(out,flush=True)
    count,total=map(int,re.search(r'(\d+)/(\d+) passed',out).groups())
    assert count==total and total>0 and '3-arm parity' in out
    names=re.findall(r'^pub fn (test_cl_\w+)\(',tests,re.M)
    assert len(names)==count
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
        *[a for x in names for a in ('--wasm-export','laser_'+x)],log='wasm')
    print(run('node',oracle/'wasm.js',str(count),log='node'),flush=True)
    mutations=reject(source,tests,laser,work,run)
    generated=generate(tree,work,oracle,run)
    integrated=integrate(tree,work,oracle,run)
    pins=dict(exact3=env["EXACT3_PIN"],laser=env.get("K_PIN") or env["LASER_PIN"])
    ev=dict(pins=pins,host=platform.platform(),rust=run('rustc','--version').strip(),
        k_sha256=hashlib.sha256(source.encode()).hexdigest(),
        suite_sha256=hashlib.sha256((source+tests).encode()).hexdigest(),
        vectors_sha256=hashlib.sha256(raw.encode()).hexdigest(),
        commands=commands,physical_lines=lengths,
        rung1=dict(approved=n,residual=m-n),
        rung3=integrated,
        rung2=dict(generated=generated,vectors=cases,total=sum(cases.values()),three_arm=count,wasm=count,refused=mutations))
    payload=json.dumps(ev,indent=2)+'\n'
    (work/'evidence.json').write_text(payload)
    # The lead's disposable staging directory starts without evidence.
    if not (src/'evidence.json').exists():
        with (src/'evidence.json').open('x') as f: f.write(payload)
    print('Evidence written to',work/'evidence.json')

if __name__=='__main__': main()
