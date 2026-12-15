import re, shutil

def private_methods(work,tree,fragment):
    src=tree/'web/src'
    for f,source,start in [('key','provenance','pub(crate) fn key(file:'),
                           ('select','routes','pub(crate) fn select_template('),
                           ('escape','sanitize','pub fn escape_inline_script('),
                           ('quote','resource','pub(crate) fn quote(s:')]:
        text=(src/(source+'.rs')).read_text()
        pos=text.index(start)
        (work/(f+'.rs')).write_text(text[pos:text.index('\n}',pos)+2])
    directory=work/'fixture'
    directory.mkdir(exist_ok=True)
    for js in src.glob('drawing*.js'):
        shutil.copy(js,work)
    shutil.copy(tree/'web/tests/caltrain-home/drawing-on-page.js',directory)
    text=fragment('drawing.rs','use serde_json::Value;', '    pub(crate) fn enabled(')+'}\n'
    text+=fragment('drawing.rs','pub(crate) fn runtime(', 'const TURN_HOOKS:')
    (work/'drawing.rs').write_text(text.replace('../tests/caltrain-home/','fixture/'))
    child=fragment('drawing.rs','format!("[{{tag:', '\n}')
    (work/'children.rs').write_text(child)
