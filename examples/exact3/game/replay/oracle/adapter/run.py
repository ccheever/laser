from pathlib import Path
import os, shutil, subprocess, re
def integrate(s,r,run,evidence,deps):
    from codec_probe import limits
    limits(s, run, r)
    evidence['codec_limits'] = ['at_limit', 'over_limit', 'one_row',
                                'before_magic', 'past_end', 'zero_rows', 'short_table']
    dest=s/'overlay'
    game=dest/'game'
    game.mkdir(parents=True)
    for base,into,skip in [(r.parents[1],dest,'game'),(r.parent,game,'replay')]:
        for path in base.iterdir():
            if path.name!=skip:
                (into/path.name).symlink_to(path)
    replay=game/'replay'
    shutil.copytree(r,replay)
    src=replay/'src'
    shutil.copy('oracle/adapter/keeper.rs',src)
    def replace(name,old,new):
        f=src/(name+'.rs')
        data=f.read_text()
        assert data.count(old)==1,old
        f.write_text(data.replace(old,new))
    replace('history','self.keeper.list.truncate(1);','self.keeper.release();')
    replace('capsule','let mut h = Hasher::new();\n    h.bytes(bytes);\n    h.finish()','grbindings::ffi::gr_digest(bytes).unwrap()')
    from adapter.replace import apply
    apply(src)
    from adapter.callers import verify
    verify(src, evidence)
    inputs=[f for f in (r/'tests').rglob('*') if f.is_file()]
    assert all(f.read_bytes()==(replay/f.relative_to(r)).read_bytes() for f in inputs)
    shutil.copy('oracle/adapter/bindings.rs',s)
    bindings=s/'abi/gr.rs'
    os.environ.pop('GR_SKIP_ENTRY',None)
    os.environ.pop('GR_FORCE_EQUAL',None)
    os.environ.pop('GR_FORCE_TEXT',None)
    def observe(m):
        skip='if super::skip_entry("'+m[1]+'") { return Err(LaserError::Fail(731921)); }\n    '
        count = {'gr_escape':'super::text_call(0);','gr_unescape':'super::text_call(1);'}.get(m[1],'')
        if m[1] in ('gr_text_update','gr_finish_line','gr_scalar_write'):
            alter={'gr_text_update':'out_ret.active=0;', 'gr_finish_line':'out_ret-=1;',
                   'gr_scalar_write':'dst[0]^=1;'}[m[1]]
            count += """
    if super::force_text("ENTRY") {
        ALTER
        eprintln!("forced ENTRY");
    }""".replace("ENTRY",m[1]).replace("ALTER",alter)
        if m[1] == 'gr_frames_equal':
            count += """
    if let Some(forced) = std::env::var_os("GR_FORCE_EQUAL") {
        out_ret = forced == "true";
        eprintln!("forced gr_frames_equal={out_ret}");
    }"""
        return skip+m[0]+count+"""
    std::thread_local! { static OBSERVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if !OBSERVED.with(|v| v.replace(true)) { super::record_entry("ENTRY"); }""".replace("ENTRY",m[1])
    code,n=re.subn(r'let st = unsafe \{ laser_(gr_\w+)\([^\n]+\n    LaserError::from_status\(st\)\?;',observe,bindings.read_text())
    assert n>100,n
    bindings.write_text(code)
    run('rustc','--edition=2021','-O','--crate-name','grbindings','--crate-type=rlib',s/'bindings.rs','-L',s,'-lstatic=gr','--out-dir',s,cwd=r)
    os.environ['RUSTFLAGS']=f'--extern grbindings={s}/libgrbindings.rlib -Ldependency={s}'
    os.environ["RUSTDOCFLAGS"]=os.environ["RUSTFLAGS"]
    os.environ['GR_REPLAY_TRACE']=str(s/'example.tsv')
    evidence["example"]=example(s,r,run,deps)
    entries={line.split('\t')[1] for line in (s/'example.tsv').read_text().splitlines()}
    assert entries=={'gr_example','gr_example_field','gr_example_reply'},entries
    evidence['example_exports']=sorted(entries)
    print(evidence["example"],flush=True)
    from adapter.controls import generated, skipped
    generated(s,r,src,run,deps,evidence)
    counts={}
    for profile,args in [('release',['--release']),('debug',[])]:
        trace=s/(profile+'.tsv')
        os.environ['GR_REPLAY_TRACE']=str(trace)
        log=run('cargo','test','--offline','--locked',*args,'-p','exact-game-replay','-p','exact-game-scenario',cwd=game)
        (s/(profile+'.txt')).write_text(log)
        results=[int(n) for n in re.findall(r'test result: ok. (\d+) passed',log)]
        assert len(results)>=4 and min(results[:2])>0 and sum(results[2:])>0
        counts[profile]={'replay':sum(results[:2]),'scenario':sum(results[2:])}
        print(profile,counts[profile],flush=True)
    skipped(s,replay,evidence)
    evidence['integrated']=dict(profiles=counts, unchanged_inputs=len(inputs),
        scope='Selective Rust body replacement only. Remaining Rust owners prevent a crate rung 3 claim.')

def example(s,r,run,deps):
    os.environ["CARGO_PKG_NAME"]="exact-game-replay"
    shutil.copy('oracle/adapter/example.rs',s/'example_driver.rs')
    args=['rustc','--edition=2021','-O','-Coverflow-checks=yes','-L',s,*deps]
    args+=['--extern',f'grbindings={s}/libgrbindings.rlib']
    run(*args,s/'example_driver.rs','-o',s/'example_driver',cwd=r)
    return run(s/'example_driver').strip()
