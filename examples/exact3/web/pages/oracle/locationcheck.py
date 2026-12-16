"""Extra dependency experiment for tests/pages.rs, separate from the pages bridge."""
from pathlib import Path
from hashlib import sha256
import os, re
from integration import work, root, cargo, suite
from results import record


def location(run):
    owner=Path('vendor/location')
    dest=work/'location'
    dest.mkdir(exist_ok=True)
    src=dest/'location.lsrk'
    order=(owner/'order').read_text().splitlines()
    parts=[Path('vendor/base/007/text.lsrk')]+[owner/(name+'.lsrk') for name in order]
    for path in parts[1:]:
        assert path.read_bytes()==(Path('../../location')/path.name).read_bytes()
    src.write_text('\n'.join(p.read_text().expandtabs(2) for p in parts))
    import json
    lean=json.loads(run(os.environ['LASER'],'verify',src,'--target=native64','--lean','--json'))
    assert lean['ok'] and lean['lean_certify_ok']
    run(os.environ['LASER'],'build',src,'--release','--lean','--emit-abi',dest,
        '--static-lib',dest/'libloc_native.a')
    run('python3','-B','../../location/oracle/adapter/overlay.py',env=dict(os.environ,S=str(dest)))
    overlay=dest/'overlay'
    pkg=overlay/'location/pages-location'
    pkg.mkdir()
    (pkg/'Cargo.toml').write_text('[package]\nname="loc_k"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="location.rs"\n')
    (pkg/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=loc_native");
    println!("cargo:rerun-if-changed=libloc_native.a");
}
''')
    (pkg/'libloc_native.a').write_bytes((dest/'libloc_native.a').read_bytes())
    abi=(dest/'location.rs').read_text()
    offset=abi.index('LaserError::from_status(st)?;',abi.index('pub fn loc_call('))+len('LaserError::from_status(st)?;')
    abi=abi[:offset]+'''
    if let Some(path)=std::env::var_os("PAGES_HITS") {
        use std::io::Write;
        let mut log=std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        let thread=std::thread::current();
        log.write_all(format!("{}\\tloc_call/{}\\n",thread.name().unwrap_or("worker"),op).as_bytes()).unwrap();
    }
'''+abi[offset:]
    guard=abi.index('{',abi.index('pub fn loc_call('))+1
    abi=abi[:guard]+"""
    if std::env::var("PAGES_BYPASS").as_deref()==Ok("loc_call") {
        eprintln!("seeded bypass loc_call");
        return Err(LaserError::OverflowTrap);
    }
"""+abi[guard:]
    (pkg/'location.rs').write_text(abi)
    version='0.0.0-'+sha256(str(pkg).encode()+(pkg/'libloc_native.a').read_bytes()).hexdigest()[:16]+'k'
    spec=pkg/'Cargo.toml'
    spec.write_text(spec.read_text().replace('0.0.0',version))
    path=overlay/'location/Cargo.toml'
    path.write_text(path.read_text().replace('[dependencies]','[dependencies]\nloc_k={path="pages-location"}'))
    lock=overlay/'Cargo.lock'
    text=lock.read_text()
    pos=text.index('dependencies = [',text.index('name = "exact-location"'))+len('dependencies = [')
    lock.write_text(text[:pos]+'\n "loc_k",'+text[pos:]+'\n[[package]]\nname = "loc_k"\nversion = "'+version+'"\n')
    assert (overlay/'web/tests/pages.rs').read_bytes()==(root/'web/tests/pages.rs').read_bytes()
    label='location-pages'
    stats=record(label,suite(label,cargo+['--test','pages'],workspace=overlay))
    hits={}
    for line in (work/(label+'.trace')).read_text().splitlines():
        name,op=line.split('\t')
        hits.setdefault(name,{}).setdefault(op,0)
        hits[name][op]+=1
    stats['by_case']=hits
    stats['approved']=lean['lean_approved_sites']
    stats['residual']=lean['lean_total_sites']-lean['lean_approved_sites']
    assert stats['passed'] and len(stats['traced_tests'])==stats['passed'],stats
    args=cargo+['--test','pages','pages_location_accepts_its_routes_table']
    stats['bypass']=record('skip-loc_call',suite('skip-loc_call',args,fault='loc_call',workspace=overlay))
    return stats
