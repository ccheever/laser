from pathlib import Path
import re
def wasm(work,oracle,laser,run):
    import os,subprocess,shutil
    version=re.search(r'clang version (\d+)',subprocess.check_output(['clang','--version'],text=True))
    if version and not shutil.which('wasm-ld-'+version[1]):
        sysroot=Path(subprocess.check_output(['rustc','--print','sysroot'],text=True).strip())
        link=next((sysroot/'lib/rustlib').glob('*/bin/gcc-ld/wasm-ld'),None)
        if link:
            tool=work/('wasm-ld-'+version[1])
            if tool.is_symlink(): tool.unlink()
            tool.symlink_to(link)
            os.environ['PATH']=str(work)+os.pathsep+os.environ['PATH']
    names=re.findall(r'@export_abi\npub fn (cli_\w+)',(work/'profiles.lsrk').read_text())
    export=[arg for n in names for arg in ('--wasm-export','laser_'+n)]
    run(1,'wasm_build',[laser,'build','profiles.lsrk','--release','--lean','--target=wasm32',*export,'-o','profiles.wasm'])
    return run(2,'wasm',['node',oracle/'wasm.js',oracle/'columns.tsv'])
