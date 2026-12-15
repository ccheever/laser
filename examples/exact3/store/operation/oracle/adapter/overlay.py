"""Assemble a disposable Rust workspace with the original tests and public types.

Copy only type definitions, view accessors, forwarding conveniences and tests.
Build products and adapted modules are confined to scratch.
"""
import os
import re
from pathlib import Path

root = Path(os.environ['RUST_TREE']).resolve()
scratch = Path(os.environ['S'])
target = scratch / 'overlay'
here = Path(__file__).resolve().parent
reference = root / 'store/operation'


def overlay(src, dst, exclude):
    dst.mkdir(exist_ok=True)
    for path in src.iterdir():
        link = dst / path.name
        if path.name in exclude:
            continue
        if link.is_symlink():
            link.unlink()
        link.symlink_to(path)


overlay(root, target, {'store', 'Cargo.lock', 'target'})
(target/'Cargo.lock').write_bytes((root/'Cargo.lock').read_bytes())
overlay(root/'store', target/'store', {'operation'})
crate = target/'store/operation'
overlay(reference, crate, {'src', 'build.rs'})
dest = crate / 'src'
dest.mkdir(exist_ok=True)


def source(name):
    return (reference/'src'/f'{name}.rs').read_text()


def adapter(name):
    return (here/f'{name}.rs').read_text()


def between(text, start, stop):
    i = text.index(start)
    return text[i:text.index(stop, i)]


lib = source('lib')
prefix = lib[:lib.index("impl Value<'_>")].replace('#![forbid(unsafe_code)]', '#![deny(unsafe_code)]')
prefix = prefix.replace('    Compare, Form, Instruction, Type,', '    Form,')
# The only unsafe code is the compiler-generated FFI module.
prefix = prefix.replace(", MAX_STACK,", ",") + "\n#[cfg(test)] use form::Instruction;\n"
views = between(lib, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Held', '    pub(crate) fn reset')
views = views.replace(' && proposal.changed', '').replace('    changed: bool,','').replace('        changed: false,','')
views = views[:views.index('                if !proposals')] + views[views.index('                let read = &self.reads[index]'):]
# Replace the entire iterator body, including its field selection.
views = (views[:views.index('    /// Yield')] + '}\n' + adapter('diff') +
         views[views.index('const EMPTY_VALUE'):])
default = between(lib, 'impl<Row: Copy> Default', 'struct Stack')
(dest/'lib.rs').write_text(prefix + views + '}\n' + default + adapter("transport") + adapter("range") + adapter('lib') +
                           lib[lib.index('#[cfg(test)]\n#[path'):])
form = source('form')
consts = ''
for k, v in re.findall(r'const OP_(DIGEST|MAX_\w+): u\d+=(\d+)', (scratch/'constants.lsrk').read_text()):
    consts += f'pub const {k}: {"u64" if k=="DIGEST" else "usize"} = {v};\n'
types = between(form, '#[derive(Clone, Copy, Debug, PartialEq, Eq)]', 'impl Kind')
fields = between(form, '#[derive(Clone, Copy)]\npub struct Fields', '    pub fn iter')
fields += '''    pub fn iter(self) -> impl Iterator<Item=u32> + 'a {
        (0..self.len()).map(move |i| match self.0 {
            FieldWords::Native(n) => n[i],
            FieldWords::Encoded(b) => ffi::op_word(b, i as u32).unwrap()
        })
    }
}
'''
fields += between(form, 'impl fmt::Debug for Fields', '#[derive(Clone, Copy, Debug)]\nstruct Params')
view = between(form, '    pub fn bytes(&self)', '/// Owned operation bytes')
(dest/'form.rs').write_text(consts + types + fields + adapter("form") + "impl<'a> Form<'a>{\n" + view +
                             form[form.index('#[cfg(test)]\n#[path'):])
agent = source('agent')
declarations = between(agent, '#[derive', 'fn insert_sorted') + between(agent,'#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]','    pub fn to_hex')
declarations += '}\n' + between(agent,'#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct DryRun','pub(crate) fn hash_value')
functions = ''
for name in ['dry_run','dry_run_authorized','verify_receipt','probe_affordances','authorize_and_evaluate']:
    functions += between(agent, 'pub fn '+name+'<', '\n}') + '\n}\n'
(dest/'agent.rs').write_text(declarations + functions + adapter("agent"))
sha = source('sha256')
(dest/'sha256.rs').write_text('#[cfg(test)]\n'+adapter('sha') + sha[sha.index('#[cfg(test)]\nmod tests'):])
(crate/'build.rs').write_text('''fn main(){
    let s=std::env::var("S").unwrap();
    println!("cargo:rustc-link-search=native={s}");
    println!("cargo:rustc-link-lib=static=operation");
    println!("cargo:rerun-if-changed={s}/liboperation.a");
}
''')
