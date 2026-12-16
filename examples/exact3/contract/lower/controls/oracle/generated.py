"""Stream the original private Rust bodies' observations straight to the K ABI."""
from check import *
from harvest import overlay,install

def generated(tree):
    path=overlay(tree,"generated")
    lower=path/'contract/lower/src'
    install(lower,True,False)
    wire=lower/'controls_wire.rs'
    code=wire.read_text()
    stub='fn private_loan(_: u32, _: &str) -> Option<Vec<u8>> { None }'
    assert stub in code
    code=code.replace(stub, 'use crate::controls_generated::private_loan;')
    i=code.index('let mut row = format!')
    j=code.index('\n    }\n}',i)
    wire.write_text(code[:i]+'crate::controls_generated::verify(op,&self.data,&bytes);'+code[j:])
    run('gen_abi','rustc','--edition=2024','--crate-name','cl_ffi','--crate-type=rlib','abi/controls.rs',
        '-O','-L','.','-l','static=controls','-o','libcl_ffi.rlib')
    env['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join(['-L',f'dependency={work}','--extern',f'cl_ffi={work}/libcl_ffi.rlib'])
    with (lower/'lib.rs').open('a') as f: f.write('\n#[allow(missing_docs)] pub mod controls_generated;\n')
    ref=(lower/'asserts.rs').read_text()
    setup=ref[ref.index('    let file = checked.file;'):ref.index('    if let Err(e) = l.declare_shapes')]
    windows=(here/'adapter/windows.rs').read_text()
    assert 'const WINDOW: usize = 1 << 20;' in windows
    (lower/'controls_windows.rs').write_text(windows.replace('1 << 20;', '8;'))
    (lower/'controls_generated.rs').write_text((here/'generated.rs').read_text().replace('// CONSTRUCT',setup))
    examples=lower.parent/'examples'
    examples.mkdir(exist_ok=True)
    (examples/'controls_generated.rs').write_text('fn main(){contract_lower::controls_generated::run();}')
    run("gen_build","cargo","rustc","--release","--offline","--locked","-p","contract-lower","--example","controls_generated",cwd=path)
    output=run("generated",work.parent/'release/examples/controls_generated')
    print(output,flush=True)
    return dict(line.split('=') for line in output.splitlines())
if __name__=='__main__': generated(Path(env['RUST_TREE']))
