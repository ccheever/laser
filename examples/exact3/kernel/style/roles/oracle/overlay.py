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
    with p.open("a") as stream:
        stream.write((here/'adapter/color.rs').read_text())
    p=root/'roles/session.rs'
    original=p.read_text()
    start=original.index("fn unbound(")
    p.write_text((here/"session.rs").read_text()+original[start:original.index("\n}",start)+2]+"\n")
