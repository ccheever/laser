# Every K call site in the installed adapter must be load-bearing.
#
# oracle/sites.tsv lists each site as file, entry point, occurrence, poison
# variant and runner. The adapter must contain exactly those sites: a site
# rewritten as Rust disappears from the list and fails the check. For each
# row, one occurrence is routed through a wrapper that still calls K and then
# corrupts either its return value (`ret`, one bit) or every slice it may
# write (`out`, every bit), and the runner must then fail a running test. An adapter that
# ignored K's answer at that site would pass, and the check stops.
#
# Runner column: optional NAME=value environment words, then `@` and a hook
# name with its arguments. A hook returns the names of what failed and an
# empty list when the poisoned program passed. `@suite` runs the crate's
# tests with its dependent's; oracle/hooks.py may add hooks or extend it.
import csv as _csv

def _try(*args):
    # Run cargo test and return failing test names. A build failure or a
    # crash outside a test is an error of the driver, not a detection.
    args=['cargo','test','--offline','--locked','-p',package,*args]
    print(' '.join(args),flush=True)
    proc=subprocess.run(args,cwd=game,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    s=proc.stdout+'\n'+proc.stderr
    failed=re.findall(r'^test (.+?) \.\.\. FAILED$',s,re.M)
    if proc.returncode and not failed:
        raise RuntimeError('poisoned adapter did not run its tests\n'+s[-3000:])
    if not proc.returncode and failed:
        raise RuntimeError('cargo passed with failing tests\n'+s[-3000:])
    return failed

def suite_extra():
    return []

def hook_suite():
    dep=(oracle/'dependent').read_text().strip()
    return _try(*(['-p',dep] if dep else []))+suite_extra()

def _signatures():
    text=(work/'native'/'port.rs').read_text()
    sigs={}
    for name,params,ret in re.findall(r'^pub fn (\w+)\(([^)]*)\) -> Result<(.+?), LaserError> \{',text,re.M):
        args=[]
        for p in filter(None,(x.strip() for x in params.split(','))):
            n,_,t=p.partition(':')
            args.append((n.strip(),t.strip()))
        sigs[name]=(args,ret.strip())
    assert sigs,'no K wrappers in native/port.rs'
    return sigs

def _installed(rel):
    rel=Path(rel)
    if rel.parts[0]=='examples':
        return crate/rel
    return crate/'src'/rel

def _adapter_files():
    adapter=oracle/'adapter'
    return sorted(str(p.relative_to(adapter)) for p in adapter.rglob('*.rs'))

def _occurrences(text,name):
    # A call path ending in k:: or a bare imported name; never a definition.
    out=[]
    for m in re.finditer(r'(?<![\w$:])((?:[\w$]+::)*)'+re.escape(name)+r'\s*\(',text):
        prefix=m.group(1)
        if prefix and not prefix.endswith('k::'): continue
        if re.search(r'\bfn\s+$',text[:m.start()]): continue
        out.append(m)
    return out

def _root(rel,prefix):
    if prefix.startswith('$crate'): return '$crate'
    if rel.startswith('examples/') or rel=='main.rs': return package.replace('-','_')
    return 'crate'

def _poison_module(sigs,used):
    lines=['','#[doc(hidden)] #[allow(dead_code, unused_imports, unused_mut)] pub mod k_poison {',
           # A returned value moves by one bit, so a count stays a small count.
           # Written storage is inverted word by word, which no use survives.
           '    pub trait Poison: Copy { fn poison(self) -> Self; fn flip(self) -> Self; }',
           '    macro_rules! ints { ($($t:ty),*) => { $(impl Poison for $t { fn poison(self) -> Self { self ^ 1 } fn flip(self) -> Self { !self } })* } }',
           '    ints!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);',
           '    impl Poison for bool { fn poison(self) -> Self { !self } fn flip(self) -> Self { !self } }',
           '    impl Poison for f32 { fn poison(self) -> Self { if self == 0.0 { 1.0 } else { f32::from_bits(self.to_bits() ^ 0x0080_0000) } } fn flip(self) -> Self { f32::from_bits(!self.to_bits()) } }',
           '    impl Poison for f64 { fn poison(self) -> Self { if self == 0.0 { 1.0 } else { f64::from_bits(self.to_bits() ^ 0x0010_0000_0000_0000) } } fn flip(self) -> Self { f64::from_bits(!self.to_bits()) } }',
           '    impl Poison for () { fn poison(self) -> Self {} fn flip(self) -> Self {} }',
           '    pub fn slice<T: Poison>(s: &mut [T]) { for x in s.iter_mut() { *x = x.flip(); } }']
    for variant in ('ret','out'):
        lines.append(f'    pub mod {variant} {{')
        lines.append('        pub use crate::k::*;')
        lines.append('        use super::{Poison, slice};')
        for name,(args,ret) in sorted(sigs.items()):
            if name not in used: continue
            params=', '.join(f'{n}: {t}' for n,t in args)
            call=', '.join(f'&mut *{n}' if t.startswith('&mut') else n for n,t in args)
            body=[f'let r = crate::k::{name}({call});']
            if variant=='out':
                body+= [f'slice({n});' for n,t in args if t.startswith('&mut')]
                body.append('r')
            else:
                body.append('r.map(Poison::poison)')
            lines.append(f'        pub fn {name}({params}) -> Result<{ret}, crate::k::LaserError> {{ {" ".join(body)} }}')
        lines.append('    }')
    lines.append('}')
    return '\n'.join(lines)+'\n'

def sites():
    sigs=_signatures()
    found=set()
    texts={}
    for rel in _adapter_files():
        text=_installed(rel).read_text()
        texts[rel]=text
        for name in sigs:
            for i,_ in enumerate(_occurrences(text,name)):
                found.add((rel,name,i))
    with (oracle/'sites.tsv').open() as f:
        rows=[r for r in _csv.DictReader(f,delimiter='\t')]
    listed={(r['file'],r['entry'],int(r['occurrence'])) for r in rows}
    if found!=listed:
        raise RuntimeError(f'K call sites changed. Adapter only: {sorted(found-listed)}. Listed only: {sorted(listed-found)}')
    for rel,name,i in sorted(found):
        args,ret=sigs[name]
        need={'ret'} if ret!='()' else set()
        if any(t.startswith('&mut') for _,t in args): need.add('out')
        have={r['variant'] for r in rows if (r['file'],r['entry'],int(r['occurrence']))==(rel,name,i)}
        if have!=need:
            raise RuntimeError(f'{rel} {name}#{i}: variants {sorted(have)} listed, {sorted(need)} required')
    lib=crate/'src'/'lib.rs'
    original_lib=lib.read_text()
    results=[]
    accepted=[]
    try:
        lib.write_text(original_lib+_poison_module(sigs,{n for _,n,_ in found}))
        for r in rows:
            rel,name,i,variant=r['file'],r['entry'],int(r['occurrence']),r['variant']
            path=_installed(rel)
            text=texts[rel] if rel!='lib.rs' else lib.read_text()
            m=_occurrences(text,name)[i]
            root=_root(rel,m.group(1))
            path.write_text(text[:m.start()]+f'{root}::k_poison::{variant}::{name}('+text[m.end():])
            words=r['runner'].split()
            saved={}
            while words and re.fullmatch(r'[A-Z_]+=\S*',words[0]):
                k,_,v=words.pop(0).partition('=')
                saved[k]=env.get(k); env[k]=v
            try:
                assert words and words[0].startswith('@'),r['runner']
                failed=globals()['hook_'+words[0][1:]](*words[1:])
                if failed: print('refused:',rel,name,i,variant,failed[:3],flush=True)
                else:
                    accepted.append(f'{variant} at {rel} {name}#{i} by {r["runner"]}')
                    print('ACCEPTED:',accepted[-1],flush=True)
            finally:
                for k,v in saved.items():
                    if v is None: env.pop(k,None)
                    else: env[k]=v
                path.write_text(text)
            results.append(dict(file=rel,entry=name,occurrence=i,variant=variant,runner=r['runner'],failed=failed))
    finally:
        lib.write_text(original_lib)
    if accepted:
        raise RuntimeError('poisoned K results were accepted:\n'+'\n'.join(accepted))
    evidence['k_sites']=dict(sites=len(found),poisoned=len(results),results=results)

if (oracle/'hooks.py').exists(): exec((oracle/'hooks.py').read_text(),globals())
sites()
