"""Require a named value failure (or, for the native corpus replay, a trap), never a build failure."""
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
           ('let n=words/2\n\tif n==0: return 0', 'let n=words/2\n\tif n!=0: return 0', 'attempt_order'),
           ('if live[i*2]>=live[child*2]: break', 'if live[i*2]<=live[child*2]: break', 'attempt_order')]
faults += [('generation: gd_sat_add(a: t.generation, b: 1)', 'generation: t.generation+1', 'generation_cap'),
           ('c<=102', 'c<=103', 'name_digits'),
           ('\tif q[0]==0: q[1]=0\n', '', 'queue_rules'),
           ('if n!=0 and content_error==0', 'if n!=0', 'corpus')]
# Refused by vectors added in the third round: the heap's output order, an
# empty last resource span, a duplicate third capability, compression of a
# resource section and the 32-byte span entry minimum.
faults += [('var child=i*2+1', 'var child=i*2+0', 'heap_order'),
           ('if tape.len-pos<4: return gc_lz_invalid(1)', 'if tape.len-pos<=4: return gc_lz_invalid(1)', 'corpus'),
           ('prior+=4+n', 'prior+=4-n', 'corpus'),
           ('at=gc_archives_pack(raw: rest.take(n), edit dst:, pos: at, tag:, delta: false)', 'at=gc_archives_pack(raw: rest.take(n), edit dst:, pos: at, tag:, delta: true)', 'corpus'),
           ('count=gc_archives_count(edit r:, src:, least: 32)', 'count=gc_archives_count(edit r:, src:, least: 33)', 'corpus')]
here=Path(os.environ['AR_DIR'])/'oracle'
corpus=(here/'corpus.lsrk').read_text()+(here/'corpus_tests.lsrk').read_text()
archive=Path('archive.lsrk').read_text()
for i,(old,new,case) in enumerate(faults):
    assert src.count(old)==1,old
    if case=='corpus':
        # The native corpus replay names the first case whose answer moved.
        assert archive.count(old)==1,old
        p=Path(f'fault{i}.lsrk')
        p.write_text(archive.replace(old,new)+corpus)
        subprocess.run([os.environ['LASER'],'build',str(p),'--exe',f'fault{i}','--entry','gc_archives_corpus_run','--release'],check=True,stdout=subprocess.DEVNULL,timeout=1800)
        r=subprocess.run([f'./fault{i}'],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=600)
        Path(f'fault{i}.log').write_text(r.stdout+r.stderr)
        # The unmodified replay exits 0 and prints 0. A fault is refused when
        # the replay names a differing case or the native run traps.
        assert r.returncode!=0 or r.stdout.strip() not in ('','0'), r.stdout
        how='case '+r.stdout.strip() if r.returncode==0 else 'trap '+' '.join(r.stderr.split())
        print(old.replace('\n','\\n'),'=>',new.replace('\n','\\n'),'('+how+')','refused')
        continue
    p=Path(f'fault{i}.lsrk')
    p.write_text(focus(src.replace(old,new),['test_gc_archives_'+case]))
    r=subprocess.run([os.environ['LASER'],'test',str(p)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=1800)
    Path(f'fault{i}.log').write_text(r.stdout)
    assert r.returncode and 'FAIL test_gc_archives_'+case in r.stdout, r.stdout
    print(old.replace('\n','\\n'),'=>',new.replace('\n','\\n'),'refused')
