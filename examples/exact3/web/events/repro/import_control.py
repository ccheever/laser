"""Trace the images import chosen by the lead assembler with and without events."""
from pathlib import Path
import hashlib,json,os,shutil,subprocess,sys,tempfile

output=Path('import-control.json').resolve()
joins=json.loads(Path('join.json').read_text())
os.chdir('..')
sys.path.insert(0,'oracle')
from join import assemble

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def inspect(dest):
    result={}
    # The all-groups join may be blocked before import resolution by
    # held vendor conflicts. Check the ready assembly in that case.
    resolved=[]
    for name in ('ready','all','without_events'):
        if 'sha256' not in joins[name]:
            result[name]=dict(assembly_error=joins[name]['error'])
            continue
        log={}
        folder=dest/name
        folder.mkdir()
        src=assemble(joins[name]['groups'],folder,log)
        assert log['sha256']==joins[name]['sha256']
        lines=src.read_text().splitlines()
        headers=[line for line in lines if line.startswith('from "images.lsrk" import ')]
        if not headers:
            caller='from "images.lsrk" import web_assets_url_for'
            assert caller in Path('nodes/bytes.lsrk').read_text()
            assert sum(line.startswith('pub fn web_assets_url_for(') for line in lines)==1
            assert 'images/paths.lsrk' in log['sources']
            resolved.append(name)
            result[name]=dict(join_sha256=digest(src),defined_in='images/paths.lsrk',local=True)
            continue
        header,=headers
        target=folder/'images.lsrk'
        provider=Path('images/vendor/contract/lower/assets/images.lsrk')
        assert digest(target)==digest(provider)
        result[name]=dict(join_sha256=digest(src),header=header,
                          staged=str(provider),staged_sha256=digest(target),
                          requested_by='nodes/bytes.lsrk',defined_in='images/paths.lsrk',
                          symbol_in_staged='web_assets_url_for' in target.read_text(),
                          symbol_in_join=any(line.startswith('pub fn web_assets_url_for(') for line in lines))
    if not resolved and any('assembly_error' in row for row in result.values()):
        result['isolated']=dict(compiler_pin=os.environ['K_PIN'],exit=1,
                                status='blocked before import comparison')
        return result
    if resolved:
        assert set(resolved)=={n for n in result if 'assembly_error' not in result[n]}
        result['isolated']=dict(compiler_pin=os.environ['K_PIN'],exit=0,resolved=resolved)
        return result
    assert result['all']['header']==result['without_events']['header']
    assert all(entry['header'] in Path('nodes/bytes.lsrk').read_text() for entry in result.values())
    # Keep only the identical dependency and a caller. No event source is present.
    shutil.copyfile(dest/'all/images.lsrk',dest/'images.lsrk')
    probe=dest/'consumer.lsrk'
    probe.write_text(result['all']['header']+'''
pub fn web_probe_asset(source, published: Slice[u8], edit dst: Slice[u8]) -> i64:
    facets fuel
    return web_assets_url_for(source:, published:, edit dst:)
'''.replace('    ','\t'))
    check=subprocess.run([os.environ['LASER'],'verify',probe,'--lean','--target=native64','--json'],
                         capture_output=True,text=True)
    data=json.loads(check.stdout)
    result['isolated']=dict(compiler_pin=os.environ['K_PIN'],exit=check.returncode,
                            first_errors=data['certification_errors'][:5])
    return result

with tempfile.TemporaryDirectory() as tmp:
    report=inspect(Path(tmp))
output.write_text(json.dumps(report,indent=2)+'\n')
print(report['isolated'])
sys.exit(report['isolated']['exit'])
