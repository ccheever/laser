#!/usr/bin/env python3
"""Self-contained local native, negative, evidence and scale tests. Artifacts in tmp."""
import sys, pathlib, tempfile, subprocess, time, statistics, json, struct, os
from build import Error,compile_source
from check import verify
ROOT=pathlib.Path(__file__).resolve().parent

def run(args,ok=True):
    p=subprocess.run([str(x) for x in args],cwd=ROOT,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if (p.returncode==0)!=ok: raise RuntimeError('unexpected status: '+str(args)+'\n'+p.stdout)
    return p.stdout

def main():
    bench='--bench' in sys.argv; use_rust='--rust' in sys.argv
    with tempfile.TemporaryDirectory(prefix='tide2-') as tmp:
        tmp=pathlib.Path(tmp); rust=[]
        if use_rust:
            print(run(['rustc','-O','--crate-type','staticlib','-C','target-cpu=native','-C','panic=abort',ROOT/'tests/baseline.rs','-o',tmp/'rust.a']),end='')
            rust=['-DRUST_BASELINE',tmp/'rust.a']
        for schedule in ('left','right'):
            timings=[]
            for _ in range(7):
                t=time.perf_counter();out=run([sys.executable,'-B',ROOT/'build.py',ROOT/'public.src',tmp/'public.o','--schedule',schedule]);timings.append((time.perf_counter()-t)*1000)
            print(out,end='')
            print('compile process ms median %.3f range %.3f..%.3f object bytes %d' % (statistics.median(timings),min(timings),max(timings),(tmp/'public.o').stat().st_size))
            print(run([sys.executable,'-B',ROOT/'build.py',ROOT/'examples/reuse.src',tmp/'reuse.o','--schedule',schedule]),end='')
            print(run(['clang','-O3',ROOT/'tests/native.c',tmp/'public.o',tmp/'reuse.o',*rust,'-o',tmp/'native']),end='')
            t=time.perf_counter(); evidence=verify(ROOT/'public.src',tmp/'native',schedule)
            verify(ROOT/'examples/reuse.src',tmp/'native',schedule)
            print('check in-process ms %.3f executable bytes %d' % ((time.perf_counter()-t)*1000,(tmp/'native').stat().st_size))
            print(run([tmp/'native']+(['--bench'] if bench else [])),end='')
            dis=run(['otool','-tvV',tmp/'native'])
            unfold=dis.split('\n_unfold:\n',1)[1].split('\n_compose:',1)[0]
            assert 'x9' in unfold and 'eor' in unfold
            assert 'orr.16b' in dis or 'orr\tv0.16b' in dis or 'orr.16b' in dis.replace(' ', '') or 'v0.16b' in dis
            # Flip a real instruction. Never execute a tampered executable.
            data=bytearray((tmp/'native').read_bytes());off=evidence['ranges'][0][0];data[off]^=1
            (tmp/'corrupt').write_bytes(data)
            try: verify(ROOT/'public.src',tmp/'corrupt',schedule)
            except Error: pass
            else: raise RuntimeError('checker accepted corrupted instruction')
            # Redirect an actual BL within compose to a different word.
            code,meta=compile_source(ROOT/'public.src',schedule)
            f=next(x for x in meta if x['name']=='compose')
            loc=next(x for x in range(f['offset'],f['offset']+f['size'],4) if struct.unpack_from('<I',code,x)[0]&0xfc000000==0x94000000)
            data=bytearray((tmp/'native').read_bytes());fileoff=evidence['ranges'][2][0]+loc-f['offset'];data[fileoff]^=1
            (tmp/'redirected').write_bytes(data)
            try: verify(ROOT/'public.src',tmp/'redirected',schedule)
            except Error: pass
            else: raise RuntimeError('checker accepted a different call destination')
            stale=tmp/'stale.src';stale.write_text((ROOT/'public.src').read_text().replace('(let c0 0)','(let c0 1)'))
            try: verify(stale,tmp/'native',schedule)
            except Error: pass
            else: raise RuntimeError('checker accepted stale source')
            print('PASS: linked instructions, changed call destination and stale source refused; corrupted files never executed')
        bads=[(ROOT/'bad.src').read_text(),
              '(fn bad ((a read64)) (store a 0 1) (return 1))',
              '(fn bad ((a u64)) (return (mystery a 3)))',
              '(fn bad ((a u64)) (return (add a)))',
              '(fn bad () (let x 1) (pin x x8) (return x))',
              '(fn helper () (return 1)) (fn bad () (let x 1) (pin x x9) (return (call helper)))',
              '(fn bad () (return (call bad)))',
              '(fn bad () (if 1 (do (let x 2))) (return x))',
              '(fn bad () (exact 0xd65f03c0) (return 0))',
              '(fn bad ((a u64)) (return (encoded xor 0x8b0a016a a 1)))',
              '(fn bad () (let x 0) (if 1 (do (pin x x8))) (return x))',
              '(fn bad () (return 18446744073709551616))',
              '(fn bad () (return (call missing)))',
              '(fn bad () (return ()))', '(', '', 'arbitrary garbage']
        for j,source in enumerate(bads):
            inp=tmp/('bad%d.src'%j);inp.write_text(source);out=tmp/('bad%d.o'%j)
            diagnostic=run([sys.executable,'-B',ROOT/'build.py',inp,out],False)
            assert not out.exists() and 'error:' in diagnostic
        print('PASS: %d invalid programs refused, no output artifacts'%len(bads))
        # Local verification scaling: many independently named reusable functions.
        for count in (100,1000):
            source='\n'.join('(fn generated_%d ((a u64) (b u64)) (return (xor (add a %d) b)))'%(i,i) for i in range(count))
            inp=tmp/'scale.src';inp.write_text(source)
            t=time.perf_counter();run([sys.executable,'-B',ROOT/'build.py',inp,tmp/'scale.o']);buildms=(time.perf_counter()-t)*1000
            (tmp/'driver.c').write_text('#include <stdint.h>\nextern uint64_t generated_0(uint64_t,uint64_t);\nint main(void){return generated_0(1,1)!=0;}\n')
            run(['clang',tmp/'driver.c',tmp/'scale.o','-o',tmp/'scale'])
            t=time.perf_counter();verify(inp,tmp/'scale');checkms=(time.perf_counter()-t)*1000
            run([tmp/'scale'])
            print('scale %d functions source=%d object=%d linked=%d build_ms=%.3f check_ms=%.3f'%(count,len(source),(tmp/'scale.o').stat().st_size,(tmp/'scale').stat().st_size,buildms,checkms))
        print('ALL TESTS PASSED')
if __name__=='__main__': main()
