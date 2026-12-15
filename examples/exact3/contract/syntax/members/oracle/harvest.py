from pathlib import Path
import os, shutil, sys

oracle=Path(__file__).parent
base=Path(os.environ["RUST_TREE"])
src=Path("work/contract/syntax/src")

def setup():
    def exclude(parent,names):
        return {n for n in names if n in ('.git','target') or
                (Path(parent)/n).resolve()==Path(os.environ['CARGO_TARGET_DIR']).resolve()}
    shutil.copytree(base,'work',symlinks=True,ignore=exclude)
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod capture;\nmod projection;\n')
    shutil.copy(oracle/'capture.rs',src/'capture.rs')
    shutil.copy(oracle/'adapter/view.rs',src/'projection.rs')
    def inject(file,needle,code):
        p=src/(file+'.rs')
        s=p.read_text()
        assert s.count(needle)==1,needle
        p.write_text(s.replace(needle,needle+'\n    '+code))
    for fn,ret in [('is_method','bool'),('method_fix','String'),('refusal','Option<String>')]:
        inject('idioms',f'pub fn {fn}(name: &str) -> {ret} {{',
               'crate::capture::emit(format!("'+fn+'\\t{}",crate::capture::hex(name)));')
    inject('idioms','pub fn method_form(name: &str, args: &[crate::Expr]) -> String {',
           'crate::capture::args(name,args);')
    inject('tool','pub fn derive(tool: &str, clause: &str) -> String {',
           r'crate::capture::emit(format!("tool\t{}\t{}",crate::capture::hex(tool),crate::capture::hex(clause)));')
    inject('members','pub fn after(c: &Component) -> Self {',
           r'crate::capture::emit(format!("after\t{}",crate::capture::words(&[c.states.len() as _,c.persist.len() as _,c.derives.len() as _,c.resources.len() as _,c.mutations.len() as _,c.actions.len() as _,c.tasks.len() as _,c.sequences.len() as _])));')
    inject('test_steps','pub fn named(word: &str) -> Option<Self> {',
           r'crate::capture::emit(format!("named\t{}\t{}",stringify!($name),crate::capture::hex(word)));')
    inject('anatomy','pub fn take_marks(view: &mut [Node]) -> Vec<Mark> {',
           'crate::capture::view(view)\n}\npub(crate) fn stock_marks(view: &mut [Node]) -> Vec<Mark> {')

if __name__=='__main__':
    if sys.argv[1]=='setup':
        setup()
    else:
        lines=Path('capture.tsv').read_text().splitlines()
        Path('inputs.tsv').write_text(''.join(x+'\n' for x in sorted(set(lines))))
        print(len(lines),'calls',len(set(lines)),'unique projections')
