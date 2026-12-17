"""Local semantic fault injection and dynamic writable-view regression tests."""
import os, sys, shutil, subprocess, tempfile
from lang import parse, compile_object, Machine, View, Error
from evidence import MachO, verify
from meaning import validate
ROOT=os.path.dirname(os.path.abspath(__file__))
def run(args, cwd=None):
    p=subprocess.run(args,cwd=cwd,capture_output=True,text=True)
    assert p.returncode==0, p.stderr
    return p.stdout

def test():
    with tempfile.TemporaryDirectory(prefix='rill-revision-') as td:
        source='''
spec touch(a: edit64, b: edit64) fails 88 { a[0]=7; b[0]=9; return 1; }
spec slices(data: edit64, lo: u64, hi: u64, end: u64) fails 77 {
    view a = data[0:hi]; view b = data[lo:end];
    return touch(a,b);
}
'''
        obj=td+'/views.o'; exe=td+'/views'; compile_object(source,obj)
        c=td+'/main.c'
        open(c,'w').write('''#include <stdint.h>
#include <assert.h>
extern uint64_t slices(uint64_t*,uint32_t,uint64_t,uint64_t,uint64_t);
int main(void) { uint64_t a[]={1,2,3,4};
assert(slices(a,4,2,2,4)==1 && a[0]==7 && a[2]==9);
a[0]=1; a[2]=3;
assert(slices(a,4,1,2,4)==77 && a[0]==1 && a[2]==3);
assert(slices(a,4,0,0,4)==88 && a[0]==1);
assert(slices(a,4,4,2,4)==88 && a[0]==7);
assert(slices(a,4,2,2,5)==77);
return 0; }''')
        run(['clang','-O2',c,obj,'-o',exe]); verify(source,exe); run([exe])
        fs=parse(source)
        for lo,hi,end,want in [(2,2,4,1),(1,2,4,77),(0,0,4,88),(4,2,4,88),(2,2,5,77)]:
            assert Machine(fs).run('slices',[View([1,2,3,4]),lo,hi,end])==want
        for args in ['a,a','a,b']:
            bad='spec f(a: edit64,b: edit64) fails 0 { return 1; } spec g(d: edit64) fails 0 { view a=d[0:3]; view b=d[1:4]; return f('+args+'); }'
            try: parse(bad)
            except Error as e: assert 'conflicting edit' in str(e)
            else: raise AssertionError('definite overlap admitted')
        for n in ('lang.py','refinement.py','evidence.py','meaning.py','build.py','check.py'):
            shutil.copyfile(ROOT+'/'+n,td+'/'+n)
        original=open(td+'/lang.py').read()
        probe='spec primitive(a: u64, b: u64) fails 0 { return (a ^ b) | (a & ~b); }'
        open(td+'/probe.src','w').write(probe)
        open(c,'w').write('int main(void) { return 0; }')
        faults=[("'^':'eor'","'^':'orr'"),("'&':'and'","'&':'eor'"),("'|':'orr'","'|':'and'"),("self.emit('mvn x10, x10')","self.emit('neg x10, x10')")]
        for index,(old,new) in enumerate(faults):
            assert old in original
            open(td+'/lang.py','w').write(original.replace(old,new))
            rejected=td+'/reject%d.o'%index
            p=subprocess.run([sys.executable,'-B',td+'/build.py',td+'/probe.src',rejected],cwd=td,capture_output=True,text=True)
            assert p.returncode and 'logical meaning mismatch' in p.stderr and not os.path.exists(rejected),p.stderr
            # Bypass the new rule solely to construct fault fixtures. The files
            # on disk and their identity remain identical for the linked CLI.
            script="import meaning; meaning.validate=lambda *a: None; from lang import compile_object; s=open('probe.src').read(); compile_object(s,'one.o'); compile_object(s,'two.o'); assert open('one.o','rb').read()==open('two.o','rb').read()"
            run([sys.executable,'-B','-c',script],td)
            broken=td+'/broken'; run(['clang',c,td+'/one.o','-o',broken])
            # Independent decoder checks actual linked bytes without rebuilding.
            try: validate(parse(probe),MachO(broken))
            except Error as e: assert 'logical meaning mismatch' in str(e)
            else: raise AssertionError('incorrect primitive certified')
            p=subprocess.run([sys.executable,'-B',td+'/check.py',td+'/probe.src',broken],cwd=td,capture_output=True,text=True)
            assert p.returncode and 'logical meaning mismatch' in p.stderr,p.stderr
            # Never execute broken, one.o or two.o.
        print('PASS 4 systematic translator faults: identical rebuilds, build and linked CLI refusal; erroneous images never executed.')
        print('PASS guarded dynamic writable slices: disjoint, overlapping, empty, bounds failure, evaluator agreement and static overlap refusals.')
if __name__=='__main__': test()
