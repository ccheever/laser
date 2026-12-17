"""Focused multi-pin native and independent proof-obligation regressions."""
import copy, os, random, struct, tempfile
from lang import compile_object, parse, Machine, View, Error, MASK, Native
from refinement import validate
from evidence import MachO, verify
from test import cmd, ROOT


def reject(action):
    try: action()
    except Error: return
    raise AssertionError('unsupported refinement accepted')


def run():
    with tempfile.TemporaryDirectory(prefix='second-', dir=ROOT) as td:
        caller=td+'/caller.c'
        open(caller,'w').write('''#include <stdint.h>
#include <stdio.h>
extern uint64_t braid(uint64_t *, uint32_t);
int main(void) {
    uint64_t a[128], r; unsigned n;
    if (scanf("%u", &n)!=1 || n>128) return 2;
    for (unsigned i=0;i<n;i++) if (scanf("%llu", &a[i])!=1) return 2;
    r=braid(a,n); printf("%llu",r);
    for (unsigned i=0;i<n;i++) printf(" %llu",a[i]);
    return 0;
}
''')
        rng=random.Random(7291)
        for file in ('placed.src','swapped.src'):
            source=open(os.path.join(ROOT,file)).read()
            obj=td+'/'+file+'.o'; exe=td+'/'+file
            fs=compile_object(source,obj)
            cmd(['clang','-O2',caller,obj,'-o',exe]); verify(source,exe)
            for i in range(45):
                data=[rng.getrandbits(64) for _ in range(i%17)]
                if i%3==0 and len(data)>2: data[rng.randrange(2,len(data))]=0
                expected=data[:]; result=Machine(fs).run('braid',[View(expected)])
                # Independent recurrence, including the preserved prefix on failure.
                oracle=data[:]; status=1
                if len(data)>=2:
                    a,b=data[:2]
                    for j in range(2,len(data)):
                        if not data[j]: status=0; break
                        a^=data[j]; b=(b+a)&MASK; oracle[j]=b
                assert (result,expected)==(status,oracle)
                import subprocess
                p=subprocess.run([exe],input=(' '.join(map(str,[len(data)]+data))).encode(),capture_output=True,check=True)
                assert list(map(int,p.stdout.split()))==[status]+oracle
            # Independently corrupt reads and writes of the SECOND declared pin.
            m=MachO(obj); at,code=m.region('_braid','_rill_end_braid')
            sec=m.symbols['_braid'][1]; offset=sec['off']+at-sec['addr']
            reg=int(list(fs['braid']['pins'].values())[1][1:])
            for word in (0xaa0003ea|(reg<<16),0xaa0a03e0|reg):
                index=next(i for i in range(0,len(code),4) if struct.unpack_from('<I',code,i)[0]==word)
                raw=bytearray(open(obj,'rb').read()); struct.pack_into('<I',raw,offset+index,word^1)
                bad=td+'/bad.o'; open(bad,'wb').write(raw)
                reject(lambda: validate(fs,bad))
            for change in ('swap','drop','alias'):
                forged=copy.deepcopy(fs); slots=forged['braid']['pin_slots']
                if change=='swap': slots['a'],slots['b']=slots['b'],slots['a']
                elif change=='drop': del slots['b']
                else: slots['b']=slots['a']
                reject(lambda: validate(forged,obj))
        reject(lambda: compile_object(open(os.path.join(ROOT,'conflict.src')).read(),td+'/conflict.o'))
        # Exercise the complete bank with distinct simultaneously live scalars,
        # views, 32-bit stores, splits and a stack-passed scalar parameter.
        bank='''spec bank(d: edit32, r: read32, a: u64, b: u64, c: u64, e: u64, f: u64) fails 99 {
    view v = r[0:len(r)];
    split d at 1 into left, right;
    left[0] = (a + b) ^ (c + e);
    right[0] = f + v[0];
    return a + b + c + e + f;
}
refine bank using register { pin a = x9; pin b = x12; pin c = x13; pin e = x14; pin f = x15; }
'''
        # Simulate a future emitter accidentally taking a register from the bank.
        from unittest.mock import patch
        emit=Native.emit
        def collision(self, instruction):
            if instruction=='ret': emit(self,'mov x12, x10')
            emit(self,instruction)
        with patch.object(Native,'emit',collision):
            reject(lambda: compile_object(bank,td+'/collision.o'))
        compile_object(bank,td+'/bank.o')
        c=td+'/bank.c'; exe=td+'/bank'
        open(c,'w').write('''#include <stdint.h>
extern uint64_t bank(uint32_t*,uint32_t,const uint32_t*,uint32_t,uint64_t,uint64_t,uint64_t,uint64_t,uint64_t);
int main(void) { uint32_t d[2]={0}, r[1]={17};
return !(bank(d,2,r,1,3,5,7,11,13)==39 && d[0]==26 && d[1]==30); }
''')
        cmd(['clang','-O2',c,td+'/bank.o','-o',exe]); verify(bank,exe); cmd([exe])
        for reg in ('x8','x10','x11','x16','x18','x19','w9','x0','x29','x31'):
            reject(lambda: parse(bank.replace('pin b = x12','pin b = '+reg)))
        for source in (
            'spec f() fails 0 { let a=1; let b=2; return a; } refine f using register { pin a=x9; pin b=x12; }',
            'spec f() fails 0 { return 1; } refine f using register { pin absent=x12; }',
            'spec f() fails 0 { if 1 { let b=2; } return 1; } refine f using register { pin b=x12; }',
            'spec g() fails 0 { return 1; } spec f() fails 0 { let b=g(); return b; } refine f using register { pin b=x12; }',
            bank.replace('using register','using stack'),
            bank.replace('pin b = x12','pin b = x9')):
            reject(lambda: compile_object(source,td+'/reject.o'))
        print('PASS multi-pin native cases, full bank, second-pin read/write mutations, metadata and unsupported-demand refusals')


if __name__=='__main__': run()
