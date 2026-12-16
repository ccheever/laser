"""Run unchanged images integration cases against the actual K providers."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

group=Path(__file__).resolve().parents[1]
tool=group.parent
images=tool.parents[1]/'apple/images'
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['TMPDIR']).resolve()
laser=os.environ['LASER']
tests=tree/'apple/tool/tests/images'
units=['natural','accessibility','schema','admission']
report={'commands':[]}
env=os.environ

def run(*cmd,cwd=None):
    args=list(map(str,cmd))
    label=' '.join(args).replace(laser,'laser').replace(str(work),'$WORK').replace(str(tree),'$RUST_TREE')
    label=label.replace(str(group),'$GROUP').replace(str(tool),'$TOOL').replace(str(images),'$IMAGES')
    label=label.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    label=re.sub(r'(-Ldependency=\S+ )+','<cargo paths> ',label)
    label=re.sub(r'(--extern [\w]+)=\S+',r'\1=<rlib>',label)
    report['commands'].append(label)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if p.returncode:
        print(label,p.stdout[-1200:],p.stderr[-3000:],flush=True)
        raise RuntimeError('provider check failed')
    return p.stdout.strip()

def build_k(path,library,abi,*extra):
    cmd=[laser,'build',path.name,*extra,'--release','--lean','--emit-abi',abi,'--static-lib',library]
    report['commands'].append(' '.join(['laser',*cmd[1:]]))
    p=subprocess.run(cmd,env=dict(env,SDKROOT=env.get('AT_SDKROOT',env.get('SDKROOT',''))),
                     cwd=path.parent,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if p.returncode: raise RuntimeError(p.stdout[:1900])
    m=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',p.stdout)
    if m is None and '--owner' in extra:
        print('Owner build',p.stdout[:420],flush=True)
        report[path.stem]=dict(built=True,sha256=hashlib.sha256(path.read_bytes()).hexdigest())
        return
    if not m: raise RuntimeError(p.stdout[:900])
    ok,total=[int(x) for x in m.groups() if x]
    report[path.stem]=dict(approved=ok,residual=total-ok,sha256=hashlib.sha256(path.read_bytes()).hexdigest())

def names(output):
    cases=re.findall(r'^test (\S+) \.\.\. ok$',output,re.M)
    assert len(cases)==len(set(cases)) and cases and 'FAILED' not in output,output[-700:]
    return sorted(cases)

def resolve():
    # Use Cargo's test feature set. The runtime tests themselves are byte-for-byte copies.
    output=run('cargo','test','--offline','--locked','-p','exact-apple-tool','--test','images',
               '--no-run','--message-format=json',cwd=tree)
    paths=set()
    libs={}
    for line in output.splitlines():
        data=json.loads(line)
        if data['reason']!='compiler-artifact': continue
        if data['target']['name']=='images' and data.get('executable'):
            binary=data['executable']
        for name in data['filenames']:
            if name.endswith(('.rlib','.dylib','.so')):
                paths.add(Path(name).parent)
                key=data['target']['name']
                if key=='getrandom' and '@0.3.' not in data['package_id']: continue
                if key=='toml' and '@1.' not in data['package_id']: continue
                libs[key]=name
    flags=['rustc','--edition=2021','-Awarnings',*[f'-Ldependency={p}' for p in sorted(paths)]]
    report['stock']=names(run(binary,'--test-threads=1',*[u+'::' for u in units],cwd=tree/'apple/tool'))
    report['files']={}
    for unit in units:
        source=(tests/(unit+'.rs')).read_bytes()
        count=source.count(b'#[test]')
        assert count>0 and count==sum(n.startswith(unit+'::') for n in report['stock'])
        report['files'][unit]=dict(cases=count,sha256=hashlib.sha256(source).hexdigest())
    return flags,libs

def extern(libs,names):
    result=[]
    for pair in names.split():
        key,_,orig=pair.partition('=')
        result.extend(['--extern',key+'='+str(libs[orig or key])])
    return result

def replay(folder,flags,libs,variant,modules,faults):
    output=folder/variant
    body=folder/(variant+'.rs')
    body.write_text(''.join(f'#[path="{tests/u}.rs"] mod {u};\n' for u in modules))
    deps='exact_apple_tool exact_apple_images exact_apple_session contract exact_scene exact_scene_images exact_engine_api exact_image_api serde_json'
    env['CARGO_MANIFEST_DIR']=str(tree/'apple/tool')
    run(*flags,'--test',body,*extern(libs,deps),'-L',folder,'-o',output)
    trace=folder/(variant+'.tsv')
    env['AIM_OBSERVED']=str(trace)
    actual=names(run(output,'--test-threads=1',cwd=tree/'apple/tool'))
    del env['AIM_OBSERVED']
    assert actual==[n for n in report['stock'] if n.split('::')[0] in modules]
    calls={case:set() for case in actual}
    for row in trace.read_text().splitlines():
        name,operation=row.split('\t')
        if name in calls: calls[name].add(operation)
    changes={}
    for case,ops in calls.items():
        op=faults(case)
        if not op:
            assert not ops,ops
            continue
        assert op in ops,(case,ops)
        report['commands'].append(f'AIM_REPLY={op} $WORK/$PROBE/{folder.name}/{variant} --exact {case}')
        p=subprocess.run([output,'--exact',case],env=dict(env,AIM_REPLY=op),cwd=tree/'apple/tool',
                         capture_output=True,text=True,timeout=120)
        assert p.returncode==101 and case+' ... FAILED' in p.stdout,(case,op,p.stdout[-600:],p.stderr[-600:])
        changes[case]=op
    report[variant]=dict(replayed=actual,completed={k:sorted(v) for k,v in calls.items()},refused=changes)
    print(variant,len(actual),'matched,',len(changes),'changed K replies refused',flush=True)

def publisher(folder,flags,libs):
    os.chdir(images)
    sys.path.insert(0,str(images/'oracle'))
    import build,call_trace,integration
    from adapter.install import install
    order=Path('order').read_text().splitlines()
    def source(name):
        # Preserve the publisher's exact production inputs, including its dependencies.
        path=group/'vendor'/name[7:] if name.startswith('vendor/') else group/'vendor/apple/images'/name
        data=path.read_bytes()
        assert data==Path(name).read_bytes(),name
        return data.decode()
    program=folder/'images.lsrk'
    program.write_text('\n'.join(source(p) for p in order)+'\n')
    constants='\n'.join(x for x in source('vendor/engine/api/model.lsrk').splitlines() if x.startswith('const EA_'))
    flight=source('scene_bridge.lsrk').split('pub fn aim_dispatch(')[0]
    flight=flight.replace('@export_abi\n','').replace('pub fn ','fn ')
    (folder/'apple.lsrk').write_text(source('vendor/apple/types.lsrk'))
    (folder/'packet.lsrk').write_text(source('native/packet.lsrk'))
    imports='from "apple.lsrk" import AppleTarget, AppleSpan\nfrom "packet.lsrk" import AimEnvelope\n'
    owner=folder/'store.lsrk'
    owner.write_text('\n'.join([imports,source('vendor/engine/api/types.lsrk'),source('types.lsrk'),
                                source('storage.lsrk'),constants,flight,source('owner.lsrk')]))
    env['AIM_ORACLE']=str(images/'oracle')
    build_k(owner,'libstore.a','storeabi','--owner','AimStore')
    build_k(program,'libimages.a','abi')
    env['AIM_STORE']=str(folder/'storeabi/store.rs')
    env['AIM_ABI']=str(folder/'abi/images.rs')
    report['generated_files']=build.compare(run,folder,tree)
    call_trace.stock['aim_size_start']=('size','out_ret=0;')
    call_trace.instrument(folder)
    site=integration.stage(tree,folder)
    install(site)
    env['CARGO_MANIFEST_DIR']=str(tree/'apple/images')
    env['OUT_DIR']=str(folder/'adapter_out')
    lib=folder/'libexact_apple_images.rlib'
    run(*flags,'--crate-name','exact_apple_images','--crate-type=rlib','-L',folder,
        '-lstatic=images','-lstatic=store',*extern(libs,integration.deps),site/'src/lib.rs','-o',lib)
    def fault(case):
        if case.startswith('accessibility::'): return 'aim_finish_take'
        if case.startswith('natural::'): return 'store.take_step'
        if case.startswith('schema::'): return 'aim_source_slot'
        if 'owns_refusals' in case: return 'aim_size_start'
    replay(folder,flags,{**libs,'exact_apple_images':lib},'publisher',units,fault)

def selection(folder,flags,libs):
    env['AT_WORK']=str(folder)
    os.chdir(tool/'selection')
    sys.path.insert(0,str(tool/'selection/oracle'))
    import replay as provider
    src=folder/'selection.lsrk'
    src.write_text(provider.source())
    shutil.copyfile(tool/'types.lsrk',folder/'types.lsrk')
    build_k(src,'libselection.a','abi')
    os.chdir(tool)
    sys.path.insert(0,str(tool/'oracle'))
    import linked
    root=folder/'exact3'
    site=root/'apple/tool'
    shutil.copytree(tree/'apple/tool',site,symlinks=True,ignore=shutil.ignore_patterns('target'))
    for base,skip in [(tree,'apple'),(tree/'apple','tool')]:
        for child in base.iterdir():
            if child.name in (skip,'.git','target'): continue
            (root/child.relative_to(tree)).symlink_to(child)
    (site/'examples').mkdir(exist_ok=True)
    shutil.copyfile('vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs',site/'examples/at_core_tables.in')
    (folder/'joined').mkdir()
    linked.install_selection(site)
    with (site/'src/lib.rs').open('a') as f:
        f.write('\nmod at_bridge;\n')
    # Observe only completed K calls. In a separate run flip the result after the call.
    raw=(folder/'abi/selection.rs').read_text()
    for name in ['at_selection_native','at_selection_required_inputs','at_selection_style_rows']:
        start=raw.index('pub fn '+name+'(')
        mark='LaserError::from_status(st)?;'
        at=raw.index(mark,start)+len(mark)
        observe='super::record("'+name+'");'
        if name!='at_selection_style_rows':
            observe+='if std::env::var("AIM_REPLY").as_deref()==Ok("'+name+'"){out_ret=!out_ret;}'
        raw=raw[:at]+observe+raw[at:]
    raw+=r'''
fn record(op:&str){
    use std::io::Write;
    if let Some(p)=std::env::var_os("AIM_OBSERVED"){
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
        writeln!(f,"{}\t{}",std::thread::current().name().unwrap_or("other"),op).unwrap();
    }
}
'''
    (site/'src/at_bridge.rs').write_text(raw)
    env['CARGO_MANIFEST_DIR']=str(site)
    env['CARGO_PKG_VERSION']=re.search(r'(?m)^version = "([^"]+)"',(tree/'Cargo.toml').read_text())[1]
    deps=(site/'Cargo.toml').read_text().split('[dependencies]')[1].split('[dev-dependencies]')[0]
    direct=' '.join(re.findall(r'(?m)^([\w-]+)\s*=',deps)).replace('-','_')
    lib=folder/'libexact_apple_tool.rlib'
    run(*flags,'--crate-name','exact_apple_tool','--crate-type=rlib','-L',folder,
        '-lstatic=selection',*extern(libs,direct),site/'src/lib.rs','-o',lib)
    def fault(case):
        return 'at_selection_required_inputs' if 'owns_refusals' in case else 'at_selection_native'
    replay(folder,flags,{**libs,'exact_apple_tool':lib},'selection_cases',['admission'],fault)
    assert any('at_selection_style_rows' in ops for ops in report['selection_cases']['completed'].values())

if __name__=='__main__':
    if len(sys.argv)>1 and sys.argv[1] in ('publisher','selection'):
        folder=Path(sys.argv[2])
        info=json.loads((folder.parent/'resolved.json').read_text())
        report['stock']=info['stock']
        globals()[sys.argv[1]](folder,info['flags'],info['libs'])
        del report['stock']
        (folder/'result.json').write_text(json.dumps(report))
    else:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            parent=Path(tmp)
            flags,libs=resolve()
            (parent/'resolved.json').write_text(json.dumps(dict(flags=flags,libs=libs,stock=report['stock'])))
            import schema_replay
            report['schema_replay']=schema_replay.replay(parent,flags,libs,run,extern,tests,'--full' in sys.argv)
            for stage in ['publisher','selection']:
                folder=parent/stage
                folder.mkdir()
                subprocess.run([sys.executable,'-B',__file__,stage,str(folder)],check=True)
                data=json.loads((folder/'result.json').read_text())
                report['commands'].extend(data.pop('commands'))
                report.update(data)
            cases=set(report['publisher']['refused']) | set(report['selection_cases']['refused'])
            assert cases==set(report['stock'])
            report['verified']=len(cases)
            text=json.dumps(report,indent=2).replace(parent.name,'$PROBE')+'\n'
            (work/'providers.json').write_text(text)
