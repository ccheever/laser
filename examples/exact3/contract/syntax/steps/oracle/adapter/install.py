from pathlib import Path
import os,shutil
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
dest=Path('work/contract/syntax/src')
shutil.copytree(src,dest,dirs_exist_ok=True)
here=Path(__file__).parent
for name in 'json layout_step media_session midi sounds'.split():
    (dest/'parser'/f'{name}.rs').write_text('')
code=(here/'bridge.rs').read_text()+(here/'convert.rs').read_text()
code=code.replace("// TRACE",(here/"trace.rs").read_text())
p=dest/'parser.rs'
p.write_text(p.read_text().replace("struct Parser<'src> {","struct Parser<'src> {\n    step_tokens: std::cell::OnceCell<Option<(Vec<u32>,Vec<u8>)>>,"))
p=dest/'parser/migration.rs'
p.write_text(p.read_text().replace('            source: "",','            step_tokens:Default::default(),\n            source: "",'))
# The fault controls are excluded from Cargo integration.
code=code.replace('let limit = || SyntaxError {', '''#[cfg(steps_trace)]
        if skip(op){return Err(SyntaxError{id:"skipped",span:self.peek().span,message:String::new()})}
        let limit = || SyntaxError {''',1)
for name,num,result in [('is_launch',6,'false'),('same_launch',7,'false'),('launch_word',8,'""')]:
    start=code.index('{',code.index('fn '+name+'('))+1
    code=code[:start]+f'\n    #[cfg(steps_trace)] if skip({num}){{return {result}}}\n'+code[start:]
assert 'if skip(op)' in code
code+='\n#[cfg(steps_trace)] mod audit {\n'+(here/'audit.rs').read_text()+'\npub(super) fn suppressed(op:u32)->bool {skip(op)}\n}\n#[cfg(steps_trace)] use audit::suppressed as skip;\n#[cfg(steps_trace)] pub use audit::{steps_skip,steps_hits,steps_count_limits};\n'
(dest/'parser/steps.rs').write_text(code)
with (dest/'parser.rs').open('a') as f:
    f.write('\n#[cfg(steps_trace)] pub use steps::{steps_skip,steps_hits,steps_count_limits};\n')
observed=Path("observed")
shutil.copytree(src,observed,dirs_exist_ok=True)
for path in [observed,dest]:
    with (path/'parser.rs').open('a') as f:
        f.write('\n#[cfg(steps_trace)]\n'+(here.parent/'probes.rs').read_text())
