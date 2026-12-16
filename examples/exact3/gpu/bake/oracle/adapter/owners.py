"""Compile each Rust fallback independently and check call edges in rustc MIR.

The inventory is committed. Deleting a call must not delete a control.
The digest also catches a replacement that leaves a decoy call behind.
The separate runtime control in bypass.py goes through Cargo's real tests.
"""
from collections import Counter
from pathlib import Path
import hashlib, json, os, re, shutil, subprocess, sys

s = Path(os.environ['S'])
src = Path(os.environ['RUST_TREE'])/'gpu/bake/src'
work = s/'owners'
if work.exists():
    shutil.rmtree(work)
shutil.copytree(s/'overlay/bake/src',work)
inventory=Path('oracle/adapter/owners.json')
deps={}
for line in (s/'artifacts').read_text().splitlines():
    obj=json.loads(line)
    for file in obj.get('filenames',[]):
        if file.endswith(('.rlib','.dylib','.so')):
            deps[obj['target']['name']]=Path(file)

def section(text,a,b):
    return text[text.index(a):text.index(b,text.index(a)+len(a))]

def body(text,name):
    if name=='ROUTE':
        return section(text,'pub(crate) const ROUTE:', '};')+'};'
    start=re.search(r'^( *)(?:pub(?:\(\w+\))? )?fn '+name+r'\b',text,re.M)
    assert start,name
    end=re.search(r'^'+start[1]+r'\}$',text[start.start():],re.M)
    assert end,name
    return text[start.start():start.start()+end.end()]

def enable_dxil(root):
    p=root/'lib.rs'
    p.write_text(p.read_text().replace('#[cfg(target_os = "windows")]\nmod dxil;', 'mod dxil;'))

enable_dxil(work)

def collect():
    owners={}
    for p in sorted(work.glob('*.rs')):
        text=p.read_text()
        pattern=r'\b(?:gb_\w+|compile_to)(?=\()' if p.stem=='lib' else r'\bgb_\w+(?=\()'
        if p.stem=='reflect':
            pattern=r'\b(?:gb_\w+|report_text)(?=\()'
        calls=Counter(re.findall(pattern,text))
        if not calls: continue
        for name in re.findall(r'^ *(?:pub(?:\(\w+\))? )?(?:fn|const) (\w+)',text,re.M):
            if name!='ROUTE' and not re.search(r'^(?:    )?(?:pub(?:\(\w+\))? )?fn '+name+r'\b',text,re.M):continue
            chunk=body(text,name)
            found=Counter(re.findall(pattern,chunk))
            if name=='report_text':
                # The declaration is not a call.
                calls[name]-=1
                del found[name]
            if not found:continue
            key=p.stem+'.'+name
            assert key not in owners,key
            owners[key]=dict(calls=found,sha256=hashlib.sha256(chunk.encode()).hexdigest())
            calls.subtract(found)
        assert not +calls and not -calls,(p,calls)
    return owners

def replace(file,name,live,stock):
    if file=='coordinate_one':
        return stock
    if name=='ROUTE':
        return live.replace(body(live,name),section(stock,'#[cfg(target_env = "sim")]','/// Runs a Metal tool'))
    if name=='select':
        helper=Path('oracle/adapter/ledger.rs').read_text()
        return stock+'\n'+helper[helper.index('pub(crate) fn append_layouts'):]
    if name=='compile_to':
        prefix='use exact_gpu_manifest::MANIFEST_VERSION;\nconst TRANSLATOR:&str=exact_gpu_manifest::SHADER_TRANSLATOR;\n'+section(stock,'struct TempDir','/// What the bake')
        original=body(stock,'compile_in').replace('fn compile_in(', 'fn original_compile_in(')
        other=body(live,name).split('    use crate::ffi::*;')[0]+"""
    let (abi,libs)=original_compile_in(sources,target,math_mode,env)?;
    if let Some(place)=metadata {*place=Some(abi);}
    Ok(libs)
}"""
        return prefix+original+'\n'+live.replace(body(live,name),other)
    if name=='report_text':
        other=(s/'report_original.rs').read_text()
    elif name=='layout_key':
        other='fn layout_key(layouts:&[VertexLayout])->[u8;32]{vertex_layouts_digest(layouts)}'
    elif name=='ordered':
        # This helper replaced all three sorts. Restore their original callers.
        return stock
    elif name=='slot_text':
        text=(s/'pipeline_original.rs').read_text()
        other=text[:text.index('fn original(')]+'fn slot_text(code:u32,n:u32)->String{message(code,n as u8)}'
    elif name=='validator_error':
        other=(s/'validator_original.rs').read_text().replace('fn original(', 'fn validator_error(')
    elif name=='validator_args':
        other='fn validator_args(probe:bool)->String{if probe{"--version"}else{"--target-env\\0vulkan1.1\\0-"}.into()}'
    elif name=='filtered_texture_globals':
        return live.replace(body(live,name),section(stock,'fn resolve_image_global(', 'pub(crate) fn binding_kind(')).replace('filtered[h.index()]!=0','filtered.contains(&h)').replace('use exact_gpu_device::{','use std::collections::BTreeSet;\nuse exact_gpu_device::{',1)
    else:
        other=body(stock,name)
    prefix=''
    if name=='parse':
        prefix='use std::collections::BTreeSet;\n'+section(stock,'fn resolve_image_global(', 'pub(crate) fn binding_kind(').replace('filtered_texture_globals','stock_filter')
        other=other.replace('filtered_texture_globals','stock_filter')
    if name=='vertex_types':
        prefix='use exact_gpu_device::VertexFormat;use naga::ScalarKind;use std::collections::BTreeMap;\n'
    if name=='binding_kind':
        prefix='use naga::{ImageClass,ImageDimension,ScalarKind,StorageAccess,StorageFormat};\n'
    if name in ('rewrite_frames_source_only','rewrite_frames'):
        prefix='use std::collections::BTreeMap;\n'
    if name=='bake_vulkan':
        prefix='use exact_gpu_manifest::vertex_layouts_digest;use std::collections::BTreeSet;\n'
    if name=='translate':
        prefix='use exact_gpu_device::Stages;\n'
    if name=='stage_slots':
        prefix='use exact_gpu_device::{BindingKind,Stages};\n'+body(stock,'take_slot')+'\n'
    return prefix+live.replace(body(live,name),other)

def build(test=None):
    cmd=['rustc','--edition=2024','--crate-type=lib','--crate-name=bake_owner',
         '-Awarnings','--cfg','feature="vulkan"','--emit=mir',str(work/'lib.rs'),'-o',str(work/'check.mir')]
    if test:
        cmd=['rustc','--edition=2024','--test','--crate-name=bake_portable','-Awarnings',
             '--cfg','feature="vulkan"',str(test/'lib.rs'),'-o',str(s/'hlsl-tests'),'-L',str(s),'-lstatic=bake','-L',str(s/'store'),'-lstatic=libraries','-L',str(s/'stream'),'-lstatic=streaming']
    for path in sorted(set(p.parent for p in deps.values())):
        cmd+=['-L','dependency='+str(path)]
    for name in ['exact_gpu_manifest','exact_gpu_device','naga','naga_types','spirv']:
        cmd+=['--extern',name+'='+str(deps[name])]
    subprocess.run(cmd,check=True)
    if test:
        return
    return Counter(re.findall(r'\b(gb_\w+|compile_to|report_text)\(', (work/'check.mir').read_text()))

if sys.argv[1:]==['--hlsl']:
    reference=s/'original-hlsl'
    if reference.exists(): shutil.rmtree(reference)
    shutil.copytree(src,reference)
    enable_dxil(reference)
    for root, prefix in [(reference,'stock-'),(work,'')]:
        os.environ['GB_TRANSPORT']=prefix+'transport.bin'
        with (root/'lib.rs').open('a') as f:
            print(Path('oracle/vulkan_observer.rs').read_text(),file=f)
        build(root)
        subprocess.run([s/'hlsl-tests','--exact','observe_vulkan_transport','--test-threads=1'],check=True)
        log=s/(prefix+'portable-dxil.log')
        run=subprocess.run([s/'hlsl-tests','dxil::tests','--test-threads=1'],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        log.write_text(run.stdout)
        print(run.stdout)
        assert run.returncode==0 or (run.returncode==101 and 'test result: FAILED' in run.stdout)
    assert (s/'transport.bin').read_bytes()==(s/'stock-transport.bin').read_bytes()
    sys.exit()
actual=collect()
if sys.argv[1:]==['--record']:
    inventory.write_text(json.dumps(actual,indent=2,sort_keys=True)+'\n')
    sys.exit()
expected=json.loads(inventory.read_text())
assert actual==expected,'adapter body or entry inventory changed'
before=build()
rejected=[]
for key,entry in expected.items():
    file,name=key.split('.')
    p=work/(file+'.rs')
    orig=p.read_text()
    stock=(src/p.name).read_text()
    try:
        p.write_text(replace(file,name,orig,stock))
        after=build()
        missing=before-after
        assert all(missing[c]>=n for c,n in entry['calls'].items()),(key,missing,entry)
        rejected.append(key)
        print('Rust substitution refused',key,flush=True)
    finally:
        p.write_text(orig)
(s/'owner-controls.json').write_text(json.dumps(dict(entries=len(actual),refused=len(rejected),
    names=rejected,bindings=sorted({c for r in actual.values() for c in r['calls'] if c.startswith('gb_')}))))
