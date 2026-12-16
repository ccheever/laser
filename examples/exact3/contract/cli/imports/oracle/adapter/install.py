"""Replace isolated body regions in the scratch control. Never edit tests."""
import hashlib, os, subprocess, sys
from pathlib import Path

work=Path.cwd()
tree=work/'tree'
assert (tree/'.cli-scratch-copy').is_file()
source=Path(os.environ['RUST_TREE'])/'contract/cli/src/sources'
dest=tree/'contract/cli/src/sources'
here=Path(__file__).parent
if len(sys.argv)==1:
    (work/'combined.rs').write_text('include!("abi/imports.rs"); pub mod metadata { include!("abi/metadata.rs"); } pub mod manifest { include!("abi/manifest.rs"); } pub mod exports { include!("abi/exports.rs"); } pub mod choices { include!("abi/choices.rs"); } pub mod binding { include!("abi/binding.rs"); } pub mod fix_walk { include!("abi/fix_walk.rs"); } pub mod name_table { include!("abi/name_table.rs"); }')
subprocess.run(['rustc','--edition=2024','-O','--crate-name','cli_k','--crate-type','rlib',
                (sys.argv[1] if len(sys.argv)>1 else 'combined.rs'),'-L','native=.','-l','static=imports','-l','static=choices','-l','static=exports','-l','static=manifest','-l','static=metadata','-l','static=binding','-l','static=fix_walk','-l','static=name_table','-o','libcli_k.rlib'],check=True)
digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()

def original(name):
    return (source/(name+'.rs')).read_text()

def fragment(name):
    return (here/(name+'.rs')).read_text()

def save(name,body):
    raw=original(name)
    if '#[cfg(' in raw:
        assert body.endswith(raw[raw.index('#[cfg('):])
    (dest/(name+'.rs')).write_text(body+'\n// K library '+digest+'\n')

def cut(text,start,end,new):
    i=text.index(start)
    j=text.index(end,i+len(start))
    return text[:i]+new+text[j:]

save('refused',original('refused').split('impl Refused')[0]+
     'use cli_k as k;\nimpl Refused'+fragment('refused').split('impl Refused')[1].replace('ids::cli_import_ids','cli_k::name_table::cli_import_ids'))

s=original('members')
s=s.replace('use std::collections::{BTreeMap, HashMap, HashSet};','use std::collections::HashSet;')
s=cut(s,'    fn hosts(', '    /// Refuse a members file',fragment('hosts')+'\n')
s=s.replace('for (&(host, component), parts) in &hosts {','for &((host, component),ref parts) in &hosts {')
s=cut(s,'let relative =','            let message','if !cli_k::cli_link_members(written.as_bytes()).unwrap() {\n')
s=cut(s,'        let mut listed: HashMap','        if !errors.is_empty()',fragment('members'))
s=cut(s,'        let mut first: HashMap','                    let message',"""
        let flat:Vec<_>=files.iter().flatten().collect();
        let props:Vec<_>=own.props.iter().chain(&own.injects).map(|p|p.name.clone()).collect();
        let (keys,_)=key_rows(false,flat.iter().map(|row|row.0.as_bytes()).chain(props.iter().map(|p|p.as_bytes())));
        let (names,prop_ids)=keys.split_at(flat.len());
        let sources:Vec<_>=flat.iter().map(|row|row.2.source_id).collect();
        let mut pair=[0;2];
        match cli_k::cli_member_duplicate(names,&sources,&mut pair).unwrap(){
            0=>(),
            1=>{
                let prior=&flat[pair[0] as usize].2;
                let (name,_,span)=flat[pair[1] as usize];
""")
s=cut(s,'                Some(_) => {}','        // A block',"""            _=>unreachable!()
        }
""")
s=cut(s,'        let mut listed = vec!',"    /// Each file's local",'''
        let mut links=vec![];
        for (h,u) in self.units.iter().enumerate(){
            for part in &u.parts {links.extend([part.unit as u32,h as u32]);}
        }
        let mut owners=vec![0;self.units.len()];
        assert!(cli_k::cli_listed_by(owners.len() as u32,&links,&mut owners).unwrap());
        owners.into_iter().map(|id|(id!=u32::MAX).then_some(id as usize)).collect()
    }

''')
s=cut(s,'        let names = |c: &contract_syntax::Component|','                    let error',fragment('actions'))
s=s.replace('use contract_syntax::members::{declared, splice};','use contract_syntax::members::declared;')
s=cut(s,'        // A block','        let outer = names(0);',"""
        let mut ends=vec![];
        let mut total=0;
        for f in &files {total+=f.len(); ends.push(total.try_into().unwrap());}
        let name_ids=names;
        let names=|skip:usize|->Vec<(String,bool)>{
            let mut order=vec![0;flat.len()];
            let n=cli_k::binding::cli_member_outer(skip as u32,&ends,name_ids,prop_ids,&mut order).unwrap();
            order[..usize::try_from(n).unwrap()].iter().map(|&i|{
                let (name,callable,_)=flat[i as usize];
                (name.clone(),*callable)
            }).collect()
        };
""")
s=cut(s,'            let mut parts = parts.clone();','                let block = self.units',"""
            let lines:Vec<_>=parts.iter().map(|p|p.line.try_into().unwrap()).collect();
            let mut order=vec![0;parts.len()];
            assert!(cli_k::binding::cli_splice_members(&lines,&mut order).unwrap());
            for i in order {
                let part=parts[i as usize];
""")
s=s.split('pub(crate) fn standalone_members')[0]+fragment('binding')
save('members',s+'\n'+fragment('tables'))

s=original('helpers')
s=cut(s,'    exact_plan::Stdlib','\n}', '    cli_k::cli_compiler_call(name.as_bytes(),exact_plan::Stdlib::from_name(name).is_some()).unwrap()')
s=s.replace('Kind, Scope, STATUS_CALLS','Kind, Scope')
s=cut(s,'    let names = u','\n}',"""
    let mut names=vec![];
    let mut ends=vec![];
    for n in &u.names {
        names.extend_from_slice(n.name.as_bytes());
        ends.push(names.len().try_into().unwrap());
    }
    let mut dst=vec![0;names.len()+u.path.len()+2*ends.len()+14];
    let size=cli_k::cli_described(u.path.as_bytes(),&names,&ends,&mut dst).unwrap();
    dst.truncate(size.try_into().unwrap());
    String::from_utf8(dst).unwrap()""")
s=cut(s,'    CompileError {\n        pass:','\n}',"""
    let mut row=[u32::MAX;6];
    assert!(cli_k::cli_name_error(1,2,3,&mut row).unwrap());
    assert_eq!(row,[0,1,2,3,u32::MAX,0]);
    CompileError {pass:["use"][row[0] as usize],id:id.into(),message,span,
        file:None,related:Box::new([])}""")
s=cut(s,'    let mut choices = Vec','\n}',fragment('choice_adapter'))
assert 'names.sort()' not in s
save('helpers',s)

s=original('entry_file')
s=cut(s,'        let text = match cx','        Ok(EntrySource',"""
"""+fragment("entry_overlay")+"""            3=>crate::workspace_policy::read_bounded_under(cx.policy.as_mut(),root,&key,false),
            4=>read_relative(directory,relative),
            _=>unreachable!()
        }.map_err(|e|entry_error(path,"contract-use-unreadable",e.to_string()))?;
""")
s=s.replace('!key.starts_with(root)','!cli_k::cli_entry_inside(root.as_os_str().as_encoded_bytes(),key.as_os_str().as_encoded_bytes()).unwrap()')
s=cut(s,'pub(crate) fn read_relative','#[cfg(',fragment('entry')+'\n')
s=s.replace('Ok(parent.join(path.file_name().unwrap_or_default()))','Ok(joined_path(&parent,path.file_name().unwrap_or_default()))')
s=s.replace('#[cfg(',fragment('joined_path')+'\n#[cfg(',1)
save('entry_file',s)

s=original('home')
s=s.replace('    let named = |dir:', '''    let raw_root=root.unwrap_or(Path::new("")).as_os_str().as_encoded_bytes();
    let named = |dir:''')
s=s.replace('!path.starts_with(&app) && !root.is_some_and(|root| path.starts_with(root))',
    '!cli_k::cli_home_manifest(path.as_os_str().as_encoded_bytes(),app.as_os_str().as_encoded_bytes(),raw_root,root.is_some()).unwrap()')
s=cut(s,'        let ours = root','        if let (Some(name)',"""
        let op=cli_k::cli_named_home(dir.as_os_str().as_encoded_bytes(),
            app.as_os_str().as_encoded_bytes(),raw_root,root.is_some()).unwrap();
        if op==0 {break;}
""")
s=s.replace('root == Some(dir)','op==2')
s=s.replace('let home = format!("{name}/{rest}");','let home = render(&name,&rest,true);')
s=s.replace('Some((rest, None))','Some((render("",&rest,false), None))')
s=s.replace(r"""p.to_string_lossy().replace('\\', "/")""",'p.to_string_lossy().into_owned()',1)
s+='''
pub(super) fn render(name:&str,rest:&str,named:bool)->String{
    let mut bytes=vec![0;name.len()+rest.len()+1];
    let n=cli_k::cli_home(name.as_bytes(),rest.as_bytes(),named,&mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}
'''
s=s.replace('serde_json::from_str::<serde_json::Value>(&t).ok()', 'super::packages::import_metadata(&t)')
s=s.replace('.and_then(|m| m["name"].as_str().map(str::to_string))','.and_then(|m|m.0)')
s=s.replace('let at = dir.join(given.file_name()?);','let at=super::entry_file::joined_path(&dir,given.file_name()?);')
s=s.replace(r"""p.to_string_lossy().replace('\\', "/")""",'render("",&p.to_string_lossy(),false)')
s=s.replace('dir.join("package.json")','super::entry_file::joined_path(dir,"package.json".as_ref())')
assert 'serde_json' not in s and '.replace(' not in s
save('home',s)

s=original('library')
s=s.replace('package_design, package_entry, package_subpath, Origin','Origin')
s=s.replace('use std::collections::HashMap;','use super::members::key_rows;\nuse super::packages::{import_metadata,package_design};')
s=s.replace('HashMap<PathBuf, Option<Arc<contract_syntax::File>>>','Vec<(PathBuf,Option<Arc<contract_syntax::File>>)>').replace('HashMap::new()','Vec::new()')
s=cut(s,'        let Some(json)','        let ships =','''        let Ok(json)=std::fs::read_to_string(&p.manifest) else {continue};
        let Some((name,_,private))=import_metadata(&json) else {continue};
''')
s=s.replace('json["private"] != serde_json::Value::Bool(true) || !ships','!cli_k::cli_library_read(private,ships).unwrap()')
s=s.replace('json["name"].as_str().unwrap_or(&p.name).to_owned()','name.unwrap_or_else(||p.name.clone())')
s=s.replace('package_entry(&json)','target_file(2,&json,"").unwrap()')
s=s.replace('package_subpath(self.manifest, sub)','target_file(3,self.manifest,sub)')
s=s.replace("manifest: &'a serde_json::Value","manifest: &'a str")
s=cut(s,'    out.components.sort();','    out\n}',"""
    let (_,names)=key_rows(false,out.components.iter().map(String::as_bytes));
    out.components=names.into_iter().map(|i|out.components[i as usize].clone()).collect();
    let (_,paths)=key_rows(true,out.read.iter().map(|p|p.as_os_str().as_encoded_bytes()));
    out.read=paths.into_iter().map(|i|out.read[i as usize].clone()).collect();
""")
s=cut(s,'    if let Some(entry) = cache.get(path)','    let parsed =',"""
    let ordinal=lookup(true,cache.iter().map(|p|p.0.as_os_str().as_encoded_bytes()),
                       path.as_os_str().as_encoded_bytes());
    if let Some(row)=cache.get(ordinal) {return row.1.clone()}
""")
s=s.replace('cache.insert(path.to_path_buf(), parsed.clone());','cache.push((path.to_path_buf(),parsed.clone()));')
s=s.replace('seen.contains(&target)','lookup(true,seen.iter().map(|p|p.as_os_str().as_encoded_bytes()),target.as_os_str().as_encoded_bytes())<seen.len()')
s=s.replace('file.components.iter().any(|c| c.name == name)','lookup(false,file.components.iter().map(|c|c.name.as_bytes()),name.as_bytes())<file.components.len()')
s=cut(s,'            u.names','                .and_then(|n| self.declared',"""
            let index=lookup(false,u.names.iter().map(|n|n.alias.as_deref().unwrap_or(&n.name).as_bytes()),name.as_bytes());
            u.names.get(index)
""")
s+='\n'+fragment('library')
assert all(t not in s for t in ('serde_json','HashMap','seen.contains','.sort()','.dedup()'))
s=cut(s,'        let base = match','            Some(sub) =>',"""
        let at=cli_k::cli_library_target(self.name.as_bytes(),used.as_bytes()).unwrap();
        let base=match (at>=0).then(||&used[at as usize..]) {
""").replace("None if used.starts_with('.')",'None if at == -1')
s=cut(s,'        let owner = self','        if owner !=',"""
        let mut bytes=vec![];
        let mut ends=vec![];
        for root in self.roots {
            bytes.extend_from_slice(root.as_os_str().as_encoded_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        let at=cli_k::cli_library_owner(target.as_os_str().as_encoded_bytes(),&bytes,&ends).unwrap();
        if at == -1 {return None;}
        let owner=&self.roots[at as usize];
""")
save('library',s)

s=original('packages')
s=s.replace('if manifest.is_file() && !read.contains(&manifest)', 'if manifest.is_file()')
s=s.replace('let Some(json) =','let Some((Some(name),version,_)) =')
s=s.replace('serde_json::from_str::<serde_json::Value>(&t).ok()', 'import_metadata(&t)')
s=cut(s,'            let Some(name) = json[','            let root = dir.canonicalize()','')
s=cut(s,'            if !all.iter().any','            break;',"""
            all.push(Package {
                name,version:version.unwrap_or_default(),
                manifest:root.join("package.json"),root,
            });
""")
s=s.replace('.and_then(|m| m["version"].as_str().map(str::to_string))','.and_then(|m|m.1)')
s=cut(s,'    let mut seen = Vec','    (all, read)',fragment('package_rows'))
assert 'serde_json' not in s and 'all.iter().any' not in s
s=cut(s,'        let optional_absent','            return Err(refusal(','''
        let root=package.root.as_os_str().as_encoded_bytes();
        let raw=path.as_os_str().as_encoded_bytes();
        let file=design.named || path.is_file();
        let op=cli_k::cli_import_read(root,raw,&[],design.named,file,false,false).unwrap();
        probe(&path,op==0);
        if op==0 {continue;}
        let exists=op==1 && path.exists();
        let real=exists.then(||path.canonicalize().ok()).flatten();
        let target=real.as_deref().unwrap_or(Path::new("")).as_os_str().as_encoded_bytes();
        if cli_k::cli_import_read(root,raw,target,design.named,file,exists,real.is_some()).unwrap()==2 {
''')
s=s.replace('d.package.as_deref().map(namespace) == Some(ns)','d.package.as_ref().is_some_and(|s|cli_k::cli_import_namespace_conflict(s.as_bytes(),design.name.as_bytes()).unwrap())')
s=s.replace('namespace, package_design, Origin','Origin')
s=s.replace('let ns = namespace(&design.name);','let ns=&design.name[usize::try_from(cli_k::exports::cli_namespace(design.name.as_bytes()).unwrap()).unwrap()..];')
s=s.replace('home: format!("{}/{rest}", design.name),','home: super::home::render(&design.name,&rest,true),')
s=s.replace(r"""p.to_string_lossy().replace('\\', "/")""",'p.to_string_lossy().into_owned()')
save('packages',s+'\n'+'pub(super) '+fragment('metadata')+'\n'+fragment('design'))

s=original('uses')
s=cut(s,'pub(crate) fn apply','fn root_loader',fragment('apply')+'\n')
s=cut(s,'        let mut seen = vec![false;', '\n    }','''
        let mut edges=vec![];
        let mut ends=vec![];
        for (i,u) in self.units.iter().enumerate(){
            edges.extend(u.loads().map(|j|j as u32));
            edges.extend(self.proposed.iter().filter(|(a,_)|*a==i).map(|(_,b)|*b as u32));
            ends.push(edges.len().try_into().unwrap());
        }
        match cli_k::cli_import_reaches(from as u32,to as u32,&ends,&edges).unwrap(){
            0=>false,1=>true,_=>unreachable!()
        }''')
s=s.replace('        self.sources.imports.clear();\n        for index in 0..self.units.len() {','''
        self.sources.imports.clear();
        let mut edges=vec![];
        let mut ends=vec![];
        for (index,unit) in self.units.iter().enumerate(){
            for (u,&target) in unit.file.uses.iter().zip(&unit.targets) {
                if !self.declaration_shapes(index,target,u) {edges.push(target as u32);}
            }
            ends.push(edges.len().try_into().unwrap());
        }
        let mut order=vec![0;ends.len()];
        let count=cli_k::cli_import_scopes(&ends,&edges,&mut order).unwrap();
        assert_eq!(count,self.units.len() as i64);
        for index in order.into_iter().map(|i|i as usize) {''')
s=cut(s,'        for (u, &target) in uses.iter().zip(&targets) {','        let mut names = unique[index]','')
s=cut(s,'                        match names.get(&key)','                            return Err(name_error(','''
                        let prior=names.get(&key);
                        match cli_k::cli_scope_of(prior.is_some(),prior==Some(&to),unique[index].contains_key(&key)).unwrap() {
                        1=>{}
                        2=>{
''')
s=s.replace('                        Some(prior) => {','                        3=>{ let prior=prior.unwrap();')
s=s.replace('                        None => {\n                            names.insert(key','                        0 => {\n                            names.insert(key')
s=s.replace('names.insert(key, to.clone());\n                        }','names.insert(key, to.clone());\n                        }\n                        _=>unreachable!()')
s=cut(s,'    fn reached_with_fixes(', '\n}\n\n/// The `.contract`',fragment('fix_walk'))
s=s.replace('let reach = loader.reached_with_fixes(reached);','let (reach,write) = loader.reached_with_fixes(reached);')
s=s.replace('reach.contains(&i).then_some(unit)','(reach[i]!=0).then_some(unit)')
s=cut(s,'                    .filter(|fix| reach.contains(&fix.unit))','                            fix.lines.clear();',"""
                    .zip(write)
                    .filter(|(fix,_)| reach[fix.unit]!=0)
                    .map(|(mut fix,write)| {
                        if write==0 {
""")
save('uses',s)
