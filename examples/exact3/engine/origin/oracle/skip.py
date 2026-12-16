"""Run each observed ABI boundary again with that call returning before K."""
import os,re,subprocess
from pathlib import Path

def probe(work,record,stage):
    log=(work/'integrated.log').read_text()+(work/'integrated-endpoints.log').read_text()
    binaries={}
    for path in re.findall(r'^\s*Running .*? \((.*)\)$',log,re.M):
        exe=Path(path)
        binaries[re.sub('-[a-f0-9]{16}$','',exe.name)]=exe
    normal={line.split(' ... ')[0][5:] for line in log.splitlines() if line.startswith('test ') and line.endswith(' ... ok')}
    selected={}
    for row in record.splitlines()[1:]:
        binary,name,entries=row.split('\t')
        if name not in normal or binary not in binaries: continue
        for entry in entries.split(','):
            # Prefer small unit tests over model sessions.
            cost=(binary!='exact_engine_origin',len(entries),len(name),name,binary)
            if entry not in selected or cost<selected[entry]:selected[entry]=cost
    assert selected
    refused={}
    for entry,(_,_,_,name,binary) in sorted(selected.items()):
        cmd=[binaries[binary],'--exact',name,'--test-threads=1']
        result=subprocess.run(cmd,cwd=stage/'engine/origin',text=True,stderr=subprocess.STDOUT,
                stdout=subprocess.PIPE,env=dict(os.environ,EO_SKIP=entry,EO_OUT=str(work)),timeout=120)
        assert result.returncode!=0 and 'skipped '+entry in result.stdout and ' ... FAILED' in result.stdout,(entry,name,result.stdout[-1200:])
        refused[entry]=[binary,name]
    import reach
    challenged={}
    for entry in sorted(reach.wrong):
        candidates=[]
        for row in record.splitlines()[1:]:
            binary,name,entries=row.split('\t')
            if name in normal and binary in binaries and entry in entries.split(','):
                candidates.append((name!='origin_endpoints',binary!='exact_engine_origin',len(entries),name,binary))
        for *_,name,binary in sorted(candidates):
            cmd=[binaries[binary],'--exact',name,'--test-threads=1']
            result=subprocess.run(cmd,cwd=stage/'engine/origin',text=True,stderr=subprocess.STDOUT,
                    stdout=subprocess.PIPE,env=dict(os.environ,EO_WRONG=entry,EO_OUT=str(work)),timeout=120)
            if result.returncode and 'changed '+entry in result.stdout and ' ... FAILED' in result.stdout:
                challenged[entry]=[binary,name]
                break
        assert entry in challenged,('successful K result ignored',entry)
    payload=catalog_probe(work,stage,binaries['eo_endpoints'])
    return refused,challenged,payload

def catalog_probe(work,stage,exe):
    import reach
    reference=work/'observer-endpoints.log'
    if work.name=='linked':reference=work.parent/'observer-endpoints.log'
    expected,=[line for line in reference.read_text().splitlines() if line.startswith('ORACLE catalog ')]
    file=work/'catalog-expected.txt'
    file.write_text(expected)
    def run(**changes):
        return subprocess.run([exe,'--exact','origin_catalog_words','--nocapture'],cwd=stage/'engine/origin',
            env=dict(os.environ,EO_OUT=str(work),**changes),stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,text=True,timeout=120)
    clean=run(EO_EXPECT_CATALOG=str(file))
    assert clean.returncode==0 and expected in clean.stdout,clean.stdout[-1400:]
    # Independent of EO_WRONG. Only the input projection changes, never the plan.
    renamed=run(EO_RENAME_LOAN='1')
    assert renamed.returncode==0,renamed.stdout[-1400:]
    def shape(text):
        return int(re.search(r'ORACLE catalog \[(\d+),',text)[1])
    before,after=shape(expected),shape(renamed.stdout)
    assert before!=after,('discarded shape result',before,after)
    failed=[]
    for entry in ('eo_catalog','eo_descriptor'):
        for index,word in enumerate(reach.catalog_words):
            key=f'{entry}.{index}'
            result=run(EO_CATALOG_WORD=key,EO_EXPECT_CATALOG=str(file))
            reason={3:'catalog field count',13:'catalog holding'}.get(index,'catalog payload mismatch')
            if entry=='eo_descriptor' and index==1:reason='shape did not follow the schema loan'
            assert result.returncode and f'altered {key}' in result.stdout and reason in result.stdout,(
                entry,word,result.stdout[-1000:])
            failed.append(f'{entry}.{word}')
    return dict(shape=before,renamed=after,refused=failed)

def require(record,expected,source):
    # Only enforce host tests that the unmodified suite ran. This catches
    # returning the original Rust result without entering the K binding.
    names={line.split(' ... ')[0][5:] for line in source.splitlines() if line.startswith('test ') and line.endswith(' ... ok')}
    def entries(data):
        for row in data.splitlines()[1:]:
            binary,name,called=row.split('\t')
            if name in names or name=='main':
                for fn in called.split(','):yield (binary,name,fn)
    missing=set(entries(expected))-set(entries(record))
    assert not missing,sorted(missing)[:8]
