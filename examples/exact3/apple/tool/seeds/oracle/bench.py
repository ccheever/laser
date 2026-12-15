import json, os, random, re, shutil, statistics, subprocess
from bootstrap import w
from pathlib import Path

def prepare_benchmark(rust):
    project=w/'bench'
    shutil.copytree('oracle/bench',project,dirs_exist_ok=True)
    src=project/'src'
    src.mkdir(exist_ok=True)
    # Standalone build of the unchanged module with its pinned serde versions.
    # All measured operations succeed, so the error carrier is never constructed.
    (src/'lib.rs').write_text('pub type Result<T>=std::result::Result<T,String>;\n'
        'pub fn root()->std::path::PathBuf { std::path::PathBuf::from(env!("RUST_TREE")) }\n'
        f'pub mod build {{ #[path={json.dumps(str(rust/"apple/tool/src/build/seed_patches.rs"))}] pub mod seed_patches; }}\n')
    shutil.copyfile('oracle/bench.rs',src/'main.rs')
    (src/'seed_patches.rs').write_text(Path('oracle/adapter/seed_patches.rs').read_text().replace('mod native {','pub(crate) mod native {'))
    shutil.copyfile('oracle/adapter/wire.rs',src/'wire.rs')
    return project

def benchmark(rust):
    prepare_benchmark(rust)
    env=dict(os.environ,SEEDS_WORK=str(w),CARGO_TARGET_DIR=str(w/'quick'))
    subprocess.run(['cargo','rustc','--locked','--offline','--release','--manifest-path','bench/Cargo.toml',
                    '--bin','exact-apple-tool','--','-L',f'native={w}','-l','static=seeds'],cwd=w,env=env,check=True)
    mac=os.uname().sysname=='Darwin'
    p=subprocess.run(['/usr/bin/time','-l' if mac else '-v','quick/release/exact-apple-tool'],
                     cwd=w,capture_output=True,text=True,check=True)
    print(p.stdout)
    rss=re.search(r'(\d+)\s+maximum resident set size' if mac else r'Maximum resident set size .*?:\s*(\d+)',p.stderr)
    dims,*pairs=[list(map(int,row.split())) for row in p.stdout.splitlines()]
    pairs,staging=pairs[:11],pairs[11:]
    assert len(pairs)==len(staging)==11
    rng=random.Random(42)
    def stats(i,j,samples=pairs):
        ratios=[p[i]/p[j] for p in samples]
        boot=sorted(statistics.median(rng.choices(ratios,k=len(pairs))) for _ in range(4000))
        return [statistics.median(ratios),boot[100],boot[-101]]
    data=dict(workload='Head.swift All x40',source_output_capacity=dims,peak_process_bytes=int(rss[1])*(1 if mac else 1024),
              paired_ns_K_reused_control_free=pairs,k_over_reused=stats(0,1),k_over_free=stats(0,3),
              rust_control=stats(2,1),compiler=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'])
    data['stage']=dict(workload="stage_development_sources Head.swift x10",paired_ns_K_Rust_control=staging,
                       k_over_rust=stats(0,1,staging),rust_control=stats(2,1,staging))
    print(data)
    return data
