"""Rebuild a single kmutate copy and run the native ABI against the corpus."""
import os,sys,shutil,subprocess,re
from pathlib import Path

here=Path(__file__).resolve().parent
lead=Path(os.environ['CG_LEAD'])
sys.path.insert(0,str(lead/'oracle'))
from assemble import assemble
work=Path(os.environ['TMPDIR'])/'native'
work.mkdir(parents=True,exist_ok=True)
shutil.copyfile(lead/'types.lsrk',work/'types.lsrk')
(work/'groups.lsrk').write_text(assemble(here.parent,lead))
rust=(here/'abi.rs').read_text()
extra=''
for line in (here/'vectors.txt').read_text().splitlines():
    s,v=re.fullmatch(r'accessory cl_grouped_accessory\((.*)\)==(\d+)',line).groups()
    extra+=f'    assert_eq!(cl_ffi::cl_grouped_accessory({s}).unwrap(),{v});\n'
(work/'sample.rs').write_text(rust.replace('fn main(){','fn main(){\n'+extra))
cases=(here/'cases.tsv').read_text()
cases+=(here/'plans.tsv').read_text()
(work/'sample.tsv').write_text(cases)
for cmd in [[os.environ['LASER'],'build','groups.lsrk','--release','--lean','--static-lib','libgroups.a','--emit-abi','abi'],
            ['rustc','--edition=2024','sample.rs','-L.','-lstatic=groups','-o','sample'],
            ['./sample','sample.tsv']]:
    subprocess.run(cmd,cwd=work,check=True)

# A legal projected count is bounded by the input tree. Test the private
# decimal decoder at its wider u32 boundary too.
if os.environ.get('CG_MUTANT')=='value.lsrk':
    replay=(here/'replay.lsrk').read_text()
    (work/'boundary.lsrk').write_text((work/'groups.lsrk').read_text()+'\n'+replay)
    subprocess.run([os.environ['LASER'],'test','boundary.lsrk'],cwd=work,check=True)
