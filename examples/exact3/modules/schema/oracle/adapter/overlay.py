"""Overlay only replaced functions in the scratch crate. Preserve every test byte."""
from pathlib import Path
import re, shutil

def replace(text, name, code):
    m = re.search(r'(?m)^([ ]*)(?:pub )?fn '+name+r'\b', text)
    assert m, name
    end=text.index('\n'+m[1]+'}',m.end())+len(m[1])+2
    return text[:m.start()]+code+text[end:]


def install(src, orig, adapter):
    for p in orig.rglob('*.rs'):
        shutil.copyfile(p,src/p.relative_to(orig))
    (src/'k').mkdir(exist_ok=True)
    shutil.copyfile(adapter/'lib.rs',src/'k.rs')
    shutil.copyfile(adapter/'wire.rs',src/'k/wire.rs')
    manifest=src.parent/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('serde_json = "1"', 'serde_json = { version = "1", features = ["unbounded_depth", "float_roundtrip"] }'))
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\nmod k;\npub fn schema_wire(m:&ModuleSchema)->String { k::call(k::ms_schema_json,&m.ms_bytes()).unwrap() }\n')
    android=src/'android.rs'
    tests=android.read_text().split('#[cfg(test)]',1)[1]
    android.write_text((adapter/'android.rs').read_text()+'\n#[cfg(test)]'+tests)
    cg=src/'codegen.rs'
    cg.write_text(replace(cg.read_text(),'pascal_slug',
        'pub fn pascal_slug(s: &str) -> String { crate::k::call(crate::k::ms_pascal_slug,s.as_bytes()).unwrap() }'))
    dg=src/'digest.rs'
    body=replace(dg.read_text(),'target_impl_digest',
        'pub fn target_impl_digest(inputs: &TargetImplInputs) -> String { crate::k::call(crate::k::ms_target_impl_digest,&crate::k::wire::impl_inputs(inputs)).unwrap() }')
    body=replace(body,'sha256_hex',
        'pub fn sha256_hex(bytes: &[u8]) -> String { crate::k::call(crate::k::ms_sha256_hex,bytes).unwrap() }')
    body=replace(body,'hash_named_section','')
    body=replace(body,'hex_lower','')
    dg.write_text(body.replace('use sha2::{Digest, Sha256};',''))
    shutil.copyfile(adapter/'rows.rs',src/'k/rows.rs')
    body=lib.read_text()+'\nuse k::Loan;\n'
    body=replace(body,'is_apple','''    pub fn is_apple(self) -> bool {
        k::call(k::ms_target_is_apple,&[self as u8]).unwrap()=="1"
    }''')
    body=replace(body,'refusal_for_slice','''    pub fn refusal_for_slice(&self, slice: &str) -> Option<String> {
        k::call(k::ms_target_support_refusal_for_slice,&(self,slice).ms_bytes()).ok()
    }''')
    body=replace(body,'adapter_sources','''    pub fn adapter_sources(&self,target:Target) -> Option<&[String]> {
        let i=k::index(k::call(k::ms_slice_decl_adapter_sources,&(&self.contributions,target).ms_bytes()))?;
        let BundleContribution::AdapterSources{paths,..}=&self.contributions[i] else { unreachable!() };
        Some(paths)
    }''')
    for name,ty,collection,query in [('default_provider','ProviderDecl','providers','target: Target'),
                                     ('provider','ProviderDecl','providers','name: &str'),
                                     ('slice','SliceDecl','slices','name: &str')]:
        body=replace(body,name,f'''    pub fn {name}(&self,{query}) -> Option<&{ty}> {{
        let i=k::index(k::call(k::ms_module_schema_{name},&(&self.{collection},{query.split(':')[0]}).ms_bytes()))?;
        Some(&self.{collection}[i])
    }}''')
    lib.write_text(body)
    local=src/'local.rs'
    body=local.read_text()
    for name,sig,value,ans in [
        ('kotlin_package','slug:&str','slug.as_bytes()','String'),
        ('view_tag','id:&str,declared:&str','&(id,declared).ms_bytes()','String'),
        ('valid_scheme','scheme:&str','scheme.as_bytes()','bool')]:
        body=replace(body,name,'pub '+
            f'fn {name}({sig}) -> {ans} {{ k::call(k::ms_{name},{value}).unwrap()'+
            ('=="1"' if ans=='bool' else '')+' }')
    local.write_text(replace(body,'slug','''pub fn slug(id:&str) -> Result<&str,String> {
        let v=k::call(k::ms_slug,id.as_bytes())?;
        Ok(&id[id.len()-v.len()..])
    }'''))
    cg.write_text(replace(cg.read_text(),'swift_type','''pub fn swift_type(ty:&TypeRef,optional:bool)->String {
        use crate::k::{self,Loan};
        k::call(k::ms_swift_type,&(ty,optional).ms_bytes()).unwrap()
    }'''))
    ex=src/'export.rs'
    body=replace(ex.read_text(),'package_short_name','''pub fn package_short_name(package_id:&str)->Option<&str> {
        let v=crate::k::call(crate::k::ms_package_short_name,package_id.as_bytes()).ok()?;
        Some(&package_id[package_id.len()-v.len()..])
    }''')
    ex.write_text(replace(body,'type_string','''pub fn type_string(ty:&TypeRef,enums:&BTreeMap<&str,&[String]>)->Result<String,String> {
        use crate::k::{self,Loan};
        k::call(k::ms_type_string,&(ty,enums).ms_bytes())
    }'''))
    cg.write_text(replace(cg.read_text(),'reachable_types','''pub fn reachable_types<'a>(schema:&'a ModuleSchema,slices:&[&str])->ReachableTypes<'a> {
        use crate::k::{self,Loan};
        let mask=k::call(k::ms_reachable_types,&(schema,slices).ms_bytes()).unwrap();
        assert_eq!(mask.len(),schema.enums.len()+schema.shapes.len());
        let (e,s)=mask.as_bytes().split_at(schema.enums.len());
        ReachableTypes {
            enums: schema.enums.iter().zip(e).filter_map(|(row,&v)| (v==b'1').then_some(row)).collect(),
            shapes: schema.shapes.iter().zip(s).filter_map(|(row,&v)| (v==b'1').then_some(row)).collect()
        }
    }'''))
    dg.write_text('''use crate::{ModuleSchema,Target,k,k::Loan};
use std::collections::BTreeMap;
pub fn target_schema_digest(schema: &ModuleSchema,provider_name:&str,slice_name:&str,target:Target)->Result<String,String>{
    k::call(k::ms_target_schema_digest,&(schema,provider_name,slice_name,target).ms_bytes())
}
''' + dg.read_text().split('/// Inputs hashed')[1].split('\n',1)[1])
    pred=src/'predicates.rs'
    body=pred.read_text().split('fn is_numeric_type')[0]
    body=replace(body,'predicates_for','''    pub fn predicates_for(&self,operation:&str)->Vec<&ResponsePredicate> {
        let mask=k::call(k::ms_protocol_schema_predicates_for,&(&self.response_predicates,operation).ms_bytes()).unwrap();
        assert_eq!(mask.len(),self.response_predicates.len());
        self.response_predicates.iter().zip(mask.as_bytes()).filter_map(|(p,&v)|(v==b'1').then_some(p)).collect()
    }''')
    body=replace(body,'validate','''    pub fn validate(&self)->Result<(),Vec<String>> {
        let result=k::call(k::ms_protocol_schema_validate,&self.ms_bytes()).unwrap();
        if result.is_empty() {Ok(())} else {Err(k::fields(&result))}
    }''')
    pred.write_text(body+'''use crate::k::{self,Loan};
pub fn evaluate_response_predicate(pred:&ResponsePredicate,request:&BTreeMap<String,Json>,reply:&Json)->bool {
    k::call(k::ms_evaluate_response_predicate,&(pred,request,reply).ms_bytes()).unwrap()=="1"
}
''')
    body=lib.read_text()
    codes=sorted(set(re.findall(r'code: "(module\.schema\.[^"]+)"',body)))
    a=body.index('    pub fn validate(')
    b=body.index('    pub fn provider(',a)
    body=body[:a]+'''    pub fn validate(&self)->Result<(),Vec<SchemaError>> {
        let v=k::call(k::ms_module_schema_validate,&self.ms_bytes()).unwrap();
        if v.is_empty() {Ok(())} else {Err(schema_errors(&v))}
    }
''' +body[b:]
    body=replace(body,'validate_type_ref','')
    lib.write_text(replace(body,'effective_resources','''pub fn effective_resources(schema:&ModuleSchema,op:&OperationDecl)->BTreeSet<ResourceKey> {
    let v=k::call(k::ms_effective_resources,&(&schema.package_id,op).ms_bytes()).unwrap();
    k::fields(&v).chunks_exact(2).map(|r|ResourceKey{package_id:r[0].clone(),resource_name:r[1].clone()}).collect()
}
fn schema_errors(v:&str)->Vec<SchemaError> {
    let fields=k::fields(v);
    assert_eq!(fields.len()%4,0);
    fields.chunks_exact(4).map(|r|SchemaError{code:match r[0].as_str(){
''' + ''.join(f'        "{code}"=>"{code}",\n' for code in codes)+'''
        _=>panic!("unexpected K diagnostic"),
    },path:r[1].clone(),message:r[2].clone(),fix:r[3].clone()}).collect()
}'''))
    support=src/'support.rs'
    body=support.read_text().split('impl HostSupportTable')[0]
    body=body.replace('use crate::digest::target_schema_digest;', 'use crate::k::{self, Loan};').replace(', SLICE_PREDICATE','')
    support.write_text(body+'''impl HostSupportTable {
    pub fn generate(schemas:&[&ModuleSchema])->Result<Self,Vec<SchemaError>> {
        let v=k::call(k::ms_host_support_table_generate,&schemas.ms_bytes()).map_err(|e|crate::schema_errors(&e))?;
        let mut f=k::fields(&v).into_iter();
        let mut rows=Vec::new();
        while let Some(package_id)=f.next() {
            let provider=f.next().unwrap();
            let slice=f.next().unwrap();
            let target=Target::ALL[f.next().unwrap().parse::<usize>().unwrap()];
            let status=match f.next().unwrap().as_str() {
                "0"=>DeclaredSupportStatus::Supported{binding:f.next().unwrap()},
                "1"=>DeclaredSupportStatus::DeclaredRefusal{reason:f.next().unwrap()},
                _=>unreachable!()
            };
            let min_os=(f.next().unwrap()=="1").then(||f.next().unwrap());
            let mut predicates=Vec::new();
            while f.next().unwrap()=="1" {
                let field=f.next().unwrap();
                let n=f.next().unwrap().parse().unwrap();
                predicates.push(SupportPredicate{field,allowed_values:f.by_ref().take(n).collect()});
            }
            let receipt_class=[ReceiptClass::Unattended,ReceiptClass::Attended,ReceiptClass::PeripheralRig][f.next().unwrap().parse::<usize>().unwrap()];
            let target_schema_digest=f.next().unwrap();
            rows.push(SupportRow{package_id,provider,slice,target,status,min_os,predicates,receipt_class,target_schema_digest});
        }
        Ok(Self{rows})
    }
    pub fn lookup(&self,p:&str,q:&str,s:&str,t:Target)->Option<&SupportRow> {
        let i=k::index(k::call(k::ms_host_support_table_lookup,&(&self.rows,(p,q,s,t)).ms_bytes()))?;
        Some(&self.rows[i])
    }
    pub fn evaluate_declared_support(&self,p:&str,q:&str,s:&str,t:Target,o:&BTreeMap<String,String>)->Result<(),String> {
        k::call(k::ms_host_support_table_evaluate_declared_support,&(&self.rows,(p,q,s,t),o).ms_bytes()).map(|_|())
    }
}
''')
    cl=src/'closure.rs'
    body=cl.read_text()+'\nuse crate::k::{self,Loan};\n'
    body=replace(body,'check_ota_containment','''pub fn check_ota_containment(base:&[ArtifactSurfaceSet],candidate:&[ArtifactSurfaceSet])->Result<(),Vec<ContainmentViolation>> {
    let values=k::call(k::ms_check_ota_containment,&(base,candidate).ms_bytes());
    values.map(|_|()).map_err(|v|k::fields(&v).chunks_exact(4).map(|r|ContainmentViolation{
        artifact_kind:[ArtifactKind::EmbedFramework,ArtifactKind::Extension,ArtifactKind::MainExecutable][r[0].parse::<usize>().unwrap()],
        artifact_id:r[1].clone(),reason:r[2].clone(),fix:r[3].clone()
    }).collect())
}''')
    codes=sorted(set(re.findall(r'code: "(preflight\.[^"]+)"',body)))
    cl.write_text(replace(body,'preflight_offline','''pub fn preflight_offline(c:&ResolvedClosure,input:&OfflinePreflightInputs)->Result<(),Vec<PreflightError>> {
    let values=k::call(k::ms_preflight_offline,&(&c.contributions,&c.embed.merged_privacy_entries,&c.artifact_surfaces,input).ms_bytes());
    values.map(|_|()).map_err(|v|k::fields(&v).chunks_exact(3).map(|r|PreflightError{
        code:match r[0].as_str(){
''' + ''.join(f'        "{code}"=>"{code}",\n' for code in codes)+'''
        _=>unreachable!()},message:r[1].clone(),fix:r[2].clone()
    }).collect())
}'''))
    release=src/'local/release.rs'
    release.write_text(replace(release.read_text(),'check','''    pub fn check(&self,candidate:&Self)->Result<(),String> {
        use crate::k::{self,Loan};
        k::call(k::ms_release_check,&(self,candidate).ms_bytes()).map(|_|())
    }'''))
    body=cl.read_text().replace('use crate::digest::{sha256_hex, target_schema_digest};','')
    codes=sorted(set(re.findall(r'code: "(module\.closure\.[^"]+)"',body)))
    body=replace(body,'solve_closure','''pub fn solve_closure(schemas:&[&ModuleSchema],plan:&AppModulePlan)->Result<ResolvedClosure,Vec<ClosureError>> {
    match k::call(k::ms_solve_closure,&(schemas,plan).ms_bytes()) {
        Ok(v)=>Ok(serde_json::from_str(&v).expect("K result ABI")),
        Err(v)=>Err(k::fields(&v).chunks_exact(4).map(|r|ClosureError{
            code:match r[0].as_str(){
''' + ''.join(f'        "{code}"=>"{code}",\n' for code in codes)+'''
            _=>unreachable!()},subject:r[1].clone(),message:r[2].clone(),fix:r[3].clone()
        }).collect())
    }
}''')
    body=replace(body,'swift_module_alias','''    pub fn swift_module_alias(&self)->String {
        k::call(k::ms_embed_mode_swift_module_alias,&self.ms_bytes()).unwrap()
    }''')
    body=replace(body,'xcframework_name','''    pub fn xcframework_name(&self)->Option<String> {
        k::call(k::ms_embed_mode_xcframework_name,&self.ms_bytes()).ok()
    }''')
    body=replace(body,'fmt','''    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.write_str(&k::call(k::ms_closure_error_display,&(self.code,&self.subject,&self.message,&self.fix).ms_bytes()).unwrap())
    }''')
    for name,field in [('package_id','package_id'),('symbol_name','name')]:
        body=replace(body,name,f'''    pub fn {name}(&self)->&str {{
        let v=k::call(k::ms_symbol_ref_{name},&self.ms_bytes()).unwrap();
        let (a,b)=match self {{
            Self::Operation{{package_id,name}} | Self::Stream{{package_id,name}} |
            Self::View{{package_id,name}} | Self::PublishedValue{{package_id,name}} =>(package_id,name)
        }};
        if &v==a {{a}} else {{assert_eq!(&v,b);b}}
    }}''')
    for name,job,opts in [('as_str','artifact_kind_as_str','embed-framework extension main-executable'),
                          ('kind_tag','symbol_ref_kind_tag','operation stream view published-value')]:
        body=replace(body,name,f'''    pub fn {name}(&self)->&'static str {{
        match k::call(k::ms_{job},&self.ms_bytes()).unwrap().as_str() {{
''' + ''.join(f'        "{v}"=>"{v}",\n' for v in opts.split())+'''        _=>unreachable!()}
    }''')
    cl.write_text(body)
    body=ex.read_text()
    body=body[:body.index('pub fn export_declaration_json')]+'''pub fn export_declaration_json(schema:&ModuleSchema)->Result<String,String> {
    use crate::k::{self,Loan};
    k::call(|s,dst| {
        let mut work=vec![0;dst.len()];
        let mut tape=vec![0;dst.len()];
        k::ms_export_declaration_json(s,&mut work,&mut tape,dst)
    }, &schema.ms_bytes())
}

'''+body[body.index('pub fn type_string'):]
    ex.write_text(body)
    body=cg.read_text()
    for name in ['generate_typescript_dts','generate_js_mock_harness']:
        body=replace(body,name,f'''pub fn {name}(m:&ModuleSchema)->GeneratedFile {{
    use crate::k::{{self,Loan}};
    let mut v=k::fields(&k::call(k::ms_{name},&m.ms_bytes()).unwrap()).into_iter();
    GeneratedFile{{relative_path:v.next().unwrap(),content:v.next().unwrap()}}
}}''')
    body=replace(body,'generate_build_server_json','''pub fn generate_build_server_json(name:&str,alias:&str,paths:&[String])->String {
    use crate::k::{self,Loan};
    k::call(k::ms_generate_build_server_json,&(name,alias,paths).ms_bytes()).unwrap()
}''')
    body=replace(body,'ts_type','')
    cg.write_text(replace(body,'generate_vocab_and_docs','''pub fn generate_vocab_and_docs(m:&ModuleSchema)->(Vec<VocabEntry>,String) {
    use crate::k::{self,Loan};
    let mut v=k::fields(&k::call(k::ms_generate_vocab_and_docs,&m.ms_bytes()).unwrap());
    let md=v.pop().unwrap();
    assert_eq!(v.len()%5,0);
    (v.chunks_exact(5).map(|r|VocabEntry{package_id:r[0].clone(),kind:r[1].clone(),name:r[2].clone(),
     slice:r[3].clone(),doc:r[4].clone()}).collect(),md)
}'''))
    body=cg.read_text()
    body=replace(body,'is_empty','''    pub fn is_empty(&self)->bool {
        use crate::k::{self,Loan};
        k::call(k::ms_reachable_types_is_empty,&(self.enums.len(),self.shapes.len()).ms_bytes()).unwrap()=="1"
    }''')
    public=body[:body.index('fn declared_slices')]
    for name in ('swift_type','generate_typescript_dts','generate_js_mock_harness','generate_vocab_and_docs','generate_build_server_json','pascal_slug'):
        a=body.index('pub fn '+name+'(')
        end=body.index('\n',a) if name=='pascal_slug' else re.search(r'(?m)^ *}',body[a:]).end()+a
        public+=body[a:end]+'\n'
    public+='''
fn files(result:Result<String,String>)->Result<Vec<GeneratedFile>,String> {
    let values=crate::k::fields(&result?);
    assert_eq!(values.len()%2,0);
    Ok(values.chunks_exact(2).map(|r|GeneratedFile{relative_path:r[0].clone(),content:r[1].clone()}).collect())
}
'''
    for lang in ('kotlin','swift6','rust'):
        for package in ([False] if lang=='rust' else [False,True]):
            name='generate_'+lang+('_package' if package else '')
            ret='Vec<GeneratedFile>' if package else 'GeneratedFile'
            param='slices:&[&str]' if package else 'slice:&str'
            parts='slices' if package else '&[slice][..]'
            if lang=='swift6': param+=',alias:&str'
            parts+=',alias' if lang=='swift6' else ',""'
            public+=f'''pub fn {name}(schema:&ModuleSchema,{param})->Result<{ret},String> {{
    use crate::k::{{self,Loan}};
    let mut v=files(k::call(k::ms_{name},&(schema,{parts}).ms_bytes()))?;
    Ok('''+('v' if package else 'v.pop().unwrap()')+')\n}\n'
    cg.write_text(public)
    body=local.read_text()+'''
fn manifest_call(f:fn(&[u8],&mut[u8],&mut[u8])->Result<i64,k::LaserError>,input:&[u8])->Result<String,String>{
    k::call(|s,d|{let mut work=vec![0;d.len()];f(s,&mut work,d)},input)
}
fn manifest_completion(app:&Path)->Result<Vec<u8>,String> {
    fs::read(child(app,"app.json")?).map_err(|e|e.to_string())
}
'''
    local.write_text(replace(body,'android_permissions','''pub fn android_permissions(app:&Path,schema:&mut ModuleSchema,names:&[String])->Result<(),String>{
    let run=|raw:Option<&[u8]>|manifest_call(k::ms_android_permissions,&(&schema.package_id,&schema.slices,names,raw.map(k::rows::Raw)).ms_bytes());
    let result=match run(None) {
        Err(v) if v=="read:app.json"=>run(Some(&manifest_completion(app)?)),
        other=>other
    }?;
    for name in k::fields(&result) {schema.slices[0].contributions.push(BundleContribution::AndroidPermission{name});}
    Ok(())
}'''))
    apple=src/'local/apple.rs'
    apple.write_text(replace(apple.read_text(),'apple_access','''pub fn apple_access(app:&Path,id:&str,target:Target,required:&[GrantSpec])->Result<AppleAccess,String>{
    let run=|raw:Option<&[u8]>|manifest_call(k::ms_apple_access,&(id,target,required,raw.map(k::rows::Raw)).ms_bytes());
    let result=match run(None) {
        Err(v) if v=="read:app.json"=>run(Some(&manifest_completion(app)?)),
        other=>other
    }?;
    let mut r=AppleAccess::default();
    let mut v=k::fields(&result).into_iter();
    if let Some(len)=v.next() {
        r.names=v.by_ref().take(len.parse().unwrap()).collect();
        for key in ["NSCameraUsageDescription","NSMicrophoneUsageDescription"] {
            let value=v.next().unwrap();
            if !value.is_empty() {r.purposes.insert(key.into(),value);}
        }
        r.schemes=v.collect();
    }
    Ok(r)
}'''))
    release.write_text(replace(release.read_text(),'protocol_routes','''pub fn protocol_routes(app:&Path)->Result<BTreeMap<String,String>,String>{
    let raw=app.join("app.json").try_exists().map_err(|e|e.to_string())?.then(||manifest_completion(app)).transpose()?;
    let result=manifest_call(k::ms_protocol_routes,&raw.as_deref().map(k::rows::Raw).ms_bytes())?;
    Ok(k::fields(&result).chunks_exact(2).map(|r|(r[0].clone(),r[1].clone())).collect())
}'''))
    (src/'local/parse.rs').write_text('''use super::*;
pub(super) type Uses=Vec<(String,Vec<(String,Option<String>)>)>;
pub(super) type Defaults=Vec<(String,Vec<(String,String)>)>;
pub(super) type Node=(ModuleSchema,Uses,Defaults);
pub(super) fn read(text:&str,id:&str)->Result<Node,String>{
    let bytes=manifest_call(k::ms_parse_read,&(id,text).ms_bytes())?;
    Ok(k::published(&bytes).expect("K parse ABI"))
}
''')
    body=local.read_text()
    body=body[:body.index('struct Workspace {')]+'''struct Workspace;
''' +body[body.index('impl Workspace {'):]
    body=replace(body,'visit','')
    body=replace(body,'listed','')
    a=body.index('        let manifest =',body.index('    fn read_inputs('))
    b=body.index('        let root = ws.app.join',a)
    body=body[:a]+'''        let manifest=fs::read(file).map_err(|e|e.to_string())?;
        let mut nodes:Vec<parse::Node>=vec![];
        let mut consulted=vec![];
        let mut unit=loop {
            let result=k::call(|s,dst|{
                let mut work=vec![0;dst.len()];
                let mut cache=vec![0;dst.len()];
                k::ms_interface(s,&mut work,&mut cache,dst)
            },&(app.to_str().ok_or("app path is not UTF-8")?,id,k::rows::Raw(&manifest),&nodes).ms_bytes());
            match result {
                Ok(value)=>{
                    let (schema,origins,defaults):(ModuleSchema,Vec<(String,String)>,parse::Defaults)=k::published(&value).unwrap();
                    let defaults=defaults.into_iter().map(|(k,v)|(k,v.into_iter().map(|(p,value)|
                        (p,k::published(&value).unwrap())).collect())).collect();
                    break Interface{schema,origins:origins.into_iter().collect(),defaults}
                }
                Err(request) if request.starts_with("read:")=>{
                    let args=k::fields(&request[5..]);
                    let dir=child(&child(&app,"modules")?,slug(&args[0])?)?;
                    let file=child(&dir,"module.contract")?;
                    assert_eq!(file,Path::new(&args[1]));
                    let text=fs::read_to_string(&file).map_err(|e|format!("{}: {e}",file.display()))?;
                    let node=parse::read(&text,&args[0]).map_err(|e|format!("{}: {e}",file.display()))?;
                    consulted.push(args[1].clone());
                    nodes.push(node);
                }
                Err(e)=>return Err(e)
            }
        };
''' +body[b:]
    local.write_text(body.replace('ws.app.join','app.join').replace('ws.consulted','consulted'))
    shutil.copyfile(adapter/'fs.rs',src/'local/host.rs')
    body=local.read_text()
    body=body[:body.index('fn child(')]+'''mod host;
fn child(base:&Path,name:&str)->Result<PathBuf,String>{
    let next=base.join(name);
    let path=next.to_str().ok_or("non-UTF-8 provider file")?;
    k::call(k::ms_child,&host::perform("stat",path,mac_framework_alias).ms_bytes())?;
    Ok(next)
}
fn io_loop(mut next:impl FnMut(&[host::Completion])->Result<String,String>)->Result<String,String> {
    let mut log=vec![];
    loop {
        match next(&log) {
            Err(r) if matches!(r.split_once(':').map(|v|v.0),Some("test"|"have"|"stat"|"link"|"list"|"alia"))=>{
                let (op,path)=r.split_once(':').unwrap();
                log.push(host::perform(op,path,mac_framework_alias));
            }
            result=>return result
        }
    }
}
pub fn mac_framework_alias(path:&Path)->Result<PathBuf,String> {
    let path=path.to_str().ok_or_else(||format!("{}: invalid versioned framework alias",path.display()))?;
    io_loop(|log|manifest_call(k::ms_mac_framework_alias,&(path,log).ms_bytes())).map(PathBuf::from)
}
fn add_sources(root:&Path,targets:&[Target],schema:&mut ModuleSchema,consulted:&mut Vec<String>)->Result<(),String>{
    let root=root.to_str().ok_or("non-UTF-8 provider file")?;
    let mut scans:Vec<(Target,Option<String>,Vec<String>)>=vec![];
    loop {
        match manifest_call(k::ms_add_sources,&(&*schema,targets,&scans).ms_bytes()) {
            Err(request) if request.starts_with("scan:")=>{
                let target=Target::ALL[request[5..].parse::<usize>().unwrap()];
                let result=io_loop(|log|manifest_call(k::ms_source_files,&(root,target,log).ms_bytes()))?;
                let mut fields=k::fields(&result).into_iter();
                let error=fields.next().unwrap();
                let mut files=vec![];
                for field in fields {
                    match field.split_at(1) {
                        ("p",file)=>files.push(file.to_string()),
                        ("c",file)=>{consulted.push(file.to_owned());}
                        _=>panic!("invalid K scan")
                    }
                }
                scans.push((target,(!error.is_empty()).then_some(error),files));
            }
            Ok(value)=>{*schema=k::published(&value).unwrap();return Ok(())}
            Err(e)=>return Err(e)
        }
    }
}
''' +body[body.index('struct Workspace;'):]
    a=body.index('        if !targets.is_empty()')
    b=body.index('        unit.schema.validate()',a)
    body=body[:a]+'''        add_sources(&root,targets,&mut unit.schema,&mut consulted)?;
''' +body[b:]
    body=replace(body,'load','''pub fn load(app:&Path,id:&str,target:Target)->Result<ModuleSchema,String>{
    let (unit,_)=Workspace::read_inputs(app,id,&[target])?;
    k::call(k::ms_load,&(&unit.schema,target).ms_bytes())?;
    Ok(unit.schema)
}''')
    body=replace(body,'declaration','''pub fn declaration(app:&Path,id:&str)->Result<String,String>{
    let (unit,_)=Workspace::read(app,id)?;
    k::call(|s,dst|{
        let mut work=vec![0;dst.len()];
        let mut tape=vec![0;dst.len()];
        k::ms_declaration(s,&mut work,&mut tape,dst)
    },&(unit.schema,unit.origins,unit.defaults).ms_bytes())
}''')
    body=body.replace("Ok((unit, consulted.into_iter().collect()))", """let paths=k::call(k::ms_inputs,&consulted.ms_bytes())?;
        Ok((unit,k::fields(&paths).into_iter().map(PathBuf::from).collect()))""")
    local.write_text(body)
    body=release.read_text().split("fn implementation(")[0]
    release.write_text(body.replace("use sha2::{Digest, Sha256};","")+(adapter/'release.rs').read_text())
    body=lib.read_text()
    for name,job,opts in [('Target','target_as_str','ios macos tvos android web linux windows'),
                          ('DistributionProfile','distribution_profile_as_str','direct app-store play enterprise app-drop microsoft-store flatpak')]:
        start=body.index('impl '+name+' {')
        body=body[:start]+replace(body[start:],'as_str',f'''    pub fn as_str(self)->&'static str {{
        match k::call(k::ms_{job},&self.ms_bytes()).unwrap().as_str() {{
''' + ''.join(f'            "{opt}"=>"{opt}",\n' for opt in opts.split())+'''
            _=>unreachable!()
        }
    }''')
    body=replace(body,'new','''    pub fn new(package_id:impl Into<String>,resource_name:impl Into<String>)->Self{
        let mut data=k::fields(&k::call(k::ms_resource_key_new,&(package_id.into(),resource_name.into()).ms_bytes()).unwrap()).into_iter();
        Self{package_id:data.next().unwrap(),resource_name:data.next().unwrap()}
    }''')
    body=replace(body,'fmt','''    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        f.write_str(&k::call(k::ms_schema_error_display,&(self.code,&self.path,&self.message,&self.fix).ms_bytes()).unwrap())
    }''')
    body=replace(replace(body,'is_slug',''),'is_ident','')
    lib.write_text(body)
    body=lib.read_text()
    for field in ("min","max"):
        old=f"#[serde(default)]\n        {field}: Option<f64>"
        assert body.count(old)==1
        body=body.replace(old,old.replace("default",'default, deserialize_with = "k::float_bound"'))
    lib.write_text(body)
    for path,job in [(lib,"module_schema_from_toml"),(pred,"protocol_schema_from_toml")]:
        body=replace(path.read_text(),"from_toml",f'''    pub fn from_toml(text:&str)->Result<Self,String>{{
        let value=k::call(|s,dst|{{
            let mut work=vec![0;s.len()];
            let mut tape=vec![0;dst.len()];
            k::ms_{job}(s,&mut work,&mut tape,dst)
        }},text.as_bytes())?;
        Ok(k::published(&value).expect("K TOML result ABI"))
    }}''')
        path.write_text(body)
