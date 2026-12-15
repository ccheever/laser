from pathlib import Path
import os,re,subprocess,shutil

def flags(src):
    names=re.findall(r'@export_abi\s+pub fn (cli_\w+)\(',src)
    exports=[a for n in names for a in ['--wasm-export','laser_'+n]]
    return [os.environ['LASER'],'build','projection.lsrk','--release','--lean','--target=wasm32',
            '--wasm-ld-arg','-zstack-size=1048576',*exports,'-o','projection.wasm','--json']

if __name__=='__main__':
    import join
    work=Path(os.environ['CARGO_TARGET_DIR'])/'cli-projection'
    shutil.copy('oracle/wasm.js',work)
    subprocess.run(flags(join.join(work)),cwd=work,check=True)
    subprocess.run(['node','wasm.js'],cwd=work,check=True)
