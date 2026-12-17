#!/usr/bin/env python3
"""Extra revision checks; faulty linked images are inspected, never run."""
import pathlib, subprocess, sys, tempfile, shutil, time
from build import generate, Error
ROOT=pathlib.Path(__file__).resolve().parent
SOURCE='''def edits(a: edit64, b: edit64) -> u64:
    a[0] = 71
    b[0] = 83
    return 1

def lend(data: edit64, base: u64, size: u64, other: u64) -> u64:
    parent = view(data, base, len(data) - base)
    a = view(parent, 0, size)
    b = view(data, other, size)
    return edits(a, b)

def lengths(a: edit64, b: read64) -> u64:
    return len(a) + len(b)

def empty_lend(data: edit64, where: u64, count: u64) -> u64:
    a = view(data, where, count)
    b = view(data, where, count)
    return lengths(a, b)

def bits(a: u64, b: u64) -> u64:
    return ((a & b) | (a ^ b)) ^ ~eor(a, b)

def vectors(data: edit64) -> u64:
    a = vload(data, 0)
    b = vload(data, 2)
    vstore(data, 0, (a & b) | (a ^ ~b))
    return 1
'''
DRIVER='''#include <stdint.h>
#include <assert.h>
#include <string.h>
typedef uint64_t U;
extern U lend(U*,uint32_t,U,U,U),bits(U,U),vectors(U*,uint32_t),empty_lend(U*,uint32_t,U,U);
int main(void) {
 U d[8], saved[8];
 for (U base=0;base<8;base++) for(U size=1;size<=8-base;size++)
 for(U other=0;other<=8-size;other++) {
   for(int i=0;i<8;i++)d[i]=i+100;
   memcpy(saved,d,sizeof d);
   U result=lend(d,8,base,size,other);
   int overlap=base<other+size && other<base+size;
   assert(result==(overlap?UINT64_MAX:1));
   if(!overlap){saved[base]=71;saved[other]=83;}
   assert(!memcmp(d,saved,sizeof d));
 }
 assert(empty_lend(d,8,8,0)==0);
 assert(empty_lend(d,8,2,1)==UINT64_MAX);
 assert(empty_lend(d,8,9,0)==UINT64_MAX);
 U state=17;
 for(int i=0;i<1000;i++){
   state=state*6364136223846793005ULL+1; U a=state;
   state=state*6364136223846793005ULL+1; U b=state;
   assert(bits(a,b)==(((a&b)|(a^b))^~(a^b)));
   U v[4]={a,b,b,a}; assert(vectors(v,4)==1);
   assert(v[0]==((a&b)|(a^~b)) && v[1]==((b&a)|(b^~a)));
 }
 return 0;
}
'''
def run(args, good=True):
 p=subprocess.run(list(map(str,args)),capture_output=True,text=True)
 assert (p.returncode==0)==good, p.stdout+p.stderr
 return p

def main():
 with tempfile.TemporaryDirectory(prefix='relation-revision-') as tmp:
  t=pathlib.Path(tmp); src=t/'probe.src';src.write_text(SOURCE)
  driver=t/'driver.c'; driver.write_text(DRIVER)
  for f in ('build.py','check.py','meaning.py'): shutil.copyfile(ROOT/f,t/f)
  py=[sys.executable,'-B']
  run(py+[t/'build.py',src,t/'good.o'])
  run(['clang','-O3',driver,t/'good.o','-o',t/'good'])
  print(run(py+[t/'check.py',src,t/'good']).stdout,end='')
  run([t/'good'])
  # Definite overlap still fails statically, even when read/edit rights differ.
  for kind in ('edit64','read64'):
   bad=f'def h(a: edit64, b: {kind}) -> u64:\n    return 1\ndef f(a: edit64) -> u64:\n    x = view(a, 1, 3)\n    y = view(a, 2, 2)\n    return h(x, y)\n'
   try: generate(bad)
   except Error as e: assert 'conflicting loans' in str(e)
   else: raise AssertionError('accepted definite overlap')
  compiler=t/'build.py'; original=compiler.read_text()
  checker=t/'check.py'; checked=checker.read_text()
  # Same wrong translator builds both the target and the checker's fresh object.
  for old,new in (("ast.BitAnd:'&'","ast.BitAnd:'^'"),
                  ("ast.BitOr:'|'","ast.BitOr:'&'"),
                  ("ast.BitXor:'^'","ast.BitXor:'|'"),
                  ("self.bitwise(n,'~',a,t)","self.bitwise(n,'^',a,t,a)"),
                  ("self.bitwise(n,'^',a,'u64',b)","self.bitwise(n,'|',a,'u64',b)")):
   assert old in original
   compiler.write_text(original.replace(old,new))
   run(py+[compiler,src,t/'wrong.o'])
   run(py+[compiler,src,t/'again.o'])
   assert (t/'wrong.o').read_bytes()==(t/'again.o').read_bytes()
   run(['clang','-O3',driver,t/'wrong.o','-o',t/'wrong'])
   p=run(py+[t/'check.py',src,t/'wrong'],False)
   assert 'disagrees with machine operation' in p.stderr,p.stderr
   checker.write_text(checked.replace('        verify_operations(text,b)', '        # semantic check disabled for control experiment'))
   run(py+[checker,src,t/'wrong'])
   checker.write_text(checked)
  print('revision: runtime nested loans and scalar/vector semantics passed; five reproducible translator mutations refused without execution')
if __name__=='__main__': main()
