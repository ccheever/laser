import collections, hashlib, itertools, json, os, signal, subprocess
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
                hold_foreign_push publish_reader publish publish_foreign source_after_edits own_write
                drain""".split())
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

# Every op the adapter sends through a shared entry. Skipping any one of
# them without calling K must change the matrix or stop the program.
# with_hint (call 1) records only a capacity hint Rust never exposes;
# single_slice (view 3) is a fast path whose one caller, receipt.rs, reads
# the same children through chunk_slice when it answers None; and
# the owner release runs as chunk 4 in a debug build and chunk 1 otherwise. The
# crate-internal views (chunk_slice and chunks) serve other
# modules of the crate, so the crate's own suite must fail without them.
# The owner retain (chunk 3) serves FragmentArena::own, which nothing in
# the adapted crate calls; the check confirms that from its source.
OPS={'la_lists_child_call':range(1,18),'la_lists_children_view':range(0,12),
     'la_lists_chunk':range(0,5)}
UNOBSERVABLE={('la_lists_child_call',1),('la_lists_children_view',3)}
DEBUG_ONLY={('la_lists_chunk',4)}
RELEASE_ONLY={('la_lists_chunk',1)}
CRATE_ONLY={('la_lists_children_view',o) for o in (4,5,10)}
UNREACHABLE={('la_lists_chunk',3)}

def crate_skips(work,env):
    import re
    src=work/'layout/api/src'
    callers=[f.name for f in src.rglob('*.rs') if f.name!='child_list.rs'
             and re.search(r'\.own\(',f.read_text())]
    assert callers==[], ('FragmentArena::own has callers', callers)
    results={}
    for f,o in sorted(CRATE_ONLY):
        # A skipped view can make a crate loop forever; a suite that does not
        # finish within the limit has refused the skip as surely as a failure.
        p=subprocess.Popen(['cargo','test','--offline','--locked','--release','-p','exact-layout',
                            '--','--include-ignored'],cwd=work,stdout=subprocess.PIPE,
                           stderr=subprocess.STDOUT,text=True,start_new_session=True,
                           env=dict(env,LISTS_OP_SKIP=f'{f}:{o}'))
        try:
            text,_=p.communicate(timeout=900)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,signal.SIGKILL)
            p.communicate()
            results[f'{f}:{o}']='timeout'
            continue
        failed=sum(int(x) for x in re.findall(r'test result: FAILED\. \d+ passed; (\d+) failed',text))
        assert p.returncode and failed, ('crate suite survived skipping K', f, o)
        results[f'{f}:{o}']=failed
    print('Crate suite failed without each internal view',results)
    return results

def skip_ops(binary,reference,profile):
    import concurrent.futures
    jobs=[(f,o) for f,ops in OPS.items() for o in ops
          if (f,o) not in UNOBSERVABLE|CRATE_ONLY|UNREACHABLE
          and (f,o) not in (RELEASE_ONLY if profile=='debug' else DEBUG_ONLY)]
    def one(job):
        env=dict(os.environ,LISTS_OP_SKIP=f'{job[0]}:{job[1]}')
        try:
            p=subprocess.run([binary],env=env,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=300)
        except subprocess.TimeoutExpired:
            return job,'timeout'
        if p.returncode:
            return job,f'exit {p.returncode}'
        out=p.stdout.splitlines(keepends=True)
        for k,(x,y) in enumerate(itertools.zip_longest(reference,out)):
            if x!=y:
                return job,f'line {k+1}'
        return job,None
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        results=dict(pool.map(one,jobs))
    survived=[job for job,why in results.items() if why is None]
    assert not survived, ('skipping K survived', survived)
    print(profile,'op skips refused',len(results))
    return {f'{f}:{o}':why for (f,o),why in results.items()}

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
            reference = paths[0].read_bytes().splitlines(keepends=True)
            results[profile]['op_skips'] = skip_ops(binary,reference,profile)
    assert not any(r['mismatches'] for r in results.values()), results
    results['crate_skips'] = crate_skips(work,adapted_env)
    return results
