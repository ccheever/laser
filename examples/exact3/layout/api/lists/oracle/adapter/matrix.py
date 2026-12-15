import collections, hashlib, itertools, json, os, subprocess
from pathlib import Path

CLIENT = Path(__file__).resolve().parents[1]/'child_matrix.rs'

def debug_args(command, src, env):
    raw = command('cargo','build','--offline','--locked','-p','exact-layout',
                  '--message-format=json',cwd=src,env=env)
    libs = {}
    for row in map(json.loads, raw.splitlines()):
        if row['reason'] != 'compiler-artifact':
            continue
        for path in row['filenames']:
            if path.endswith('.rlib'):
                libs[row['target']['name']] = Path(path)
                if row['target']['name']=='exact_layout':
                    assert row['profile']['debug_assertions']
    return ['--edition=2024','-Cdebug-assertions=yes','-Coverflow-checks=yes',
            '--extern',f"exact_layout={libs['exact_layout']}",
            *sorted({f'-Ldependency={p.parent}' for p in libs.values()})]

SINGLE = set("""default len is_empty iter clone eq hash debug from_vec collect extend
                push push_retained push_shared push_borrowed source_after_edits drain""".split())
SWEEP = set("""index get chunk_ptr_eq with_hint index_mut index_mut_shared replace replace_unique
               replace_equal shift_y_from shift_negative shift_zero clone_prefix""".split())

def check_point(ws,command,binary,reference):
    # Check every single lookup. An assertion in Rust that tests i < len
    # before calling K would survive an ordinary whole-binding skip.
    faults = {}
    for fault in ('status','offset'):
        lines = command(binary,'point',env=dict(os.environ,LISTS_POINT_FAULT=fault)).encode().splitlines()
        assert len(lines)==len(reference)
        rejected = 0
        for original,changed in zip(reference,lines):
            *key,verdict = original.split(b' ',3)
            assert changed.split(b' ',3)[:3]==key
            if fault=='status' or verdict.startswith(b'ok '):
                assert changed!=original, ('Index bypassed K',fault,original)
                rejected+=1
            else:
                assert changed==original
        faults[fault]=rejected
    print('Point faults rejected',faults)
    return faults

def compare(ws,command,core,work,adapted_env):
    results = {}
    for profile in ('release','debug'):
        paths = []
        for arm,src,settings in [('rust',ws.RUST,os.environ),('k',work,adapted_env)]:
            env = dict(settings,CARGO_PROFILE_RELEASE_PANIC='unwind',CARGO_PROFILE_DEV_PANIC='unwind')
            args = (debug_args(command,src,env) if profile=='debug'
                    else [x for x in core.rust(src,env=env) if x!='-Cpanic=abort'])
            binary = ws.OUT/f'matrix-{profile}-{arm}'
            command('rustc',*args,'-Cpanic=unwind',f'-Ldependency={ws.OUT}',CLIENT,'-o',binary,cwd=src)
            paths.append(binary.with_suffix('.txt'))
            with paths[-1].open('wb') as out:
                subprocess.run([binary],cwd=ws.OUT,stdout=out,check=True)
        counts = collections.Counter()
        mismatches = collections.Counter()
        digest = hashlib.sha256()
        panics = 0
        points = []
        grid = [(n,i) for n in range(131) for i in (*range(n+35),200,2**64-1)]
        with paths[0].open('rb') as left, paths[1].open('rb') as right:
            for a,b in itertools.zip_longest(left,right):
                assert a and b, 'truncated matrix'
                method,n,i,status,_ = a.split(b' ',4)
                key = method.decode()
                pos = counts[key]
                expected = grid[pos] if key in SWEEP else (pos,0)
                assert (int(n),int(i))==expected and status in (b'ok',b'panic'),a[:120]
                if key=='index':
                    points.append(a.rstrip(b'\n'))
                counts[key]+=1
                digest.update(a)
                panics += status==b'panic'
                if a != b:
                    if not mismatches[key]:
                        print(profile,'first difference',a[:150],b[:150])
                    mismatches[key]+=1
        print(profile,counts,panics,'panics',mismatches)
        assert not mismatches, mismatches
        assert counts=={**dict.fromkeys(SINGLE,131),**dict.fromkeys(SWEEP,len(grid))}
        faults = check_point(ws,command,binary,points)
        results[profile] = dict(counts=counts,panics=panics,sha256=digest.hexdigest(),
                                total=sum(counts.values()),point_faults=faults)
    return results
