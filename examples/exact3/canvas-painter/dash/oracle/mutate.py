import re

# The driver compares counts, order, every coordinate, status and meter.
# Keep the Rust input fixed and alter one K rule at a time.
edits = [
    ('clamp','if n>limit: return f64_to_f32(limit)','if n>limit: return f64_to_f32(n)'),
    ('period','period+=length','period=length'),
    ('insufficient credit','if m.left<n:', 'if m.left<=n:'),
    ('work','m.work+=1','m.work+=2'),
    ('transition limit','DASH_LIMIT: u32=262144','DASH_LIMIT: u32=262143'),
    ('wide length','base_sqrt(f64_to_bits(x*x+y*y))','base_sqrt(f64_to_bits(x*x))'),
    ('column scale','let s=gp_hi(a: x,b: y)','let s=x'),
    ('quadratic flatness','gp_abs(y))>tol','gp_abs(y))>tol+tol'),
    ('cubic flatness','dash_apart(a: v,b: c)>tol','dash_apart(a: v,b: c)>tol+tol'),
    ('halving','node.depth<8','node.depth<7'),
    ('fixed parameter','(node.low+node.high)>>1','(node.low+node.high+1)>>1'),
    ('chord growth','if distance>before:', 'if distance>=before:'),
    ('chord payment','dash_pay(edit m:,n: 2)','dash_pay(edit m:,n: 1)'),
    ('piece payment','dash_pay(edit m:,n: 5)','dash_pay(edit m:,n: 4)'),
    ('discard overflow','or not gp_finite(c.length)','or false'),
    ('arc chord','gp_add(a: v.a,b: v.c)','gp_add(a: v.a,b: v.b)'),
    ('closure','c.closed=true','c.closed=false'),
    ('corner size','tiny: f32=0.000244140625','tiny: f32=0.00048828125'),
    ('corner kind','first.kind!=1 or last.kind!=1','first.kind!=1 and last.kind!=1'),
    ('visits','m.visits+=1','m.visits+=2'),
    ('first matching chord','here.distance>=d','here.distance>d'),
    ('piece cursor','while pos<=index:', 'while pos<index:'),
    ('piece arrival','w.piece=pos','w.piece=pos\n\t\tif not dash_step(edit m:): return false'),
    ('derivative','let i=6.0*s*t','let i=3.0*s*t'),
    ('curve restriction','let h=(t1-t0)/3.0','let h=(t1-t0)/4.0'),
    ('shift','p.y+shift.y','p.y-shift.y'),
    ('tiny leg','unit: f32=0.00006103515625','unit: f32=0.0'),
    ('duplicate singleton','if n==1:\n\t\tlet p=pts.at(0)','if n==0:\n\t\tlet p=pts.at(0)'),
    ('negative offset','x=period-x','x=x'),
    ('offset endpoint','if x>=period:', 'if x>period:'),
    ('gap endpoint','x==gap and gap!=gp_zero','x==gap'),
    ('M15 phase fallthrough','if m.error==0 and dash_next(edit m:,edit pos:,end: gaps.len,around: false):','if false:'),
    ('M16 seam fallthrough','return gaps.len%2!=0','return true'),
    ('seam endpoint','if not (end>gap):','if not (end>=gap):'),
    ('seam start','if start.index%2!=0:', 'if start.index%2==0:'),
    ('dot caps','pts.len==1 and not frame.caps','pts.len==1 and frame.caps'),
    ('coarse guard','length/f32_to_f64(period)>u32_to_f64(periods)','length/f32_to_f64(period)>=u32_to_f64(periods)'),
    ('strict end','while distance<length:', 'while distance<=length:'),
    ('closed join','for i in 1..<held.len:', 'for i in 0..<held.len:'),
    ('rectangle','rectangle and paths.len==1 and c.closed','rectangle and c.closed'),
    ('refusal reason','if m.error==DASH_TRANSITIONS: return DASH_TRANSITIONS','if m.error==DASH_TRANSITIONS: return DASH_EXHAUSTED'),
]

def mutations(run,laser,work,core,extras,evidence):
    passed=[]
    for i,(name,old,new) in enumerate(edits):
        assert core.count(old)==1,(old,core.count(old))
        folder='mut'+str(i)
        (work/'replay.lsrk').write_text(core.replace(old,new)+extras)
        run(2,laser,'build','replay.lsrk','--lean','--release','--emit-abi',folder,'--static-lib',folder+'.a')
        run(2,'clang','main.o',folder+'.a','-lm','-o',folder+'.test')
        result=run(2,'./'+folder+'.test',stdin='vectors.bin',refuse=True)
        if name=='piece cursor':
            # Skipping the first piece can also trip the checked one-based read.
            assert re.search(r'frame \d+ trap (?:[12] mismatch 0|0 mismatch [1-9])',result),(name,result)
        else:
            assert re.search(r'frame \d+ trap 0 mismatch [1-9]',result),(name,result)
        passed.append([name,result.strip()])
    (work/'replay.lsrk').write_text(core+extras)
    evidence['mutations']=passed

# The generated symbol hash changes per mutant. Use the paired binding.
# Reject a change only when the executable reaches a failed assertion.
def owners(run,laser,src,work,code,evidence):
    import os
    edits=[
        ('accept twice','if state!=0: return 3','if state==1: return 3'),
        ('inactive slot','if state!=3: return 3','if state!=3: return 1'),
        ('verb count','if not dash_extent(q:,staged:): return 3','if not dash_extent(q:,staged:): return 2'),
        ('trace length','or trace.len!=4: return 3','or trace.len!=4: return 2'),
        ('stale result','return 3\n\t\tready=0','return 3\n\t\tready=ready'),
        ('short read','edit dst:): return false','edit dst:): return true'),
        ('read twice','if ready==0: return false','if ready==2: return false'),
        ('release result','ready=0\n\t\twhile words.len>0:\n\t\t\twords.pop()\n\t\treturn true',
                          'ready=1\n\t\twhile words.len>0:\n\t\t\twords.pop()\n\t\treturn true'),
    ]
    limit='return n<=2147483645'
    assert code.count(limit)==1
    (work/'unit.lsrk').write_text(code.replace(limit,'return n<=3'))
    run(2,laser,'build','unit.lsrk','--lean','--release','--owner','DashUnit',
        '--emit-abi','tiny','--static-lib','libtiny.a')
    os.environ['DASH_ABI']=str(work/'tiny/unit.rs')
    run(2,'rustc','--edition=2021',src/'oracle/owner.rs','-L',work,'-lstatic=tiny','-o','tiny.test')
    assert run(2,'./tiny.test','tiny').strip()=='split publication passed'
    evidence['split_publication']=True
    failed=[]
    for i,(name,old,new) in enumerate(edits):
        assert code.count(old)==1,(name,code.count(old))
        folder='session'+str(i)
        (work/'unit.lsrk').write_text(code.replace(old,new))
        run(2,laser,'build','unit.lsrk','--lean','--release','--owner','DashUnit',
            '--emit-abi',folder,'--static-lib','lib'+folder+'.a')
        os.environ["DASH_ABI"]=str(work/folder/"unit.rs")
        run(2,'rustc','--edition=2021',src/'oracle/owner.rs','-L',work,'-lstatic='+folder,'-o',folder+'.test')
        result=run(2,'./'+folder+'.test',refuse=True)
        assert 'assertion' in result and 'failed' in result,(name,result)
        failed.append(name)
    (work/'unit.lsrk').write_text(code)
    evidence['owner_mutations']=failed
    evidence['mutations_rejected']+=len(failed)
