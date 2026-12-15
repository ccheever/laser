"""One independent build of a kmutate copy. Reuse unchanged sibling modules."""
from pathlib import Path
import os,subprocess,re,sys,shutil

root=Path.cwd()
here=Path(__file__).resolve().parents[1]
os.chdir(here)
from check import tests,laser
from fixtures import fixtures
for f in Path('vendor/base').glob('*/*.lsrk'):
    shutil.copyfile(f,root/f.name)
shutil.copyfile('../types.lsrk',root/'types.lsrk')
cases=tests()+fixtures(lambda b:'b"'+''.join('\\x%02x'%c for c in b)+'"')
src='\n'.join((root/(x+'.lsrk')).read_text() for x in ['imports','bytes','img_dims','paths','media'])
(root/'mutant.lsrk').write_text(src+'\n'+cases.replace('pub fn test_web_', '@export_abi\npub fn test_web_'))
os.chdir(root)
subprocess.run([laser,'build','mutant.lsrk','--release','--lean','--static-lib','libcheck.a'],check=True)
names=re.findall(r'pub fn (test_web_\w+)\(',cases)
Path('verify.c').write_text('#include <stdint.h>\n'+''.join('extern uint32_t laser_'+n+'(uint32_t*);\n' for n in names)
    +'int main(void){uint32_t result;\n'+''.join('if(laser_'+n+'(&result)||result)return 1;\n' for n in names)+'return 0;}\n')
subprocess.run(['cc','verify.c','libcheck.a','-lm','-o','verify'],check=True)
subprocess.run(['./verify'],check=True,timeout=10)
