import csv,json,os,sys,re,subprocess,tempfile
from pathlib import Path
from replay import tests
work=Path(os.environ['TMPDIR'])
def replay(stem):
    parts=[Path(stem+'.lsrk')]
    base=Path('vendor/base')
    if stem in ['targets','boot']:
        parts.append(base/'text.lsrk')
    if stem=='boot':parts.append(base/'libm/integral.lsrk')
    if stem=='targets':parts.extend([base/'fields.lsrk',base/'number.lsrk'])
    if stem=='delivery':parts.extend([base/'digest.lsrk',*Path('vendor/delivery').rglob('*.lsrk')])
    source='\n'.join(p.read_text() for p in parts)
    source=re.sub('^from .*$', '',source,flags=re.M)
    blocks=re.split('^// (\\w+)\n',Path('oracle/probes.lsrk').read_text(),flags=re.M)
    source+='\n'+dict(zip(blocks[1::2],blocks[2::2])).get(stem,'')
    kinds=dict(scrub=['scrub'],ranges=['range'],targets=['targets'],control=['control'],delivery=['hex'],gestures=['haptic','slop'])
    if stem in kinds:source+='\n'+'\n'.join(tests(kinds[stem]))
    with tempfile.TemporaryDirectory(dir=work) as directory:
        p=Path(directory)/'mutation.lsrk'
        p.write_text(source.expandtabs(2))
        result=subprocess.run([os.environ['LASER'],'test',str(p),'--json'],capture_output=True,text=True)
        if result.returncode:print(result.stdout[-550:],result.stderr[-550:]);sys.exit(1)
        data=json.loads(result.stdout)
        assert data['ok'] and data['passed']>0
def sweep(stems):
    for stem in stems:
        print(stem,flush=True)
        subprocess.run(['kmutate',stem+'.lsrk','--root','.','--run','python3 -B oracle/mutations.py replay '+stem,'--seed','1','--max','6','--out',str(work/(stem+'.tsv'))],check=False)
if __name__=='__main__':
    if sys.argv[1]=='replay':replay(sys.argv[2])
    else: sweep(sys.argv[2:] or sorted(p.stem for p in Path('.').glob('*.lsrk')))
