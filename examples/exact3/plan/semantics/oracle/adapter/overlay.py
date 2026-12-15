from pathlib import Path
import os, shutil, re

here=Path(__file__).parent

def replace(s,name,body):
    m=re.search(r'(?m)^( *)pub fn '+name+r'\b[^{}]*\{',s)
    assert m,name
    end=s.index('\n'+m[1]+'}',m.end())
    return s[:m.end()]+'\n'+m[1]+'    '+body+s[end:]

def prepare(work,rust):
    tree=work/'overlay'
    shutil.copytree(rust,tree,symlinks=True)
    plan=tree/'plan'
    ffi=tree/'plan-semantics-k'
    ffi.mkdir()
    (ffi/'Cargo.toml').write_text('[package]\nname="plan-semantics-k"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copy(work/'semabi/sem.rs',ffi/'lib.rs')
    os.environ['SEM_LIB']=str(work)
    (ffi/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("SEM_LIB"));println!("cargo:rustc-link-lib=static=sem");}\n')
    path=plan/'Cargo.toml'
    path.write_text(path.read_text().replace('[dependencies]','[dependencies]\nplan-semantics-k = { path = "../plan-semantics-k" }'))
    path=tree/'Cargo.lock'
    lock=path.read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-plan"'))+len('dependencies = [')
    path.write_text(lock[:at]+'\n "plan-semantics-k",'+lock[at:]+'\n[[package]]\nname = "plan-semantics-k"\nversion = "0.0.1"\n')
    shutil.copy(work/'projection.rs',plan/'src')
    (plan/'src/components.rs').write_text('#![allow(missing_docs)]\n'+(here/'components.rs').read_text())
    path=plan/'src/lib.rs'
    s=replace(path.read_text(),'is_portable_asset_path','plan_semantics_k::ffi::plan_is_portable_asset_path(source.as_bytes()).unwrap()')
    shutil.copy(here/'validation.rs',plan/'src')
    s=s.replace('mod components;', 'mod components;\nmod validation;')
    for name,arg in [('is_css_family_name','member'),('is_account_source','name'),('runner_owned_source','name'),('host_owned_source','name'),('hatch_platform_bit','platform')]:
        s=replace(s,name,f'plan_semantics_k::ffi::plan_{name}({arg}.as_bytes()).unwrap()'+(' as u16' if name=='hatch_platform_bit' else ''))
    for name,body in {
        'unscoped':'match plan_semantics_k::ffi::plan_semantics_source(0,0,false,name.as_bytes()).unwrap() {0=>Self::Ordinary,1=>Self::Runner,_=>unreachable!()}',
        'host_owned':'validation::source(self,1)',
        'account_scoped':'validation::source(self,2)',
        'account_field':'let id=plan_semantics_k::ffi::plan_account_field(name.as_bytes()).unwrap(); TypeKind::from_wire(u8::try_from(id).ok()?)',
        'list_maximum':'core::num::NonZeroU32::new(validation::query(self,1,ty.0,0))',
        'list_length_violation':'core::num::NonZeroU32::new(validation::query(self,2,ty.0,length as u64))',
        'pagination':'self.resource_pages.get(validation::query(self,3,resource.0,0) as usize)',
        'persistable':'match validation::query(self,4,ty.0,0){0=>false,1=>true,_=>panic!("invalid type")}',
        'owner_region':'let regions:Vec<_>=self.arms.iter().map(|a|a.region.0).collect(); match plan_semantics_k::ffi::plan_owner_region(&regions,slot.owner.is_some(),slot.owner.map_or(0,|a|a.0)).unwrap(){4294967296=>None,8589934592=>panic!("invalid arm"),id=>Some(RegionsId(u32::try_from(id).unwrap()))}',
        'validate_semantics':'validation::validate(self,None)',
        'validate_mutation_slot':'validation::validate(self,Some(mutation.0))',
    }.items():
        s=replace(s,name,body)
    shutil.copy(here/'edits.rs',plan/'src')
    s=s.replace('mod validation;', 'mod validation;\nmod edits;')
    for name,body in {
        'redecode':'let image=self.encode(); if plan_semantics_k::ffi::plan_semantics_terminal(self.surface.as_bytes()).unwrap(){Plan::decode_terminal(&image)}else{Plan::decode(&image)}',
        'with_design':'edits::design(self,next)',
        'without_compiled_values':'let mut candidate=self.clone(); edits::data(&mut candidate,&[],true); candidate',
        'clear_account_initials':'edits::data(self,sources,false)',
        'add_hatch':'let r=edits::edit(self,1,platforms as u64,word,("",""),&[],""); self.hatches.push(HatchesRow{word:StrId(r[0]),platforms:r[1] as u16});',
        'add_view':'let r=edits::edit(self,2,displayed as u64,tag,interface,binds,agent);self.views.push(ViewsRow{tag:StrId(r[0]),extension:StrId(r[1]),package:StrId(r[2]),displayed:r[3]!=0,binds:StrId(r[4]),agent:StrId(r[5])});',
        'set_module_substitute':'let r=edits::edit(self,3,i as u64,json,("",""),&[],"");self.modules[i].substitute=StrId(r[0]);',
        'set_tool_face':'let r=edits::edit(self,4,i as u64,json,("",""),&[],"");self.tools[i].face=StrId(r[0]);',
        'view_named':'self.views.get(edits::named(self,1,tag))',
        'module_named':'self.modules.get(edits::named(self,2,name))',
        'fetch_named':'self.fetches.get(edits::named(self,3,name))',
        'route_hold_slot':'let slots:Vec<_>=self.route_guards.iter().map(|r|r.hold_slot.map_or(4294967296,|v|u64::from(v.0))).collect();let id=plan_semantics_k::ffi::plan_route_hold_slot(&slots).unwrap(); (id!=4294967296).then(|| SlotsId(u32::try_from(id).unwrap()))',
        'handles_hatch':'edits::lookup(self,5,word,platform.as_bytes(),0,0,0,&mut[],&mut[])==1',
        'resource_each':'let mut ids=[0;2]; let n=edits::lookup(self,6,"",&[],r.each.start,r.each.len,0,&mut ids,&mut[]);assert_ne!(n,4294967294);let [a,b]=ids.map(|v|Code{offset:v as u32,len:(v>>32) as u32});(n==2).then_some((a,b))',
        'view_event_name':'let mut off=[0];let id=edits::lookup(self,7,"",&self.code,handler.args.start,handler.args.len,handler.event as u32,&mut off,&mut[]);assert_ne!(id,4294967294);if id==u32::MAX {return None} self.str(StrId(id)).get(off[0] as usize..)',
        'route_guard_resources':'let s=self.str(row.resources);let mut ids=vec![0;s.len()];let n=edits::lookup(self,8,s,&[],0,0,0,&mut ids,&mut[]);ids[..n as usize].iter().map(|x|*x as u32).collect()',
        'route_static_pages':'edits::pages(self,route)',
        'package_extensions':'edits::packages(self)',
        'fetch_parts':'let pair=plan_semantics_k::ffi::plan_fetch_parts(range.start,range.len,u32::try_from(self.fetch_parts.len()).unwrap()).unwrap();assert_ne!(pair,u32::MAX as u64);self.fetch_parts[pair as u32 as usize..(pair>>32) as usize].iter().map(|p|(self.str(p.name),self.str(p.value)))',
    }.items():
        s=replace(s,name,body)
    for filename in ('diagnostics.rs','labels.rs','ranges.rs'):
        shutil.copy(here/filename,plan/'src')
    s=s.replace('mod components;', 'mod components;\nmod diagnostics;')
    s=replace(s,'raw_for_icon','StrId(plan_semantics_k::ffi::plan_semantics_icon(self.0).unwrap())')
    s=replace(s,'at','diagnostics::at(self,table,row,field)')
    for before,after in [('f.write_str("IconPathId(..)")','diagnostics::icon(f)'),
                          ('write!(f, "{self:?}")','diagnostics::display(self,f)')]:
        assert s.count(before)==1
        s=s.replace(before,after)
    path.write_text(s)
    return tree
