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

SINGLE = set("""default len is_empty iter clone eq hash debug pretty from_vec collect extend
                push push_retained push_shared push_borrowed push_foreign push_shared_foreign
                hold_foreign_push publish publish_foreign source_after_edits drain""".split())
SWEEP = set("""index get chunk_ptr_eq with_hint index_mut index_mut_shared replace replace_unique
               replace_equal shift_y_from shift_negative shift_zero clone_prefix prefix_foreign
               replace_foreign shift_foreign""".split())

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
        diff = (ws.OUT/f'matrix-{profile}-diff.txt').open('wb')
        with diff, paths[0].open('rb') as left, paths[1].open('rb') as right:
            for a,b in itertools.zip_longest(left,right):
                assert a and b, 'truncated matrix'
                method,n,i,status,_ = a.split(b' ',4)
                key = method.decode()
                pos = counts[key]
                assert status in (b'ok',b'panic') and b' | ' in a, a[:120]
                if key.startswith('gap_'):
                    # Lists whose length exceeds their stored children,
                    # selected by each arm from its own clone_prefix result.
                    assert int(n)==grid[counts['clone_prefix']-1][0], a[:120]
                else:
                    expected = grid[pos] if key in SWEEP else (pos,0)
                    assert (int(n),int(i))==expected, a[:120]
                if key=='index':
                    points.append(a.rstrip(b'\n'))
                counts[key]+=1
                digest.update(a)
                panics += status==b'panic'
                if a != b:
                    diff.write(b'R '+a+b'K '+b)
                    if not mismatches[key]:
                        print(profile,'first difference',a[:150],b[:150])
                    mismatches[key]+=1
        print(profile,counts,panics,'panics',mismatches)
        assert {k:v for k,v in counts.items() if not k.startswith('gap_')}=={**dict.fromkeys(SINGLE,131),**dict.fromkeys(SWEEP,len(grid))}
        assert counts['gap_state'], 'no list past the end was examined'
        results[profile] = dict(counts=counts,panics=panics,sha256=digest.hexdigest(),
                                total=sum(counts.values()),mismatches=sum(mismatches.values()))
        if not mismatches:
            results[profile]['point_faults'] = check_point(ws,command,binary,points)
    assert not any(r['mismatches'] for r in results.values()), results
    return results
