"""One reproducible sample per group-owned production file."""
from pathlib import Path as P
from collections import Counter
import csv, hashlib, json, sys, os, shlex, shutil, subprocess

def sources():
    return [p for p in P('order').read_text().splitlines() if '/' not in p]

def command(name,folder=P('$TMPDIR/mutations')):
    run='if [ -n "$STYLE_SHELL_INIT" ]; then . "$STYLE_SHELL_INIT"; fi; python3 -B oracle/mutate.py'
    jobs=os.environ.get('STYLE_MUTATION_JOBS','2')
    assert jobs in ('1','2')
    return ['kmutate',name,'--root','.', '--jobs',jobs,'--max','40','--seed','1055','--out',str(folder/(name+'.tsv')),'--run',run]

def record(stage,folder,name,entry):
    assert entry["source_sha256"]==hashlib.sha256(P(name).read_bytes()).hexdigest()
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
    if folder!=dest.parent:
        shutil.copyfile(folder/dest.name,dest)
        stage['commands'].append(entry['command'])
    stage[name]=dict(counts,source_sha256=hashlib.sha256(P(name).read_bytes()).hexdigest(),
                     log=str(dest),compiler_pin=entry['compiler_pin'],inputs=entry['inputs'])

def audit(stage,work,files):
    folder=work/'mutations'
    folder.mkdir(exist_ok=True)
    for name in files:
        shutil.copyfile(name,folder/name)
    index=P('oracle/mutations/index.json')
    saved=json.loads(index.read_text()) if index.exists() else {}
    for name in files:
        env=dict(os.environ,STYLE_TYPES=str(P('../types.lsrk').resolve()),STYLE_EDIT=name)
        inputs=subprocess.check_output([sys.executable,'-B','oracle/mutate.py','--fingerprint'],env=env,text=True).strip()
        log=index.parent/(name+'.tsv')
        digest=lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
        entry=saved.get(name,{})
        if (entry.get('inputs')==inputs and log.exists() and entry['log_sha256']==digest(log)
                and entry.get('source_sha256')==digest(P(name))):
            print('recorded sweep',name,entry['compiler_pin'],flush=True)
            record(stage,log.parent,name,entry)
            continue
        (folder/log.name).unlink(missing_ok=True)
        proc=subprocess.run(command(name,folder),env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(proc.stdout[-1800:],flush=True)
        assert proc.returncode in (0,1)
        assert (folder/name).read_bytes()==P(name).read_bytes()
        label='STYLE_TYPES="$(realpath ../types.lsrk)" STYLE_EDIT='+name+' '+shlex.join(command(name)).replace("'$TMPDIR/mutations/"+name+".tsv'",'"$TMPDIR/mutations/'+name+'.tsv"')
        saved[name]=dict(compiler_pin=env['K_PIN'],inputs=inputs,log_sha256=digest(folder/log.name),
                         command=label,source_sha256=digest(P(name)))
        record(stage,folder,name,saved[name])
        index.write_text(json.dumps(saved,indent=2)+'\n')

# These edits have specific witnesses. Require an actual assertion failure
# from the wasm replay, so a build or linker error can never count as a kill.
def witnesses(stage,work):
    import tempfile,sys
    edits={
        'lengths.lsrk':[
            ('crlf_esc','\n\t\tif s[i]==13 and i+1<s.len and s[i+1]==10: i+=1',''),
            ('esc_zero','x==0 or x>0x10ffff','x>0x10ffff'),
            ('url_del','c==127 or (c>0 and c<32)','c==126 or (c>0 and c<32)'),
            ('hash_tail','\n\t\t\t\t\tif i==s.len and web_styles_odd_tail(s): bad=true',''),
            ('dot_digit','if i<s.len and s[i]==46 and i+1<s.len and web_styles_digit(s[i+1]):','if i<s.len and s[i]==46:'),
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
            ('jump_end','dest<=i or dest==ops.len','dest<=i'),
            ('two_payloads','if payload>=0 and payload!=as_i64(row.arg): return false','if false: return false'),
            ('selfjump','dest<=i','dest<i'),
            ('noincoming','row.need!=0 and row.incoming==0','false'),
            ('retfall','op!=29 and op!=40','op!=29'),
        ],
        'keyframes.lsrk':[
            ('hex16','c>15','c>16'),
            ('lone_dash','(c==45 and name.len!=1)','c==45'),
            ('room_const','153+as_u64(size)','152+as_u64(size)'),
        ],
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
