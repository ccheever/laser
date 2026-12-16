"""Generate a small, file-specific replay for the kmutate pass."""
from pathlib import Path
import re, codecs, struct
import os,sys,hashlib,subprocess,shlex
from run import code,tests,root,here
from focus import focus
os.chdir(root)

def stage(name,out):
    original=(here.parent/(name+'.lsrk')).read_text()
    main=original
    main=re.sub('^from .* import .*$', '', main, flags=re.M)
    assembled=code()
    assert assembled.count(main)==1
    replay=(here/'replay.lsrk').read_text()
    selectors={
        'policy':([5,6,8,15], 'test_ks_pt_abi_guards'),
        'projection':([16,17], 'test_ks_pt_projection_refusal'),
        'controls':([5,6,7,8,15], 'test_ks_pt_abi_guards test_ks_pt_short_writes test_ks_pt_metric_limits'),
        'schema':([0,1,2,3,14], 'test_ks_pt_abi_guards test_ks_pt_short_writes'),
        'mono':([11], 'test_ks_pt_measure_guards test_ks_pt_zero_tie'),
        'props':([9,10,13], 'test_ks_pt_update_limits'),
        'fonts':([1,2,3,18], 'test_ks_pt_font_limits'),
        'named':([4], 'test_ks_pt_publication'),
        'values':([20,21,22], 'test_ks_pt_value_guards'),
        'edits':([4], 'test_ks_pt_resolve_minimum test_ks_pt_abi_guards')
    }
    kinds,extra=selectors[name]
    start=replay.index('\t\tif m==0:')
    stop=replay.index('\t\ti+=20',start)
    branches=re.split(r'(?m)(?=^\t\t(?:else )?if m==|^\t\telse if m<|^\t\telse if not ks_pt_test_mono)',replay[start:stop])
    live=[]
    for part in branches:
        if not part:continue
        cond=part.split(':',1)[0].strip().removeprefix('else ').removeprefix('if ')
        if cond.startswith('not ks_'):cond='m==11'
        # Match the first branch of the ordered dispatcher.
        op=re.fullmatch(r'm(==|<)([0-9]+)(?: or m==([0-9]+))?',cond)
        assert op,cond
        bound=int(op[2])
        selected=[m for m in kinds if (m<bound if op[1]=='<' else m==bound) or str(m)==op[3]]
        if selected:
            live.append(part)
            kinds=[m for m in kinds if m not in selected]
    assert not kinds
    live[0]=live[0].replace('\t\telse if','\t\tif',1)
    replay=replay[:start]+''.join(live)
    replay+='\t\ti+=20+a+b+c+d\n\treturn true\n\n'+(here/'replay.lsrk').read_text()[stop:].split('return true\n',1)[1]
    fixture=tests()
    chunks=re.findall(r'ks_replay_properties_text\(b"([^"]+)"\)',fixture)
    filtered=[]
    for chunk in chunks:
        raw=codecs.escape_decode(chunk.encode())[0]
        while raw:
            m,a,b,c,d=struct.unpack_from('<5I',raw)
            end=20+a+b+c+4*d
            if m in selectors[name][0]:filtered.append(raw[:end])
            raw=raw[end:]
    joined=focus(assembled+replay,main,extra+' ks_replay_properties_text')
    a,b=joined.split(main)
    for i in range(0,len(filtered),24):
        encoded=''.join('\\x%02x'%x for x in b''.join(filtered[i:i+24]))
        b+=f'\n@export_abi\nfn test_vector_{i}() -> bool:\n\tfacets fuel\n\treturn ks_replay_properties_text(b"{encoded}")\n'
    out.mkdir(parents=True,exist_ok=True)
    (out/'prefix').write_text(a)
    (out/'suffix').write_text(b)
    (out/(name+'.lsrk')).write_text(main)
    return hashlib.sha256((a+main+b+os.environ['K_PIN']).encode()).hexdigest()

if __name__=='__main__':
    name=sys.argv[1]
    out=Path(os.environ['CARGO_TARGET_DIR'])/'sweep'/name
    digest=stage(name,out)
    print(digest,flush=True)
    os.environ.setdefault("TMPDIR",str(out.parent))
    init='if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi\n'
    cmd=f'cat prefix {name}.lsrk suffix > replay.lsrk && "$LASER" test replay.lsrk --json'
    if len(sys.argv)>2:
        subprocess.run(['kmutate',name+'.lsrk','--root',out.resolve(),'--max','40','--jobs',os.environ.get('KS_FAULT_JOBS','1'),'--timeout','60','--run','bash -c '+shlex.quote(init+cmd),'--out',out.parent/(name+'.tsv')],cwd=out,check=True)
    else:
        subprocess.run(['bash','-c',init+cmd],cwd=out,check=True)
