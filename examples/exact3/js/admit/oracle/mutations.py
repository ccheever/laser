from pathlib import Path
import os
import subprocess

tmp = Path(os.environ['TMPDIR'])
script = Path(__file__).with_name('mutation.js').resolve()
program = (tmp/'admit.lsrk').read_text()
# Single, independently compiled source edits. A compilation failure is
# never evidence of a detected semantic mutation.
seeds = [
    ('strict','traps == 0','traps <= 1'),
    ('rewrite status','return refused == 0','return refused <= 1'),
    ('line separator','d==168 or d==169','d==168 or d==170'),
    ('invalid unicode','if cp==JA_BAD: return 4','if cp==JA_BAD: return 3'),
    ('unicode','if cp < 128:', 'if cp < 1000:'),
    ('surrogate','cp=65536+','cp=65537+'),
    ('hex','if c>=97 and c<=102: return c-87','if c>=97 and c<=102: return c-86'),
    ('octal','return 2\n      cp=0','return 3\n      cp=0'),
    ('line count','cur.line=line+1','cur.line=line+2'),
    ('comment','code:6,line:', 'code:7,line:'),
    ('template','code:26,line:', 'code:25,line:'),
    ('regexp','if c==91: cls=true','if c==91: cls=false'),
    ('control','or prev==JA_while','or prev==JA_const'),
    ('postfix','line!=line: return false','line==line: return false'),
    ('slash','prev==JA_of or prev==JA_await','prev==JA_with or prev==JA_await'),
    ('numeric separator','if sep or cur.pos==start','if cur.pos==start'),
    ('radix','if tag==98: radix=2','if tag==98: radix=8'),
    ('bigint','if dot: return 21','if dot: return 20'),
    ('exponent','if cur.pos==exp: return 20','if cur.pos==exp: return 19'),
    ('depth','if depth==32: return JA_DEEP','if depth==31: return JA_DEEP'),
    ('concatenation','if k==43: mode=0','if k==42: mode=0'),
    ('template folding','if k==JA_END: mode=1','if k==JA_END: mode=0'),
    ('numeric grammar','if n==1: return a==JA_NUM','if n==1: return true'),
    ('assignment','if a==JA_POST: return true','if a==JA_POST: return false'),
    ('destructuring','return ja_destructuring(t:,start:)','return false'),
    ('for of','if not lhs: return true','if lhs: return true'),
    ('async','if k==JA_await: return not async_ctx','if k==JA_await: return async_ctx'),
    ('function','inside:ctx.functions!=0','inside:ctx.functions==0'),
    ('class','(ctx.frame&8)==0','(ctx.frame&8)!=0'),
    ('shorthand','result_site.shorthand=shorthand','result_site.shorthand=false'),
    ('dynamic key','site.code=JA_DYNAMIC_KEY','site.code=JA_BRACKET_CODE'),
    ('quoted key','site.code=JA_QUOTED','site.code=JA_MEMBER'),
    ('member','site.start=prev.start','site.start=tok.start'),
    ('in probe','site.code=JA_IN_PROBE','site.code=JA_TYPE_PROBE'),
    ('typeof','site.code=JA_TYPE_PROBE','site.code=JA_IN_PROBE'),
    ('eval','site.code=JA_EVAL','site.code=0'),
    ('new Function','site.code=JA_NEW_FUNCTION','site.code=JA_FUNCTION'),
    ('meta','site.code=JA_META','site.code=JA_IMPORT'),
    ('import','site.code=JA_IMPORT_BUILTIN','site.code=0'),
    ('require','site.code=JA_REQUIRE_DYNAMIC','site.code=0'),
    ('builtin','if ja_builtin(k): return true','if ja_builtin(k): return false'),
    ('with','site.code=JA_WITH','site.code=0'),
    ('globalThis','site.code=JA_GLOBAL','site.code=0'),
    ('foreign','k>=JA_window','k>JA_window'),
    ('nondeterminism','k>=JA_setInterval','k>JA_setInterval'),
    ('clock','(grants&1)!=0','(grants&1)==0'),
    ('crypto','(grants&4)!=0','(grants&4)==0'),
    ('timers','(grants&2)!=0','(grants&2)==0'),
    ('allowlist','k>=JA_E and','k>JA_E and'),
    ('math alias','site.code=JA_MATH_PROP','site.code=0'),
    ('origin','origin==1 and result_site.inside','origin==0 and result_site.inside'),
    ('escape','dst[pos]=92','dst[pos]=93'),
    ('replacement','ExactForbiddenGlobalError(','ExactForbiddenGlobalErrors('),
    ('report count','report.bridges=report.bridges+1','report.bridges=report.bridges+2'),
    ('finding line','x:site.line','x:site.line+1'),
]
subprocess.run(['node',script,'admit.wasm'],cwd=tmp,check=True)
misses=[]
for index,(label,old,new) in enumerate(seeds):
    assert old in program,old
    (tmp/'changed.lsrk').write_text(program.replace(old,new,1))
    subprocess.run([os.environ['LASER'],'build','changed.lsrk','--target=wasm32','--lean','--release'],
                   cwd=tmp,stdout=subprocess.DEVNULL,check=True)
    r=subprocess.run(['node',script,'changed.wasm'],cwd=tmp,capture_output=True,text=True)
    if r.returncode!=7: misses.append(label)
    print(index,label,r.stdout.strip(),r.stderr.strip(),flush=True)
assert not misses,misses
print(len(seeds),'mutations refused')
