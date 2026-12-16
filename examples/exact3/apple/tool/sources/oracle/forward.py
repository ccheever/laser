"""Run every forwarding entry with good K, changed K and individual Rust bypasses."""
import os
from pathlib import Path
import re
import subprocess
import integrate

# The original call still runs. Discard its output, then ask stock Rust.
answers={
    'images.uses_symbol_paint':'crate::images::uses_symbol_paint(plan)',
    'images.uses_edges':'crate::images::uses_edges(plan)',
    'images.attach_sources':'sources.clear(); crate::images::attach_sources(sources,image_load)',
    'images.select':'''let b=crate::images::bits(crate::images::ImageEvents::select(plan,images,all));
                     Self {load:b&1!=0,error:b&2!=0}''',
    'images.any':'crate::images::ImageEvents::default().any()',
    'images.emit':'out.clear(); crate::images::ImageEvents::default().emit(out)',
    'images.plan_uses_image_load':'crate::images::plan_uses_image_load(plan)',
    'images.image_api':'crate::images::image_api()',
    'images.image_api_from':'crate::images::api(source)',
    'images.refresh_assets':'crate::images::refresh_assets(bundle,app_dir,copy)',
    'images.copy_assets':'crate::images::copy_assets(from,to)',
    'scene.scene_headers':'''exact_apple_tool::build::scene_headers(scene_admission,vectors,
                              native_hints,typography,images,tier2_text)''',
    'vectors.swift':'super::vectors::swift(out,sdk,triple,development,cache,host)',
    'vectors.archive_recipes':'super::vectors::archive_recipes(simulator)',
}

def altered(text):
    changes=[
        ('return slot\n','return (slot+1)%32\n'),
        ('return false\n\n@export_abi\npub fn at_sources_edges',
         'return true\n\n@export_abi\npub fn at_sources_edges'),
        ('return at_selection_has_prop(bindings:, id: 313)','return not at_selection_has_prop(bindings:, id: 313)'),
        ('if not images: return hooks','if not images: return AtImageEvents(load: 1, error: 1)'),
        ('return load or error','return not (load or error)'),
        ('apple/swift/ImageLoader.swift','apple/swift/ImageLosder.swift'),
        (' = exact_images_', ' = exact_broken_'),
        ('exact-apple-vectors"', 'exact-apple-vect0rs"'),
        ('VectorRecord.swift','VectorRecord2.swift'),
    ]
    for original,wrong in changes:
        assert original in text,original
        text=text.replace(original,wrong)
    pos=text.index('return job[0]',text.index('pub fn at_sources_assets'))
    return text[:pos]+text[pos:].replace('return job[0]','return 5',1)

def stage(folder,bypass=None):
    names={'images':'joined.in','vectors':'forward-vectors.in','scene':'scene.in'}
    for unit,out in names.items():
        text=(integrate.adapter/(unit+'.rs')).read_text()
        if bypass and bypass.startswith(unit+'.'):
            body=integrate.boundaries(None)[bypass]
            sig=text[:text.index(body)].rsplit('fn ',1)[1].rsplit('{',1)[0]
            typ=sig.split('->')[-1].strip() if '->' in sig else '()'
            text=text.replace(body,'let _ = std::hint::black_box((|| -> '+typ+' {\n'+body+'\n})());\n'+answers[bypass])
        text=text.replace('"../../../include/Session.h"', 'concat!(env!("RUST_TREE"),"/apple/include/Session.h")')
        (folder/out).write_text(text)

def verify(driver):
    folder=driver.folder
    assert set(answers)==set(integrate.boundaries(None))-{'images.assets'}
    src=(folder/'sources.lsrk').read_text()
    (folder/'altered.lsrk').write_text(altered(src))
    approval=driver.build('altered',['--static-lib','libaltered.a'])
    # Build-time literal is the one immutable output in the bridge.
    env=dict(os.environ,AT_SOURCES_DIR=str(folder))
    edge_bytes=integrate.edges(folder,Path(os.environ['RUST_TREE']))
    (folder/'bridge.in').write_text((integrate.adapter/'bridge.rs').read_text().split('\n',1)[1])
    provider=(folder/'vectors.in').read_text()
    probes=r'''
    mod linked { include!("forward-vectors.in"); }
    pub fn compare() {
        if linked::archive_recipes(false)==recipes(false) {println!("vectors.archive_recipes");}
        let p=Path::new("here");
        let args=|r:Result<PathBuf>| r.unwrap_err().to_string();
        if args(linked::swift(p,"sdk","triple",false,p,None))==
           args(vectors::swift(p,"sdk","triple",false,p,None)) {println!("vectors.swift");}
    }
'''
    (folder/'faults.in').write_text(provider.rsplit('}',1)[0]+probes+'}\n')
    stage(folder)
    args=driver.compile_oracle('forward',prepare=True)
    def run(lib):
        cmd=args+['-L','native=.','-l','static='+lib]
        subprocess.run(cmd,env=env,cwd=folder,check=True)
        return set(subprocess.check_output(['./forward'],cwd=folder,text=True).splitlines())
    assert run('sources')==set(answers),'real adapter did not reproduce stock'
    assert not run('altered'),'a K change went undetected'
    refused=[]
    for name in answers:
        stage(folder,name)
        hits=run('altered')
        assert name in hits,(name,hits)
        refused.append(name)
    stage(folder)
    print('Rejected',len(refused),'adapter substitutions',flush=True)
    return dict(entries=len(answers),matched=len(answers),changed=len(answers),
                refused=refused,control_lean=approval,constant_bytes=edge_bytes)
