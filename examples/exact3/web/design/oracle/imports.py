"""Build the native import table from its own module and sibling record."""
from stage import root, work
import os, shutil, subprocess

def build():
    for name in ('design_rows.lsrk','imports.lsrk'):
        shutil.copyfile(root/name,work/name)
    cmd=['build','imports.lsrk','--owner','WebDesignImports','--release','--lean',
         '--emit-abi','mapabi','--static-lib','libdesign_imports.a']
    subprocess.run([os.environ['LASER'],*cmd],cwd=work,check=True)
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','design_imports',
                    '-O','mapabi/imports.rs','-L','.','-l','static=design_imports','-o','libdesign_imports.rlib'],cwd=work,check=True)
    return 'laser '+' '.join(cmd)

if __name__=='__main__': build()

def probe():
    from harvest import tree
    tokens=(tree/'web/src/tokens.rs').read_text()
    # Preserve the original source accessors and overlay implementation.
    access=tokens[tokens.index('    pub fn source_at'):tokens.index('    pub fn check_imports')]
    overlay=tokens[tokens.index('fn overlays('):tokens.index('fn edit_session(')]
    (work/'stock_imports.rs').write_text('mod pinned { use super::*; impl Reference {\n'+access+'''
    pub fn replace(&mut self,path:&Path,value:&str)->i64 {
        if path==self.app.join("app.contract") {return -2}
        let Some(t)=self.imported.get_mut(path) else {return -4};
        *t=value.to_owned();
        0
    }
}
'''+overlay+'}\n')
    shutil.copyfile(root/'oracle/adapter/imports.rs',work/'imports_adapter.rs')
    shutil.copyfile(root/'oracle/import_probe.rs',work/'import_probe.rs')
    from boundary import checked
    count,refused=checked('design_imports','mapabi/imports.rs','import_probe.rs',['put','find','row','count'])
    return dict(command='./probe sweep',small_budget_rechecks=16384,edits=count,lookups=2*count,refused_bypasses=refused)
