"""Build the five published K archives with only this crate and Laser installed."""
import os
from pathlib import Path
import subprocess
import mutations as m

def main():
    out=Path(os.environ['CARGO_TARGET_DIR'])/'painter-standalone'
    out.mkdir(parents=True,exist_ok=True)
    libraries={
        'painter':('gp',m.read(*m.GEOM)),
        'exgl':('exgl',m.read('vendor/base/007/text','glyph')),
        'engine':('engine',m.engine.source(out)),
        'copy_plan':('copy_plan',m.copies.source()),
        'driver':('driver',m.driver.source()),
    }
    for name,(archive,body) in libraries.items():
        src=out/(name+'.lsrk')
        src.write_text(body)
        subprocess.run([os.environ['LASER'],'build',src,'--lean','--release',
                        '--static-lib',out/('lib'+archive+'.a')],check=True)
        print('Built',name,flush=True)

if __name__=='__main__':
    main()
