"""Feed the same generated input to the stock and substituted pool decoders."""
from pathlib import Path
import os
import shutil
import subprocess

src=Path(__file__).with_suffix('.rs')
release=Path(os.environ['CARGO_TARGET_DIR'])/'release'
deps=['-Ldependency='+p for p in sorted({str(p.parent) for p in release.rglob('*.rlib')})]
compiler=[os.environ['PLAN_RUSTC'],'--cfg','test','--edition=2021','-O','-Cpanic=abort',
          '--extern','exact_plan='+str(release/'libexact_plan.rlib'),*deps]
shutil.copyfile(src,'pools.rs')
subprocess.run([*compiler,'--cfg','stock','--crate-name=stock','--crate-type=rlib',
                'pools.rs','-o','libstock.rlib'],check=True)
subprocess.run([*compiler,src,'--extern','stock=libstock.rlib',
                '--extern','plan_k_bindings=libplan_k_bindings.rlib','-L.','-o','pools'],check=True)
subprocess.run(['./pools'],check=True)
