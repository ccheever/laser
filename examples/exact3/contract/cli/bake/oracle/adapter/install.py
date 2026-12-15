"""Install only in the throwaway copy made by the lead's stock helper."""
from pathlib import Path
import os, shutil
work=Path.cwd()
tree=work/'tree'
assert (tree/'.cli-scratch-copy').exists()
src=tree/'contract/cli/src'
original=Path(os.environ['RUST_TREE'])/'contract/cli/src'
here=Path(__file__).resolve().parent
shutil.copyfile(here/'plan.rs',src/'bake_loan.rs')
(src/'lib.rs').write_text((original/'lib.rs').read_text()+'\nmod bake_loan;\n')
for name in ['activities','midi']:
    (src/(name+'.rs')).write_text((here/'shape.rs').read_text().replace('MODULE',name))
