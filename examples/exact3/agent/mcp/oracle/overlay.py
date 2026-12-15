"""Disposable Cargo overlay. Keep the tests and host interface at the pin."""
from pathlib import Path
import os
here=Path(__file__).resolve().parent
root=Path(os.environ['RUST_TREE'])
work=Path(os.environ['S'])
dest=work/'overlay'
# The operation adapter's overlay expects a lane. Use the selected checkout
# and leave agent/ available for the consumer, keeping its own types intact.
upstream=here.parent/'vendor/operation/adapter/overlay.py'
script=upstream.read_text().replace("{'store', 'Cargo.lock'","{'agent', 'store', 'Cargo.lock'")
exec(compile(script,str(upstream),'exec'),{'__file__':str(upstream)})
crate=dest/'agent/mcp'
src=crate/'src'
(src/'bin').mkdir(parents=True,exist_ok=True)
orig=root/'agent/mcp'
for rel in ['Cargo.toml']:
    link=crate/rel
    if not link.is_symlink():link.symlink_to(orig/rel)
tests=crate/'tests'
if tests.is_symlink(): tests.unlink()
tests.mkdir(exist_ok=True)
for path in [*sorted((orig/'tests').glob('*.rs')),here/'extra.rs']:
    link=tests/path.name
    if not link.is_symlink():link.symlink_to(path)
def write(p,data):
    if not p.exists() or p.read_text()!=data:p.write_text(data)
write(crate/'build.rs','''fn main(){
    let s=std::env::var("S").unwrap();
    println!("cargo:rustc-link-search=native={s}");
    println!("cargo:rustc-link-lib=static=mcp");
    println!("cargo:rerun-if-changed={s}/libmcp.a");
}''')
def code(name):return (here/'adapter'/(name+'.rs')).read_text()
lib=(orig/'src/lib.rs').read_text()
lib=lib[lib.index('pub use dev_preflight'):lib.index('/// Session-scoped stdio MCP server')]
lib=lib[:lib.index('impl Default for SessionBudget')] + lib[lib.index('/// Current cumulative usage'):]
lib=lib.replace('BTreeSet, ','').replace('mcp_progressive_tools, ','')
for name in ['RegisterError','ContextError']:
    lib=lib[:lib.index('impl fmt::Display for '+name)]+lib[lib.index('impl std::error::Error for '+name):]
dev=(orig/'src/dev_preflight.rs').read_text()
dev=dev[dev.index('pub const MAX_SOURCE_BYTES'):dev.index('const LOCAL_FILE_CHECK')]
write(src/'lib.rs',lib+'\npub mod dev_preflight;\n'+code('driver')+'\n'+code('session')+'\n'+code('host'))
write(src/'dev_preflight.rs',dev+code('dev'))
write(src/'bin/exact_agent_mcp.rs',code('main'))
