"""Run kmutate on a copy with the related vector families and misuse checks."""
from check import work, src, here, replay
from assembly import stage
import argparse, re, subprocess, sys

families={
    'platform':'platform', 'provider':'provider', 'component':'reads',
    'reach':'reach', 'slot':'slot', 'snapshot':'snapshot',
    'library':'word style control', 'parts':'word style slot', 'deny':'deny', 'written':'written','parameter':'parameter','ir':'ir','policy':'policy','location':'location','declarations':'declarations','literal':'literal','rounds':'rounds',
}
parser=argparse.ArgumentParser()
parser.add_argument('--max',type=int,default=40)
parser.add_argument('files',nargs='*')
args=parser.parse_args()
failures=[]
for name in args.files or families:
    if name in ('visits','component','class_rows','viewport'):
        subprocess.run([sys.executable,'-B',here/'seam_mutations.py','--max',str(args.max),name],check=True)
        continue
    root=work/('check-'+name)
    root.mkdir(parents=True,exist_ok=True)
    subset=families[name].split()
    target=name+'.lsrk'
    deps={
        'platform':['parts'], 'slot':['parts'], 'snapshot':['reach'], 'component':['reach','snapshot'],
        'parts':['library','slot'], 'library':['parts'], 'written':['parts','library'],'parameter':['parts'],'policy':['parts','deny'],'location':['reach','snapshot','parts','library'],'declarations':['parts'],'literal':['deny'],'rounds':['parts','platform','provider'],
    }.get(name,[])
    prefix='const CL_NONE: u32=4294967295\n'
    if name in ('deny','parameter','ir','policy','location','literal'):
        prefix=stage(root,'',roles=name=='literal')
    for f in deps: prefix+=(src/(f+'.lsrk')).read_text()+'\n'
    (root/'prefix.lsrk').write_text(prefix)
    (root/target).write_bytes((src/target).read_bytes())
    raw='\n'.join(line for line in (here/'vectors.tsv').read_text().splitlines()
                  if line.split('\t')[0] in subset)
    tests=replay(raw)
    body=''
    for chunk in re.split(r'(?=^(?:pub )?fn (?:test_cl_|cl_anatomy_))',tests,flags=re.M):
        if chunk.startswith('fn cl_anatomy_class_match'): continue
        if chunk.startswith('pub fn test_cl_anatomy_prior_reads'): continue
        if chunk.startswith('pub fn test_cl_anatomy_private_ir') and name!='ir': continue
        if chunk.startswith('pub fn test_cl_anatomy_invalid') and name!='reach': continue
        if chunk.startswith('pub fn test_cl_anatomy_snapshot_private') and name!='snapshot': continue
        hit=re.match(r'fn cl_anatomy_test_(\w+)\(',chunk)
        if hit and {'denied':'deny','ir_match':'ir','declarations_match':'declarations','declarations_lines':'declarations'}.get(hit[1],hit[1]) not in subset: continue
        body+=chunk
    checks=(here/'misuse.lsrk').read_text().splitlines()
    body+='\n'+'\n'.join(line for line in checks if '  if cl_' not in line and '  return cl_' not in line or
        re.search(r'\b(cl_anatomy_\w+)\(',line) and
        'fn '+re.search(r'\b(cl_anatomy_\w+)\(',line)[1]+'(' in (src/target).read_text())+'\n'
    if name!='deny': body+='  return true\n'
    extra=here/(name+'_test.lsrk' if name!='parts' else 'part_test.lsrk')
    if name in ('component','parts'): body+=extra.read_text()
    (root/'test.lsrk').write_text(body)
    command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat prefix.lsrk '+target+' test.lsrk > check.lsrk && "$LASER" test check.lsrk'
    print(name,flush=True)
    if subprocess.run(['kmutate',root/target,'--root',root,'--run',command,'--max',str(args.max),'--out',work/(name+'.focused.tsv')]).returncode: failures.append(name)
if failures: raise SystemExit('failed mutation checks '+str(failures))
