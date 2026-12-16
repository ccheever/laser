from pathlib import Path
import re
import json

def compile_native(w,oracle,rust,run):
    files=[Path(f) for line in (w/'artifacts.log').read_text().splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith('.rlib')]
    plan=next(p for p in files if p.name.split('-')[0].split('.')[0]=='libexact_plan')
    cycles=(rust/'contract/cli/tests/it/shape_cycles.rs').read_text()
    cases=re.findall(r'#\[test\]\s*fn (\w+)\(\)',cycles)
    cycles=cycles.replace('#[test]','').replace('contract::compile(', 'crate::capture(')
    (w/'cycles.rs').write_text(cycles+'\npub fn run(){' + ''.join(c+'();' for c in cases)+'}\n')
    (w/'ordered.rs').write_bytes((oracle/'adapter/ordered.rs').read_bytes())
    (w/'native.rs').write_bytes((oracle/'native.rs').read_bytes())
    (w/'output.rs').write_bytes((oracle/'adapter/output.rs').read_bytes())
    args=(w/'rust.args').read_text().replace('harvest','native')
    args+='--extern\nexact_plan='+str(plan)+'\n--extern\ncli_k=libcli_k.rlib\n'
    (w/'native.args').write_text(args)
    binding=(w/'abi/modules.rs').read_text()
    def trace(m):
        op={'desugar':'0','bind':'1','module_query':'op'}[m[1]]
        code=m[0]+'\n    if out_ret <= 1 { crate::record_call('+op+'); }'
        if op=='op':
            code+='\n    if op == 3 && out_ret == 0 { crate::returned_text(b, directory, reply); }'
        return code
    binding,n=re.subn(r'let st = unsafe \{ laser_cli_(desugar|bind|module_query)\(.*?\};\s*LaserError::from_status\(st\)\?;',trace,binding)
    assert n==3
    (w/'traced.rs').write_text(binding+'\n'+(oracle/'trace.rs').read_text())
    run(2,'link',['rustc','--crate-name','cli_k','--edition=2024','--crate-type=rlib','-O',
                'traced.rs','-L','native=.','-l','static=modules','-o','libcli_k.rlib'])
    run(2,'compile_native',['rustc','@native.args'])

def adapter_vectors(w,oracle,run):
    # Recompile the same oracle with additional checks over the actual ABI.
    args=(w/'native.args').read_text().replace('native.rs\n-o\nnative\n','harvest.rs\n-o\nverified\n')
    (w/'verified.args').write_text(args+'--cfg\ncheck_adapter\n')
    run(2,'compile_verified',['rustc','@verified.args'])
    output=run(2,'verified',['./verified'])
    assert output==(oracle/'vectors.tsv').read_text()
    return sum(not line.startswith(('same\t','missing_scope\t','invalid_sub\t')) for line in output.splitlines())

def wasm(w,oracle,laser,run):
    code=(w/'tests.lsrk').read_text()
    names=re.findall(r'^pub fn (test_cli_\w+)\(',code,re.M)
    code=code.replace('pub fn test_cli_', '@export_abi\npub fn test_cli_')
    (w/'wasm.lsrk').write_text(code)
    exports=[x for f in names for x in ('--wasm-export','laser_'+f)]
    run(1,'wasm_build',[laser,'build','wasm.lsrk','--target=wasm32','--release','--lean',
                        '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576',*exports,'-o','modules.wasm'])
    result=run(2,'wasm',['node',oracle/'wasm.js','modules.wasm',str(len(names))])
    return int(result.split()[0])

def generated(w,oracle,laser,run):
    import join
    s=join.join()
    (w/'roundtrip.lsrk').write_text(s+'\n'+(oracle/'roundtrip.lsrk').read_text())
    run(1,'roundtrip_build',[laser,'build','roundtrip.lsrk','--release','--lean','--static-lib','libroundtrip.a','--emit-abi','abi'])
    (w/'generate.rs').write_bytes((oracle/'generate.rs').read_bytes())
    (w/'generate.args').write_text((w/'rust.args').read_text().replace('harvest','generate')+'-L\nnative=.\n-l\nstatic=roundtrip\n')
    run(2,'compile_generated',['rustc','@generate.args'])
    return run(2,'generated',['./generate']).strip()

def bypass(w,oracle,run):
    source=(oracle/'adapter/output.rs').read_text()
    assert run(2,'probe',['./native','probe']).strip()=='adapter calls ok'
    for name in ['cli_desugar','cli_bind','cli_module_query']:
        mutated,n=re.subn('cli_k::'+name+r'\([^)]*?\)', 'Ok(0u32)',source,count=1)
        assert n==1
        (w/'output.rs').write_text(mutated)
        run(2,'build_skip_'+name,['rustc','@native.args'])
        run(2,'skip_'+name,['./native','probe'],bypass=True)
    # Reproduce the reviewer's stronger fault. Rust supplies exactly the
    # expected string, so only a missing post-FFI observation can detect it.
    start='pub fn run(mut self, op: u32, root: u32) -> (Self, u32, u32) {'
    assert source.count(start)==1
    (w/'output.rs').write_text(source.replace(start,start+"""
        if op == 3 {
            let text = crate::modules::written(&self.type_at(root));
            let id = self.text(&text);
            return (self, id, 0);
        }"""))
    for name,args in [('native',['./native','probe']),('verified',['./verified'])]:
        run(2,'build_substitute_'+name,['rustc','@'+name+'.args'])
        out=run(2,'substitute_'+name,args,substitute=True)
        if name=='verified':
            rows=''.join(line for line in out.splitlines(keepends=True) if line.count('\t')==5)
            assert rows==(oracle/'vectors.tsv').read_text()
    # Call K normally, then overwrite the returned text in place with
    # the Rust original. Both the call count and normal answers agree.
    marker='            out.original = std::mem::take(&mut self.original);'
    assert source.count(marker)==1
    (w/'output.rs').write_text(source.replace(marker,"""
            if op == 3 {
                let text = crate::modules::written(&self.type_at(root));
                let range = out.range(r[1]);
                out.bytes[range].copy_from_slice(text.as_bytes());
            }
"""+marker))
    for name,args in [('native',['./native','probe']),('verified',['./verified'])]:
        run(2,'build_discard_'+name,['rustc','@'+name+'.args'])
        out=run(2,'discard_'+name,args,discard=True)
        if name=='verified':
            rows=''.join(line for line in out.splitlines(keepends=True) if line.count('\t')==5)
            assert rows==(oracle/'vectors.tsv').read_text()
    (w/'output.rs').write_text(source)
    run(2,'restore',['rustc','@native.args'])
    run(2,'restore_verified',['rustc','@verified.args'])
