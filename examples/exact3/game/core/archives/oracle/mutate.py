"""Require a named value failure, never a build failure."""
from focus import focus
import os, subprocess
from pathlib import Path
src=Path('replay.lsrk').read_text()
faults=[('prefix.len>32','prefix.len>=32','prefixes'),('valid==0: return GC_AR_NO_ROOT','valid==0: return 0','prefixes')]
faults += [("!=gc_archives_hash(src.tail(16))","==gc_archives_hash(src.tail(16))","assembly"),("if len>4294967295-start","if len>=4294967295-start","runs")]
faults += [("if head.code==2:","if head.code==0:","compact"),("if q[11]==0:","if q[11]!=0:","worker")]
faults += [('if d.history!=t.history:', 'if d.history==t.history:', 'tracker'),
           ('let cols=as_u32(meta[8])','let cols=as_u32(meta[8])-1','writer'),
           ('if count<16: return GD_NONE','if count<=16: return GD_NONE','sparse'),
           ('let key=root.read_u64_le(at)','let key=root.read_u64_le(at)+1','rewrite')]
faults += [("if s.slot==1: return gc_archives_choose(s)","if s.slot==0: return gc_archives_choose(s)","requests")]
faults += [('r.at=head.at','r.at=head.at+1','refusals'),
           ('if prev<stop and first<high:', 'if prev<=stop and first<high:', 'splice'),
           ('if key.found==0: return false','if key.found==0: return true','reclaim'),
           ('if size<5:', 'if size<=5:', 'spans'),
           ('if not content: continue','if content: continue','small')]
faults += [("if request==3: r.request=5","if request==3: r.request=4","effects"),("if r.index<s.limit: r.request=6","if r.index<=s.limit: r.request=6","freeze")]
faults += [("if present or s.full==0:", "if present or s.full!=0:", "capture"), ("if request==5 and puts==2:", "if request==5 and puts==1:", "publish")]
faults += [("return s.bundles!=0", "return s.bundles==0", "freeze")]
faults += [("as_u64(resources)>536870909", "as_u64(resources)>=536870909", "limits"),
           ("if caps>2147483644", "if caps>=2147483644", "limits"),
           ("pages.len-at<4", "pages.len-at<=4", "limits")]
faults += [("if s.row>=2 and start==end:", "if s.row>2 and start==end:", "limits")]
faults += [(' or d.generation!=t.generation', '', 'saturation'),
           (' or d.attempt!=t.attempt', '', 'saturation'),
           ('if prev<=first:', 'if prev<first:', 'equal_start'),
           ('var least: u32=13','var least: u32=14','min_columns')]
faults += [('if prev<last: ordered=false', 'if prev<last: ordered=true', 'unsorted'),
           ('if dst.len-start-bytes<bytes:', 'if dst.len-start-bytes<=bytes:', 'radix'),
           ('for digit in 0..<4:', 'for digit in 0..<2:', 'radix'),
           ('if group==2: least=10', 'if group==2: least=11', 'min_columns'),
           ('if count!=0 and live[count-2]==key:', 'if false:', 'spans'),
           ('if n==0: return 0', 'if n!=0: return 0', 'attempt_order'),
           ('if live[i*2]>=live[child*2]: break', 'if live[i*2]<=live[child*2]: break', 'attempt_order')]
for i,(old,new,case) in enumerate(faults):
    assert src.count(old)==1,old
    p=Path(f'fault{i}.lsrk')
    p.write_text(focus(src.replace(old,new),['test_gc_archives_'+case]))
    r=subprocess.run([os.environ['LASER'],'test',str(p)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    Path(f'fault{i}.log').write_text(r.stdout)
    assert r.returncode and 'FAIL test_gc_archives_'+case in r.stdout, r.stdout
    print(old,'=>',new,'refused')
