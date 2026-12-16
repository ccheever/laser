import os,re

def flags(src):
    names=re.findall(r'@export_abi\s+pub fn (cli_\w+)\(',src)
    exports=[a for n in names for a in ['--wasm-export','laser_'+n]]
    return [os.environ['LASER'],'build','projection.lsrk','--release','--lean','--target=wasm32',
            '--wasm-ld-arg','-zstack-size=1048576',*exports,'-o','projection.wasm','--json']
