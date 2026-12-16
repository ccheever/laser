"""Check every surviving default fault against the strengthened tests."""
import csv, hashlib, json, os, shutil, subprocess, sys
from pathlib import Path
from checked import checked
from stage import stage

def table(path):
    with path.open() as fp:
        return list(csv.DictReader(fp,delimiter='\t'))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def tests():
    base='\n'.join(Path(p).read_text() for p in [
        'oracle/parts_tests.lsrk','oracle/seam_tests.lsrk','oracle/audit_limits.lsrk','oracle/private.lsrk','oracle/limits.lsrk',
        'repro/list_inputs.lsrk','repro/row_inputs.lsrk','repro/pointer_style.lsrk'])

    return base+'\n'+Path('oracle/round2_regressions.lsrk').read_text()

def replay(work,files,repeat_faults=False):
    work.mkdir(parents=True,exist_ok=True)
    for p in [*Path('vendor/base').glob('*.lsrk'),*Path('vendor/contract').glob('*.lsrk'),
              Path('../types.lsrk'),Path('oracle/vendor/web/sanitize/sanitize.lsrk')]:
        shutil.copy(p,work)
    stage(work)
    units={p:Path(p).read_text() for p in Path('order').read_text().splitlines()}
    from pressure import limited
    from fingerprint import digest,verified
    base=Path('oracle/audit/round2')
    inputs=digest(work,tests())
    record=verified(work)
    boundary=tests()+'\n'
    def extra_for(parts):
        return boundary+limited(parts['pointer.lsrk'])
    extra=extra_for(units)
    src=work/'edges.lsrk'
    wasm=work/'edges.wasm'
    joined='\n'.join(units.values())
    src.write_text(joined+'\n'+extra)
    laser=os.environ['LASER']
    result=json.loads(subprocess.check_output([laser,'test',src,'--native-timeout-ms','3600000','--json']))
    result=checked(result,src)
    print(result,flush=True)
    assert result['ok'] and result['passed']==extra.count('pub fn test_')
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    report=dict(inputs=inputs,compiler=os.environ['K_PIN'],sha256=hashlib.sha256(joined.encode()).hexdigest(),
                tests_sha256=hashlib.sha256(extra.encode()).hexdigest(),private=result['passed'],
                arms=result['arms'],trials={},retested=[])
    def run(parts,strict=False):
        src.write_text('\n'.join(parts.values())+'\n'+extra_for(parts).replace('pub fn test_', '@export_abi\npub fn test_'))
        subprocess.run([laser,'build',src,'--target=wasm32','--release','--lean','-o',wasm],
                       check=True,stdout=subprocess.DEVNULL)
        p=subprocess.run(['node','oracle/wasm.mjs',wasm,str(result['passed'])],capture_output=True,text=True)
        if not p.returncode: return json.loads(p.stdout)
        if strict: assert 'ERR_ASSERTION' in p.stderr,p.stderr[-500:]
        if 'ERR_ASSERTION' not in p.stderr and 'RuntimeError: unreachable' not in p.stderr: raise RuntimeError(p.stderr[-1200:])
        return None
    report['wasm']=run(units)
    assert report['wasm']
    if not repeat_faults:
        report['retested']=record['retested']
    equivalent={key(r) for r in table(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    for f in files or Path('round2.order').read_text().splitlines():
        faults=table(base/(f+'.tsv'))
        repeat=base/'repeat'/(f+'.tsv')
        if repeat.exists():
            repeated=table(repeat)
            assert [key(r) for r in repeated]==[key(r) for r in faults]
            faults=repeated
        assert len(faults)==40
        report['trials'][f]=len(faults)
        for row in faults:
            if row['result']=='refused': continue
            assert row['result']=='SURVIVED' and row['file']==f
            if not repeat_faults:
                assert any(tuple(entry[:4])==key(row) for entry in report['retested'])
                continue
            lines=units[f].splitlines(keepends=True)
            i=int(row['line'])-1
            before=lines[i]
            old=row['was']
            assert before.strip()==row['source'] and old in before,(before,row)
            matched=False
            # Retry every position if the TSV did not distinguish equal tokens.
            for pos in range(len(before)):
                if not before.startswith(old,pos): continue
                if before[:pos].count('"')%2: continue
                if old.isalpha() and (before[pos-1].isalnum() or before[pos+len(old)].isalnum()): continue
                matched=True
                lines[i]=before[:pos]+row['became']+before[pos+len(old):]
                ok=run({**units,f:''.join(lines)}) is not None
                outcome='equivalent' if ok and key(row) in equivalent else 'miss' if ok else 'refused'
                entry=[*key(row),pos,outcome]
                print(entry,flush=True)
                report['retested'].append(entry)
            assert matched,row
    if not files:
        previous=json.loads(Path('oracle/audit/seams/audit.json').read_text())
        report['historical_review']=previous['historical_review']
        report['seams_review']={'compiler':previous['compiler'],'trials':previous['trials']}
        Path('oracle/audit.json').write_text(json.dumps(report,indent=2)+'\n')
    assert all(t[-1]!='miss' for t in report['retested'])
    return report

if __name__=='__main__':
    replay(Path(os.environ['TMPDIR'])/'recheck',sys.argv[1:])
