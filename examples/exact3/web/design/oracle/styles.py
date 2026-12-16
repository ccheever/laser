"""Build the native styles table from its own module and sibling record."""
from stage import root, work
import os, shutil, subprocess

def build():
    for name in ('design_rows.lsrk','styles.lsrk'):
        shutil.copyfile(root/name,work/name)
    cmd=['build','styles.lsrk','--owner','WebDesignStyles','--release','--lean',
         '--emit-abi','styleabi','--static-lib','libdesign_styles.a']
    subprocess.run([os.environ['LASER'],*cmd],cwd=work,check=True)
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','design_styles',
                    '-O','styleabi/styles.rs','-L','.','-l','static=design_styles','-o','libdesign_styles.rlib'],cwd=work,check=True)
    return 'laser '+' '.join(cmd)


def probe():
    from harvest import tree
    from boundary import checked
    tokens=(tree/'web/src/tokens.rs').read_text()
    (work/'shape_methods.rs').write_text(tokens[:tokens.index('/// A host')])
    output=(tree/'web/src/output.rs').read_text()
    (work/'stock_output.rs').write_text(output[output.index('pub(crate) fn append_scheme'):output.index('pub(crate) fn open_document')])
    shutil.copyfile(root/'oracle/adapter/styles.rs',work/'styles_adapter.rs')
    shutil.copyfile(root/'oracle/style_probe.rs',work/'style_probe.rs')
    count,refused=checked('design_styles','styleabi/styles.rs','style_probe.rs',['add','dump','assess','document','fork','size'])
    return dict(command='./probe sweep',small_budget_rechecks=16384,comparisons=count,pair_edits=count,refused_bypasses=refused)
