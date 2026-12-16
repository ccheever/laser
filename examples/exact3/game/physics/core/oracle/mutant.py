"""Replay the committed vectors for one implementation module with laser run."""
import json,os,re,subprocess,sys
from pathlib import Path
from join import join,reachable
groups={
 'admission':'charge vector', 'math':'vector', 'lanes':'vector', 'authoring':'definition shape joint',
 'batches':'batch','boundary':'pair bins pairs indices heap','cold':'cold','held':'component release fast',
 'owed':'owed','profile':'profile','registration':'list','schema':'schema','state':'impact contacts',
 'tier_authoring':'coeff','tier_inputs':'input','tier_kinematic':'input','tier_query':'filter',
 'tier_sweep_paths':'clock support straight face count','tier_sweep_paths_clamp':'project transfer fast',
 'turning':'cells terminal','wide':'wide','work':'work','geometry':'geo','request':'request retain all',
 'mod':'all request filter geo','types':'work definition input'}
def program(file,ieee=None):
    key=Path(file).stem
    names=groups[key].split()
    src=join(ieee)+'\n'+Path('oracle/shapes.lsrk').read_text()+Path('oracle/replay.lsrk').read_text()
    rows=[]
    for v in Path('oracle/vectors.txt').read_text().splitlines():
        if not any(v.startswith('pc_'+name+'_') or v.startswith('pc_'+name+'(') for name in names):continue
        if v.startswith('pc_vector('):
            op=int(re.search(r'op: (\d+)',v)[1])
            if ('math' if op<20 else 'admission' if op<30 else 'lanes')!=key:continue
        rows.append(v)
    assert rows,file
    src+='\n'+Path('oracle/boundaries.lsrk').read_text()
    if 'fn test_extra_'+key+'(' in src:rows.insert(0,'test_extra_'+key+'()')
    src=reachable(src,rows)
    for i in range(0,len(rows),24):
        src+=f'\nfn pc_chunk_{i}() -> u32:\n'
        for j,v in enumerate(rows[i:i+24]):
            src+=f'\tif not {v}: return {i+j+1}\n'
        src+='\treturn 0\n'
    src+='\npub fn pc_trial() -> u32:\n'
    for i in range(0,len(rows),24):
        src+=f'\tlet r{i}=pc_chunk_{i}()\n\tif r{i}!=0: return r{i}\n'
    return src+'\treturn 0\n'
def policies(file):
    return (False,True) if file in ('math.lsrk','lanes.lsrk','query/request.lsrk') else (False,)

if __name__=='__main__':
    path=Path('trial.lsrk')
    for ieee in policies(sys.argv[1]):
        body=program(sys.argv[1],ieee)
        path.write_text(body)
        r=subprocess.run([os.environ['LASER'],'run',str(path),'--entry','pc_trial'],text=True,stdout=subprocess.PIPE)
        if r.stdout.strip()!='0' or r.returncode:
            print(r.stdout[:400])
            raise SystemExit(1)

        if '--native' in sys.argv:
            path.write_text(body+'\npub fn test_mutation() -> bool:\n\treturn pc_trial()==0\n')
            r=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64','--json'],
                             text=True,stdout=subprocess.PIPE)
            if r.returncode:
                print(r.stdout[:400])
                raise SystemExit(1)
            report=json.loads(r.stdout)
            assert report['ok'] and report['passed']>=1
            entry,=report['entries']
            assert entry['status']=='complete' and entry['path']==str(path)
            assert any(t['name']=='test_mutation' and t['status']=='passed' for t in entry['tests'])
