from pathlib import Path
import lzma
import os
import sys
import tempfile

def sample(folder, key):
    # Both Darwin and Linux return per-child resource usage from wait4.
    # Darwin reports bytes, Linux reports KiB.
    with tempfile.TemporaryFile(dir=folder) as target:
        pid = os.posix_spawn(str(folder/'bench'), ['bench', key], os.environ,
                             file_actions=[(os.POSIX_SPAWN_DUP2, target.fileno(), 1)])
        _, status, usage = os.wait4(pid, 0)
        if status:
            raise RuntimeError(f'{key} benchmark exited with status {status}')
        target.seek(0)
        ns = int(target.read())
        kib = usage.ru_maxrss // (1024 if sys.platform == 'darwin' else 1)
        return f'{ns},{kib}'


OP_ENTRIES=['la_lists_child_call','la_lists_children_view','la_lists_chunk']

def binding(command,folder,rust,entries=None):
    src=folder/'lists.rs'
    if entries is not None:
        # The generated public ABI is the only route from the adapter
        # to K. A selected mutation returns a normal empty answer.
        import re
        def inject(m):
            name=m[1]
            entries.append(name)
            answer={'la_lists_lane':'1','la_lists_from_vec':'true'}.get(name,'Default::default()')
            return m[0]+f"""
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(|| std::env::var("LISTS_SKIP").as_deref()==Ok("{name}")) {{
        return Ok({answer});
    }}
"""
        code=re.sub(r'pub fn (la_lists_\w+)\(.*?LaserError> \{',inject,src.read_text())
        # Several methods share an entry through an op code. LISTS_OP_SKIP
        # names one entry and op whose call returns at once without K.
        for name in OP_ENTRIES:
            head=re.search(r'pub fn '+name+r'\(.*?LaserError> \{\n',code)
            code=code[:head.end()]+f"""
    static OP_SKIP: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    let skip = OP_SKIP.get_or_init(|| std::env::var("LISTS_OP_SKIP").ok()
        .and_then(|v| v.strip_prefix("{name}:")?.parse().ok()));
    if *skip == Some(op) {{
        return Ok(Default::default());
    }}
"""+code[head.end():]
        assert entries and len(entries)==code.count('pub fn la_lists_')
        # Index shares this entry with bulk reads. Fault only the point
        # lookup, after K returns, leaving the other view operations intact.
        view=code.index('pub fn la_lists_children_view(')
        end=code.index('    Ok(out_ret)',view)
        code=code[:end]+"""
    if op == 8 {
        static FAULT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        match FAULT.get_or_init(|| std::env::var("LISTS_POINT_FAULT").unwrap_or_default()).as_str() {
            "status" => out_ret ^= 1,
            "offset" if out_ret != 0 => dst[0] ^= 1,
            _ => {}
        }
    }
"""+code[end:]
        from abi_trace import inject_rust
        code,_=inject_rust(code)
        src=folder/'instrumented.rs'
        src.write_text(code)
    lib=folder/'liblists_k.rlib'
    command('rustc','--edition=2024','--crate-type=rlib','--crate-name=lists_k','-Copt-level=3',
            src,f'-Lnative={folder}','-lstatic=lists','-o',lib,cwd=rust)
    return f'--extern=lists_k={lib}'

def bench(command,core,folder,rust):
    (folder/'cases').write_bytes(lzma.decompress(Path('oracle/vectors.xz').read_bytes()))
    command('rustc',*core.rust(),binding(command,folder,rust),Path('oracle/bench.rs').resolve(),'-o',folder/'bench',cwd=rust)
    os.chdir(folder)
    print('normalize_512_sweeps,pair,rust_ns,rust_kib,k_ns,k_kib,control_ns,control_kib')
    for i in range(7):
        order=['rust','k'] if i%2==0 else ['k','rust']
        row={key:sample(folder,key) for key in order+['control']}
        print('normalize_512_sweeps',i,row['rust'],row['k'],row['control'],sep=',')
