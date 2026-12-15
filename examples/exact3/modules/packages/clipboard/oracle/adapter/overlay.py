from pathlib import Path
import re,shutil,json
here=Path(__file__).parent
def install(crate,work,body):
    src=crate/'src'
    def values(name):
        return re.search(r'const CLIP_'+name+r': Slice\[u8\]=b"([^"]*)"',body)[1]
    def number(name):
        return re.search(r'const CLIP_'+name+r': u\d+=(\d+)',body)[1]
    # Only constant-valued public Rust items are projected at build time.
    (src/'identity.rs').write_text(f'pub const PACKAGE_ID:&str="{values("PACKAGE")}";\npub const WRITE_TEXT:&str="{values("WRITE")}";\n')
    chunks=re.findall('....',values("CHUNKS"))
    (src/'constants.rs').write_text(f"""
pub const MAX_CLIPBOARD_BYTES:usize={number("LIMIT")};
pub const MAX_DEPTH:usize={number("DEPTH")};
pub const ALLOWED_TAGS:&[&str]=&{json.dumps(values("TAGS").split())};
pub const DROP_BODY_TAGS:&[&str]=&{json.dumps(values("DROP").split())};
pub const ALLOWED_PNG_CHUNKS:&[[u8;4]]=&[{','.join('*b'+json.dumps(x) for x in chunks)}];
pub(crate) const CODES:&[&std::ffi::CStr]=&[{','.join('c'+json.dumps(x) for x in values("CODES").split())}];
""")
    original=(src/'ffi.rs').read_text()
    jni=original[original.index('#[cfg(any(target_os = "android"'):]
    for p in here.glob('*.rs'): shutil.copyfile(p,src/p.name)
    with (src/'ffi.rs').open('a') as f: f.write('\n'+jni)
    shutil.copyfile(work/"clipboard.rs",src/"kernel.rs")
    (crate/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}","'+str(work)+'");println!("cargo:rustc-link-lib=static=clipboard");}')
