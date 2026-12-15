"""Install the tag adapter and convert borrowed K literals to Rust references."""
import ast, json, re, shutil
from pathlib import Path

here = Path(__file__).resolve().parent
src = here.parent.parent

def constant(module, name):
    code=(src/(module+'.lsrk')).read_text()
    value=re.search(r'^const CL_'+name+r': [^=]+=(.+)$',code,re.M)
    return ast.literal_eval(value[1])

def string(data):
    return json.dumps(data.decode(),ensure_ascii=False)

def fixed_rows(payload):
    data=payload[5:]
    rows=[]
    for count,width,kind in [(payload[3],1,'StyleId'), (payload[4],2,'PropId')]:
        fields=[]
        for _ in range(count):
            wire=int.from_bytes(data[:width],'little')
            length=data[width]
            data=data[width+1:]
            value=f'StyleId::ALL[{wire}]' if width==1 else f'prop_literal({wire})'
            fields.append(f'({value},{string(data[:length])})')
            data=data[length:]
        rows.append('&['+','.join(fields)+']')
    assert not data
    return '('+','.join(rows)+')'

def literals():
    data=constant('tables','TAGS_DATA')
    descriptors=[]
    fixed=[]
    styles=[]
    while data:
        family,key=data[:2]
        n=int.from_bytes(data[2:4],'little')
        payload=data[4+key:4+key+n]
        data=data[4+key+n:]
        descriptors.append('&'+str(list(payload)))
        if family==0:
            fixed.append(fixed_rows(payload))
        ids=payload[1:] if family in (1,7) and payload[0]==0 else []
        styles.append('&['+','.join(f'StyleId::ALL[{i}]' for i in ids)+']')
    head=constant('tables','TAGS_HEAD_FIELDS')
    fields=[]
    while head:
        fields.append(string(head[1:1+head[0]]))
        head=head[1+head[0]:]
    return f"""
const STYLE_OFFSET: u32 = {constant('lookup','TAGS_STYLE')};
const DESCRIPTORS: &[&[u8]] = &[{','.join(descriptors)}];
const FIXED: &[(&[(StyleId, &str)], &[(PropId, &str)])] = &[{','.join(fixed)}];
const STYLE_LISTS: &[&[StyleId]] = &[{','.join(styles)}];
/// Head keys in schema order.
pub const HEAD_FIELDS: &[&str] = &[{','.join(fields)}];
"""

def install(lower):
    original=(lower/'tags.rs').read_text()
    # build.rs still needs the original match patterns as data. This file
    # is outside the module graph and is never compiled by rustc.
    (lower/'patterns.txt').write_text(original)
    build=lower.parent/'build.rs'
    build.write_text(build.read_text().replace('src/tags.rs','src/patterns.txt'))
    declarations=original[:original.index('fn p(')]
    declarations+=original[original.index('/// What a prop attribute'):original.index('/// The type a prop')]
    for name in ['attrs','validation','tree','requests']:
        contents=(here/(name+'.rs')).read_text()
        if name=='requests':
            for key in ['LINK_TEXT','LINK_INHERIT']:
                contents+=f'const {key}: &str = {string(constant("link",key))};\n'
        (lower/'tags'/(name+'.rs')).write_text(contents)
    (lower/'tags.rs').write_text(declarations+(here/'tags.rs').read_text()+literals())
    shutil.copyfile(here/'valued.rs',lower/'tags/valued.rs')
    shutil.copyfile(here/'spelling.rs',lower/'spelling.rs')
    rid=string(constant('roles','ROLES_ID'))
    (lower/'roles.rs').write_text(f'const ROLE_ID: &str = {rid};\n'+(here/'roles.rs').read_text())
