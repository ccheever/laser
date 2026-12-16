import csv,subprocess,os,sys
from pathlib import Path
import source,wasm

def rows(path):
    with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))

def changed(row,occurrence):
    path=Path(row['file'])
    line=int(row['line'])-1
    before=path.read_text()
    lines=before.splitlines(keepends=True)
    old=lines[line]
    assert old.strip()==row['source'],(old,row)
    was=row['was']
    now=row['became'].replace('(removed)','')
    assert was in old
    if was in ('true','false') and old.rstrip().endswith('return '+was):
        lines[line]=old.rsplit(was,1)[0]+now+'\n'
    else:
        pieces=old.split(was)
        lines[line]=was.join(pieces[:occurrence+1])+now+was.join(pieces[occurrence+1:])
    src=source.native_owner()
    assert src.count(before)==1
    return src.replace(before,''.join(lines))

def control(out,laser,src):
    # Compiler errors do not count as a detected semantic change.
    wasm.compile_wasm(out,laser,src,False,witnesses=True)
    r=subprocess.run(wasm.command(out),capture_output=True,text=True,timeout=45)
    if r.returncode==0: return False
    assert 'AssertionError' in r.stderr or 'RuntimeError' in r.stderr,r.stderr
    return True

def sweep(out,laser,names):
    equivalent=rows(Path('mutation-survivors.tsv'))
    totals={}
    for name in names:
        cases=rows(Path('oracle/mutations/'+name+'.tsv'))
        refused=witnesses=same=0
        repeated=set()
        for row in cases:
            assert row['file']==name+'.lsrk'
            assert Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()==row['source']
            if row['result']=='refused':
                refused+=1
                continue
            assert row['result']=='SURVIVED'
            if any(all(match[k]==row[k] for k in ('file','line','was','became')) for match in equivalent):
                same+=1
                continue
            # kmutate reports the line but not the column. Try every
            # matching operator on a shared line, including duplicate rows.
            key=(row['line'],row['was'],row['became'])
            if key in repeated:
                witnesses+=1
                continue
            repeated.add(key)
            n=row['source'].count(row['was'])
            caught=all(control(out,laser,changed(row,i)) for i in range(n))
            print(name,row['line'],row['was'],row['became'],caught,flush=True)
            if caught: witnesses+=1
        totals[name]=dict(seeded=len(cases),refused=refused,additional=witnesses,equivalent=same)
        assert len(cases)==refused+witnesses+same,totals
    return totals

if __name__=='__main__':
    print(sweep(Path(os.environ['TMPDIR']),os.environ['LASER'],sys.argv[1:]))

def semantic(out,laser):
    # Target rules that ordinary arithmetic mutations rarely select.
    controls=[
        ('newest matching window','if same: hit=pos','if same and hit==0: hit=pos'),
        ('empty family stem','n>=7 and part.eq_at','n>7 and part.eq_at'),
        ('single-cache eviction','limit: u32=2048','limit: u32=2049'),
        ('word-cache eviction','limit=4096','limit=4097'),
        ('window consumption','if window: cache[hit+8]=0','if window: cache[hit+8]=1'),
        ('reset words','words.clear()\n\twindows.clear()', 'singles.clear()\n\twindows.clear()'),
        ('custom weight','if weight!=400 and','if weight!=401 and'),
        ('grapheme links','if linker and indic==','if not linker and indic=='),
        ('word boundaries','(text[index]&192)!=128','(text[index]&192)==128'),
        ('metrics size','metrics[p+1]==v[2]','metrics[p+1]!=v[2]'),
        ('capabilities','return reply.push(1) and reply.push(0) and reply.push(0)','return reply.push(0) and reply.push(0) and reply.push(0)'),
        ('fallback size','text.len<=4096','text.len<4096'),
    ]
    src=source.owner()
    for name,old,new in controls:
        assert src.count(old)==1,(old,src.count(old))
        assert control(out,laser,src.replace(old,new)),name
        print('Rejected',name,flush=True)
    return [name for name,_,_ in controls]

def inputs(file,pin):
    # Hash the inputs to the per-file replay, independently of timings in
    # the sample. Every receipt also depends on all vendored source bytes.
    import hashlib
    tests={
        'codec':['oracle/replay.lsrk','oracle/clusters.jsonl','oracle/fixtures.jsonl'],
        'wasm':['oracle/private.lsrk','oracle/audit.lsrk','oracle/sessions.lsrk',
                'oracle/sessions.txt','oracle/wasm.mjs'],
        'session':['oracle/private.lsrk','oracle/sessions.lsrk','oracle/sessions.txt','oracle/recovery.lsrk'],
        'jni':['oracle/jni_replay.lsrk','oracle/jni.jsonl'],
    }
    group='jni' if file.startswith('jni/') else 'session' if file=='session.lsrk' else (
        'codec' if file in ('clusters.lsrk','codec.lsrk') else 'wasm')
    paths=[Path(file),*map(Path,tests[group]),*Path('vendor').glob('*/*.lsrk')]
    if group in ('wasm','session'):
        paged=file in ('parts.lsrk','fonts.lsrk')
        # Bind both the actual joined source and the replay drivers.
        # The core sweep uses the same session corpus as the extended one.
        paths+=list(map(Path,tests['wasm']+tests['session']+[
            'check.sh','oracle/source.py','oracle/fixtures.py','oracle/wasm.py','oracle/gate.py']))
        if paged: paths.append(Path('oracle/pages.lsrk'))
        paths=sorted(set(paths))

    digest=hashlib.sha256(pin.encode())
    if group in ('wasm','session'):
        joined=source.page_checks(source.native_owner()) if paged else source.checks(source.owner())
        digest.update(hashlib.sha256(joined.encode()).digest())
    for p in sorted(paths):
        digest.update(str(p).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    return digest.hexdigest()
