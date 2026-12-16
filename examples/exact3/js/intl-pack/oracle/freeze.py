"""Offline foreign data projection. K requests ICU fields in provider order."""
import os,subprocess,sys,shutil
from pathlib import Path
w=Path(sys.argv[1])
work=Path(os.environ['K_LIB'])
examples=w/'examples'
shutil.copyfile('oracle/freeze.rs',examples/'provider_fields.rs')
shutil.copyfile('oracle/fields.rs',examples/'fields.inc')
subprocess.run(['cargo','rustc','--offline','--locked','--release','--example','provider_fields',
                '--','-L',work,'-l','static=provider'],check=True,cwd=w,
               env=dict(os.environ,K_PROVIDER=str(work/'provider.rs')))
subprocess.run([Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/provider_fields'],cwd=w,check=True)
