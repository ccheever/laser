"""Build the schema session from lead providers and the group owner."""
import json
import os
from pathlib import Path
import re
import subprocess

here=Path(__file__).resolve().parent.parent


def assemble(folder):
    folder.mkdir(parents=True, exist_ok=True)
    src=(here/'schema_owner.lsrk').read_text()
    shared=here.parent/'shared'
    # The owner loader allows imported records only. Resolve the module
    # imports at link time as in the lead's self-contained mutation join.
    for module in ['listed','bind']:
        provider=((here if module=='bind' else shared)/(module+'.lsrk')).read_text().replace('@export_abi\n','')
        pattern=r'^from "'+module+r'\.lsrk" import (\w+)\n'
        names=re.findall(pattern,src,re.M)
        assert names and set(names)<=set(re.findall(r'^pub (?:record|fn) (\w+)',provider,re.M))
        src=re.sub(pattern,'',src,flags=re.M)
        src=src.replace('owner GsSchema:',re.sub(r'^pub ','',provider,flags=re.M)+'\nowner GsSchema:')
    fields=folder/'fields.lsrk'
    fields.unlink(missing_ok=True)
    os.link(shared/'groups/fields.lsrk',fields)
    root=folder/'schema_owner.lsrk'
    root.write_text(src)
    return root


def build(folder):
    root=assemble(folder/'schema')
    cmd=[os.environ['LASER'],'build',root,'--owner','GsSchema','--release','--lean','--emit-abi',
         folder/'schema/abi','--static-lib',folder/'libschema.a','--json']
    out=json.loads(subprocess.check_output(cmd,text=True))
    assert out['verification_mode']=='lean4'
    return folder/'schema/abi/schema_owner.rs'



def probe(folder):
    abi=build(folder)
    env=dict(os.environ,SCHEMA_ABI=str(abi))
    subprocess.run(['rustc','--edition=2021',here/'oracle/schema_session.rs','-L',folder,'-lstatic=schema','-o',folder/'schema-probe'],env=env,check=True)
    subprocess.run([folder/'schema-probe'],check=True)


if __name__=='__main__':
    probe(Path(os.environ['TMPDIR'])/'schema_check')


def install(src, replace):
    work=Path(os.environ['STORE_BUILD'])
    abi=build(work)
    # Independent entry controls in the same style as the root adapter.
    code=abi.read_text()
    for name,wrong in [('base','u64::MAX'),('list','false'),('member','false'),('bind','4'),('edge','u64::MAX')]:
        tag='gs_schema_'+name
        start=code.index('    pub fn r#'+tag+'(')
        end=code.index('\n    }',start)
        i=code.index('\n',start)
        j=code.index('\n        status(',i) if name not in ('base','edge') else code.index('\n        Ok(value)',i)
        if name not in ('base','edge'):
            j=code.index('\n',j+1)
        code=code[:i]+f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "skip:{tag}" {{
            eprintln!("SKIPPED {tag}");
            return Err(Error::Refused);
        }}
'''+code[i:j]+f'''
        #[cfg(debug_assertions)]
        if crate::store_probe() == "wrong:{tag}" {{
            eprintln!("REPLACED {tag}");
            return Ok({wrong});
        }}
        #[cfg(debug_assertions)]
        if crate::store_probe() == "trace" {{
            static HIT: std::sync::Once = std::sync::Once::new();
            HIT.call_once(|| eprintln!("K_REACHED schema.{tag}"));
        }}
'''+code[j:]
    abi.write_text(code)
    build_path=src.parent/'build.rs'
    build_path.write_text(build_path.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-lib=static=schema");
    println!("cargo:rerun-if-changed={}/libschema.a", env!("STORE_BUILD"));'''))
    lib=src/'lib.rs'
    text=lib.read_text()
    text=replace(text,'        let (mut columns, mut bases)', '        Store {','''
        let mut bases = schema::host::Session::new(1).unwrap();
        bases.create(0).unwrap();
        let mut columns = Vec::new();
        for (list, kinds) in lists {
            assert!(bases.gs_schema_list(0, list.0, u32::try_from(kinds.len()).unwrap()).unwrap());
            for kind in kinds {
                assert!(bases.gs_schema_member(0, kind.id(), kind.class() as u32).unwrap());
                columns.push(column(kind));
            }
        }
        let bases = Rc::new(std::cell::RefCell::new(bases));
''')
    text=replace(text, '        let slot = listed_slot(', '        if !self\n            .columns', '''
        let base = self.bases.borrow_mut().gs_schema_base(0, C::LIST.0, C::INDEX).unwrap();
        if base == u64::MAX {
            let name = exact_game_data::shown(type_name::<C>());
            panic!("`{name}` belongs to a list this game does not register; add its crate's `list()` to the game's registration");
        }
        let offset = if base >> 32 == 1 { 0 } else { C::INDEX };
        let slot = match k::gs_listed_slot(&[C::LIST.0,base & u32::MAX as u64], C::LIST.0, offset).unwrap() {
            4294967297 => panic!("attempt to add with overflow"),
            4294967296 => unreachable!("K list disappeared"),
            n => n as usize,
        };
''')
    lib.write_text(text+'''
#[allow(dead_code,unused_imports)]
mod schema { include!(concat!(env!("STORE_BUILD"), "/schema/abi/schema_owner.rs")); }
''')
    for file in [lib,src/'capture.rs']:
        text=file.read_text()
        assert text.count('bases: Vec<(ListId, u32)>')==1
        file.write_text(text.replace('bases: Vec<(ListId, u32)>',
            'bases: Rc<std::cell::RefCell<crate::schema::host::Session>>'))
