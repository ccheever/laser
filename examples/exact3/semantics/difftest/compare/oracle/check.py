import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess as sp
import sys
import tempfile

sys.path.append(str(Path(__file__).resolve().parents[2]/'oracle'))
from test_report import checked
from sweeps import sweep
import harvest
import replay
from stage import production

env = os.environ
laser = env['LASER']
faults = {
    'shrink':[
        ('tags[kept[start]]<=1','tags[kept[start]]<1'),
        ('tags[kept[i]]==5','tags[kept[i]]==4'),
        ('tags[kept[i]]==3','tags[kept[i]]==2'),
        ('job[4]==n','job[4]>=n'),
        ('job[2]/2+job[2]%2','1'),
        ('tags[event]==5 or tags[event]==3','tags[event]==5'),
        ('reply==0: return 5','reply==0: return 1'),
        ('tags[job[11]]<=1','tags[job[11]]<1'),
        ('reply==2: return 7','reply==2: return 0'),
        ('job[9]==0: job[10]+=1','job[9]==1: job[10]+=1'),
        ('return start+width','return start+1'),
        ('width>n-start','false'),
    ],
    'compare':[
        ('0xcbf29ce484222325','0xcbf29ce484222326'),
        ('line[i]==35: return 0xffffffffffffffff','line[i]==36: return 0xffffffffffffffff'),
        ('line[i]<48','line[i]<=48'),
        ('b"# outside: a module\'s answer moved"','b"# outside: moved"'),
        ('end>start and text[end-1]==13','end>start and text[end-1]==12'),
        ('b"trace disagrees"','b"trace disagreed"'),
        ('b"# refused: the oracle has no answer"','b"# refused: no answer"'),
        ('as_u64(note[0])<=missing','as_u64(note[0])<missing'),
        ('at<as_u64(count) and omitted','at<=as_u64(count) and omitted'),
        ('not omitted:', 'omitted:'),
        ('adjacent and dt_census_reason','not adjacent and dt_census_reason'),
        ('b" trapped "','b" trapped!"'),
        ('LLP 1090 D8','LLP 1090 D9'),
        ('not dt_census_has(s: line, word: b"ran handler ")','false'),
        ('bytes.len>=suffix.len','true'),
    ],
    'property_corpus':[
        ('end-start==6','end-start==7'),
        ('file[start]==46','file[start]==45'),
        ('if file[i]==46','if file[i]==45'),
        ('stem==1 or file[stem-2]==47','stem==1'),
        ('if exists: return 2','if exists: return 0'),
        ('return 4\n\treturn 3','return 3\n\treturn 3'),
        ('line[line.len-1]!=34','line[line.len-1]==34'),
        ('source[end-1]==13','source[end-1]==12'),
        ('start: 0)>=0: return i','start: 0)>0: return i'),
        ('completed<count','completed<=count'),
        ('if announce: detail','if not announce: detail'),
        ('if hit==0xffffffff','if hit!=0xffffffff'),
        ('n<=as_u64(path.len)','n<as_u64(path.len)'),
        ('if count<values.len','if count<=values.len'),
        ('if count<values.len','if true'),
        ('next<0: break','next<=0: break'),
    ],
    'gate':[
        ('argc!=1','argc==1'),
        ('b"--record"','b"--recOrd"'),
        ('b"trace/tasks.contract"','b"trace/task.contract"'),
        ('(index-6)/2','(index-5)/2'),
        ('index%2!=0','index%2==0'),
        ('n-9: dst','n-10: dst'),
        ('order==0 and a<b','order==0 and a>b'),
        ('if present: n+=','if not present: n+='),
        ('dst[flag]=1','dst[flag]=0'),
        ('(8*i)','(7*i)'),
        ('if newline: dst[64]=10','if newline: dst[64]=13'),
        ('n==expected.len and','n!=expected.len and'),
        ('left.len==right.len','left.len!=right.len'),
        ('mode==2 and completed<4','mode==2 and completed<=4'),
        ('return index<2','return index<=2'),
        ('dst.len>=name.len','dst.len>name.len'),
        ('newline: width=65','newline: width=66'),
        ('last and dst.len<width','last and dst.len<=width'),
        ('code!=0 or not last','code==0 or not last'),
        ('raw.as_slice(), edit dst:)!=64','raw.as_slice(), edit dst:)==64'),
        ('dst[64]=10\n\treturn width','dst[64]=13\n\treturn width'),
        ('return width\n\n// Reuse','return width+1\n\n// Reuse'),
        ('not present or need','present or need'),
        ('need>as_u64(dst.len)','need>=as_u64(dst.len)'),
        ('as_u32(need)-8','as_u32(need)-9'),
        ('as_u8(size>>(8*i))','as_u8(size>>(7*i))'),
    ],
    'batch':[
        ('text[0]==43','text[0]==45'),
        ('n>(0xffffffffffffffff-d)','n>=(0xffffffffffffffff-d)'),
        ('text[i]>57','text[i]>=57'),
        ('cores/2','cores/3'),
        ('jobs=2','jobs=3'),
        ('cores==0','false'),
        ('if width==0','if width==1'),
        ('count%width!=0','count%width==0'),
        ('next>=plan[1]','next>plan[1]'),
        ('index>=plan[1]','index>plan[1]'),
        ('dst[offset]=45','dst[offset]=46'),
        ('request<=2:', 'request<2:'),
        ('success[i]==0','success[i]==1'),
        ('request==1 and success','request==1 or success'),
        ('agree and not success','agree or not success'),
    ],
    'corpus':[
        ('path.len>=14','path.len>14'),
        ('if gate: op=2','if not gate: op=2'),
        ('reply>=2 and job[2]==0','reply>=2'),
        ('if reply==1: op=6','if reply==1: op=5'),
        ('if decision==1: op=5','if decision==1: op=2'),
        ('if job[1]!=0:', 'if job[1]==0:'),
        ('path.len<=9','path.len<9'),
        ('if start==0:', 'if start>0:'),
        ('dst[n]=3','dst[n]=2'),
        ('reply==2: return 11','reply==2: return 6'),
        ('reply==1: return 7','reply==1: return 8'),
        ('line.len<6 or','line.len<=6 or'),
        ('n<=as_u64(dst.len)','true'),
        (r'line.len<8 or not line.eq_at(0,b"view \"")','false'),
        ('if not passed: return 3','if passed: return 3'),
        ('tag>=3','tag>3'),
        ('tag==0: job[1]+=1','tag==2: job[1]+=1'),
        ('line.len-at==value.len','line.len-at>=value.len'),
        ('if tree: return present','if tree: return not present'),
        ('tree and not present','tree and present'),
        ('not prerendered and','prerendered and'),
        ('persist[i]!=0','persist[i]==0'),
        ('n<=as_u64(dst.len)','n<as_u64(dst.len)'),
        ('start: 6)>=0','start: 6)<0'),
        ('job[0]<2','job[0]<1'),
        ('job[3]=1000','job[3]=1001'),
        ('job[3]=60000','job[3]=60001'),
        ('path[path.len-10]==47','path[path.len-10]==46'),
        ('path.len>=14','path.len>=30'),
    ],
    'record':[
        ('ends[i]<start or ends[i]>size','ends[i]<start and ends[i]>size'),
        ('ends[i]<start or ends[i]>size','false'),
        ('n+as_i64(data.len)>','n+as_i64(data.len)>='),
        ('if size==-1: return -4','if size==-1: return -2'),
        ('if size<0: return -2','if size<0: return -4'),
        ('i!=start','i==start'),
        ('ends[i]<start','ends[i]<=start'),
        ('ends[i]>size','ends[i]>=size'),
        ('if start!=size','if start==size'),
        ('left<2 or','left<=3 or'),
        ('counts[i]>left-2','counts[i]>left'),
        ('left>=1','left>=0'),
        ('if i!=0: n=','if i==0: n='),
        ('first+2+counts[i]','first+2'),
        ('data: b"],\\"name','data: b"],\\"Name'),
        ('item: first+1','item: first'),
        ('first=stop','first=0'),
        ('start: first+1','start: first'),
        ('version\\":2','version\\":1'),
        ('job.len<5','job.len<=5'),
        ('request>=7','request>7'),
        ('if more or data.len!=0','if more and data.len!=0'),
        ('if continued: start=1','if continued: start=0'),
        ('if more: stop-=1','if more: stop-=0'),
        ('if size<2: return -2','if size<2: return -4'),
        ('if count==0: next=3','if count==0: next=4'),
        ('count=lines','count=as_u64(as_u32(lines))'),
        ('if row!=0: n=','if row==0: n='),
        ('if item==count: next=3','if item+1==count: next=3'),
        ('if job[4]==0:','if job[4]!=0:'),
        ('if more: job[4]=1','if more: job[4]=0'),
        ('next==6 and item==programs','next==6 and item!=programs'),
        ('row>=scripts or','row>scripts or'),
        ('row>=prepared or','row>prepared or'),
        ('row>=observed:', 'row>observed:'),
        ('if n<0: return n\n\tjob[0]=next','if n>0: return n\n\tjob[0]=next'),
    ],
}

def check(build, unit, portable):
    path = Path(unit+'.lsrk')

    out = build/unit
    out.mkdir()
    text = production(unit,out)
    stats = dict(source_sha256=hashlib.sha256(text.encode()).hexdigest())
    path = out/path
    path.write_text(text)
    flags = ['--lean','--release','--json']
    obj = json.loads(sp.check_output([laser,'build',path,*flags,'--emit-abi',out/'abi',
                                      '--static-lib',out/('lib'+unit+'.a')]))
    assert obj['ok'] and obj['verification_mode']=='lean4'
    stats.update(approved=obj['lean_approved'],residual=obj['lean_total']-obj['lean_approved'])
    if not portable:
        data,info = getattr(harvest,unit)(out,1_000_000)
        assert data==Path('oracle',unit+'.hex').read_bytes(), f'{unit} vectors changed'
        stats.update(oracle=info,vector_sha256=hashlib.sha256(data).hexdigest())
        print(unit,info,flush=True)
    tests = getattr(replay,unit)()
    src = out/'replay.lsrk'
    src.write_text(text+'\n'+tests)
    result = json.loads(sp.check_output([laser,'test',src,'--json']))
    checked(result,src)
    assert result['ok'] and result['passed'] and len(result['arms'])==3
    wasm = out/'replay.wasm'
    sp.check_output([laser,'build',src,*flags,'--target=wasm32','-o',wasm])
    count = int(sp.check_output(['node','../oracle/wasm.js',wasm]))
    assert count==result['passed']
    stats.update(tests=count,arms=result['arms'],wasm=count,refused=[])
    stats['refused'] = sweep('compare', unit, src, faults[unit], first=True)
    print(unit, count, 'tests per arm and Wasm,',len(stats['refused']),'faults rejected',flush=True)
    return stats

def main():
    portable=sys.argv[1:]==['k']
    evidence=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],host=platform.platform(),
                  rustc=sp.check_output(['rustc','--version'],text=True).strip() if not portable else None,
                  commands=['./check.sh'],modules={})
    with tempfile.TemporaryDirectory(dir=env['TMPDIR']) as tmp:
        for unit in faults:
            evidence['modules'][unit]=check(Path(tmp),unit,portable)
    if not portable:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    main()
