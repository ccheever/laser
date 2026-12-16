from marshal_ast import generate,here,syntax
from ids import ids
from pathlib import Path
import ast,json,os,re,shutil,sys
src=Path('work/contract/syntax/src')
orig=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
shutil.copyfile(orig/'lib.rs',src/'lib.rs')
rom=(here.parents[1]/'root.lsrk').read_text()
s='#![allow(dead_code,unused)]\n'+generate(True)+ids()+(here/'wire_io.rs').read_text()+(here/'call.rs').read_text()
for name in ['EXACT_RM_RESOURCE','EXACT_RM_SHAPE']:
    val=ast.literal_eval(re.search('^const CS_'+name+': .*?=(.*)$',rom,re.M)[1]).decode()
    s+='\n/// Name reserved for reduced motion.\npub const '+name+': &str='+json.dumps(val)+';\n'
entry=(here/'entry.rs').read_text()
# The fault exists only in this scratch overlay. The normal case calls
# the unmodified FFI and the other returns early without touching File.
entry=entry.replace('    let mut w = Input::default();','''    if std::env::var_os("NORM_SKIP").is_some(){return Ok(());}
    let mut w = Input::default();''')
(src/'normalize_vnext.rs').write_text(s+entry)
