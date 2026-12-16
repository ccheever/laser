"""One independently selectable original-body mutant per Rust entry.

Only the disposable control build contains original bodies. Compile the
switches together, then select one entry per process. A change to another
entry that happens to call the same binding cannot satisfy the control.
"""
import os
import re
import shutil
import subprocess


def functions(module,source):
    pattern=r'(?m)^(    |)(pub(?:\(\w+\))? )?(?:const )?fn (\w+)\([^\n]*?\)[^\n{]*\{'
    for m in re.finditer(pattern,source):
        if not m[2] and m[3] not in ('default','clone'): continue
        if m[3] in ('snapshot','projection','cell_tree'): continue  # ABI helpers
        name=module+'::'
        if m[1]:
            name+=re.findall(r'(?m)^impl (?:\w+ for )?(\w+) \{',source[:m.start()])[-1]+'::'
        start=m.end()
        end=source.index('\n'+m[1]+'}',start)
        yield name+m[3],start,end,source[start:end]


def primary(key,adapter):
    method=key.split('::')[-1]
    if method in ('name','prefix','reason'): return 'ks_env_label'
    if method=='link': return 'ks_env_install'
    if method in ('linked','enable_strict_local_insets'): return 'ks_env_session'
    if method=='resolve_inset': return 'ks_env_substitute'
    if method in ('resolve','resolve_wide'): return 'ks_env_sample'
    if method in ('uses_env','root_font_readers'): return 'ks_env_properties'
    if method in ('inset','root_inset','local_inset','region_inset'): return 'ks_env_read'
    if method.startswith('with_') or method=='clone': return 'ks_env_project'
    if key=='env::Env::is_finite': return 'ks_env_finite_rows'
    if method=='spaced': return 'ks_cells_basis'
    calls=re.findall(r'k::(ks_\w+)\(',adapter)
    assert calls,key
    return calls[0]


def generate(module,original,adapter):
    if module=='cells':
        original=original.split('#[cfg(test)]')[0]
        adapter,tests=adapter.split('#[cfg(test)]',1)
        tests='#[cfg(test)]'+tests
    else:
        tests=''
    stock={key:body for key,_,_,body in functions(module,original)}
    if module=='env':
        # The pinned struct derives Clone. Expand the ordinary field
        # copies for the single test build where Env has a manual impl.
        fields=original.split('pub struct Env {')[1].split('\n}')[0]
        stock['env::Env::clone']='Self{'+''.join(
            f'{field}:self.{field}.clone(),' for field in re.findall(r'(?m)^    pub (\w+):',fields))+'}'
        stock['env::term']='let inner=text;'+stock['env::term']
        for name in ('env::uses_env','env::root_font_readers'):
            stock[name]='let style=s;'+stock[name]
        # Mirror Rust's setters into the test session for the subsequent
        # K-backed readers. The original constructor and OnceLocks come
        # straight from the stock file. No setter binding is called.
        stock['env::link']+='\n*SESSION.lock().unwrap() |= u32::from(LINKED.get().is_some());'
        stock['env::enable_strict_local_insets']+='\nif STRICT.get()==Some(&true){*SESSION.lock().unwrap() |= 6;}'
        tests+=original[original.index('struct Hooks'):original.index('pub fn link()')]
        tests+=original[original.index('fn resolve_segment('):original.index('/// The `env()` variable families')]
        tests+=original[original.index('fn rename_regions('):original.index('pub fn uses_env(')]
        tests+='\nstatic STRICT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();\n'
    entries={}
    for key,start,end,body in reversed(list(functions(module,adapter))):
        fn=entries[key]=primary(key,body)
        stock_body=stock.pop(key)
        # Keep the original callback table live for decode, CSS, named
        # and wide resolution when link itself is using the K adapter.
        if key=='env::link':
            body=stock_body.split('*SESSION.lock()')[0]+body
        adapter=adapter[:start]+f'''
        let scope=k::entry("{key}","{fn}");
        if scope.1 {{ {stock_body}
        }} else {{ {body}
        }}'''+adapter[end:]
    assert not stock,stock.keys()
    return adapter+'\n'+tests,entries


def check(c,here,abi):
    root=c.work/'entry-controls'
    if root.exists(): shutil.rmtree(root)
    shutil.copytree(c.work/'integrated',root)
    src=root/'kernel/style/src/style'
    entries={}
    for module in ('env','cells'):
        path=src/(module+'.rs')
        updated,keys=generate(module,(c.rust/'kernel/style/src/style'/path.name).read_text(),path.read_text())
        entries.update(keys)
        path.write_text(updated)
    # This binding library is never used in a suite or a benchmark.
    lib=root/'binding'
    lib.mkdir()
    def inject(m):
        replacement='true' if m[1]=='ks_env_project' else 'Default::default()'
        return m[0]+f'\n    if crate::refuse_call("{m[1]}") {{ return Ok({replacement}); }}\n'
    binding=re.sub(r'(?m)^pub fn (ks_\w+)\(.*?\) -> Result<.*?, LaserError> \{',
                   inject,(abi/'style.rs').read_text())
    (lib/'style.rs').write_text(binding+'\n'+(here/'entry.rs').read_text())
    c.run('rustc','-O','--edition=2021','--crate-name','laser_style','--crate-type','rlib',
          lib/'style.rs','-Lnative='+str(abi),'-lstatic=style','--out-dir',lib)
    flags=f"-Ldependency={lib} --extern=laser_style={lib}/liblaser_style.rlib"
    c.cargo('entry-controls','build','--example','environment','-p','exact-kernel-style',
            env=dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags))
    exe=c.target/'entry-controls/release/examples/environment'
    log=root/'r9.log'
    def invoke(key,stock):
        log.write_text('')
        opts=dict(os.environ,KS_ENTRY_LOG=str(log),KS_ENTRY=key)
        if stock: opts['KS_ORIGINAL']='1'
        r=subprocess.run([exe],cwd=root,env=opts,capture_output=True,timeout=90)
        return r,set(log.read_text().splitlines())
    expected=(here/'vectors.txt').read_bytes()
    base,_=invoke('',False)
    assert base.returncode==0 and base.stdout==expected,base.stderr[-500:]
    refused={}
    for key,fn in sorted(entries.items()):
        changed,seen=invoke(key,False)
        assert {'adapter',fn}<=seen,(key,fn,seen)
        assert changed.returncode or changed.stdout!=expected,('ignored K answer',key,fn)
        original,seen=invoke(key,True)
        assert 'original' in seen,(key,seen)
        # The same dependence check must now reject the switch back to
        # stock. Its result stays equal to Rust despite the poisoned K.
        assert original.returncode==0 and original.stdout==expected,(key,original.stderr[-500:])
        refused[key]=fn
    print(len(refused),'of',len(entries),'Rust body substitutions detected',flush=True)
    return dict(entries=len(entries),refused=refused)
