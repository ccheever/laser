import shutil, re, os
from pathlib import Path

def install(crate, native):
    src=crate/'src'
    reference=Path(os.environ['RUST_TREE'])/'modules/registry'
    original=(reference/'src/lib.rs').read_text()
    types=original[original.index('pub const ROSTER'):original.index('/// Returns the locked')]
    types+=original[original.index('/// Public release'):original.index('/// Strips')]
    # ABI bridge for the static diagnostic string field. K chooses the diagnostic.
    codes=set(re.findall(r'"(module\.[\w.-]+)"','\n'.join(f.read_text() for f in Path('vendor/schema').glob('*.lsrk'))))
    code='fn diagnostic(s:&str)->&\'static str{match s{\n'+''.join(f'"{x}"=>"{x}",\n' for x in sorted(codes))+'_=>panic!("unknown diagnostic {s}"),}}\n'
    adapter=Path('oracle/adapter')
    (src/'lib.rs').write_text((adapter/'lib.rs').read_text().replace('// TYPES',types+code))
    shutil.copyfile('vendor/schema/oracle/adapter/rows.rs',src/'rows.rs')
    shutil.copyfile(adapter/'host.rs',src/'host.rs')
    shutil.copyfile(adapter/'main.rs',src/'bin/export_declarations.rs')
    def mark(m):
        return m[0]+'''
    if let Some(dir)=std::env::var_os("MR_HITS"){
        std::fs::write(std::path::Path::new(&dir).join("'''+m[1]+'''"),b"1").unwrap();
    }'''
    pattern=r'(?m)^    let st = unsafe \{ laser_mr_(\w+)\(.*\n    LaserError::from_status\(st\)\?;'
    ffi,n=re.subn(pattern,mark,(native/'registry.rs').read_text())
    assert n==len(re.findall('pub fn mr_',ffi)) and n>0
    (src/'k.rs').write_text(ffi)
    (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(native)+'");println!("cargo:rustc-link-lib=static=registry");}\n')
    for p in [reference/'src/tests.rs',*(reference/'tests').rglob('*.rs')]:
        assert p.read_bytes()==(crate/p.relative_to(reference)).read_bytes()
