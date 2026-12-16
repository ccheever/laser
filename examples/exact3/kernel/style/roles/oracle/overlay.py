from pathlib import Path
here=Path(__file__).parent

def remove(text,start,end):
    i=text.index(start)
    return text[:i]+text[text.index(end,i):]

def apply(dest):
    root=dest/'kernel/style/src/style'
    p=root/'roles.rs'
    code=p.read_text()
    code=remove(code,'fn strip_prefix_ascii_ci','pub fn role_of')
    for name in 'is_css_system role_pair follows_accent web_accent is_tint_role set_reported theme_property overridden native_name_ok intern_literals parse_platform'.split():
        start='pub fn '+name+'('
        if name=='overridden': start='#[track_caller]\n'+start
        i=code.index(start)
        # Remove docs with the replaced function.
        i=code.rfind('\n\n',0,i)+2
        code=code[:i]+code[code.index('\n}',i)+2:]
    code=code.replace('const PLATFORM_CAP: usize = 1024;','')
    p.write_text(code+'\n'+(here/'role.rs').read_text()+(here/'report.rs').read_text()+(here/'adapter/output.rs').read_text())
    p=root/'roles/session.rs'
    code=p.read_text().replace('use super::{reported_generation, role_of};','use super::reported_generation;')
    code=remove(code,'fn table(next:', '    let kept =').replace('    let kept =','''fn table(next: Vec<(u8, ColorValue)>,initial:usize) -> (Vec<(u8, ColorValue)>, crate::style::wide::Keep) {
    let table=selected(&next,initial);
    let kept =''')
    code=code.replace('let (table, kept) = table(next);','let initial=next.len();\n        let (table, kept) = table(next,initial);',1)
    code=remove(code,'        for &(id, c) in changes {','        *self.table.borrow_mut()').replace('        *self.table.borrow_mut()', '''        let initial=next.len();
        next.extend_from_slice(changes);
        let (table,kept)=table(next,initial);
        *self.table.borrow_mut()''')
    code=remove(code,'    /// The overridden role `id`','    /// Whether it overrides')
    code=remove(code,'#[track_caller]\npub fn generation()', 'pub fn set_overrides(')
    p.write_text(code+'\n'+(here/'session.rs').read_text())
