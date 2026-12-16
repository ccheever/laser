"""Use the landed images owner and symbol reader in focused linked tests."""
from integrate import P,work,tree,tool,cargo,os,sys,shutil,re,json

def build(run,laser):
    vendor=P('oracle/vendor/images')
    current=P('../../images')
    if current.exists():
        for src in vendor.rglob('*'):
            if src.is_file():
                dest=src.relative_to(vendor)
                if dest.parts[0]=='adapter': dest=P('oracle')/dest
                assert src.read_bytes()==(current/dest).read_bytes(),dest
    def read(name):return (vendor/name).read_text()
    (work/'images.lsrk').write_text('\n'.join(read(p) for p in read('order').splitlines())+'\n')
    # Same two joins as apple/images/oracle/check.py.
    constants='\n'.join(line for line in read('vendor/engine/api/model.lsrk').splitlines() if line.startswith('const EA_'))
    flight=read('scene_bridge.lsrk').split('pub fn aim_dispatch(')[0].replace('@export_abi\n','').replace('pub fn ','fn ')
    shutil.copy(vendor/'vendor/apple/types.lsrk',work/'apple.lsrk')
    shutil.copy(vendor/'native/packet.lsrk',work)
    imports='from "apple.lsrk" import AppleTarget, AppleSpan\nfrom "packet.lsrk" import AimEnvelope\n'
    (work/'store.lsrk').write_text('\n'.join([imports,read('vendor/engine/api/types.lsrk'),read('types.lsrk'),read('storage.lsrk'),constants,flight,read('owner.lsrk')]))
    logs={}
    for name in ['images','store']:
        args=['--owner','AimStore'] if name=='store' else []
        log=run(laser,'build',name+'.lsrk',*args,'--release','--lean','--static-lib','lib'+name+'.a','--emit-abi',name+'abi')
        match=re.search(r'LEAN \d+/\d+|\d+/\d+ CheckIr',log)
        logs[name]=match[0] if match else "Lean build passed without site counts"
    return logs

def install():
    vendor=P('oracle/vendor/images')
    env={'AIM_STORE':str(work/'storeabi/store.rs'),'AIM_ABI':str(work/'imagesabi/images.rs')}
    os.environ.update(env)
    site=tree/'apple/images'
    out=tree/'adapter_out'
    out.mkdir(exist_ok=True)
    # The original generator is used only to supply the bodies that the
    # upstream entry adapter edits. Cargo sees those same edited bytes.
    subprocess=__import__('subprocess')
    subprocess.run(['rustc','--edition=2021','build.rs','-o',work/'generate_images'],cwd=site,check=True)
    subprocess.run([work/'generate_images'],cwd=site,env=dict(os.environ,OUT_DIR=str(out)),check=True)
    sys.path.insert(0,str(vendor.resolve()))
    from adapter.install import install as image_install
    image_install(site)
    (site/'build.rs').write_text('''fn main() {
    let work=std::env::var("PUBLICATION_WORK").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    for lib in ["images","store"] {
        println!("cargo:rustc-link-lib=static={lib}");
        println!("cargo:rerun-if-changed={work}/lib{lib}.a");
    }
    let out=std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for name in ["snapshot.rs","revision.rs","observation.rs"] {
        std::fs::copy(format!("../../adapter_out/{name}"),out.join(name)).unwrap();
    }
}
''')
    # Use the same native module as the publication and selection jobs.
    ledger=tool/'src/ledger.rs'
    raw=ledger.read_text()
    start=raw.index('pub fn live_symbols(')
    end=raw.index('\n}',start)+2
    adapter='''pub fn live_symbols(map: &[u8]) -> Result<Vec<&[u8]>> {
        use crate::build::publication_k::ffi as k;
        let mut data=vec![0;256];
        let mut n=k::at_ledger_live_symbols(map,&mut data).unwrap();
        if n<0 {
            data.resize((-n).try_into().unwrap(),0);
            n=k::at_ledger_live_symbols(map,&mut data).unwrap();
        }
        assert!(n>0);
        data.truncate(n as usize);
        if data[0]!=0 {return Err(String::from_utf8(data[1..].to_vec()).unwrap().into())}
        Ok(data[1..].chunks_exact(8).map(|span|{
            let i=u32::from_le_bytes(span[..4].try_into().unwrap()) as usize;
            let len=u32::from_le_bytes(span[4..].try_into().unwrap()) as usize;
            &map[i..i+len]
        }).collect())
    }'''
    ledger.write_text(raw[:start]+adapter+raw[end:])
    return env

def run_tests():
    env=install()
    rows=[]
    for label,args in [('images',['--lib','--','tests::suspension_publication::','tests::suspension_image_carrier::']),
                       ('symbols',['--test','carrier','--','hello_refuses_each_captured_transport_entry','notes_requires_a_swift_carrier_symbol'])]:
        rows.append(cargo(label,['test','-p','exact-apple-tool',*args],env))
    (work/'peers.json').write_text(json.dumps(rows,indent=2))
    return rows

def restore_images():
    """The image probe links host archives. SDK products build their own images."""
    from integrate import rust
    site=tree/'apple/images'
    assert tree!=rust and (work/'owned').is_file() and not site.is_symlink()
    assert 'PUBLICATION_WORK' in (site/'build.rs').read_text()
    shutil.rmtree(site)
    shutil.copytree(rust/'apple/images',site,symlinks=True)
    (site/'build.rs').touch()
    shutil.rmtree(tree/'adapter_out')
    for var in ('AIM_ABI','AIM_STORE'):
        os.environ.pop(var,None)
