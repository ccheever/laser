"""Exercise both exported controller functions over the original engine ABI."""
import csv, hashlib, json, os, shutil, subprocess, sys
from pathlib import Path

group = Path(__file__).resolve().parents[1]
root = group.parent
laser = os.environ['LASER']

def install(original):
    start = original.index('            exact_session_update_controller_regions(')
    mid = original.index('        }\n\n        /// # Safety',start)
    second = original.index('            #[cfg(not(exact_apple_canvas))]',mid)
    end = original.index('\n        }\n    };',second)
    args = 'raw, owner, sample, left, right, keyboard, '
    legacy = '            apple_controller_host(false, '+args+'::core::ptr::null())\n'
    regions = '            apple_controller_host(true, '+args+'regions)'
    helper = (group/'oracle/controller_shim.rs').read_text()
    entry=original[:start]+legacy+original[mid:second]+regions+original[end:]
    assert entry.count('\n    };\n}')==1
    return entry.replace('\n    };\n}', '\n'+helper+'    };\n}')

def run(folder, args):
    env=dict(os.environ)
    if args[:2]==[laser,'test'] and sys.platform=='darwin':env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    return subprocess.check_output(args,cwd=folder,env=env,text=True)

def stage(folder):
    folder.mkdir(exist_ok=True,parents=True)
    for source in [root/'types.lsrk',root/'shared/sessions.lsrk',group/'controller/entry.lsrk',
                   group/'controller/test.lsrk',root/'oracle/wasm.js']:
        shutil.copyfile(source,folder/source.name)

def build(folder):
    stage(folder)
    d=json.loads(run(folder,[laser,'build','entry.lsrk','--release','--lean','--emit-abi','abi',
                             '--static-lib','./libapple_control.a','--json']))
    assert d['ok'] and d['verification_mode']=='lean4'
    return dict(approved=d['lean_approved'],residual=d['lean_total']-d['lean_approved'])

def original_api(source):
    def item(file, name):
        text=(source/'engine/api/src'/file).read_text()
        pos=text.index('pub struct '+name+' {')
        return '#[repr(C)] #[derive(Clone,Copy,Default)]\n'+text[pos:text.index('\n}',pos)+2]
    return '\n'.join([item('lib.rs','SafeAreaInsets')]+[item('viewport.rs',k) for k in
                    ['ContentOwnerId','OwnerSample','LayoutRegions']])

def stock_and_adapted(folder, source, refresh):
    original=(source/'apple/src/window/controller.rs').read_text()
    helper=install(original)
    anchor='let code = $crate::apple_control_update(flags, &src, &mut dst).unwrap();'
    assert helper.count(anchor)==1
    prefix='#[allow(unused_imports)] #[path="abi/entry.rs"] mod abi; pub use abi::apple_control_update;\n'
    driver=(group/'oracle/controller_driver.rs').read_text()
    (folder/'api.rs').write_text(original_api(source))
    observed={}
    challenges={}
    for label,code in [('stock',original),('adapted',helper),
                       ('skip',helper.replace(anchor,'let code = 0i32;')),
                       ('replace',helper.replace(anchor,anchor+' dst.fill(0); let code = if code == -1 { 0 } else { code };'))]:
        (folder/'controller.rs').write_text(code)
        (folder/'driver.rs').write_text(driver if label=='stock' else driver.replace('include!("api.rs");',prefix+'include!("api.rs");'))
        for canvas in (False,True):
            arm='canvas' if canvas else 'normal'
            cmd=['rustc','--edition=2021','-Awarnings','driver.rs','-o','driver']
            if canvas:cmd.extend(['--cfg','exact_apple_canvas'])
            if label!='stock':cmd.extend(['-Lnative=.','-lstatic=apple_control'])
            run(folder,cmd)
            values=[json.loads(line) for line in run(folder,['./driver']).splitlines()]
            assert len(values)==64
            if label=='stock':observed[arm]=values
            elif label=='adapted':assert observed[arm]==values,arm
            else:
                changed=[i for i,(a,b) in enumerate(zip(observed[arm],values)) if a!=b]
                assert {i%2 for i in changed}=={0,1},(arm,label)
                if not canvas:assert any(i&2 and i&16 for i in changed)
                challenges[label+'_'+arm]=len(changed)
    vector=group/'oracle/controller_vectors.json'
    if refresh:vector.write_text(json.dumps(observed,separators=(',',':'))+'\n')
    assert json.loads(vector.read_text())==observed
    return observed,challenges

def tests(folder, vectors):
    code=[(folder/'entry.lsrk').read_text(),(folder/'test.lsrk').read_text()]
    for arm,rows in vectors.items():
        for bits,status,lookups,calls,recorded,answer,src in rows:
            if not bits&16:continue
            flags=(bits&1) | (2 if arm=='canvas' else 0) | ((bits&14)<<1)
            code.extend([f'@export_abi\npub fn test_apple_ctrl_{arm}_{bits}() -> bool:',
                         '\tfacets fuel','\tvar src: FixedArray[u32, 33]=fixed_new()',
                         '\tvar dst: FixedArray[u32, 34]=fixed_new()'])
            code.extend(f'\tsrc[{i}]={x}' for i,x in enumerate(src) if x)
            code.append(f'\tlet action=apple_control_update(flags: {flags}, src: src.as_slice(), edit dst: dst.as_mut_slice())')
            if not calls:
                assert not lookups and not recorded and status==-1
                code.append('\treturn action==-1')
            else:
                assert calls==lookups==1 and len(answer)==34 and recorded==[status]
                code.extend(f'\tif dst[{i}]!={x}: return false' for i,x in enumerate(answer))
                code.append('\treturn action==1')
    (folder/'trials.lsrk').write_text('\n'.join(code)+'\n')

def sample_inputs(folder):
    names=['entry.lsrk','sessions.lsrk','types.lsrk','test.lsrk','wasm.js','mutant.py']
    return {n:hashlib.sha256((folder/n).read_bytes()).hexdigest() for n in names}

def sample(work):
    folder=work/'control-samples'
    stage(folder)
    shutil.copyfile(group/'oracle/control_mutant.py',folder/'mutant.py')
    dest=work/'controller.tsv'
    dest.unlink(missing_ok=True)
    subprocess.run(['kmutate','entry.lsrk','--root','.', '--run','python3 -B mutant.py','--jobs','2',
                    '--max','12','--seed','1','--timeout','90','--out',dest],cwd=folder,check=True)
    with dest.open() as file:
        rows=list(csv.DictReader(file,delimiter='\t'))
    assert len(rows)==12 and all(r['result']=='refused' for r in rows)
    data=dict(compiler=os.environ['K_PIN'],trials=rows,inputs=sample_inputs(folder),
              sha256=hashlib.sha256((folder/'entry.lsrk').read_bytes()).hexdigest())
    (group/'oracle/controller-sample.json').write_text(json.dumps(data,indent=2)+'\n')

def check(work,source,mode):
    folder=work/'control'
    result={'lean':build(folder)}
    if mode==['build']:return result
    trial=json.loads((group/'oracle/controller-sample.json').read_text())
    shutil.copyfile(group/'oracle/control_mutant.py',folder/'mutant.py')
    assert trial['inputs']==sample_inputs(folder)
    assert trial['sha256']==hashlib.sha256((folder/'entry.lsrk').read_bytes()).hexdigest()
    assert len(trial['trials'])==12 and all(t['result']=='refused' for t in trial['trials'])
    result.update(mutations=12,sampled_on=trial['compiler'])
    vectors,challenges=stock_and_adapted(folder,source,mode==['refresh'])
    tests(folder,vectors)
    native=json.loads(run(folder,[laser,'test','trials.lsrk','--json']))
    assert native['ok'] and native['passed']==65
    native.pop('elapsed_ms',None)
    run(folder,[laser,'build','trials.lsrk','--release','--lean','--target=wasm32','-o','trials.wasm'])
    wasm=int(run(folder,['node','wasm.js','trials.wasm']))
    assert wasm==native['passed']
    result.update(native=native, wasm=wasm, bypass_changes=challenges, rust_traces=128)
    print('Controller',result,flush=True)
    return result

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'apple-unit-window'
    if sys.argv[1:]==['mutate']:sample(work)
    else:check(work,Path(os.environ['RUST_TREE']),sys.argv[1:])
