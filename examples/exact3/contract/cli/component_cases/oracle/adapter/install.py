"""Stage dispatch and the existing locations forwarding adapter in scratch."""
from pathlib import Path
import os, re, shutil, subprocess, hashlib

root=Path(__file__).resolve().parents[2]
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'component'
tree=work/'tree'
assert (tree/'.cli-scratch-copy').exists()
src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
dest=tree/'contract/cli/src'
assert dest.resolve()!=src.resolve()

def replace_fn(text,name,statement):
    start=text.index('{',text.index('pub fn '+name+'('))
    end=text.index('\n}', start)
    return text[:start+1]+'\n    '+statement+text[end:]

def build():
    # Use the sibling's unmodified K implementation and ABI at this join.
    shutil.copy(root/'vendor/base/text.lsrk',work)
    code='from "text.lsrk" import base_validate, base_compare\nconst CLI_LOC_NONE: u32=4294967295\n'
    code+=(root.parent/'locations/map/component_costs.lsrk').read_text()
    (work/'costs.lsrk').write_text(code)
    cmd=[os.environ['LASER'],'build','costs.lsrk','--release','--lean','--static-lib','libcosts.a','--emit-abi','abi']
    subprocess.run(cmd,cwd=work,check=True)
    # Observe the original typed call arguments before K reads the loans.
    bridge=(work/'abi/costs.rs').read_text()
    at=bridge.index('    let st = unsafe { laser_cli_source_map_component_code_costs(')
    params='names instances nodes plan_nodes bindings handlers args surfaces surface_args looks slots actions derives regions inits bodies computed resources subjects pool'.split()
    capture=r'''
    if let Some(log) = std::env::var_os("COMPONENT_COSTS") {
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().create(true).append(true).open(log).unwrap();
        writeln!(f,"[FIELDS]",VALUES).unwrap();
    }
'''
    capture=capture.replace("FIELDS",",".join(["{:?}"]*len(params))).replace("VALUES",",".join(params))
    (work/'abi/loans.rs').write_text(bridge[:at]+capture+bridge[at:])
    (work/'link.rs').write_text('''mod costs { include!("abi/loans.rs"); }
pub use costs::cli_source_map_component_code_costs;
pub use costs::cli_source_map_component_costs;
mod text { include!("abi/component.rs"); }
pub use text::cli_component_request;
pub use text::cli_component_errors;
''')
    subprocess.run(['rustc','--crate-type=rlib','--crate-name=cli_k','--edition=2024','-O',
                    'link.rs','-L','native=.','-lstatic=component','-lstatic=costs','-o','libcli_k.rlib'],cwd=work,check=True)

def install():
    lib=(src/'lib.rs').read_text()
    imports=lib[lib.index('    if let Some(u) = file.uses.first()'):lib.index('    compile_file(file, None)')]
    assert 'contract-use-unresolved' in imports
    lib=replace_fn(lib,'compile','component_text(src, 0)')
    lib=replace_fn(lib,'compile_inline','component_text(src, 1)')
    lib=replace_fn(lib,'compile_at_tier','component_text(src, match tier { ComponentTier::Inline => 2, ComponentTier::Defs => 3, ComponentTier::Frames => 4 })')
    lib=replace_fn(lib,'compile_path_source_all','compile_path_output(path, src, mapped).map_err(|e| component_errors(e, false))')
    lib+='\nfn component_imports(file: &File) -> Result<(), CompileError> {\n'+imports+'    Ok(())\n}\n'
    lib+=(root/'oracle/adapter/text.rs').read_text()
    lib+='\n// '+hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()+'\n'
    (dest/'lib.rs').write_text(lib)
    # Preserve component_costs. Only replace the assigned code cost query.
    text=(root.parent/'locations/oracle/adapter/component_costs.rs').read_text()
    text=text[:text.index('    /// Instance and expanded')]+text[text.index('    /// Expanded code'):]
    # Reject offsets outside a single K loan before any narrowing.
    text=text.replace('names.len() as u32','u32::try_from(names.len()).expect("component name offset")')
    text=text.replace('i.component.len() as u32','u32::try_from(i.component.len()).expect("component name length")')
    text=text.replace('let mut names = vec![];',"""let mut names = vec![];
        assert!(self.sites.instances.len() <= u32::MAX as usize / 4, "component result length");""")
    text=text.replace('names.extend(i.component.as_bytes());','''assert!(names.len() <= u32::MAX as usize - i.component.len(), "component names length");
            names.extend(i.component.as_bytes());''')
    assert ' as u32' not in text
    (dest/'component_costs.rs').write_text(text)

if __name__=='__main__':
    build()
    install()
