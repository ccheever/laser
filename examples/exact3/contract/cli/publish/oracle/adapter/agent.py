"""Join the lead's face implementation only after the publish-only comparison."""
from pathlib import Path
import hashlib,shutil,os

def join_agent(root,work,tree,rust,run,laser):
    agent=root.parent/'agent'
    stage=work/'face_module'
    stage.mkdir(exist_ok=True)
    for path in [agent/'faces.lsrk',agent/'values.lsrk',*(root.parent/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(path,stage/path.name)
    run(1,'agent_faces',[laser,'build','faces.lsrk','--symbol-prefix','cli_agent_','--release','--lean','--emit-abi','abi','--static-lib','libfaces.a'],stage)
    (work/'joined.rs').write_text('''
#[path="traced.rs"]
mod publisher;
pub use publisher::*;
#[path="face_module/abi/faces.rs"]
mod faces;
pub use faces::{cli_type_text,cli_tool_signature,cli_face_digest};
''')
    lib=work/'libcli_k.rlib'
    run(3,'joined_bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O','joined.rs','-L','native=.','-L','native=face_module','-l','static=publisher','-l','static=seams','-l','static=store','-l','static=edit','-l','static=faces','-o',lib])
    dest=tree/'contract/cli/src'
    for name in ['faces.rs','lib.rs']:
        assert (dest/name).read_bytes()==(rust/'contract/cli/src'/name).read_bytes()
    adapter=agent/'oracle/adapter'
    shutil.copyfile(adapter/'faces.rs',dest/'faces.rs')
    shutil.copyfile(adapter/'transport.rs',dest/'agent_transport.rs')
    with (dest/'lib.rs').open('a') as f:
        f.write('\nmod agent_transport;\n// '+hashlib.sha256(lib.read_bytes()).hexdigest()+'\n')
