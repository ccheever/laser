"""Compile verbatim control methods against generated sibling facts and the real plan decoder."""
import json, re
from pathlib import Path

def compare(work,src,run):
    control=(src/'control.rs').read_text()
    def section(s,a,b):
        i=s.index(a)
        return s[i:s.index(b,i)]
    def method(a,b):
        return section(control,a,b)
    raw=(work/'control.rs').read_text()
    raw=raw.replace('pub(crate) struct Hooks {','#[derive(Default)] pub(crate) struct Hooks {')
    raw=raw.replace('mod facts {','mod facts {pub use super::providers::{unconditional,listened};')
    regions=(src/'regions.rs').read_text()
    projection=(src/'projection.rs').read_text()
    raw=raw.replace('mod projection {','mod projection {pub use super::providers::{Page,nodes};')
    raw+='\nimpl providers::Page {\n'+section(projection,'    pub(crate) fn shift_activation_view(', '\n}')+'\n}\n'
    raw+='mod regions {pub use super::providers::included;\n'+section(regions,'pub(crate) struct Edit {','\n#[derive(Default)]')
    raw+='pub fn bounds(edit:&Edit)->(&str,Option<&str>,usize,usize){(&edit.source,edit.body.as_deref(),edit.range.start,edit.range.end)}}\n'
    raw+=method('pub(crate) fn activate(', 'impl Hooks {')
    raw+='impl Hooks {\n'+method('    pub(crate) fn for_plan(', '    pub(crate) fn boot_turn(')+'}\n'
    raw+='impl ColdControls {\n'+method('    pub fn bind_action(', '    pub fn activation(self)')+'}\n'
    raw+=method('pub(crate) fn row_kind(', '#[derive(Clone, Default)]')
    raw+=method('pub(crate) fn retain_focus(', '/// What a document')
    names=method('pub(crate) struct Hooks {','\n}')
    flags=re.findall(r'\b(\w+): bool',names)
    raw+='impl Hooks {fn bits(&self)->u64{['+','.join('self.'+k for k in flags)+'].iter().rev().fold(0,|a,b|a<<1|u64::from(*b))}}\n'
    (work/'owner_reference.rs').write_text(raw)
    exe=work/'owner_driver'
    run('rustc','--edition=2024','-O','oracle/owner.rs',*dependencies(work,src,run),'-o',exe)
    return run(exe).splitlines()

def dependencies(work,src,run):
    root=work/'tree' if (work/'tree/.hooks-pin').is_file() else src.parents[1]
    data=run('env','CARGO_PROFILE_DEV_DEBUG=0','cargo','build','--manifest-path',root/'Cargo.toml',
             '--offline','--locked','-p','exact-plan','--lib','--message-format=json')
    paths={Path(f).parent for line in data.splitlines() for f in json.loads(line).get("filenames",[]) if f.endswith((".rlib",".rmeta"))}
    lib=next(Path(f) for line in data.splitlines() for f in json.loads(line).get('filenames',[])
             if re.fullmatch(r'libexact_plan(-[0-9a-f]+)?[.]rlib',Path(f).name))
    return ['--extern','plan_oracle='+str(lib),
        *['-Ldependency='+str(p) for p in sorted(paths)],'-L',work,'-lstatic=hooks']
