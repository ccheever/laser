import os, json, re, subprocess as sp
from pathlib import Path as P
import link, publish

def native(d,laser,src):
    f=d/'surfaces.lsrk'
    f.write_text(src)
    cmd=[laser,'build',f,'--lean','--release','--json','--static-lib',d/'libsurfaces.a','--emit-abi',d/'abi']
    r=json.loads(sp.check_output(cmd))
    assert r['ok']
    return dict(command='laser build surfaces.lsrk --lean --release --json --static-lib libsurfaces.a --emit-abi abi',
        approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'],
        provenance=(d/'abi/surfaces.rs').read_text().splitlines()[0])

def wasm(d,laser,name,pattern):
    f=d/(name+'.lsrk')
    exports=[]
    for fn in re.findall(r'^pub fn ('+pattern+r'\w+)\(',f.read_text(),re.M):
        exports+=['--wasm-export','laser_'+fn]
    target=d/(name+'.wasm')
    cmd=[laser,'build',f,'--release','--lean','--json','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152',*exports,'-o',target]
    result=json.loads(sp.check_output(cmd))
    assert result['ok']
    info=dict(command=f'laser build {name}.lsrk --release --lean --json --target=wasm32 --wasm-ld-arg -zstack-size=2097152 (export {pattern}*) -o {name}.wasm',bytes=target.stat().st_size,exports=len(exports)//2)
    if name=='replay':
        info['runtime']='node oracle/wasm.mjs replay.wasm'
        info['passed']=int(sp.check_output(['node','oracle/wasm.mjs',target]))
    return info

def generated(d,laser,src,tree,libs):
    # Only the grammar test exports the private hoist helper.
    path=d/'generator.lsrk'
    path.write_text(src.replace('fn web_surfaces_hoist(', '@export_abi\npub fn web_surfaces_hoist('))
    sp.run([laser,'build',path,'--lean','--release','--static-lib',d/'libgenerator.a','--emit-abi',d/'genabi'],check=True)
    src=publish.reference(tree).replace('fn main(){plans();','fn fixed_vectors(){plans();')
    src+='\nmod surfaces {include!("genabi/generator.rs");}\nmod adapted {\n'+adapter_source().replace('surfaces::','crate::surfaces::')+'\n}\n'
    src+=P('oracle/combined.rs').read_text()+P('oracle/generate.rs').read_text()
    exe=link.compile_rs(d,libs+['-L',d,'-lstatic=generator'],'generated',src)
    n,documents,batches=map(int,sp.check_output([exe]).split())
    assert n>=1000000 and documents==n and batches>0
    return dict(command='laser build generator.lsrk --lean --release --static-lib libgenerator.a --emit-abi genabi + rustc -O generated.rs + ./generated',
        seed=1184,per_entry=n,publication_documents=documents,publication_batches=batches,entries=['sha256_b64','emit_streaming_document_head','emit_module_js','emit_deferred_slot_template','rewrite_dynamic_styles_to_cssom','hoist_inline_styles','push_surface_attr','plan_uses_sdui'])

def adapter_probe(d,tree,libs):
    import integrate
    base=publish.reference(tree).replace('fn main(){plans();','fn fixed_vectors(){plans();')
    # The fixture supplies the same fact surface as the compiled plan.
    text=adapter_source()
    skipped=text
    for key,answer in [('emit_module_js','String::new()'),('sha256_b64','String::new()'),
                       ('emit_streaming_document_head','Err(CspError::InvalidDigest)'),
                       ('emit_deferred_slot_template','Ok(String::new())'),
                       ('rewrite_dynamic_styles_to_cssom','String::new()'),
                       ('plan_uses_sdui','false'),('push_surface_attr','()'),('attach','Ok(())')]:
        start=skipped.index('{',skipped.index('fn '+key+'('))+1
        skipped=skipped[:start]+'return '+answer+';'+skipped[start:]
    base+='mod adapted {\n'+text+'\n}\n#[allow(unreachable_code,unused_variables)] mod skipped {\n'+skipped+'\n}\n'
    probe=base+P('oracle/large.rs').read_text()+P('oracle/adapter/probe.rs').read_text()
    exe=link.compile_rs(d,libs+integrate.link(d),'probe_adapter',probe)
    passed,refused=map(int,sp.check_output([exe]).split())
    assert passed==refused==8
    size=int(sp.check_output([exe,'large']))
    assert size==1<<30
    return dict(command='rustc -O probe_adapter.rs + ./probe_adapter + ./probe_adapter large',
                passed=passed,skips_refused=refused,publication_asset_bytes=size)

def lead_join(d,laser):
    import sys,tempfile
    assemble="""import sys
from pathlib import Path
sys.path.insert(0,'oracle')
import join
join.assemble(['chunks','sanitize','surfaces'],Path(sys.argv[1]),{})
"""
    with tempfile.TemporaryDirectory(dir=d) as temp:
        dest=P(temp)
        web=P(os.environ.get('SURFACES_WEB','..')).resolve()
        if P.cwd().resolve()!=web/'surfaces':
            # The lead must see this copy's K, including its mutation.
            view=dest/'web'
            view.mkdir()
            for child in web.iterdir():
                (view/child.name).symlink_to(P.cwd() if child.name=='surfaces' else child)
            web=view
        sp.run([sys.executable,'-B','-c',assemble,dest],cwd=web,check=True)
        r=json.loads(sp.check_output([laser,'build',dest/'webjoined.lsrk','--release','--lean','--json','--static-lib',dest/'libwebjoined.a','--emit-abi',dest/'abi']))
        assert r['ok']
        return dict(command='lead oracle/join.py assemble chunks sanitize surfaces + laser build webjoined.lsrk --release --lean --static-lib libwebjoined.a --emit-abi abi',approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])

def adapter_source():
    text=(P('oracle/adapter/module.rs').read_text()+'\nmod stream { use crate::sdui::stream::{StreamingHeadConfig,StreamingHeadOutput}; use crate::chunk_api::CspError;\n'+
          P('oracle/adapter/stream.rs').read_text()+'\n}\nmod publish { use crate::exact_kernel_style;\n'+P('oracle/adapter/publish.rs').read_text()+'\n}')
    text=text.replace('mod stream {','pub mod stream {').replace('mod publish {','pub mod publish {')
    return text
