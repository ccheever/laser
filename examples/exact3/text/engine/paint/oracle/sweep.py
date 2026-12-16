"""Record a changed file in isolation. The normal gate only verifies recordings."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
root=Path(__file__).resolve().parents[1]
folder=root/'oracle'
sys.path.insert(0,str(root.parent/'oracle'))
from groups import fragment, members, here
from run import compiler_pin
import section

def sha(data):
    return hashlib.sha256(data).hexdigest()

def inputs(name):
    if name=='ink':
        return runpy.run_path(str(folder/'ink.py'))['prefix'](),(folder/'ink_test.lsrk').read_text()
    plan=runpy.run_path(str(folder/'stage.py'))
    section.folder=folder
    section.scratch=folder/'vectors'
    body,counts,hashes=section.replay(plan)
    paths=members('paint')
    pos=paths.index(root/(name+'.lsrk'))
    support=[here/p for p in plan['support']]
    prefix='\n'.join(fragment(p) for p in [*support,*paths[:pos]])
    suffix='\n'.join(fragment(p) for p in paths[pos+1:])
    tags={'paint':'trace|visual|metrics|paint_cell_rules|paint_tail_rules|paint_excess_modes|paint_width_transitions|paint_float_edges|paint_limits',
          'fast':'glyphs|cached|paint_cache_refusals|paint_cluster_bounds|paint_limits',
          'alignment':'align|groups_walk|paint_alignment_capacity|paint_limits',
          'pieces':'rectangles|pieces|paint_piece_retry|paint_limits',
          'ends':'ends|end_cursor_contract|paint_limits'}
    selected=[]
    for part in re.split(r'(?m)(?=^@export_abi\nfn test_te_)',body):
        label=re.match(r'@export_abi\nfn test_te_(\w+)\(',part)
        if not label or re.fullmatch('('+tags[name]+')(_[0-9]+)?',label[1]):
            selected.append(part)
        else:
            # Keep private decoders that appear between tests.
            helper=re.search(r'(?m)^fn (?!test_)',part)
            if helper: selected.append(part[helper.start():])
    return prefix,suffix+'\n'+''.join(selected)

def sweep(name,record=False):
    start,end=inputs(name)
    path=root/(name+'.lsrk')
    files={'prefix':start+'\n','suffix':'\n'+end,'filename':path.name,path.name:path.read_text(),
           'mutant.py':(folder/'mutant.py').read_text(),'wasm.mjs':(here/'oracle/wasm.mjs').read_text()}
    hashes={k:sha(v.encode()) for k,v in files.items()}
    args=['kmutate',path.name,'--root','.', '--fast','python3 mutant.py fast',
          '--run','python3 mutant.py test','--jobs','2','--max','40','--seed','1']
    stamp=dict(compiler=compiler_pin(),sha256=hashes,command=args)
    cache=folder/('sample-'+name+'.json')
    old=json.loads(cache.read_text()) if cache.exists() else {}
    if old.get('inputs')!=stamp:
        if not record: raise RuntimeError('stale mutation recording for '+name)
        work=Path(os.environ['TMPDIR'])/'faults'
        dest=work/name
        dest.mkdir(parents=True,exist_ok=True)
        for k,v in files.items(): (dest/k).write_text(v)
        output=work/(name+'.tsv')
        output.unlink(missing_ok=True)
        proc=subprocess.run([*args,'--out',str(output)],cwd=dest)
        assert proc.returncode in (0,1)
        with output.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==40
        for r in rows:
            r['file']='paint/'+path.name
            r.pop('source',None)
        old=dict(inputs=stamp,rows=rows)
        cache.write_text(json.dumps(old,indent=2,sort_keys=True)+'\n')
    rows=old['rows']
    print('sample',name,len(rows),'refused',sum(r['result']=='refused' for r in rows),flush=True)
    return rows

if __name__=='__main__':
    for name in sys.argv[1:]:
        if name!='verify': sweep(name,True)
