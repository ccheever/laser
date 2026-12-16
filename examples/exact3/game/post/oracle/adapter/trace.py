"""Observe successful K calls in the generated bindings on the extra test run."""
import os,re
from pathlib import Path
work=Path(os.environ['W'])
post=work/'tree/game/post'
ref=Path(os.environ['RUST_TREE'])/'game/post'
for path in list((ref/'tests').rglob('*'))+list((ref/'src').rglob('tests.rs')):
    if path.is_file():
        assert (post/path.relative_to(ref)).read_bytes()==path.read_bytes(),path
for dest,origin in [('bindings','abi/post'),('stage','stage/stage'),('store','store/store')]:
    path=post/'src'/(dest+'.rs')
    s=(work/(origin+'.rs')).read_text()
    out=[]
    tag=None
    for line in s.splitlines(keepends=True):
        m=re.match(r'\s*pub fn (?:r#)?(\w+)\(',line)
        if m:
            tag=m[1] if m[1].startswith(('gp_','rc_')) or 'fn r#' in line else None
        if tag and line.strip().startswith(('Ok(','match pair as u32 { 0 => Ok(')):
            out.append('''        #[cfg(debug_assertions)]
        {
            std::thread_local!{static SEEN: std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
            if !SEEN.with(|s|s.replace(true)) && std::env::var_os("POST_CALLS").is_some(){
                println!("KPOST {} CALL",std::thread::current().name().unwrap_or("-"));
            }
        }
'''.replace(' CALL',' '+tag))
            tag=None
        out.append(line)
    if ''.join(out)!=path.read_text():
        path.write_text(''.join(out))
