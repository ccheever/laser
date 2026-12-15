"""Use unmodified emitted codecs and private records with the stock rlib."""
import os
from pathlib import Path
import re
import shutil
import subprocess

root=Path(os.environ['LANE_ROOT'])/'rust'
src=root/'plan/src'
target=Path(os.environ['CARGO_TARGET_DIR'])/'release'
oracle=Path(__file__).parent
text=(src/'collection.rs').read_text()
files=[text,(src/'collection/paging.rs').read_text(),(src/'collection/account.rs').read_text()]
data='\n'.join(re.findall(r'(?ms)^(?:pub )?struct (?:OriginOrder|Paging|AccountPartition|WriteSite|ServedPart|Declaration) \{.*?^\}', '\n'.join(files)))
data+='\ntype WriteSites=Vec<WriteSite>;\n'
data+=re.search(r'(?ms)^fn read_sites\(.*?^\}',text).group()+'\n'
Path('declarations.rs').write_text(data)
for name in ['collection.rs','account_collection.rs','paged_collection.rs']:
    shutil.copyfile(Path('case-0')/name,name)
shutil.copyfile(oracle/'fields.rs','fields.rs')
rustc=subprocess.check_output(['rustup','which','rustc'],cwd=root,text=True).strip()
dirs=sorted({str(f.parent) for f in target.rglob('*.rlib')})
subprocess.run([rustc,'--edition=2021','-Cpanic=abort','-Copt-level=3','-Adead_code','fields.rs',
                '--extern','exact_plan='+str(target/'libexact_plan.rlib'),*['-Ldependency='+p for p in dirs]],check=True)
subprocess.run(['./fields'],check=True)
