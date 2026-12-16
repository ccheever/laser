"""Replay committed Rust vectors against a copy of one mutated group file."""
import hashlib,os,sys,subprocess,shutil,re,csv,json
from pathlib import Path
from join import dependencies
from guards import guards
from replay import replay, traces

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'profiles'
laser=os.environ['LASER']
def lit(v): return 'b"'+''.join(f'\\x{x:02x}' for x in v)+'"'
def suite(kind):
    path='vectors'+('' if kind==1 else str(kind))+'.tsv'
    return replay((Path('oracle')/path).read_text(),lit)

def column_tests():
    src=(work/'tests.lsrk').read_text()
    return src[src.index('pub fn test_cli_profiles_admission'):src.index('pub fn test_cli_profiles_1_')]

def stage(module,prefix='audit_'):
    groups={
        'columns':('columns',column_tests() if module=='columns' else ''),
        'orientationlock':('walk orientationlock',suite(1)),
        'walk':('walk orientationlock',suite(1)+Path('oracle/row_tests.lsrk').read_text()),
        'terminal':('columns walk terminal',suite(3)),
        'share':('walk share picker',suite(2)),
        'picker':('walk share picker',suite(2)+suite(5)),
        'watch':('columns walk watch',suite(4)+suite(0)+Path('oracle/plain.lsrk').read_text()),
        'compile_watch':('columns walk watch compile_watch',(Path('oracle/protocol.lsrk')).read_text()+traces(Path('oracle/traces.tsv').read_text(),lit)+suite(4)+suite(6)+suite(9))
    }
    names,tests=groups[module]
    tests+=guards(module,lit)
    src='\n'.join(Path(n+'.lsrk').read_text() for n in names.split())
    if module in ['watch','compile_watch']:
        src+=Path('picker.lsrk').read_text().split('fn cli_pr_trim')[1].split('fn cli_picker_tokens')[0].join(('\nfn cli_pr_trim',''))
    src=src.replace(Path(module+'.lsrk').read_text(),'')
    body=src+tests
    full=body+Path(module+'.lsrk').read_text()
    pre=re.sub('(?m)^ +',lambda m:'\t'*(len(m[0])//2),dependencies(full))+'\n'
    if module=='terminal': pre+=Path('../shared.lsrk').read_text()+'\n'
    directory=work/(prefix+module)
    directory.mkdir(exist_ok=True)
    (directory/'pre').write_text(pre+src+'\n')
    (directory/'tests').write_text(tests)
    shutil.copyfile(module+'.lsrk',directory/(module+'.lsrk'))
    return directory

def fingerprint(directory,module):
    digest=hashlib.sha256()
    for name in ('pre',module+'.lsrk','tests'):
        body=(directory/name).read_bytes()
        digest.update(len(body).to_bytes(8,'big'))
        digest.update(body)
    return digest.hexdigest()


def audit(module):
    d=stage(module)
    from check import evidence
    key=fingerprint(d,module)
    output=work/(module+'-audit.json')
    if Path('evidence.json').is_file():
        recorded=json.loads(Path('evidence.json').read_text())
        for entry in recorded['rungs']['2']:
            if (entry['name']=='kmutate_'+module and entry.get('input_sha256')==key
                    and entry.get('compiler_pin') and entry['exit'] in (0,1)
                    and entry['seeded']>0 and entry['refused']+len(entry['survivors'])==entry['seeded']):
                print(module,'unchanged, retained sweep on',entry['compiler_pin'],flush=True)
                output.write_text(json.dumps(entry,indent=2))
                return
    marker=work/(module+'-inconclusive')
    marker.unlink(missing_ok=True)
    shutil.copyfile('oracle/laser_test.py',d/'laser_test.py')
    out=work/(module+'-mutations.tsv')
    out.unlink(missing_ok=True)
    cmd=('if [ -n "${PROFILE_SHELL_ENV:-}" ]; then . "$PROFILE_SHELL_ENV"; fi; '
         'cat pre '+module+'.lsrk tests > sample.lsrk && exec python3 laser_test.py sample.lsrk')
    args=['kmutate',module+'.lsrk','--root','.','--run',cmd,'--timeout','4200','--seed','1','--out',str(out)]
    with (work/(module+'-audit.log')).open('w') as log:
        code=subprocess.call(args,cwd=d,stdout=log,stderr=subprocess.STDOUT,
                             env=dict(os.environ,PROFILE_INCONCLUSIVE=str(marker)))
    if marker.exists():
        raise RuntimeError(module+' test report invalidated or incomplete')
    rows=list(csv.DictReader(out.open(),delimiter='\t'))
    report=dict(compiler_pin=evidence['compiler_pin'],input_sha256=key,
                command=args[:-1]+['$WORK/'+out.name],exit=code,seeded=len(rows),
                refused=sum(r['result']=='refused' for r in rows),
                survivors=[r for r in rows if r['result']!='refused'])
    print(module,report['refused'],report['survivors'],flush=True)
    output.write_text(json.dumps(report,indent=2))
    if code not in (0,1) or not rows or any(r['result'] not in ('refused','SURVIVED') for r in rows): raise RuntimeError(module)

if __name__=='__main__':
    for module in sys.argv[1:] or Path('order').read_text().split():
        audit(module)
