"""One independent build of a kmutate copy. Reuse unchanged sibling modules."""
from pathlib import Path
import os,subprocess,re,sys,shutil

root=Path.cwd()
here=Path(__file__).resolve().parents[1]
os.chdir(here)
from check import tests,laser,literal
from fixtures import fixtures,flows,cache
if os.environ.get('WEB_MUTATION') in ('resource','stream'):
    from check import plan_source
    from fixtures import resources
    cases=resources(literal)
    src=plan_source(root/'resource.lsrk',root/'stream.lsrk')
else:
    for f in Path('vendor/base').glob('*/*.lsrk'):
        shutil.copyfile(f,root/f.name)
    shutil.copyfile('../types.lsrk',root/'types.lsrk')
    cases=tests()+fixtures(literal)+flows(literal)+cache(literal)+(root/'state.lsrk').read_text()
    src='\n'.join((root/x).read_text() for x in (root/'order').read_text().split())
(root/'mutant.lsrk').write_text(src+'\n'+cases.replace('pub fn test_web_', '@export_abi\npub fn test_web_'))
os.chdir(root)
subprocess.run([laser,'build','mutant.lsrk','--release','--lean','--static-lib','libcheck.a'],check=True)
names=re.findall(r'pub fn (test_web_\w+)\(',cases)
Path('verify.c').write_text('#include <stdint.h>\n'+''.join('extern uint32_t laser_'+n+'(uint32_t*);\n' for n in names)
    +'int main(void){uint32_t result;\n'+''.join('if(laser_'+n+'(&result)||result)return 1;\n' for n in names)+'return 0;}\n')
subprocess.run(['cc','verify.c','libcheck.a','-lm','-o','verify'],check=True)
result=subprocess.run(['./verify'],timeout=10)
if result.returncode==1: sys.exit(41)
result.check_returncode()
