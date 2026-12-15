"""Use the published Plan codec for wait calls only. All other callers keep their original codec."""
from pathlib import Path
import re, json, shutil, sys
from check import d,env,laser,run
root=Path('vendor/image').resolve()
adapter=root/'codec/oracle/adapter'

def build():
    # Keep only definitions reachable from the two adapter files, in
    # upstream order, matching the Plan codec's own source.py join.
    entry='\n'.join((adapter/(name+'.lsrk')).read_text() for name in ['encode','decode'])
    parts=[(root/p).read_text() for p in (root/'order').read_text().split()]
    text=re.sub(r'^from .* import .*\n','','\n'.join(parts+[entry]),flags=re.M)
    blocks=re.split(r'(?m)(?=^(?:@export_abi\n)?(?:pub )?(?:fn|owner|const|record|sum) \w+)',text)
    defs={}
    for block in blocks:
        found=re.match(r'(?:pub )?(?:fn|owner|const|record|sum) (\w+)',block)
        if found:
            assert found[1] not in defs
            defs[found[1]]=block.replace('@export_abi\n','')
    names=set(re.findall(r'\b\w+\b',entry)).intersection(defs)
    queue=list(names)
    while queue:
        used=set(re.findall(r'\b\w+\b',defs[queue.pop()])).intersection(defs)-names
        queue.extend(used)
        names.update(used)
    exports={'plan_adapter_image','plan_adapter_decode'}
    source='\n'.join(('@export_abi\n' if k in exports else '')+v for k,v in defs.items() if k in names)
    # Namespace private helpers shared with the independently linked wait and routing programs.
    source=re.sub(r'\b(base_compare|base_scalar|base_validate|plan_utf8|plan_unsettled_body)\b',r'ses_image_\1',source)
    (d/'image.lsrk').write_text(source)
    log=run(laser,'build',d/'image.lsrk','--release','--lean','--emit-abi',d,'--static-lib',d/'libimage.a')
    return re.search(r'\d+/\d+ CheckIr sites approved by Lean, \d+ residual',log)[0]

def install(w):
    # The generated bindings live in exact-plan-observe. Pass safe Rust
    # functions through to the carrier projections inside exact-plan so
    # the latter retains its original forbid(unsafe_code) constraint.
    sys.path[:0]=[str(root/'semantics/oracle/adapter'),str(adapter),str(adapter.parent)]
    import project,carriers,names
    original=Path(env['RUST_TREE'])/'plan'
    src=w/'plan/src'
    data=original/'tables/format.json'
    tables=json.loads(data.read_text())['tables']
    rows=project.projection(tables,[t['name'] for t in tables]).replace('r.path.0.to_le_bytes()', 'r.path.raw_for_icon().0.to_le_bytes()')
    (src/'projection.rs').write_text(rows+'\n'+carriers.presence(tables))
    shutil.copyfile(data,d/'format.json')
    names.write(d)
    shutil.copyfile(d/'field_names.rs',src/'field_names.rs')
    shutil.copyfile(adapter/'errors.rs',src/'errors.rs')
    (src/'pool.rs').write_text((original/'src/pool.rs').read_text()+(adapter/'decoded_pool.rs').read_text())
    codec=(adapter/'codec_k.rs').read_text()
    codec=codec[:codec.index('pub(super) fn masks')]+codec[codec.index('fn columns'):codec.index('pub(super) fn validate')]+codec[codec.index('pub(super) fn image'):]
    codec=codec.replace('use plan_codec_k::ffi;','').replace('ffi::plan_adapter_image(', 'encode(')
    codec=codec.replace('pub(super) fn image(p: &Plan, structure: bool)', 'pub fn image<E:core::fmt::Debug>(p:&Plan,structure:bool,encode:fn(&[u64],&[u8],&[u8],&[u8],&[u8],&[u8],bool,&mut [u8],&mut [u8])->Result<u64,E>)')
    # Upstream logs the first call for its audit. Suppress those two
    # tracing lines in the executable that compares stdout byte for byte.
    def quiet(s):
        return re.sub(r'(?m)^    (?:static FIRST:|FIRST.call_once).*\n','',s)
    (src/'codec_k.rs').write_text(quiet(codec))
    code=carriers.decode(tables)
    code=code[code.index('fn k_decode('):].replace('plan_codec_k::ffi::plan_adapter_decode(','decode(')
    code=code.replace('fn k_decode(', 'pub fn ses_decode<E:core::fmt::Debug>(decode:fn(&[u8],u64,u64,u32,&[u8],bool,&mut [u32],&mut [u64],&mut [u64],&mut [u8])->Result<u32,E>,')
    (src/'wait_projection.rs').write_text('impl Plan {\n'+quiet(code)+'\n}\n')
    lib=(original/'src/lib.rs').read_text().replace('include!(concat!(env!("OUT_DIR"), "/format.rs"));','include!(concat!(env!("OUT_DIR"), "/format.rs"));\n    include!("wait_projection.rs");')
    (src/'lib.rs').write_text(lib+'\n#[doc(hidden)]\npub mod codec_k;\n')

if __name__=='__main__':print(build())
