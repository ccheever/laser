"""Replay extracted Rust name helpers against the actual ABI."""
from pathlib import Path
import os
here=Path(__file__).resolve().parent

def generate(work,run):
    src=Path(os.environ['RUST_TREE'])/'contract/lower/src'
    code=(src/'components.rs').read_text()
    ctx=code[code.index('pub(crate) struct ContextKey'):code.index('#[derive(Debug, Clone)]')]
    frames=(src/'components_frames.rs').read_text()
    key=frames[frames.index("    type Row<'a> ="):frames.index("    fn indices<'a, T: PartialEq>")]
    (work/'original.rs').write_text(ctx+'\ntype Span=u32;\n'+key)
    (work/'generated.rs').write_text((here/'generated.rs').read_text())
    run(['rustc','-O','--edition=2021','generated.rs','-L','.','--extern','cl_ffi=libcl_ffi.rlib','-o','generated'],'generated_build')
    count=int(run(['./generated'],'generated'))
    assert count>=1_000_000
    return dict(inputs_per_entry=count,seed='cb391deb')
