"""One reproducible sample per group-owned production file."""
from pathlib import Path as P
from collections import Counter
import csv, hashlib, os, shlex, shutil, subprocess

def sources():
    return [p for p in P('order').read_text().splitlines() if '/' not in p]

def command(name,folder=P('$TMPDIR/mutations')):
    run='if [ -n "$STYLE_SHELL_INIT" ]; then . "$STYLE_SHELL_INIT"; fi; python3 -B oracle/mutate.py'
    jobs=os.environ.get('STYLE_MUTATION_JOBS','2')
    assert jobs in ('1','2')
    return ['kmutate',name,'--root','.', '--jobs',jobs,'--max','40','--seed','1055','--out',str(folder/(name+'.tsv')),'--run',run]

def record(stage,folder,name):
    assert (folder/name).read_bytes()==P(name).read_bytes()
    with (folder/(name+'.tsv')).open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    counts=Counter(r['result'] for r in rows)
    with P('mutation-survivors.tsv').open() as f:
        allowed=list(csv.DictReader(f,delimiter='\t'))
    key=lambda r: tuple(r[k] for k in ('file','line','class','was','became'))
    assert rows and set(counts)<={'refused','SURVIVED'}
    assert all(r['reason'] for r in allowed)
    assert {key(r) for r in rows if r['result']=='SURVIVED'} == {key(r) for r in allowed if r['file']==name},counts
    dest=P('oracle/mutations')/(name+'.tsv')
    dest.parent.mkdir(exist_ok=True)
    shutil.copyfile(folder/dest.name,dest)
    stage['commands'].append('STYLE_TYPES="$(realpath ../types.lsrk)" STYLE_EDIT='+name+' '+shlex.join(command(name)).replace("'$TMPDIR/mutations/"+name+".tsv'",'"$TMPDIR/mutations/'+name+'.tsv"'))
    stage[name]=dict(counts,source_sha256=hashlib.sha256(P(name).read_bytes()).hexdigest(),log=str(dest))

def audit(stage,work,files):
    folder=work/'mutations'
    folder.mkdir(exist_ok=True)
    for name in files:
        shutil.copyfile(name,folder/name)
    for name in files:
        (folder/(name+'.tsv')).unlink(missing_ok=True)
        env=dict(os.environ,STYLE_TYPES=str(P('../types.lsrk').resolve()),STYLE_EDIT=name)
        proc=subprocess.run(command(name,folder),env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(proc.stdout[-1800:],flush=True)
        assert proc.returncode in (0,1)
        record(stage,folder,name)

# These edits have specific witnesses. Require an actual assertion failure
# from the wasm replay, so a build or linker error can never count as a kill.
def witnesses(stage,work):
    import tempfile,sys
    edits={
        'lengths.lsrk':[
            ('nul','c>=128 or c==0','c>=128'),
            ('cpmax','x>0x10ffff','x>0x10fffe'),
            ('badurl','url.count==2 and depth==0','url.count==2'),
            ('urlhex','i-at<6','i-at<5'),
            ('identhex','i-a<6','i-a<7'),
            ('dashstart',' or s[i+1]==45',''),
            ('hashdash','web_styles_digit(s[i]) or s[i]==45','web_styles_digit(s[i])'),
            ('cdo','b"<!--"','b"<!-!"'),
            ('cdc','b"-->"','b"-!>"'),
            ('stringhex','if ch==92 and i<s.len: i=web_styles_escape_end(s:, at: i)','if ch==92 and i<s.len: i+=1'),
        ],
        'option_color.lsrk':[
            ('selfjump','dest<=i','dest<i'),
            ('noincoming','row.need!=0 and row.incoming==0','false'),
            ('retfall','op!=29 and op!=40','op!=29'),
        ],
        'keyframes.lsrk':[('hex16','c>15','c>16')],
        'projection.lsrk':[('stretch','stretch!=wide','weight!=wide')],
        'escape.lsrk':[('apos2','c==39','c==96')],
    }
    script=P('oracle/mutate.py').resolve()
    stage['audit_refused']=[]
    with tempfile.TemporaryDirectory(dir=work) as folder:
        for name,changes in edits.items():
            env=dict(os.environ,STYLE_TYPES=str(P('../types.lsrk').resolve()),STYLE_EDIT=name)
            code=P(name).read_text()
            path=P(folder)/name
            for tag,before,after in changes:
                assert code.count(before)==1,tag
                path.write_text(code.replace(before,after))
                result=subprocess.run([sys.executable,'-B',script],cwd=folder,env=env,
                    stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
                assert result.returncode and 'AssertionError [ERR_ASSERTION]' in result.stdout, (tag,result.stdout[-1500:])
                print('wasm refused',tag,flush=True)
                stage['audit_refused'].append(tag)
            path.unlink()
