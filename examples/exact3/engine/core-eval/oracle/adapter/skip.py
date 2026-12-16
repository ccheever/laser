"""Make every generated K binding and every facade entry skippable at run time, in scratch only.

With CE_SKIP unset each binding calls K as before. CE_SKIP='*' makes every
binding return a successful zero without calling K; CE_SKIP=NAME does so
for that one binding; CE_SKIP=entry:ID does so for every binding called
while the facade entry ID is running. control.sh uses '*' and
oracle/adapter/each.py one binding and one entry at a time (R9 for each
adapter entry; audit round 3, R5).

An entry is a public function of the hand-written facade or a method of
a trait it implements. The 114 handler trampolines that prepare.py
generates from K's own tables share one template and form one entry,
`handlers`.
"""
from pathlib import Path
import os, re

s=Path(os.environ['S'])
root=s/'adapter/eval'
src=(root/'lib.rs').read_text()
entries=[]
def guard(text, stem):
    """Open an entry scope at the top of each public function and trait method."""
    lines=text.split('\n')
    out=[]
    scopes=[]          # (indent, kind, label): kind is 'mod', 'impl' or 'trait'
    pending=None       # entry whose body brace is still ahead
    for line in lines:
        body=line.strip()
        indent=len(line)-len(line.lstrip())
        if body and pending is None:
            while scopes and indent<=scopes[-1][0]:
                scopes.pop()
        out.append(line)
        if pending is not None:
            assert '}' not in body or body.endswith('{'), (stem, pending, line)
            if body.endswith('{'):
                out.append(' '*(indent+4)+f'let _ce_entry = crate::ce_entry("{pending}");')
                pending=None
            continue
        m=re.match(r'(?:pub )?mod (\w+) \{$',body)
        if m:
            scopes.append((indent,'mod',m[1])); continue
        m=re.match(r'impl(?:<[^>]*>)?\s+(?:([\w:]+)(?:<[^>]*>)?\s+for\s+)?(\w+)(?:<[^>]*>)?\s*\{$',body)
        if m:
            scopes.append((indent,'trait' if m[1] else 'impl',m[2])); continue
        m=re.match(r'(pub )?fn (\w+)\b',body)
        if not m:
            continue
        inside=[x for x in scopes if x[0]<indent]
        trait=bool(inside) and inside[-1][1]=='trait'
        if not (m[1] or trait):
            continue
        if any(k=='fn' for _,k,_ in inside):
            continue
        label='::'.join([stem]+[x[2] for x in inside]+[m[2]])
        entries.append(label)
        if body.endswith('{'):
            out.append(' '*(indent+4)+f'let _ce_entry = crate::ce_entry("{label}");')
        else:
            pending=label
    assert pending is None, (stem, pending)
    return '\n'.join(out)

home=Path(__file__).parent
for stem in ('bridge','handles','redirect','strings','lists','expressions'):
    text=(home/f'{stem}.rs').read_text()
    assert src.count(text)==1, stem
    src=src.replace(text,guard(text,stem))
# The generated modules: two calls entries and the uniform trampolines.
generated=src.index('pub mod op {use super::*;')
head,tail=src[:generated],src[generated:]
tramp=re.compile(r"(#\[inline\(never\)\] pub fn \w+\(f:&mut Frame<'_>,s:&Step\)->Result<\(\),Trap>\{)(\(f\.dispatch\)\(f\.scope,\d+,s\)\})")
count=len(tramp.findall(tail))
assert count>=100, count
tail=tramp.sub(lambda m: m[1]+'let _ce_entry=crate::ce_entry("handlers");'+m[2],tail)
for fn in ('supports','handler'):
    pattern=re.compile(r'(pub fn '+fn+r'\(id:exact_plan::Stdlib\)->[^{]+\{)')
    assert len(pattern.findall(tail))==1, fn
    tail=pattern.sub(lambda m: m[1]+f'let _ce_entry=crate::ce_entry("calls::{fn}");',tail)
    entries.append(f'calls::{fn}')
src=head+tail
# bridge.rs's `projected` is the trampoline for handler token 62.
marker='    (f.dispatch)(f.scope, 62, s)\n'
assert src.count(marker)==1
src=src.replace(marker,'    let _ce_entry = crate::ce_entry("handlers");\n'+marker)
entries.append('handlers')
assert len(entries)==len(set(entries)), sorted(e for e in entries if entries.count(e)>1)

n=0
names=[]
for name in ('ce','redirect'):
    code=(s/'out'/f'{name}.rs').read_text()
    header=re.compile(r'(?m)^(pub fn (\w+)\([^\n]* -> Result<\w+, LaserError> \{)\n')
    found=header.findall(code)
    assert found and len(found)==len(re.findall(r'^pub fn .*LaserError>',code,re.M))
    code=header.sub(lambda m: f'{m[1]}\n    if crate::ce_skip("{m[2]}") {{ return Ok(Default::default()); }}\n',code)
    n+=len(found)
    names.extend(f[1] for f in found)
    (root/f'zero_{name}.rs').write_text(code)
    include=f'include!(concat!(env!("S"), "/out/{name}.rs"));'
    assert src.count(include)==1
    src=src.replace(include,f'include!("zero_{name}.rs");')

helper='''
fn ce_skip_value() -> &'static str {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SKIP.get_or_init(|| std::env::var("CE_SKIP").unwrap_or_default())
}
thread_local! {
    static CE_INSIDE: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}
#[doc(hidden)]
pub struct CeEntry(bool);
#[doc(hidden)]
pub fn ce_entry(id: &str) -> CeEntry {
    let on = ce_skip_value().strip_prefix("entry:") == Some(id);
    if on {
        CE_INSIDE.with(|c| c.set(c.get() + 1));
    }
    CeEntry(on)
}
impl Drop for CeEntry {
    fn drop(&mut self) {
        if self.0 {
            CE_INSIDE.with(|c| c.set(c.get() - 1));
        }
    }
}
#[doc(hidden)]
pub fn ce_skip(name: &str) -> bool {
    let skip = ce_skip_value();
    skip == "*" || skip == name || CE_INSIDE.with(|c| c.get() > 0)
}
'''
(root/'lib.rs').write_text('#![allow(unused_variables,dead_code)]\n'+src+helper)
(s/'bindings.txt').write_text('\n'.join(names)+'\n')
(s/'entries.txt').write_text('\n'.join(entries)+'\n')
print(n,'skippable K bindings,',len(entries),'facade entries,',count+1,'trampolines in one entry')
