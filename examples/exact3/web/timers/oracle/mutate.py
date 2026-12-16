"""Build the mutated group with the exact base definitions it calls."""
import os, re, subprocess
from pathlib import Path
root=Path.cwd()
os.chdir(Path(__file__).resolve().parents[1])
part=os.environ['TIMER_PART']
files=['writer','turn_work','clock','wall_time']
entries={'turn_work':'turn','clock':'clock,action,cold,preflight,retire,enabled,handoff,interval,requirement',
         'wall_time':'reads,admit,row,events,sample','writer':''}
src='\n'.join((root/(f+'.lsrk')).read_text() for f in files if f=='writer' or part=='writer' or part==f)
base=Path('vendor/base/text.lsrk').read_text()+'\n'+Path('vendor/base/number.lsrk').read_text()
def definition(name):
    return re.search(r'(?m)^(?:pub )?fn '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',base)[0]
deps='\n'.join(definition(n) for n in ('base_scalar','base_validate','base_find','base_compare','base_digits'))
# Keep the production functions for vector replay. Test the same mutated
# bodies with controllable storage and a corruptible source template too.
limits=[]
if part=='clock':
    def test_copy(name,parameter,old,new):
        start=src.index('fn web_timers_'+name+'(')
        end=src.index('\n\n',start)
        body=src[start:end]
        assert old in body
        return body.replace(name+'(',name+'_test('+parameter+', ',1).replace(old,new)
    src+='\n'+test_copy('wire','budget: u32','var b: Arena[u8]=arena_new(0)','var b: Arena[u8]=arena_new(budget)')
    src+='\n'+test_copy('helper','template: Slice[u8]','WEB_TIMERS_HELPER','template')
    src+='\n'+Path('oracle/clock_limits.lsrk').read_text()
    limits=['limits']
joined=root/'mutated.lsrk'
joined.write_text(deps+'\n'+re.sub('(?m)^from .*','',src))
wasm=root/'mutated.wasm'
subprocess.run([os.environ['LASER'],'build',joined,'--release','--lean','--target=wasm32','-o',wasm],check=True)
subprocess.run(['node','oracle/wasm.mjs',wasm,os.environ.get('TIMER_CASE',entries[part]),*limits],check=True,timeout=90)
