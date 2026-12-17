"""Revision tests: temporary artifacts; faulty translator images never execute."""
import shutil, subprocess, sys, tempfile, time
from pathlib import Path
from native import ROOT


def main():
    with tempfile.TemporaryDirectory(prefix='.sprig-revision-',dir=ROOT) as td:
        d=Path(td)
        def run(args,ok=True,cwd=ROOT):
            p=subprocess.run(list(map(str,args)),cwd=cwd,capture_output=True,text=True)
            assert (p.returncode==0)==ok, p.stdout+p.stderr
            return p.stdout+p.stderr
        src=d/'rules.src'
        src.write_text('''
fn bits(a: u64,b: u64) -> u64 { return ((a ^ b) | (a & b)) ^ ~a; }
fn vectors(a: edit64,b: read64) -> u64 {
 var x = vload(a,0); var y = vload(b,0);
 vstore(a,0,(x ^ y) | (x & ~y)); return 1;
}
fn explicit(a: u64,b: u64) -> u64 {
 var x @x9 = a; insn eor x,b; insn orr x,b;
 insn and x,b; insn bic x,b; return x;
}
fn touch(a: edit64,b: edit64) -> u64 { a[0] = 17; b[0] = 29; return 7; }
fn dynamic(a: edit64,lo: u64,hi: u64) -> u64 {
 return touch(a[0:lo],a[hi:len(a)]);
}
fn nested(a: edit64,lo: u64,hi: u64) -> u64 {
 return touch(a[0:len(a)][0:lo],a[hi:len(a)]);
}
''')
        driver=d/'driver.c'; driver.write_text('''
#include <stdint.h>
#include <assert.h>
extern uint64_t dynamic(uint64_t*,uint32_t,uint64_t,uint64_t);
extern uint64_t nested(uint64_t*,uint32_t,uint64_t,uint64_t);
extern uint64_t bits(uint64_t,uint64_t),explicit(uint64_t,uint64_t);
extern uint64_t vectors(uint64_t*,uint32_t,const uint64_t*,uint32_t);
int main(void) {
 for(uint64_t x=0;x<32;x++)for(uint64_t y=0;y<32;y++) {
  assert(bits(x,y)==(((x^y)|(x&y))^~x));
  assert(explicit(x,y)==(((((x^y)|y)&y)&~y)));
  uint64_t a[2]={x,~x}, b[2]={y,~y};
  assert(vectors(a,2,b,2)==1);
  assert(a[0]==((x^y)|(x&~y)));
  assert(a[1]==(((~x)^(~y))|((~x)&y)));
 }
 uint64_t a[8]={0};
 assert(dynamic(a,8,2,5)==7 && a[0]==17 && a[5]==29);
 a[0]=0; a[5]=0;
 assert(dynamic(a,8,6,5)==UINT64_MAX && a[0]==0 && a[5]==0);
 assert(nested(a,8,2,5)==7 && a[0]==17 && a[5]==29);
 a[0]=0; a[5]=0;
 assert(nested(a,8,6,5)==UINT64_MAX && a[0]==0 && a[5]==0);
 assert(dynamic(a,8,9,5)==UINT64_MAX && a[0]==0);
 return 0;
}
''')
        py=[sys.executable,'-B']; obj=d/'good.o'; exe=d/'good'
        run([*py,ROOT/'build.py',src,obj])
        run(['clang','-arch','arm64',driver,obj,'-o',exe])
        start=time.monotonic(); print(run([*py,ROOT/'check.py',src,exe]).strip())
        print('revision linked check: %.3fs'%(time.monotonic()-start))
        run([exe])
        # Copy only local implementation, then change the translator, not the checker.
        copy=d/'translator'; copy.mkdir()
        for name in ('build.py','check.py','lang.py','native.py','meaning.py'):
            shutil.copyfile(ROOT/name,copy/name)
        compiler=copy/'lang.py'; text=compiler.read_text()
        old="{'&':'and','|':'orr','^':'eor'}"
        assert text.count(old)==1
        compiler.write_text(text.replace(old,"{'&':'and','|':'orr','^':'orr'}"))
        wrong=copy/'wrong.o'; rebuilt=copy/'rebuilt.o'; image=copy/'wrong'
        run([*py,copy/'build.py',src,wrong],cwd=copy)
        run([*py,copy/'build.py',src,rebuilt],cwd=copy)
        assert wrong.read_bytes()==rebuilt.read_bytes(), 'faulty rebuild must match'
        run(['clang','-arch','arm64',driver,wrong,'-o',image],cwd=copy)
        output=run([*py,copy/'check.py',src,image],False,cwd=copy)
        assert 'source bitwise meaning mismatch' in output, output
        print(output.strip())
        print('PASS: scalar/SIMD bitwise rules, explicit updates, dynamic/nested loans; identical faulty rebuild rejected; faulty image NEVER executed')


if __name__=='__main__': main()
