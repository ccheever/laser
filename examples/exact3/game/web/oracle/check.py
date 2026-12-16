"""Rebuild K independently, then compare stock and adapted scratch workspaces."""
from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys
from join import joined, graph
from scan import scan
from replay import replay
from mutate import refuse
from harvest import harvest
from overlay import install
from runtime import observe, report, coverage

here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
only_k = sys.argv[1:] == ["k"]
ref = None if only_k else Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
os.environ.pop("UPDATE_FLOAT_FIXTURE",None)
def revision(path):
    return subprocess.check_output(["git","-C",path,"rev-parse","HEAD"],text=True).strip()

def pin():
    value = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert re.fullmatch(r"[a-f0-9]{40}", value)
    assert os.environ.get("LASER_PIN", value) == value
    return value

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

evidence = dict(compiler=pin(),binary=digest(laser),host=platform.platform(),rungs={})
if ref is not None:
    evidence['exact3']=revision(ref) if (ref/".git").exists() else os.environ["EXACT3_PIN"]
def save(name):
    assert pin()==evidence['compiler'] and digest(laser)==evidence['binary']
    (work/name).write_text(json.dumps(evidence,indent=2)+'\n')
    print("Recorded", work/name)

def stage(rank):
    global log
    log=evidence["rungs"][rank]={"commands":[]}

def run(*args, cwd=work, fail=False):
    cmd = " ".join(map(str,args)).replace(laser,'laser').replace(str(here)+"/","")
    cmd = re.sub(r'( --wasm-export laser_test_\w+)+',' [--wasm-export laser_test_* for each suite test]',cmd)
    print(cwd.relative_to(work),cmd)
    p = subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    log['commands'].append(dict(cmd=cmd,cwd=str(cwd.relative_to(work)),status=p.returncode))
    if bool(p.returncode) != fail:
        failure=work/"failure.log"
        failure.write_text(p.stdout+p.stderr)
        print("Full output",failure)
        print((p.stdout+p.stderr)[-6000:])
        raise SystemExit(1)
    return p.stdout+p.stderr if fail else p.stdout

def workspace(folder):
    root = work/folder
    root.mkdir(exist_ok=True)
    def link(dst,src):
        if dst.is_symlink() and dst.readlink()!=src: dst.unlink()
        if not dst.is_symlink(): dst.symlink_to(src)
    for name in ['gpu','android','apple']:
        link(root/name,ref/name)
    game = root/'game'
    game.mkdir(exist_ok=True)
    for f in (ref/'game').iterdir():
        if f.name=='web':
            if (game/'web').exists(): shutil.rmtree(game/'web')
            shutil.copytree(f,game/'web')
        else:
            link(game/f.name,f)
    return game

def verify(src,target,*opts):
    v=json.loads(run(laser,'verify',src,'--lean','--json',*opts))
    assert v['ok'] and v['lean_certify_ok']
    log[target]=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'],functions=v['total_fns'])

if not __debug__:
    raise RuntimeError("The comparisons require Python assertions")
def checked_tests(path, names):
    summary=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000'))
    assert summary['test_report_version']==2 and summary['ok'] and not summary['entry_errors']
    entry,=summary['entries']
    assert entry['path']==path and entry['status']=='complete' and not entry['error']
    assert all(t['status']=='passed' for t in entry['tests'])
    assert sorted(t['name'] for t in entry['tests'])==sorted(names)
    assert summary['passed']==len(names) and not summary['failed']
    print(path,summary['passed'],'tests passed on',*summary['arms'])
    return summary['passed']

def snapshots():
    base=here.parent.parent/'base/snapshot'
    published=sorted(p for p in base.glob('[0-9][0-9][0-9]') if p.is_dir())
    files=sorted(Path("vendor/base").glob("*.lsrk"))
    assert published and files
    matches={}
    for f in files:
        found=[p.name for p in published if (p/f.name).is_file() and (p/f.name).read_bytes()==f.read_bytes()]
        print(f,'base snapshots',*found)
        assert published[-1].name in found, f
        matches[f.name]=found
    return matches

stage(1)
log['base_snapshots']=snapshots()
if not only_k:
    evidence["rustc"]=run("rustc","--version").strip()
if sys.argv[1:]==["bench"]:
    game=workspace("bench")
    dest=game.parent
    (dest/"web.lsrk").write_text(Path("stamp.lsrk").read_text())
    run(laser,'build','web.lsrk','--release','--lean','--emit-abi','benchabi','--static-lib','libweb.a',cwd=dest)
    os.environ["WEB_ABI"]=str(dest/"benchabi/web.rs")
    os.environ["WEB_LINK_DIR"]=str(dest)
    shutil.copyfile('oracle/bench.rs',game/'web/examples/bench.rs')
    shutil.copyfile('oracle/adapter/build.rs',game/'web/build.rs')
    print(run('cargo','run','--quiet','--offline','--locked','--release','-p','exact-game-web','--example','bench',cwd=game),end='')
    sys.exit()

src=joined()
log["scan"]=scan(src)
shutil.copyfile('rows.lsrk',work/'rows.lsrk')
(work/'web.lsrk').write_text(graph(src))
log['rows_sha256']=digest(work/'rows.lsrk')
log['joined_sha256']=hashlib.sha256(src.encode()).hexdigest()
log['source_sha256']=digest(work/'web.lsrk')
verify('web.lsrk','native')
verify('web.lsrk','wasm32','--target=wasm32')
run(laser,'build','web.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libweb.a')
(work/'wasm').mkdir(exist_ok=True)
run('clang','-mbulk-memory','-std=c11','-O3','-ffp-contract=off','--target=wasm32-unknown-unknown',
    '-ffreestanding','-DLASER_FREESTANDING','-c','abi/web.c','-o','wasm/web.o')
(work/'wasm/libweb.a').unlink(missing_ok=True)
run('llvm-ar','rcs','wasm/libweb.a','wasm/web.o')

if only_k:
    save('k-evidence.json')
    sys.exit()

def example(game,name,*args):
    return run('cargo','run','--quiet','--offline','--locked','-p','exact-game-web','--example',name,*args,cwd=game)

def integration(game):
    for f in (ref/'game/web/tests').rglob('*'):
        if f.is_file(): assert digest(f)==digest(game/'web/tests'/f.relative_to(ref/'game/web/tests'))
    results=run('cargo','test','--offline','--locked','-p','exact-game-web','-p','exact-game-bridge','-p','exact-game-web-fixture',cwd=game)
    names=sorted(re.findall(r'^test (.+) \.\.\. ok$',results,re.M))
    summaries=re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',results,re.M)
    assert names and len(names)==sum(int(item[0]) for item in summaries),results[-1000:]
    assert all(failed==ignored=='0' for _,failed,ignored in summaries),summaries
    return names

def trace(game,adapted):
    harvest(game)
    if adapted:
        with (game/'web/examples/trace.rs').open('a') as f: f.write('use exact_game_web::k;\n#[path="../src/holding.rs"] mod holding;\n')
    rows=example(game,'trace')
    (game.parent/'observations.txt').write_text(rows)
    assert rows==Path('oracle/vectors.txt').read_text()
    canvas=example(game,'canvas2d_schema','--','--replay')
    assert canvas==Path('oracle/canvas.txt').read_text()
    return rows,canvas,example(game,'canvas2d_schema')

def edge_cases(game):
    shutil.copyfile('oracle/edges.rs',game/'web/examples/edges.rs')
    if game.parent.name=='adapt':
        # The healthy release decision normally controls an invisible drop.
        path=game/'web/examples/edges.rs'
        path.write_text(path.read_text().replace('fn main() {',
            'fn main() { assert!(exact_game_web::release(&Session::new(1,0)));'))
    values=example(game,"edges")
    assert values==Path("oracle/edges.txt").read_text(),values
    held=[example(game,"edges","--",str(i)) for i in range(2)]
    assert held[0]!=held[1]
    if game.parent.name=='stock':
        for i,v in enumerate(held): (work/f'player{i}').write_text(v)
    else:
        for i,v in enumerate(held): assert (work/f'player{i}').read_text()==v
    return len(values.splitlines())

def wasm(game,name):
    os.environ["WEB_LINK_DIR"]=str(work/"wasm")
    run('cargo','build','--offline','--locked','--target','wasm32-unknown-unknown','--release','-p','exact-game-web','--example','canvas2d_wasm',cwd=game)
    shutil.copyfile(Path(os.environ["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release/examples/canvas2d_wasm.wasm",work/name)

def generated():
    from generate import prepare
    game=workspace('generated')
    prepare(game)
    os.environ["WEB_LINK_DIR"]=str(work)
    result=run("cargo","run","--offline","--locked","--quiet",
               "--config","profile.dev.package.exact-game-web.opt-level=2",
               "-p","exact-game-web","--example","generated",cwd=game)
    print(result.strip())
    count,names=result.strip().split(" cases each: ")
    assert int(count)>=1_000_000 and names
    return dict.fromkeys(names.split(),int(count))

def wasm_suite(exports):
    os.environ['LASER_WASM_CC']=str(here/'oracle/wasm-cc.sh')
    # A stock rustup installation includes a Wasm linker. Use it even
    # when the system Clang was installed without the lld package.
    saved=os.environ["PATH"]
    bindir=Path(run("rustc","--print","target-libdir").strip()).parent/"bin"
    bundled=bindir/"gcc-ld"/"wasm-ld"
    if bundled.is_file():
        directory=bundled.parent
        log["suite_linker"]="rustc gcc-ld/wasm-ld"
    elif (bindir/"rust-lld").is_file():
        directory=work/"linker"
        directory.mkdir(exist_ok=True)
        linker=directory/"wasm-ld"
        linker.unlink(missing_ok=True)
        linker.symlink_to(bindir/"rust-lld")
        log["suite_linker"]="rust-lld"
    else:
        assert shutil.which("wasm-ld"),"wasm-ld is missing from both rustc and PATH"
        directory=Path(shutil.which("wasm-ld")).parent
        log["suite_linker"]="PATH wasm-ld"
    try:
        os.environ["PATH"]=str(directory)+os.pathsep+saved
        run(laser,'build','suite.lsrk','--release','--lean','--target=wasm32',*exports,'-o','suite.wasm')
    finally:
        os.environ["PATH"]=saved

stage(2)
from review import review
log['audit']=review()
log["coverage"]=coverage(next((d for d in here.parents if d.name=="exact3"),here),ref)
os.environ["WEB_ABI"]=str(work/"abi/web.rs")
run("rustc","--edition","2021","-O","-L","native=.","-l","static=web",here/"oracle/unicode.rs","-o","unicode")
unicode_result=run("./unicode")
print(unicode_result.strip())
log["unicode_scalars"]=int(unicode_result.split()[0])
run('clang','-O0','-std=c11','-I.',here/'oracle/contract.c','libweb.a','-lm','-o','contract')
contract=run('./contract')
print(contract.strip())
log['loan_refusals']=int(contract.split()[0])
log["generated_cases"]=generated()
del os.environ["WEB_ABI"]
stock=workspace('stock')
original=integration(stock)
log['stock_edges']=edge_cases(stock)
log['stock_tests']=len(original)
shutil.copyfile('oracle/stamp.rs',stock/'web/examples/stamp.rs')
stamp=example(stock,'stamp','--','../..')
assert stamp==Path('oracle/stamp.lsrk').read_text()
rows,canvas,schema=trace(stock,False)
wire=Path('oracle/publication-wire.json')
assert wire.read_bytes()==(stock/'web/tests/fixtures/publication-wire.json').read_bytes()
vectors=stamp+replay(rows,json.loads(wire.read_text()),canvas)
log['trace_rows']=len(rows.splitlines())
log['differential']=vectors.count('pub fn test_')
suite=src+vectors+Path("oracle/private.lsrk").read_text()
log["scan_suite"]=scan(suite)
(work/'suite.lsrk').write_text(suite)
tests=re.findall(r'^pub fn (test_\w+)\(',suite,re.M)
log['three_arm']=checked_tests('suite.lsrk',tests)
log['mutations_refused']=refuse(run,work,laser,src,suite)
exports=[a for name in tests for a in ('--wasm-export','laser_'+name)]
wasm_suite(exports)
print(run('node',here/'oracle/wasm.mjs',str(len(tests))))
log['wasm32']=len(tests)
import float_cases
assert digest("oracle/float-fixture.json")==digest(stock/'web/tests/float-fixture.json')
fmt=float_cases.source()
checks=float_cases.cases()
log["scan_float"]=scan(float_cases.source(digest=True)+checks)
(work/'named.lsrk').write_text(fmt+checks)
log["float_three_arm"]=checked_tests("named.lsrk",re.findall(r'^pub fn (test_\w+)\(',fmt+checks,re.M))
(work/'badfmt.lsrk').write_text(fmt.replace('dst[p]=101','dst[p]=69')+checks)
assert "FAIL test_fmt_0:" in run(laser,'test','badfmt.lsrk',fail=True)
log["float_mutations_refused"]=1
(work/'fmt.lsrk').write_text(float_cases.source(digest=True))
run(laser,'build','fmt.lsrk','--release','--lean','--static-lib','libfloats.a','--emit-abi','floatabi')
(work/'floats.rs').write_text((stock/'web/tests/float_format.rs').read_text()+Path('oracle/format.rs').read_text())
os.environ.update(WEB_FLOAT=str(work/'floatabi/fmt.rs'),CARGO_MANIFEST_DIR=str(stock/'web'))
run('rustc','--edition','2021','--test','-O','-L','native=.','-l','static=floats','floats.rs','-o','floats')
floats=run('./floats','--nocapture','k_bulk')
print(floats)
log['native_float_pairs']=int(re.search('compared ([0-9]+)',floats)[1])
del os.environ['CARGO_MANIFEST_DIR']
wasm(stock,'reference.wasm')

stage(3)
adapt=workspace('adapt')
os.environ["WEB_ABI"]=str(work/"abi/web.rs")
run("rustc","--edition","2021","-L","native=.","-l","static=web",here/"oracle/canvas/constants.rs","-o","constants")
(work/"constants.rs").write_text(run("./constants"))
install(adapt,work)
os.environ["WEB_ABI"]=str(observe(work))
os.environ["WEB_LINK_DIR"]=str(work)
assert integration(adapt)==original
log.update(tests=len(original),names=original)
log['linked_edges']=edge_cases(adapt)
assert trace(adapt,True)==(rows,canvas,schema)
log.update(trace_rows=len(rows.splitlines()),canvas_replay=1,canvas_schema=1)
log.update(report(work,src))
print('Outside native trace',log['outside_native_trace'])
wasm(adapt,'browser.wasm')
calls=run('node',here/'oracle/browser.mjs')
print(calls)
log['browser_calls']=int(calls.split()[0])
log['adapter_sha256']={p.name:digest(p) for p in sorted(Path('oracle/adapter').glob('*.rs'))}
log["canvas_sha256"]={p.name:digest(p) for p in sorted(Path("oracle/canvas").glob("*.rs"))}
save('evidence.json')
