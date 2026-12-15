from stage import *
import hashlib
ad=here/'adapter'
def replace(module,name,code):
    p=src/('forma_'+module+'.rs')
    s=p.read_text()
    start=s.index('fn '+name+'(')
    start=s.rindex('\n',0,start)+1
    end=s.index('\n}',start)+2
    p.write_text(s[:start]+code+s[end:])
def install():
    stage()
    (src/'fe_packet.rs').write_text((ad/'packet.rs').read_text()+(ad/'reader.rs').read_text())
    shutil.copy(work/'abi/forma_edit.rs',src/'fe.rs')
    archive=work/'libforma_edit.a'
    digest=hashlib.sha256(archive.read_bytes()).hexdigest()
    with (src/'main.rs').open('a') as f:
        f.write('\nmod fe_packet;\nmod fe;\n// '+digest+'\n')
    (tree/'contract/cli/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("FE_LIB"));println!("cargo:rustc-link-lib=static=forma_edit");}\n')
    replace('ops','parse_ops',(ad/'ops.rs').read_text())
    replace('contract','string_literal',(ad/'literal.rs').read_text())
if __name__=='__main__':install()
