import os,subprocess,sys,re
from pathlib import Path
from harvest import prepare


def replace(s,start,end,text):
    pos=s.index(start)
    return s[:pos]+text+s[s.index(end,pos+len(start)):]


def part(name):
    return Path('oracle/adapter',name+'.rs').read_text()+'\n'


def install(work,rust,run):
    tree=prepare(work,rust)
    web=tree/'web'
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_data_adapter',
        '-L','native='+str(work),'-l','static=webdata',work/'webdata.rs','-o',work/'libweb_data_adapter.rlib')
    # Give the adapter build script its own Cargo identity. A stock build
    # can otherwise reuse the same cached link directives in a shared target.
    p=web/'Cargo.toml'
    p.write_text(p.read_text().replace('[package]', '[package]\nbuild = "adapter_build.rs"',1))
    p=web/'adapter_build.rs'
    p.write_text((web/'build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("WEB_LIB_DIR"));
    println!("cargo:rerun-if-changed={}/libweb_data_adapter.rlib",env!("WEB_LIB_DIR"));'''))
    p=web/'src/lib.rs'
    p.write_text(p.read_text().replace('mod app_data;', 'extern crate web_data_adapter;\nmod app_data;'))
    p=web/'src/app_data.rs'
    s=p.read_text().replace('use exact_data_seam', 'use crate::web_data_adapter::ffi as k;\nuse exact_data_seam')
    s=s.replace('crate::list_maximum::without_carrier','without_carrier')+'\n'+part('limits')
    s=s.replace('crate::baked_arms::mark(', 'mark(')+'\n'+part('guards')
    s=replace(s,'impl Count {','pub(crate) fn specialize',part('count')+part('trace')+part('job')+part('conform')+part('diagnostic'))
    s=replace(s,'    let Some(name) = names.first()', '        let (plan, digest) = rust::specialize',part('route'))
    s=replace(s,'            let own = |row:', '            let selected = vec!',part('literals'))
    s=replace(s,'    !exact_plan::host_owned_source','fn reads_page','''    k::web_data_app_source(name.as_bytes(),plan.fetch_named(name).is_some(),plan.module_named(name).is_some()).unwrap()
}

fn fixed_lifetime(row:&exact_plan::ResourcesRow)->bool{
    k::web_data_fixed(row.reader,row.keep,row.transient,row.placeholder.is_some(),row.each.len,row.gate.len).unwrap()
}

''')
    s=replace(s,'    let mut reads = Vec::new();','fn fold(',part('reads'))
    s=s.replace('if !value.conforms(plan, ty)', 'if !data_conforms(plan,ty,&value)')
    s=replace(s,'    let mut positions = Vec::new();','    for (index, &selected)','')
    s=replace(s,'            positions.push(None);','    let bool_ty', '''        } else { answers.push(None); }
    }
''')
    s=replace(s,'    for step in reads {','    let position =',part('fold'))
    s=s.replace('names.len() == 1 && compiled.mutations.is_empty() && bytes.len() as u64 <= MODULE_BYTES','k::web_data_specialize(names.len() as u32,false,compiled.mutations.len() as u32,bytes.len() as u64).unwrap()==2')
    p.write_text(s)
    p=web/'src/app_data_rust_plan.rs'
    s=p.read_text().replace('use super::{app_source', 'use super::k;\nuse super::{app_source')
    s=replace(s,"    pub fn new(plan:",'    pub fn names',part('entry'))
    s=replace(s,'    fn check_carrier(', "struct Evaluation",'}\n'+part('rows'))
    s=replace(s,'fn record_type(', '    if !value.conforms',part('order'))
    s=s.replace('if !value.conforms(plan, ty)', 'if !super::data_conforms(plan,ty,&value)')
    s=replace(s,'        if !matches!(target, Target::Resource','            return Err(DataError::Unavailable(format!', '''        let resource=if let Target::Resource(index)=target {Some(index as u64)}else{None};
        let flags:Vec<u8>=self.known.iter().copied().map(u8::from).collect();
        if !k::web_data_answer_target(resource.is_some(),resource.unwrap_or_default(),&flags).unwrap() {
''')
    s=s.replace("    known: Vec<bool>,", "    known: Vec<bool>, store: Vec<u8>, catalog: Vec<u32>,")
    s=replace(s,'        let types = self','        let failure = RefCell','')
    s=s.replace('            types,','            store:&self.store,catalog:&self.catalog,')
    s=s.replace("types: BTreeMap<&'a str, TypesId>,","store:&'a [u8],catalog:&'a [u32],")
    s=s.replace('let Some(&ty) = self.types.get(name) else {','''let index=k::web_data_type_id(self.store,self.catalog,name.as_bytes()).unwrap();
        let Ok(ty)=u32::try_from(index).map(TypesId) else {''')
    s=s.replace('answers: BTreeMap::new(),','answers: Vec::new(), foreign: Vec::new(), cache: Vec::new(),').replace('answers: BTreeMap<Vec<u8>, Value>,','answers: Vec<u8>, foreign: Vec<Value>, cache: Vec<u8>,')
    s=replace(s,'        let request = Value::record','        match (self.call)', '''        let args=Value::list(args.to_vec()).to_bytes();
        let mut request=vec![0;10+name.len()+args.len()];
        let n=k::web_rust_bake_entry_evaluate(name.as_bytes(),&args,&mut request).unwrap();
        assert_eq!(n,request.len() as i64);
        let hit=k::web_data_lookup(&self.cache,&request).unwrap();
        if hit>0 {
            let mut span=[0;2];
            let kind=k::web_data_answer_get(&self.answers,hit.try_into().unwrap(),&mut span).unwrap();
            let start=span[0] as usize;
            return Ok(match kind {
                1=>Value::from_bytes(&self.answers[start..start+span[1] as usize]).unwrap(),
                2=>self.foreign[start].clone(),
                _=>unreachable!("invalid answer tape")
            })
        }
''')
    s=s.replace('self.answers.insert(request, value.clone());','''let at=self.cache.len();
                self.cache.resize(at+4+request.len(),0);
                let n=k::web_data_remember(&request,&mut self.cache,at as u32).unwrap();
                assert_eq!(n,self.cache.len() as i64);
                let wire=value.to_bytes();
                let pos=self.answers.len();
                self.answers.resize(pos+4+wire.len().max(4),0);
                let mut end=[0];
                match k::web_data_answer_store(&wire,self.foreign.len() as u32,pos as u32,&mut self.answers,&mut end).unwrap(){
                    1=>{},
                    2=>self.foreign.push(value.clone()),
                    _=>unreachable!("answer capacity")
                }
                self.answers.truncate(end[0] as usize);''')
    p.write_text(s)
    import more
    more.install(web,replace,part)
    return tree


def cargo(tree,work,run,extra):
    return run('cargo','test','--offline','--locked','--no-fail-fast',*extra,cwd=tree,env=dict(os.environ,WEB_LIB_DIR=str(work),TMPDIR=str(work)))


if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'webdata'
    def call(*cmd,**kw):
        subprocess.run(cmd,check=True,**kw)
    tree=install(work,Path(os.environ['RUST_TREE']),call)
    cargo(tree,work,call,sys.argv[1:])
