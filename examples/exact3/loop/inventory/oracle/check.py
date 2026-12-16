import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path as P

env = os.environ
work = P(env['CARGO_TARGET_DIR']).resolve()/'inventory'
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
vectors = P('oracle/vectors.json')
cargo = 'cargo test --locked --offline -p exact-loop'.split()

def run(args, cwd=None, reject=False, **kw):
    p = subprocess.run(args,cwd=cwd,env={**env,**kw},text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if bool(p.returncode)!=reject:
        print(p.stdout[:1200],p.stdout[-1200:])
        raise RuntimeError(args)
    return p.stdout

def overlay(kind):
    dest = work/kind
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ['loop','.git','target'] and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if kind in ('capture','original') and (dest/'loop').exists():
        # Reuse an overlay only if every pinned source except the appended
        # test module is still byte-identical.
        if all((dest/p.relative_to(tree)).is_file() and (dest/p.relative_to(tree)).read_bytes()==p.read_bytes()
               for p in (tree/'loop').rglob('*') if p.is_file() and (kind=='original' or p!=tree/'loop/src/lib.rs')):
            return dest
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

if not __debug__:
    raise RuntimeError('Assertions required')
if mode not in ('fault','mutate','build'):
    tree = P(env['RUST_TREE']).resolve()
    import adapter,controls
    controls.selection_regression(tree)
    if mode=='adapter':
        print(adapter.exercise(run,tree,overlay,work,work/'library',cargo))
        sys.exit()
    root = overlay('capture')
    target = work/'fresh.json'
    lib = root/'loop/src/lib.rs'
    fresh=(tree/'loop/src/lib.rs').read_text()+'\n'+P('oracle/harvest.rs').read_text()
    if lib.read_text()!=fresh: lib.write_text(fresh)
    harvest = cargo+['--lib','inventory_vectors','--','--exact']
    log = run(harvest, root, LO_VECTORS=str(target), CARGO_TARGET_DIR=str(work/'stock'))
    assert '1 passed' in log, log
    if mode=='record':
        shutil.copy(target,vectors)
        sys.exit()
    assert vectors.read_bytes()==target.read_bytes()

def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s.encode())+'"'

def tests(rows):
    for i, (kind,*args) in enumerate(rows):
        yield f'pub fn test_lo_inventory_{i}() -> bool:\n\tfacets no_gc, fuel'
        if kind=='path':
            p,d,a,b,c=args
            yield f'\tlet p={literal(p)}'
            yield f'\tif lo_inventory_under(path:p,directory:{literal(d)})!={str(a).lower()}: return false'
            yield f'\tif lo_inventory_validate(p)!={str(b).lower()}: return false'
            yield f'\treturn lo_inventory_input(p)=={str(c).lower()}'
        elif kind in ('digest','content','build'):
            items,answer=args
            data=''
            spans=[]
            for string in (items if kind=='digest' else [v for pair in items for v in pair]):
                if string is None:
                    spans.append(2**64-1)
                else:
                    spans.append((len(data.encode())<<32)+len(string.encode()))
                    data+=string
            if kind=='build' and items[0][0]=='src/a.z' and os.environ.get('LO_FAULT')!='hash':
                yield f'\tif not lo_inventory_build_trace(key:{literal(answer)},deny:0): return false'
            yield f'\tlet data={literal(data)}'
            yield '\tvar spans: FixedArray[u64,16]=fixed_new()'
            for j,span in enumerate(spans): yield f'\tspans[{j}]={span}'
            yield '\tvar dst: FixedArray[u8,64]=fixed_new()'
            yield '\tvar scratch: FixedArray[u8,1024]=fixed_new()'
            marker={'build':'files','digest':'parts','content':'entries'}[kind]
            fn='implementation' if kind=='build' else kind
            tail=''
            head=''
            if kind=='build':
                yield '\tvar indices: FixedArray[u32,8]=fixed_new()'
                tail='edit indices:indices.as_mut_slice(),'
            if kind=='content':
                yield '\tvar absent: FixedArray[u8,256]=fixed_new()'
                head='identity:b"identity",'
            extra='edit absent:absent.as_mut_slice(),' if kind=='content' else ''
            yield f'\tif lo_inventory_{fn}({head}data:,{marker}:spans.as_slice().take({len(spans)}),{tail}edit scratch:scratch.as_mut_slice(),{extra}edit dst:dst.as_mut_slice())!=64: return false'
            yield f'\treturn dst.as_slice().eq_at(0,{literal(answer)})'
        elif kind=='work':
            tree,listing,lookups,captures=args
            yield f'\treturn lo_inventory_work_trace(tree:{literal(tree)},listing:{literal(listing)},lookups:{lookups},captures:{captures},attempts:{1+sum(x[0]=="work" for x in rows[:i])})'
        elif kind=='selection':
            yield '\tvar words: FixedArray[u64,18]=fixed_new()'
            yield '\tif not lo_inventory_count(edit words:words.as_mut_slice(),slot:12,amount:0xffffffffffffffff,debug:false): return false'
            for j,value in enumerate(args[0]):
                yield f'\tif not lo_inventory_count(edit words:words.as_mut_slice(),slot:{12+j},amount:{3 if j==0 else j+2},debug:false) or words[{12+j}]!={value}: return false'
            if mode!='fault' or env.get('LO_FAULT')=='selection':
                yield '\tif not lo_inventory_selection_vector(words:words.as_slice()): return false'
            yield '\treturn true'
        elif kind=='entry':
            entry,name,oid,exe,link=args
            yield f'\tlet data={literal(entry)}'
            yield '\tvar r: FixedArray[u32,5]=fixed_new()'
            yield '\tif lo_inventory_tree_entry(entry:data,edit result:r.as_mut_slice())!=0: return false'
            yield f'\tif r[0]!={len(entry.encode())-len(name.encode())-1} or r[2]!={len(oid)} or not data.eq_at(r[1],{literal(oid)}): return false'
            yield f'\treturn r[3]=={int(exe)} and r[4]=={int(link)}'
        elif kind=='blob':
            raw,oid,actual=args
            yield f'\tlet batch={literal(raw)}'
            yield '\tvar r: FixedArray[u32,2]=fixed_new()'
            yield f'\tif lo_inventory_blob(batch:,oid:{literal(oid)},edit result:r.as_mut_slice())!=0: return false'
            yield f'\treturn r[1]=={len(actual.encode())} and batch.eq_at(r[0],{literal(actual)})'
        elif kind=='stat':
            listing,status=args
            yield '\tvar meta: FixedArray[u64,1]=fixed_new()'
            yield '\tvar r: FixedArray[u32,2]=fixed_new()'
            yield f'\treturn lo_inventory_stat(s:{literal(listing)},metadata:meta.as_slice().take(0),edit result:r.as_mut_slice())=={status}'
        elif kind=='diagnostic':
            tag,file,message,display,answer=args
            yield '\tvar dst: FixedArray[u8,1024]=fixed_new()'
            yield f'\tlet expected={literal(answer)}'
            call=f'lo_inventory_format_error(tag:{tag},file:{literal(file)},message:{literal(message)},display:{literal(display)},edit dst:'
            yield f'\tif {call}dst.as_mut_slice().take_mut(0))!=as_u64(expected.len): return false'
            yield f'\treturn {call}dst.as_mut_slice().take_mut(expected.len))==as_u64(expected.len) and dst.as_slice().eq_at(0,expected)'
        elif kind=='cache':
            text,status,cursor,msg,line,col=args
            yield f'\treturn lo_inventory_check_cache(src:{literal(text)},status:{status},cursor:{cursor},message:{literal(msg)},line:{line},col:{col})'
        elif kind=='locks':
            listing,reps,result=args
            yield f'\treturn lo_inventory_replay_locks(list:{literal(listing)},count:{result["locks_found"]},attempts:{result["cargo_checks"]},failures:{len(result["failures"])},reps:{reps},scenario:0,reason:b"",command:b"",fix:b"")'
        elif kind=='lock':
            text,name,answer=args
            yield f'\treturn lo_inventory_expect_graph(s:{literal(text)},name:{literal(name)},answer:{literal(answer or "")},valid:{str(answer is not None).lower()})'
        else:
            raise ValueError(kind)

rows=json.loads(vectors.read_text())
stage=work/'library'
stage.mkdir(exist_ok=True)
shutil.copy(env.get('LO_TYPES','../types.lsrk'),stage)
for path in P('vendor/base').rglob('*.lsrk'):
    if mode not in ('fault','mutate'):
        newest=max(P('../../base/snapshot').glob('[0-9]*'))
        assert path.read_bytes()==(newest/path.relative_to('vendor/base')).read_bytes()
        print(path,newest.name)
    shutil.copy(path,stage)
source='\n'.join(P(p).read_text() for p in P('order').read_text().split())
parts=['fields','number','text','reader']
(stage/'base.lsrk').write_text('\n'.join(line for a in parts for line in (stage/(a+'.lsrk')).read_text().splitlines() if not line.startswith('from "')))
imports=re.findall('^from "(?:text|reader).lsrk" import (.*)$',source,re.M)
source='from "base.lsrk" import '+', '.join(imports)+'\n'+re.sub('^from "(?:text|reader).lsrk" import .*$','',source,flags=re.M)
source='\n'.join(sorted(source.splitlines(),key=lambda x:not x.startswith('from "')))+'\n'
(stage/'inventory.lsrk').write_text(source)
def build(report):
    for target,flags in [('native',['--emit-abi','abi','--static-lib','libinventory.a']),('wasm32',['--target=wasm32','-o','inventory.wasm'])]:
        args=['build','inventory.lsrk','--release','--lean',*flags,'--json']
        r=json.loads(run([laser,*args],stage))
        assert r['ok'] and r['verification_mode']=='lean4'
        report[target]=dict(command='laser '+' '.join(args),approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])

if mode=='build':
    targets={}
    build(targets)
    print(json.dumps(targets))
    sys.exit()

suite=P('oracle/links.lsrk').read_text()+P('oracle/selection.lsrk').read_text()+P('oracle/report.lsrk').read_text()+P('oracle/directories.lsrk').read_text()+P('oracle/catalog.lsrk').read_text()+P('oracle/prefetch.lsrk').read_text()+P('oracle/diagnostic.lsrk').read_text()+P('oracle/snapshot.lsrk').read_text()+P('oracle/walk.lsrk').read_text()+P('oracle/build.lsrk').read_text()+P('oracle/cache.lsrk').read_text()+P('oracle/tree.lsrk').read_text()+P('oracle/hash.lsrk').read_text()+P('oracle/work.lsrk').read_text()+P('oracle/graph.lsrk').read_text()+P('oracle/locks.lsrk').read_text()+'\n'.join(tests(rows))+'\n'
if mode=='fault':
    import fault
    rows,source,custom=fault.select(rows,source)
    if custom is not None: suite=custom+'\n'+'\n'.join(tests(rows))+'\n'
def exercise(body,reject=False):
    (stage/'replay.lsrk').write_text(body+'\n'+suite)
    result=json.loads(run([laser,'test','replay.lsrk','--json'],stage,reject))
    assert [e['path'] for e in result['entries']]==['replay.lsrk'] and result['entry_errors']==0 and result['entries'][0]['status']=='complete' and len(result['arms'])==3
    assert (result['failed']>0 if reject else result['ok'] and result['passed']>=len(rows))
    return result['passed']
if mode=="mutate":
    import mutations
    print(mutations.check(source,suite,stage,laser,run))
    sys.exit()
count=exercise(source)
if mode=='fault': sys.exit()
compiler=run([laser,'--version']).strip()
report=dict(group='inventory',host=platform.platform(),exact3=env.get('EXACT3_PIN') or run(['git','rev-parse','HEAD'],tree).strip(),
    laser=re.search('git=(\\w+)',compiler)[1],rustc=run(['rustc','--version']).strip(),
    harvest=' '.join(harvest),vectors=len(rows),test='laser test replay.lsrk --json',passed_per_arm=count)
import samples
report["sweeps"]=samples.verify(report["laser"])
build(report)
shutil.copy(stage/'abi/inventory.rs',stage)
src=tree/'loop/src'
bench='use std::path::{Component,Path};\n'+P('oracle/bench.rs').read_text()
for file,name in [('lib','under'),('lib','validate_path'),('lockfiles','input')]:
    orig=(src/(file+'.rs')).read_text()
    start=orig.index('fn '+name+'(')
    bench+='\n'+orig[start:orig.index('\n}',start)+2]
(stage/'bench.rs').write_text(bench)
run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=inventory'],stage)
raw=run(['./bench'],stage)
report['path_comparisons']=int(raw.splitlines()[0].split('=')[1])
if mode=='bench':
    print(raw)
    P('oracle/bench.csv').write_text('pair,engine,ns,matches\n'+'\n'.join(raw.splitlines()[1:])+'\n')
    sys.exit()
import generated
report["counter_modes"]=generated.modes(run,tree,stage)
report['locks']=generated.compare(run,root,work,stage)
wasm_count=int(run(['node','oracle/wasm.js',stage/'inventory.wasm',vectors]))
assert wasm_count==sum(r[0] in ('path','digest','lock') for r in rows)
report['wasm32'].update(run='node oracle/wasm.js inventory.wasm oracle/vectors.json',vectors=wasm_count)
run(['rustc','-O','oracle/unicode.rs','-o',stage/'unicode'])
assert run([stage/'unicode'])==P('hidden.lsrk').read_text()
report['overlay']=adapter.exercise(run,tree,overlay,work,stage,cargo)
metadata='cargo metadata --offline --locked --no-deps --format-version 1'
packages=json.loads(run(metadata.split(),tree))['packages']
dependents=[p['name'] for p in packages if any(d['name']=='exact-loop' for d in p['dependencies'])]
report['rung3']=dict(claimed=False,command=metadata,dependents=dependents,reason='Group overlay only')

import mutations
report['mutations']=mutations.check(source,suite,stage,laser,run)
report['passed']=True
print(count,'tests per arm',report['mutations']['refused'],'refused')
P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
