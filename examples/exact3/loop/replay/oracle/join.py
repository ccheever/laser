"""Exercise the lead's join on the replay subset in disposable storage."""
import json,os,shutil,sys,tempfile
from pathlib import Path

def compare(c):
    root=Path.cwd()
    os.chdir('..')
    sys.path.insert(0,str(Path('oracle').resolve()))
    try:
        import joined
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)
            shutil.copy('types.lsrk',p)
            for name in ['unit_catalog','tree_digest']:
                shutil.copy('shared/'+name+'.lsrk',p)
            shutil.copy('process/vendor/base/digest.lsrk',p)
            joined.base_module(p)
            for name in ['radix','pull','json']:
                # Rewrite only the imports of names supplied by the common base.
                path=Path('replay/vendor/base')/(name+'.lsrk')
                joined.group_source(p,name,[path])
            groups={name:joined.group_source(p,name,joined.sources(name))
                    for name in ('schedule','policy','replay')}
            result=joined.probe(p,groups)
            cmd=['test','combined.lsrk','--json','--native-timeout-ms','3600000']
            r=json.loads(c.run([c.laser,*cmd],cwd=p))
            assert r['ok'] and not r['entry_errors'] and len(r['entries'])==1
            assert r['entries'][0]['status']=='complete' and r['passed']==1 and len(r['arms'])==3
            result.update(command='laser '+' '.join(cmd),arms=r['arms'],passed=r['passed'])
            return result
    finally:
        del sys.path[0]
        os.chdir(root)

if __name__=='__main__':
    import check as c
    result=compare(c)
    print(result)
    (c.work/'join.json').write_text(json.dumps(result))
