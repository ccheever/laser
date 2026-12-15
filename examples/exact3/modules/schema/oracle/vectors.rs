use exact_module_schema::*;
use serde_json::json;

// The filesystem oracle uses real absolute paths. Substitute the same
// logical root in borrowed strings and answers before framing their lengths.
fn fixture_text(s: &str) -> std::borrow::Cow<'_,str> {
    use std::{borrow::Cow, sync::OnceLock};
    static ROOTS: OnceLock<[String;2]> = OnceLock::new();
    let roots=ROOTS.get_or_init(|| {
        let temp=std::env::temp_dir();
        [temp.display().to_string(),temp.canonicalize().unwrap().display().to_string()]
    });
    let mut text=Cow::Borrowed(s);
    for root in roots {
        if !text.contains(root) { continue; }
        for name in ["graph-cases","fs-cases","swift-cases"] {
            let key=format!("{root}/{name}");
            if text.contains(&key) {
                text=Cow::Owned(text.replace(&key,&format!("/fixtures/{name}")));
            }
        }
    }
    text
}

fn vector(job: &str, src: impl AsRef<[u8]>, answer: Result<String, String>) {
    let (value, ok) = match answer {
        Ok(v) => (v, true),
        Err(e) => (e, false),
    };
    println!("{}", json!([job, src.as_ref(), ok, fixture_text(&value)]));
}

include!("fixtures.inc");

include!("scheme.inc");

fn main() {
    for scheme in ["","0","a","Z","A0","z+","A.","A-","A_","a:","x/y","é","aé","+a","a+b.c-9","http","https"] {
        vector("valid_scheme",scheme,Ok(u8::from(valid_scheme(scheme)).to_string()));
    }
    android_cases(); digest_cases();
    lookups(); spellings();
    reachability();
    schema_json();
    projections();
    relations();
    validation();
    support_cases();
    harvested_closure_cases();
    release_cases();
    closure_cases();
    closure_names();
    declarations();
    generated_cases();
    harvested_native();
    native_cases();
    manifest_cases();
    parser_cases();
    interface_cases();
    fs_cases();
    local_inputs();
    public_items();
    toml_cases();
    for paths in [vec!["/a.kt","/a/x","/b","/a/x"],vec!["/modules","/modules/scanner","/app","/app"],vec![]]{
        let answer=paths.iter().map(std::path::Path::new).collect::<BTreeSet<_>>();
        vector("inputs",paths.ms_bytes(),Ok(fields(answer.iter().map(|p|p.to_str().unwrap().to_string()))));
    }
    malformed_cases();
    let media = sample_media_schema();
    let pair = two_slice_schema();
    let mut names = vec!["", "alreadyCamel", "123-abc", "__", "a.b/é😄go", "a1", "a-1"];
    for schema in [&media, &pair] {
        names.push(&schema.package_id);
        names.extend(schema.slices.iter().map(|s| s.name.as_str()));
    }
    let mut seed = 314159u32;
    for i in 0..16 {
        let name: String = (0..i).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            char::from((seed >> 25) as u8)
        }).collect();
        vector("pascal_slug", &name, Ok(codegen::pascal_slug(&name)));
    }
    for name in names {
        vector("pascal_slug", name, Ok(codegen::pascal_slug(name)));
    }
}

#[path = "wire.inc"] mod wire;
fn android_cases() {
    use BundleContribution::*;
    let check = |base: &str, c: &[BundleContribution]| {
        vector("assemble_android_manifest", wire::manifest(base, c),
               android::assemble_android_manifest(base, c));
    };
    let perm = |name: &str| AndroidPermission { name: name.into() };
    let frag = |xml: &str| AndroidManifestFragment { path: "broken.xml".into(), xml: xml.into() };
    let reversed="</application><application>";
    let none: &[BundleContribution]=&[];
    assert!(std::panic::catch_unwind(||android::assemble_android_manifest(reversed, none)).is_err());
    println!("{}",json!(["assemble_android_manifest",wire::manifest(reversed,none),null,""]));
    check(reversed,&[frag("<broken>")]);
    check(reversed,&[frag("<application"),frag("no app")]);
    check("<application>",&[frag("no app")]);
    check("no app",&[frag("<application")]);
    check(BASE,&[frag("<application>"),frag("<application")]);
    check(BASE,&[frag("<application"),frag("<application>")]);
    check("<application></application>",&[frag("<application></application>")]);
    let a = "android/AndroidManifest.xml";
    let receiver = "        <receiver android:name=\"a.B\" android:exported=\"false\" />\n";
    check(BASE, &[perm("android.permission.INTERNET"), perm("android.permission.POST_NOTIFICATIONS"),
                  fragment(a, receiver), fragment(a, receiver)]);
    check(BASE, &[AndroidManifestFragment {path: "x.xml".into(), xml:"<manifest><application/></manifest>".into()}]);
    check(BASE, &[frag("<manifest><application></manifest>")]);
    check("<manifest/>", &[]);
    let r = fragment(a, "        <receiver android:name=\"a.Receiver\" android:exported=\"false\" />\n");
    let s = fragment(a, "        <service android:name=\"b.Service\" android:exported=\"false\" />\n");
    check(BASE, &[r.clone(), s, r]);
    check("<application>", &[]);
    check(BASE, &[frag(""), frag("<application")]);
    check(BASE, &[frag("<application")]);
    check(BASE, &[perm("z"), perm("a"), perm("z"), perm("é"), AppGroup {group_id:"x".into()},
                  frag("<application>\r\n \u{2003}\n  body\r\nx</application>")]);
    check(BASE, &[fragment("a", receiver), fragment("b", receiver)]);
}

fn digest_cases() {
    use digest::*;
    let mut inputs = TargetImplInputs {
        compiler_sdk_tuple: "swift-6.4:ios-26.0:arm64".into(),
        ..Default::default()
    };
    let check = |v: &TargetImplInputs| {
        vector("target_impl_digest", wire::impl_inputs(v), Ok(target_impl_digest(v)));
    };
    check(&TargetImplInputs::default());
    inputs.impl_files.insert("Audio.swift".into(), b"struct Audio {}".to_vec());
    inputs.generated_bindings.insert("ExactMedia_audio.swift".into(), b"protocol Slice {}".to_vec());
    check(&inputs);
    inputs.generated_bindings.insert("ExactMedia_audio.swift".into(), b"protocol Slice { func f() }".to_vec());
    check(&inputs);
    inputs.rust_core_files.insert("β.rs".into(), vec![0,255,1]);
    inputs.vendor_lockfiles.insert("deps".into(), vec![]);
    inputs.impl_files.insert("0".into(), vec![0;155]);
    check(&inputs);
    for n in [0,1,55,56,63,64,65,130] {
        let v = vec![0xab; n];
        vector("sha256_hex", &v, Ok(sha256_hex(&v)));
    }
}

#[path = "rows.inc"] mod rows;
use rows::Loan;

fn lookups() {
    let mut m=sample_media_schema();
    let mut extra=m.providers[0].clone();
    extra.name="another".into();
    extra.default_for_targets=vec![Target::Linux];
    m.providers.push(extra);
    m.slices[0].contributions.push(BundleContribution::AdapterSources {
        target: Target::Web, paths:vec!["file".into()],
    });
    for t in [Target::Ios,Target::Web,Target::Linux,Target::Windows] {
        vector("target_is_apple",[t as u8],Ok((t.is_apple() as u32).to_string()));
        vector("module_schema_default_provider", (&m.providers,t).ms_bytes(),
          m.default_provider(t).map(|p|m.providers.iter().position(|q|std::ptr::eq(p,q)).unwrap().to_string()).ok_or_else(String::new));
        let slice=&m.slices[0];
        vector("slice_decl_adapter_sources",(&slice.contributions,t).ms_bytes(),
          slice.adapter_sources(t).map(|paths|slice.contributions.iter().position(|c|matches!(c,BundleContribution::AdapterSources{paths:p,..} if p.as_slice()==paths)).unwrap().to_string()).ok_or_else(String::new));
    }
    for name in ["default","another","unknown"] {
        vector("module_schema_provider",(&m.providers,name).ms_bytes(),
           m.provider(name).map(|p|m.providers.iter().position(|q|std::ptr::eq(p,q)).unwrap().to_string()).ok_or_else(String::new));
    }
    for name in ["audio","camera","bad"] {
        vector("module_schema_slice",(&m.slices,name).ms_bytes(),
           m.slice(name).map(|p|m.slices.iter().position(|q|std::ptr::eq(p,q)).unwrap().to_string()).ok_or_else(String::new));
    }
    let mut support=m.providers[0].targets[0].clone();
    for step in 0..4 {
        if step==1 {
            support.predicates.push(SupportPredicate{field:"slice".into(),allowed_values:vec!["audio".into()]});
            support.refusal_reason=Some("unsupported slice".into());
        }
        if step==2 { support.supported=false; }
        if step==3 { support.refusal_reason=None; }
        for name in ["audio","camera"] {
            vector("target_support_refusal_for_slice",(&support,name).ms_bytes(),support.refusal_for_slice(name).ok_or_else(String::new));
        }
    }
}

fn spellings() {
    for name in ["when","while","class","scanner","one-two","as","abc","","Étoile"] {
        vector("kotlin_package",name,Ok(local::kotlin_package(name)));
    }
    for name in ["local/../scanner","@exact/barcode","local//scanner","local/SCANNER",
                 "local/a-1","local/a--b","local/phone-kit","local/é","local/x\n\"","local/\u{301}a"] {
        vector("slug",name,local::slug(name).map(String::from));
        vector("view_tag",(name,"barcode-scanner").ms_bytes(),Ok(local::view_tag(name,"barcode-scanner")));
    }
    for id in ["@exact/","@exact/sample","@exact/tmp/a","@exact/β","local/a"] {
        vector("package_short_name",id,export::package_short_name(id).map(String::from).ok_or_else(String::new));
    }
    let pair=two_slice_schema();
    let enums: std::collections::BTreeMap<&str,&[String]>=pair.enums.iter()
        .map(|e|(e.name.as_str(),e.members.as_slice())).collect();
    let mut types=vec![TypeRef::Unit, TypeRef::Bool, TypeRef::Int {min:None,max:None},
        TypeRef::Float{min:None,max:None},TypeRef::String{max_bytes:None}, TypeRef::Bytes{max_bytes:None},
        TypeRef::Handle{handle_kind:"Item".into(),borrowed:false},
        TypeRef::Named{name:"Shared".into()},TypeRef::Named{name:"Missing".into()}];
    types.extend(pair.shapes.iter().flat_map(|s|s.fields.iter().map(|f|f.ty.clone())));
    types.push(TypeRef::Option{inner:Box::new(TypeRef::List{item:Box::new(types[7].clone()),max_len:Some(1)})});
    for t in types {
        vector("type_string",(&t,&enums).ms_bytes(),export::type_string(&t,&enums));
        for opt in [false,true] {
            vector("swift_type",(&t,opt).ms_bytes(),Ok(codegen::swift_type(&t,opt)));
        }
    }
}

fn reachability() {
    let check = |schema: &ModuleSchema,slices: &[&str]| {
        let r=codegen::reachable_types(schema,slices);
        let mut bits=String::new();
        for e in &schema.enums { bits.push(if r.enums.iter().any(|x|std::ptr::eq(*x,e)) {'1'} else {'0'}); }
        for s in &schema.shapes { bits.push(if r.shapes.iter().any(|x|std::ptr::eq(*x,s)) {'1'} else {'0'}); }
        vector("reachable_types",(schema,slices).ms_bytes(),Ok(bits));
    };
    let mut pair=two_slice_schema();
    for s in [&["left"][..],&["right"],&["right","left"],&["left","right"],&[],&["missing"]] {check(&pair,s);}
    for slice in ["audio","camera"] {check(&sample_media_schema(),&[slice]);}
    pair.shapes[1].fields[0].ty=TypeRef::Named{name:"LeftResult".into()};
    check(&pair,&["left"]);
    pair.shapes.clear();
    pair.enums.clear();
    check(&pair,&["left"]);
}

fn schema_json() {
    for schema in [sample_media_schema(),two_slice_schema()] {
        vector("schema_json",schema.ms_bytes(),Ok(serde_json::to_string(&schema).unwrap()));
    }
}

fn projections() {
    let check=|s:&ModuleSchema, provider:&str,slice:&str,t:Target| {
        vector("target_schema_digest",(s,provider,slice,t).ms_bytes(),digest::target_schema_digest(s,provider,slice,t));
    };
    let mut m=sample_media_schema();
    check(&m,"default","audio",Target::Ios);
    m.providers[0].targets.iter_mut().find(|t|t.target==Target::Android).unwrap().binding=Some("binding_android_v2".into());
    m.operations[2].doc="Updated camera photo doc".into();
    check(&m,"default","audio",Target::Ios);
    m.operations[0].args[0].ty=TypeRef::Int{min:Some(16_000),max:Some(96_000)};
    check(&m,"default","audio",Target::Ios);
    check(&m,"default","camera",Target::Android);
    check(&m,"default","missing",Target::Ios);
    check(&m,"bad\"provider","camera",Target::Ios);
    check(&two_slice_schema(),"default","left",Target::Ios);
    let mut t=two_slice_schema();
    t.providers[0].targets=all_targets(&[Target::Ios]);
    check(&t,"default","right",Target::Ios);
}

fn fields(values:impl IntoIterator<Item=String>)->String {
    values.into_iter().map(|s| { let s=fixture_text(&s); format!("{:08x}{s}",s.len()) }).collect()
}

fn relations() {
    use PredicateOp::*;
    use PredicateTerm::*;
    use std::collections::BTreeMap;
    let mut pred=ResponsePredicate{name:"duration".into(),operation:"startRecording".into(),
        lhs:RequestField{field:"sampleRateHz".into()},op:Le,rhs:ReplyField{field:"durationMs".into()},admission:false};
    let run=|p:&ResponsePredicate,a:serde_json::Value,b:serde_json::Value|{
        let req=BTreeMap::from([("sampleRateHz".to_owned(),a)]);
        let result=evaluate_response_predicate(p,&req,&b);
        vector("evaluate_response_predicate",(p,&req,&b).ms_bytes(),Ok((result as u32).to_string()));
    };
    for op in [Eq,Ne,Lt,Le,Gt,Ge] {
        pred.op=op;
        for (a,b) in [(json!(0),json!(1)),(json!(2),json!(1)),(json!(1),json!(1.0)),
                      (json!(u64::MAX),json!(i64::MAX)),(json!(null),json!(null)),
                      (json!({"a":[-0.0,"a"]}),json!({"a":[0.0,"a"]}))] {
            run(&pred,a,json!({"durationMs":b}));
        }
        run(&pred,json!(0),json!(false));
    }
    pred.op=Eq;
    run(&pred,json!(-1),json!({"durationMs":u64::MAX}));
    run(&pred,json!(2),json!({"durationMs":-2}));
    pred.op=Ge;
    let mut protocol=ProtocolSchema{schema:sample_media_schema(),response_predicates:vec![pred.clone()]};
    let check=|p:&ProtocolSchema|vector("protocol_schema_validate",p.ms_bytes(),Ok(fields(p.validate().err().unwrap_or_default())));
    check(&protocol);
    for (a,b) in [(IntLit{value:1},IntLit{value:1}),(BoolLit{value:true},StrLit{value:"s".into()}),
                  (RequestField{field:"format".into()},ReplyField{field:"takeId".into()}),
                  (RequestField{field:"x".into()},ReplyField{field:"y".into()})] {
        pred.lhs=a;
        pred.rhs=b;
        run(&pred,json!(1),json!(null));
        protocol.response_predicates.push(pred.clone());
    }
    pred.operation="missing".into();
    protocol.response_predicates.insert(1,pred);
    check(&protocol);
    for name in ["startRecording","setGain","missing"] {
        let selected=protocol.predicates_for(name);
        let mask=protocol.response_predicates.iter().map(|p|if selected.iter().any(|x|std::ptr::eq(p,*x)) {'1'} else {'0'}).collect();
        vector("protocol_schema_predicates_for",(&protocol.response_predicates,name).ms_bytes(),Ok(mask));
    }
}

fn validation() {
    let check=|m:&ModuleSchema|vector("module_schema_validate",m.ms_bytes(),
        Ok(fields(m.validate().err().unwrap_or_default().into_iter().flat_map(|e|[e.code.to_string(),e.path,e.message,e.fix]))));
    let mut m=sample_media_schema();
    check(&m);
    check(&two_slice_schema());
    m.operations[2].sync_from_owner=true;
    check(&m);
    m=sample_media_schema();
    m.operations[0].callbacks[0].allowed_reentrant_ops.push("takePhoto".into());
    check(&m);
    m=sample_media_schema();
    m.providers[0].targets[0].binding=None;
    check(&m);
    m.package_id="bad!!".into();
    m.operations[0].args[0].ty=TypeRef::Option{inner:Box::new(TypeRef::Named{name:"NotThere".into()})};
    m.operations[0].result=TypeRef::Int{min:Some(2),max:Some(-1)};
    m.operations[0].callbacks[0].budget_ms=0;
    m.operations[0].callbacks[0].allowed_reentrant_ops.push("missing".into());
    m.operations[0].coordinators.push("missing".into());
    m.operations[2].result=TypeRef::Float{min:Some(f64::NAN),max:None};
    m.operations[1].result=TypeRef::Float{min:Some(1.0),max:Some(-2.0)};
    m.operations.push(m.operations[1].clone());
    m.enums.push(EnumDecl{name:"bad.".into(),members:vec![],doc:String::new()});
    m.enums.push(EnumDecl{name:"Bad".into(),members:vec!["1".into(),"1".into()],doc:String::new()});
    m.shapes.push(m.shapes[0].clone());
    m.slices.push(m.slices[0].clone());
    m.providers[0].targets.pop();
    let repeated=m.providers[0].targets[0].clone(); m.providers[0].targets.push(repeated);
    m.providers.push(m.providers[0].clone());
    for v in &mut m.streams {v.contract=StreamContract::Lossless{capacity:0};}
    check(&m);
    m.slices.clear();
    m.providers.clear();
    check(&m);
    let mut m=sample_media_schema();
    for op in &m.operations {
        vector("effective_resources",(&m.package_id,op).ms_bytes(),Ok(fields(effective_resources(&m,op).into_iter().flat_map(|r|[r.package_id,r.resource_name]))));
    }
    m.operations[0].coordinators=vec!["b".into(),"b".into(),"a".into()];
    m.operations[0].resources=vec![ResourceKey::new("zz","1"),ResourceKey::new(format!("coordinator:{}",m.package_id),"b"),ResourceKey::new("coordinator","1")];
    let op=&m.operations[0];
    vector("effective_resources",(&m.package_id,op).ms_bytes(),Ok(fields(effective_resources(&m,op).into_iter().flat_map(|r|[r.package_id,r.resource_name]))));
}

fn support_cases() {
    use support::{HostSupportTable,DeclaredSupportStatus::*};
    use std::collections::BTreeMap;
    let check=|schemas:&[&ModuleSchema]| {
        let t=HostSupportTable::generate(schemas);
        let expected=t.as_ref().map(|t| {
            let mut v=vec![];
            for r in &t.rows {
                v.extend([r.package_id.clone(),r.provider.clone(),r.slice.clone(),(r.target as u32).to_string()]);
                match &r.status {
                    Supported{binding}=>v.extend(["0".into(),binding.clone()]),
                    DeclaredRefusal{reason}=>v.extend(["1".into(),reason.clone()])
                }
                v.push((r.min_os.is_some() as u32).to_string());
                v.extend(r.min_os.iter().cloned());
                for p in &r.predicates {
                    v.extend(["1".into(),p.field.clone(),p.allowed_values.len().to_string()]);
                    v.extend(p.allowed_values.iter().cloned());
                }
                v.extend(["0".into(),(r.receipt_class as u32).to_string(),r.target_schema_digest.clone()]);
            }
            fields(v)
        }).map_err(|es|fields(es.iter().flat_map(|e|[e.code.into(),e.path.clone(),e.message.clone(),e.fix.clone()])));
        vector("host_support_table_generate",schemas.ms_bytes(),expected);
        t
    };
    let mut m=sample_media_schema();
    let _=check(&[]).unwrap();
    let plain=check(&[&m]).unwrap();
    for target in [Target::Ios,Target::Linux] {
        let key=("@exact/media","default","audio",target);
        let r=plain.lookup(key.0,key.1,key.2,target).unwrap();
        vector("host_support_table_lookup",(&plain.rows,key).ms_bytes(),Ok(plain.rows.iter().position(|x|std::ptr::eq(x,r)).unwrap().to_string()));
        let opts=BTreeMap::new();
        vector("host_support_table_evaluate_declared_support",(&plain.rows,key,&opts).ms_bytes(),
            plain.evaluate_declared_support(key.0,key.1,key.2,target,&opts).map(|_|String::new()));
    }
    let ts=&mut m.providers[0].targets[0];
    ts.refusal_reason=Some("audio only".into());
    ts.predicates=vec![SupportPredicate{field:"slice".into(),allowed_values:vec!["audio".into()]},
                       SupportPredicate{field:"mode".into(),allowed_values:vec!["pcm".into(),"aac".into()]}];
    m.providers[0].targets.reverse();
    let t=check(&[&m,&sample_maps_schema()]).unwrap();
    for (slice,target) in [("audio",Target::Ios),("camera",Target::Ios),("audio",Target::Linux),("absent",Target::Web)] {
        let key=("@exact/media","default",slice,target);
        let found=t.lookup(key.0,key.1,key.2,key.3);
        vector("host_support_table_lookup",(&t.rows,key).ms_bytes(),
            found.map(|r|t.rows.iter().position(|x|std::ptr::eq(x,r)).unwrap().to_string()).ok_or(String::new()));
        for mode in [None,Some("pcm"),Some("ogg\n\"")] {
            let opts:BTreeMap<String,String>=mode.map(|x|("mode".into(),x.into())).into_iter().collect();
            vector("host_support_table_evaluate_declared_support",(&t.rows,key,&opts).ms_bytes(),
               t.evaluate_declared_support(key.0,key.1,key.2,key.3,&opts).map(|_|String::new()));
        }
    }
    m.slices.clear();
    check(&[&m,&m]).unwrap_err();
}

use std::collections::{BTreeSet,BTreeMap};
use closure::{AppModulePlan,ArtifactKind,ArtifactPlan,ArtifactSurfaceSet,EmbedMode,OfflinePreflightInputs,
              SymbolRef,ResolvedClosure,MAX_SIGNED_HEAD_BYTES};

fn solve_closure(schemas:&[&ModuleSchema],plan:&AppModulePlan)->Result<ResolvedClosure,Vec<closure::ClosureError>> {
    let result=closure::solve_closure(schemas,plan);
    let expected=result.as_ref().map(|v|serde_json::to_string(v).unwrap()).map_err(|es|fields(es.iter().flat_map(|e|
          [e.code.into(),e.subject.clone(),e.message.clone(),e.fix.clone()])));
    vector("solve_closure",(schemas,plan).ms_bytes(),expected);
    result
}

fn check_ota_containment(base:&[ArtifactSurfaceSet],candidate:&[ArtifactSurfaceSet])->Result<(),Vec<closure::ContainmentViolation>> {
    let answer=closure::check_ota_containment(base,candidate);
    let expected=answer.as_ref().map(|_|String::new()).map_err(|es|fields(es.iter().flat_map(|e|
          [(e.artifact_kind as u32).to_string(),e.artifact_id.clone(),e.reason.clone(),e.fix.clone()])));
    vector("check_ota_containment",(base,candidate).ms_bytes(),expected);
    answer
}

fn preflight_offline(c:&ResolvedClosure,input:&OfflinePreflightInputs)->Result<(),Vec<closure::PreflightError>> {
    let answer=closure::preflight_offline(c,input);
    let expected=answer.as_ref().map(|_|String::new()).map_err(|es|fields(es.iter().flat_map(|e|
         [e.code.into(),e.message.clone(),e.fix.clone()])));
    vector("preflight_offline",(&c.contributions,&c.embed.merged_privacy_entries,&c.artifact_surfaces,input).ms_bytes(),expected);
    answer
}

fn release_cases() {
    use local::Release;
    use closure::SurfaceEntry;
    let mut c=solve_closure(&[],&AppModulePlan{app_id:"demo".into(),target:Target::Ios,profile:DistributionProfile::Direct,
        embed_mode:EmbedMode::Standalone,selected_providers:Default::default(),config_values:Default::default(),
        acknowledged_privileged:Default::default(),artifacts:vec![]}).unwrap();
    c.contributions.insert(BundleContribution::Entitlement{key:"key\"".into(),value:"true".into(),privileged:true});
    c.embed.merged_privacy_entries.insert(("call".into(),vec!["test".into()]));
    for target in Target::ALL {
        let i=OfflinePreflightInputs{target,cert_valid:false,cert_expired:false,cert_revoked_cached:true,
            provisioning_entitlements:Default::default(),has_app_icon:false,has_arm64_required_device_cap:false,
            has_privacy_manifest:false,has_gradle_lockfile:false,signed_head_bytes:usize::MAX};
        let _=preflight_offline(&c,&i);
        let mut boundary=i;
        boundary.cert_valid=true;
        boundary.cert_revoked_cached=false;
        for size in [511,512,513] {
            boundary.signed_head_bytes=size;
            let _=preflight_offline(&c,&boundary);
        }
    }
    let entry=SurfaceEntry{package_id:"local/mod".into(),provider:"default".into(),slice:"core".into(),symbol_kind:"view".into(),
        view_commands:vec!["draw".into()],symbol_name:"test".into(),target_schema_digest:"0".into()};
    let surface=ArtifactSurfaceSet{artifact_kind:ArtifactKind::MainExecutable,artifact_id:"app".into(),
        entries:BTreeSet::from([entry.clone()]),surface_digest:"digest".into()};
    let base=Release{target:Target::Ios,surface,grants:Default::default(),
        implementations:BTreeMap::from([("local/mod".into(),"aa".into())]),swift_pins:Default::default(),protocol_routes:Default::default()};
    let check=|a:&Release,b:&Release| vector("release_check",(a,b).ms_bytes(),a.check(b).map(|_|String::new()));
    check(&base,&base);
    let mut m=base.clone();
    m.target=Target::Web;
    check(&base,&m);
    check(&m,&base);
    m=base.clone();
    m.surface.artifact_kind=ArtifactKind::Extension;
    check(&base,&m);
    let _=check_ota_containment(&[base.surface.clone()],&[m.surface.clone()]);
    m=base.clone();
    m.surface.entries.clear();
    let _=check_ota_containment(&[base.surface.clone(),m.surface.clone()],&[base.surface.clone()]);
    check(&base,&m);
    let mut altered=entry.clone();
    altered.view_commands.clear();
    m.surface.entries.insert(altered);
    check(&base,&m);
    m=base.clone();
    m.implementations.clear();
    check(&base,&m);
    m.implementations.insert("local/mod".into(),"bb".into());
    check(&base,&m);
    m.swift_pins.insert("lib".into(),"2".into());
    check(&base,&m);
    m.protocol_routes.insert("demo".into(),"/url/%s".into());
    check(&base,&m);
    for g in [GrantSpec::Capability{name:"test".into()},GrantSpec::PathPrefix{capability:"read".into(),arg:"path".into()},
              GrantSpec::UrlOrigin{capability:"url".into(),arg:"url".into()}] {
        m.grants=BTreeSet::from([g]);
        check(&base,&m);
    }
}

fn closure_cases() {
    for mode in [EmbedMode::Standalone,EmbedMode::SharedFramework,EmbedMode::EmbedSingleAbi,EmbedMode::EmbedMultiAbi{toolchain_abi:"abi\"2026".into()}] {
        vector("embed_mode_swift_module_alias",mode.ms_bytes(),Ok(mode.swift_module_alias()));
        vector("embed_mode_xcframework_name",mode.ms_bytes(),mode.xcframework_name().ok_or(String::new()));
    }
    let mut media=sample_media_schema();
    let maps=sample_maps_schema();
    let pkg=media.package_id.clone();
    let audio=(pkg.clone(),"audio".to_owned());
    let mut art=ArtifactPlan{kind:ArtifactKind::MainExecutable,id:"z".into(),reached_symbols:vec![],
        link_ahead_slices:vec![audio.clone(),audio.clone()],opted_in_activation_roots:vec![]};
    let mut plan=AppModulePlan{app_id:"app".into(),target:Target::Ios,profile:DistributionProfile::Direct,
        embed_mode:EmbedMode::EmbedMultiAbi{toolchain_abi:"a\"1".into()},selected_providers:Default::default(),
        config_values:Default::default(),acknowledged_privileged:Default::default(),artifacts:vec![art.clone()]};
    art.id="a".into();
    art.kind=ArtifactKind::Extension;
    art.opted_in_activation_roots.push((pkg.clone(),"audio-boot".into()));
    plan.artifacts.push(art.clone());
    media.slices[0].link_unit.clear();
    media.slices[0].contributions.extend([BundleContribution::AppIntentsMetadata{module_name:"M".into()},
        BundleContribution::OsExtension{extension_kind:"K".into(),target_name:"T".into()},
        BundleContribution::PrivacyManifest{category:"test".into(),reasons:vec!["z".into()]},
        BundleContribution::PrivacyManifest{category:"test".into(),reasons:vec!["aa".into()]}]);
    solve_closure(&[&media],&plan).unwrap();
    media.slices[0].contributions.push(BundleContribution::Entitlement{key:"power".into(),value:"yes".into(),privileged:true});
    media.slices[0].required_config_keys.push("name".into());
    art.link_ahead_slices.extend([("missing".into(),"unit".into()),(pkg.clone(),"missing".into()),("@exact/maps".into(),"core".into())]);
    art.reached_symbols.extend([SymbolRef::Stream{package_id:pkg.clone(),name:"???".into()},
                               SymbolRef::PublishedValue{package_id:"miss".into(),name:"???".into()}]);
    art.opted_in_activation_roots.extend([("missing".into(),"root".into()),(pkg.clone(),"???".into())]);
    plan.artifacts.push(art);
    solve_closure(&[&media,&maps],&plan).unwrap_err();
    plan.artifacts.truncate(1);
    plan.selected_providers.insert(pkg.clone(),"lost".into());
    solve_closure(&[&media],&plan).unwrap_err();
    plan.selected_providers.clear();
    plan.target=Target::Linux;
    solve_closure(&[&media],&plan).unwrap_err();
    media.providers[0].targets.clear();
    solve_closure(&[&media],&plan).unwrap_err();
    media.providers.clear();
    solve_closure(&[&media],&plan).unwrap_err();
}

fn closure_names() {
    for s in [SymbolRef::Operation{package_id:"p".into(),name:"op".into()},SymbolRef::PublishedValue{package_id:"local/m".into(),name:"value".into()},
              SymbolRef::View{package_id:"pkg".into(),name:"".into()},SymbolRef::Stream{package_id:"é".into(),name:"流".into()}] {
        vector("symbol_ref_package_id",s.ms_bytes(),Ok(s.package_id().into()));
        vector("symbol_ref_symbol_name",s.ms_bytes(),Ok(s.symbol_name().into()));
        vector("symbol_ref_kind_tag",s.ms_bytes(),Ok(s.kind_tag().into()));
    }
    for k in [ArtifactKind::Extension,ArtifactKind::MainExecutable,ArtifactKind::EmbedFramework] {
        vector("artifact_kind_as_str",k.ms_bytes(),Ok(k.as_str().into()));
    }
    let e=closure::ClosureError{code:"code",subject:"x".into(),message:"bad".into(),fix:"restore".into()};
    vector("closure_error_display",(e.code,&e.subject,&e.message,&e.fix).ms_bytes(),Ok(e.to_string()));
}

fn declarations() {
    use BundleContribution::*;
    let run=|m:&ModuleSchema|vector("export_declaration_json",m.ms_bytes(),export::export_declaration_json(m));
    let mut a=sample_schema();
    run(&a);
    a.operations.reverse();
    a.providers[0].targets.reverse();
    run(&a);
    a.operations[0].slice="missing-slice".into();
    run(&a);
    run(&two_slice_schema());
    run(&sample_maps_schema());
    let mut m=sample_media_schema();
    run(&m);
    let ts=&mut m.providers[0].targets[0];
    ts.refusal_reason=Some("not in camera".into());
    ts.predicates.push(SupportPredicate{field:"slice".into(),allowed_values:vec!["audio".into()]});
    m.slices[0].contributions.extend([
        AdapterSources{target:Target::Ios,paths:vec!["first".into()]},
        AdapterSources{target:Target::Ios,paths:vec!["last".into()]},
        AndroidManifestFragment{path:"manifest".into(),xml:"a".into()},
        InfoPlist{key:"NSCameraUsageDescription".into(),value:"x".into()},
        AndroidPermission{name:"CAMERA".into()}]);
    m.providers[0].contributions=m.slices[0].contributions.clone();
    m.providers[0].required_config_keys.push("a".into());
    run(&m);
    let mut configured=m.clone();
    configured.slices[0].required_config_keys.push("media.api_key".into());
    run(&configured);
    m.operations[0].args[0].ty=TypeRef::Unit;
    run(&m);
    m.package_id="invalid".into();
    m.slices.clear();
    run(&m);
}

fn generated_cases() {
    for m in [sample_media_schema(),sample_maps_schema(),two_slice_schema()] {
        let t=codegen::generate_typescript_dts(&m);
        vector("generate_typescript_dts",m.ms_bytes(),Ok(fields([t.relative_path,t.content])));
        let j=codegen::generate_js_mock_harness(&m);
        vector("generate_js_mock_harness",m.ms_bytes(),Ok(fields([j.relative_path,j.content])));
        let (v,md)=codegen::generate_vocab_and_docs(&m);
        vector("generate_vocab_and_docs",m.ms_bytes(),Ok(fields(v.into_iter().flat_map(|e|
            [e.package_id,e.kind,e.name,e.slice,e.doc]).chain([md]))));
    }
    for paths in [vec!["modules/audio".to_string()],vec![],vec!["one".into(),"two \"é\"".into()]] {
        vector("generate_build_server_json",("Recorder","ExactModules",&paths).ms_bytes(),
            Ok(codegen::generate_build_server_json("Recorder","ExactModules",&paths)));
    }
}

fn native_cases() {
    let mut m=sample_media_schema();
    for left in [false,true] {
        m.operations[0].args[0].optional=left;
        let _=generate_swift6(&m,"audio","ExactModules").unwrap();
        let _=generate_kotlin(&m,"audio").unwrap();
        let _=generate_rust(&m,"audio").unwrap();
    }
    for (a,b) in [(0usize,0usize),(0,1),(2,0)] {
        let m=two_slice_schema();
        let r=codegen::ReachableTypes{enums:m.enums.iter().take(a).collect(),shapes:m.shapes.iter().take(b).collect()};
        vector("reachable_types_is_empty",(r.enums.len(),r.shapes.len()).ms_bytes(),Ok((r.is_empty() as u32).to_string()));
    }
}

fn generate_swift6(m:&ModuleSchema,slice:&str,alias:&str)->Result<codegen::GeneratedFile,String> {
    let result=codegen::generate_swift6(m,slice,alias);
    let expected=result.as_ref().map(|files|fields([files.relative_path.clone(),files.content.clone()])).map_err(Clone::clone);
    vector("generate_swift6",(m,&[slice][..],alias).ms_bytes(),expected);
    result
}

fn generate_swift6_package(m:&ModuleSchema,slices:&[&str],alias:&str)->Result<Vec<codegen::GeneratedFile>,String> {
    let result=codegen::generate_swift6_package(m,slices,alias);
    let expected=result.as_ref().map(|files|fields(files.iter().flat_map(|f|[f.relative_path.clone(),f.content.clone()]))).map_err(Clone::clone);
    vector("generate_swift6_package",(m,slices,alias).ms_bytes(),expected);
    result
}

fn generate_kotlin(m:&ModuleSchema,slice:&str)->Result<codegen::GeneratedFile,String> {
    let result=codegen::generate_kotlin(m,slice);
    let expected=result.as_ref().map(|files|fields([files.relative_path.clone(),files.content.clone()])).map_err(Clone::clone);
    vector("generate_kotlin",(m,&[slice][..],"").ms_bytes(),expected);
    result
}

fn generate_kotlin_package(m:&ModuleSchema,slices:&[&str])->Result<Vec<codegen::GeneratedFile>,String> {
    let result=codegen::generate_kotlin_package(m,slices);
    let expected=result.as_ref().map(|files|fields(files.iter().flat_map(|f|[f.relative_path.clone(),f.content.clone()]))).map_err(Clone::clone);
    vector("generate_kotlin_package",(m,slices,"").ms_bytes(),expected);
    result
}

fn generate_rust(m:&ModuleSchema,slice:&str)->Result<codegen::GeneratedFile,String> {
    let result=codegen::generate_rust(m,slice);
    let expected=result.as_ref().map(|files|fields([files.relative_path.clone(),files.content.clone()])).map_err(Clone::clone);
    vector("generate_rust",(m,&[slice][..],"").ms_bytes(),expected);
    result
}

fn manifest_cases() {
    use std::fs;
    let app=std::env::temp_dir().join(format!("manifest-cases-{}",std::process::id()));
    fs::create_dir(&app).unwrap();
    let path=app.join("app.json");
    let routes=|v:Option<String>|{
        if let Some(raw)=&v {fs::write(&path,raw).unwrap();}
        let expected=local::protocol_routes(&app).map(|m|fields(m.into_iter().flat_map(|(k,v)|[k,v])));
        vector("protocol_routes",v.ms_bytes(),expected);
    };
    routes(None);
    routes(Some("{}".into()));
    for handlers in [json!(false),json!([]),json!([{}]),json!([{"protocol":"Shop+Demo","url":"/receipt?from=%s"}]),
        json!([{"protocol":"shop+demo","url":"/order/%s"}]),
        json!([{"protocol":"Demo","url":"/%s"},{"protocol":"demo","url":"/other/%s"}]),
        json!([{"protocol":"shop","url":"/%s","distribution_only":true}]),
        json!([{"protocol":"x","url":"/%s","distribution_only":0}]),
        json!([{"protocol":"Z","url":"/%s"},{"protocol":"a","url":"/s/%s"},{"protocol":"http","url":"/nav/%s"}])] {
        routes(Some(json!({"packages":["local/scanner","local/barcode"],"protocol_handlers":handlers}).to_string()));
    }
    for bad in ["//domain/%s","/open/%s#fragment","/empty","/%s/%s","/\n%s","/\\%s","/\u{2029}%s"] {
        routes(Some(json!({"protocol_handlers":[{"protocol":"demo","url":bad}]}).to_string()));
    }
    let cap=|s:&str|GrantSpec::Capability{name:s.into()};
    let apple=|target:Target,grants:&[GrantSpec],manifest:serde_json::Value|{
        let raw=manifest.to_string();
        fs::write(&path,&raw).unwrap();
        let id="local/scanner";
        let expected=local::apple_access(&app,id,target,grants).map(|a|{
            if grants.is_empty() {return String::new()}
            let mut v=vec![a.names.len().to_string()];
            v.extend(a.names);
            for k in ["NSCameraUsageDescription","NSMicrophoneUsageDescription"] {
                v.push(a.purposes.get(k).cloned().unwrap_or_default());
            }
            v.extend(a.schemes);
            fields(v)
        });
        vector("apple_access",(id,target,grants,&raw).ms_bytes(),expected);
    };
    apple(Target::Ios,&[],json!({}));
    apple(Target::Ios,&[cap("media.camera")],json!({}));
    apple(Target::Ios,&[GrantSpec::UrlOrigin{capability:"x".into(),arg:"url".into()}],json!({}));
    let grants=[cap("media.camera"),cap("auth.redirect")];
    for (camera,mic,scheme) in [("Scan","Input","auth"),("Scan","Updated","auth"),("Scan","Input","changed"),
        ("Other","Input","auth"),("","Input","auth"),("Scan","Input","")] {
        apple(Target::Ios,&grants,json!({"packages":["local/scanner"],"grants":["media.camera","auth.redirect"],
           "host":{"ios":{"urlSchemes":[scheme]}},"apple":{"permissions":{"NSCameraUsageDescription":camera,"NSMicrophoneUsageDescription":mic}}}));
    }
    apple(Target::Macos,&[cap("media.microphone")],json!({"grants":["media.microphone"],"apple":{"permissions":{"NSMicrophoneUsageDescription":"  ü\r\n "}}}));
    for target in [Target::Ios,Target::Macos] {
        for scheme in ["http","HTTPS","auth/return","1auth","","RET","ret"] {
            apple(target,&[cap("auth.redirect")],json!({"packages":["local/scanner"],"grants":["auth.redirect"],
                "host":{(target.as_str()):{"urlSchemes":[scheme]}},
                "protocol_handlers":[{"protocol":"ret","url":"/callback/%s"},{"protocol":"shop","url":"/nav/%s"}]}));
        }
    }
    apple(Target::Macos,&[cap("auth.redirect")],json!({"grants":["auth.redirect"],
         "protocol_handlers":[{"protocol":"Ret","url":"/return/%s"}]}));
    let mut schema=sample_media_schema();
    schema.package_id="local/barcode".into();
    schema.slices[0].contributions.clear();
    let grant="android.permission.CAMERA".to_string();
    for (names,doc) in [(vec![grant.clone()],json!({"packages":["local/barcode","local/scanner"]})),
        (vec![grant.clone()],json!({"packages":["local/barcode"],"android":{"permissions":[grant]}})),
        (vec![grant.clone(),grant.clone()],json!({"android":{"permissions":[grant]}})),
        (vec!["".into()],json!({"android":{"permissions":[""]}})),(vec![],json!({}))] {
        let raw=doc.to_string();
        fs::write(&path,&raw).unwrap();
        let input=(&schema.package_id,&schema.slices,&names,&raw).ms_bytes();
        let first=schema.slices[0].contributions.len();
        let expected=local::android_permissions(&app,&mut schema,&names).map(|_|fields(
            schema.slices[0].contributions[first..].iter().map(|v| match v {BundleContribution::AndroidPermission{name}=>name.clone(),_=>unreachable!()})));
        vector("android_permissions",input,expected);
    }
    fs::remove_dir_all(app).unwrap();
}

include!("private.inc");
#[path="reference.inc"] mod reference;
use serde_json::Value;

fn parser_cases() {
    let id="local/scanner";
    for bad in ["short","12345é"] {
        let src="module:\n  value item: int\n";
        assert!(std::panic::catch_unwind(||reference::read(src,bad)).is_err());
        println!("{}",json!(["parse_read",(bad,src).ms_bytes(),null,""]));
        let invalid="type Broken\nmodule:\n  value item: int\n";
        vector("parse_read",(bad,invalid).ms_bytes(),Err(reference::read(invalid,bad).err().unwrap()));
    }
    let check=|s:&str| {
        let expected=reference::read(s,id).map(|(unit,uses)| {
            let imports=uses.into_iter().map(|u|(u.path,u.names.into_iter().map(|n|(n.name,n.alias)).collect::<Vec<_>>())).collect::<Vec<_>>();
            let defaults=unit.defaults.into_iter().map(|(k,v)|(k,v.into_iter().map(|(prop,v)|(prop,v.to_string())).collect::<Vec<_>>())).collect::<Vec<_>>();
            serde_json::to_string(&(unit.schema,imports,defaults)).unwrap()
        });
        vector("parse_read",(id,s).ms_bytes(),expected)
    };
    for depth in [127,128,129] {
        check(&format!("module:\n  value item: int{}\n","[]".repeat(depth)));
        check(&format!("module:\n  value item: {}int{}\n","option<".repeat(depth),">".repeat(depth)));
    }
    for ty in ["option<int>[]?","option<int?>?","int[][]?", "int[1][4294967295]","int[4294967295][1]","int[ 0 ]","option<int[]>?[5]","int[01_1]","int[0_1]"] {
        check(&format!("module:\n  value item: {ty}\n"));
    }
    for fragment in [
        "int", "float", "string", "_", "hello_2", "_v", "bool", "string[]", "string[]?",
        "option<int>?", "option<int[]>", "int?[2]", "int??", "String", "integer", "int[-1]",
        "bytes[0]", "bytes[10]", "string[ 1 ]", "string[1_024]", "string[+12]", "int[2.0]",
        "int[1e2]", "int[0x10]", "int[01]", "int[4294967295]", "int[4294967296]", "option< >",
        "option < int >", "Option<int>", "option<int", "(int)", "int | string", "int: string",
        "a.b", "T<A>", "string trailing", "int[", "int]", "int{2}", "list<string>",
        "map<string, int>", "{}", "any", "self", "type", "let", "true", "null", "Number?",
        "bool   ?", "[int]", "string(32)", "int(0, 1)", "one_of(1,2)", "ref<X>", "int // comment",
        "é", "δ", "a-b", "app.User", "literal \"ok\"", "none", "false", "match", "view", "module",
        "use", "as", "from", "async", "or", "and", "not", "option", "option string", "enum",
        "enum<\"a\",\"b\">", "action", "action<int>", "action(int)", "Id<Thing>", "Id<\"table\">",
        "Id<1>", "option<option<int>>", "option<int?>", "list<int?>", "list<int[2]>",
        "list<option<int>>", "int[1", "int[1 ?", "int?[1]", "int?[]", "int[]??", "int[1][1]?",
        "int,", "1", "-a", "a--b", "a-", "a-9", "int[0]", "int[9_9]",
        "int[999999999999999999999999999999999999]", "int /* hi */", "x+y", "int@", "δelta",
    ] { check(&format!("module:\n  value item: {fragment}\n")); }
    for fragment in [
        "async x( a : int , b : string ) -> unit",
        "async x(a: int b: string) -> unit",
        "async x(a: int,) -> unit",
        "async x(a,b:string) -> unit",
        "async x() -> ",
        "async x() -> int, y: int",
        "async x() -> unit?",
        "value x:",
        "value x?: int",
        "value foo-bar: int",
        "value 0abc: int",
        "value x: int,",
        "value x: int   // ok",
        "value x : int",
        "stream x: int lossless(+5)",
        "stream x: int lossless(4294967296)",
        "requires camera.",
        "requires x..y",
        "view b-a:\n    prop v: int = 9223372036854775808",
        "view b-a:\n    prop v: int = -0",
        "view b-a:\n    prop v: string = \"\\q\"",
    ] { check(&format!("module:\n  {fragment}\n")); }
    for fragment in [
        "type Foo = { a: int, b: int }",
        "type Foo = { a: int b: int }",
        "type Foo = { a: int } // ok",
        "type Foo = { a: int, }",
        "type Foo = { }",
        "type Foo = {}",
        "type Foo = {a?: int}",
        "type Foo = {a: int = 4}",
        "type Foo = {a: int",
        "type Foo { a: int }",
        "type Foo = int",
        "type Foo = A | B",
        "type Foo = {x: int} junk",
        "type Foo = { a: int }\ntype Foo = {a:bool}",
        "use A from \"local/path\"",
        "use A from \"local/path\" as Ab",
        "use {A, B} from \"local/test\"",
        "use A, B as Bee from \"local/1\"",
        "use A from \"local/\\u0061\"",
        "use A from \"local/\\q\"",
        "use A from path",
        "use A, from \"local/test\"",
        "use A as B from \"local/test\"",
        "use X from \"x\"\nuse X from \"y\"",
        "type A = {\n  name: string\n  text: int\n}",
        "type K = {\n  // yo\n  a: int\n}",
        "use A from \"a\\u{2011}\"",
        "use A from \"a\\n\"",
        "use A from \"a\\q\"",
        "use A from \"a\\u12\"",
        "use A from \"test",
        "use A",
        "use A from",
        "type Foo",
        "type Foo = { x: int // c\n}",
        "type A = {x: bool, y: int, x: int}",
        "type A = { x: string }\ntype B = { y: int }",
    ] { check(&format!("{fragment}\nmodule:\n  value item: int\n")); }
    check("type Code = {\n  value: string,\n  format: string,\n}\nmodule:\n  async decode(image: bytes) -> option<Code>\n");
    check("use Code from \"local/barcode\"\n\nmodule:\n  stream scans: Code lossless(12)\n  value ready: boolean\n  view barcode-scanner:\n    prop paused: boolean = false\n    event scanned(code: Code)\n    command focus() once\n");
    check("type Code = {value: string}\nmodule:\n  async broken() -> Missing\n");
    check("use Code from \"local/scanner\"\nmodule:\n  async read() -> Code\n");
    check("module:\n  requires media.camera\n  requires auth.redirect\n  present scan() -> string\n");
    check("module:\n  requires auth.redirect\n  present scan() -> string\n");
    for member in ["async read(value: Unknown) -> string","async read() -> string\n  async read() -> string",
        "stream scans: string lossless(0)","view wrong:\n    command focus() twice","requires media.camera",
        "stream read: int loss-tolerant(1)","stream read: number latest-value","stream read: bytes bogus(2)",
        "stream read: string missing","view x-y:\n    event focus()\n    command focus() once",
        "view x-y:\n    prop ok: boolean = true\n    command clear() replay-safe\n    event done()",
        "async task(one: int, two: string[]) -> unit","value a: number[64]","value b: string?",
        "async read(a: int, a: int) -> unit","async read", "async read(a: string", "async a() string",
        "view x-y:\n    prop ok: int = false","view x-y:\n    command focus() twice","unknown thing",
        "  value count: int","requires @@@","async 1no() -> unit"] {
        check(&format!("module:\n  {member}\n"));
    }
    check("type Code = {value: string}\n");
    check("hello\nmodule:\n  value ok: bool\n");
    for value in ["value a: string[0]","async a(x: string, y: int,) -> bool","async a(x: int=1) -> unit","value item: option < string >","value item: string | int",
        "value item: number?","value item: option<string>","value item: List<int>","value item: number[4][]", "value item: number[]?","value item: int | null","value item: unit",
        "value z: string, a: int","value x:","value a string","value a: string // documentation","value item: int[1_000]","value item: int[4294967296]","value item: int[-1]",
        "view dash-name:\n    prop z: string = \"\\u007a\"\n    prop a: int = 42","view dash-name:\n    prop amplitude: number = 1e0",
        "view dash-name:\n    prop amplitude: number = 0.75","view dash-name:\n    prop ok: boolean = true\n    prop hello: int = 2", "view x-view:\n    prop bad: int = {",
        "value read: record", "async foo() -> option<unit>", "value hi: a.b", "value hi: string!","value hello: string?[]",
        "async go(a: string,b: bool,a: int) -> unit"]{
        check(&format!("module:\n  {value}\n"));
    }
    for h in ["type A = { x: int, y: string }\n","type A = {x: int, x: string}\n","type A = {x: int // hey\n, y: string}\n","type T = string\n","type T = A | B\n","type User = {\n  a: string\n  b: number\n}\n","type T = {x: int}\ntype T = {y: int}\n","use A, B from \"local/lib\"\n","use { A, B } from \"local/lib\"\n","use A as B from \"local/lib\"\n","use A from \"local/lib\" // ok\n","// ok\n"]{check(&format!("{h}module:\n  value x: int\n"));}

}

type ModuleUses=Vec<(String,Vec<(String,Option<String>)>)>;
type ModuleDefaults=Vec<(String,Vec<(String,String)>)>;
type ParsedModule=(ModuleSchema,ModuleUses,ModuleDefaults);

fn parsed(id:&str,text:&str)->ParsedModule {
    let (unit,uses)=reference::read(text,id).unwrap();
    let imports=uses.into_iter().map(|u|(u.path,u.names.into_iter().map(|n|(n.name,n.alias)).collect())).collect();
    let defaults=unit.defaults.into_iter().map(|(k,v)|(k,v.into_iter().map(|(prop,v)|(prop,v.to_string())).collect())).collect();
    (unit.schema,imports,defaults)
}

fn interface_cases() {
    use std::fs;
    let app=std::env::temp_dir().join("graph-cases");
    fs::create_dir(&app).unwrap();
    let app=app.canonicalize().unwrap();
    let root=app.to_str().unwrap();
    let manifest=r#"{"packages":["local/scanner","local/barcode","local/third"]}"#;
    let read=|id:&str,src:&[(&str,&str)]| {
        let mut nodes=vec![];
        fs::write(app.join("app.json"),manifest).unwrap();
        for &(id,text) in src {
            let dir=app.join("modules").join(&id[6..]);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("module.contract"),text).unwrap();
            let request=fields([id.into(),dir.join("module.contract").to_str().unwrap().into()]);
            vector("interface",(root,src[0].0,manifest,&nodes).ms_bytes(),Err(format!("read:{request}")));
            nodes.push(parsed(id,text));
        }
        let expected=local::interface(&app,id).map(|m|{
            let doc:Value=serde_json::from_str(&local::declaration(&app,id).unwrap()).unwrap();
            let origins=m.shapes.iter().filter_map(|r|doc["shapeOrigins"][&r.name].as_str().map(|v|(&r.name,v))).collect::<Vec<_>>();
            serde_json::to_string(&(&m,origins,&nodes[0].2)).unwrap()
        });
        vector("interface",(root,id,manifest,nodes).ms_bytes(),expected);
    };
    let scan=("local/scanner","use Code from \"local/barcode\"\n\nmodule:\n  stream scans: Code lossless(12)\n  value ready: boolean\n  view barcode-scanner:\n    prop paused: boolean = false\n    event scanned(code: Code)\n    command focus() once\n");
    let code=("local/barcode","type Code = {\n  value: string,\n  format: string,\n}\nmodule:\n  async decode(image: bytes) -> option<Code>\n");
    read(scan.0,&[scan,code]);
    read(code.0,&[code]);
    read(scan.0,&[scan,(code.0,"use Code from \"local/scanner\"\nmodule:\n  async read() -> Code\n")]);
    read(scan.0,&[scan,(code.0,"type Code = {value: string}\nmodule:\n  async broken() -> Missing\n")]);
    read(scan.0,&[scan,(code.0,"module:\n  async read() -> string\n")]);
    read(scan.0,&[scan,(code.0,"type Other = {id: int}\ntype Code = {child: Other[]}\nmodule:\n  async read() -> Code\n")]);
    read(scan.0,&[(scan.0,"use Code from \"local/barcode\"\ntype Code = {value: string}\nmodule:\n  async read() -> Code\n"),code]);
    read("local/unlisted",&[]);
    read("local/../scanner",&[]);
    fs::remove_dir_all(app).unwrap();
}
#[path="host.inc"] mod host;
mod file_reference {
    use super::*;
    use std::{fs,path::{Path,PathBuf}};
    include!("filesystem.inc");
}

fn fs_cases() {
    use std::{fs,os::unix::fs::symlink,path::Path};
    use host::{perform,Completion};
    let app=std::env::temp_dir().join("fs-cases");
    fs::create_dir(&app).unwrap();
    let app=app.canonicalize().unwrap();
    let text="module:\n  value ready: boolean\n  view code-scanner:\n    prop paused: boolean = false\n";
    let id="local/scanner";
    fs::write(app.join("app.json"),r#"{"packages":["local/scanner"]}"#).unwrap();
    let root=app.join("modules/scanner");
    let put=|name:&str|{
        let p=root.join(name);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p,"").unwrap()
    };
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("module.contract"),text).unwrap();
    let r=root.to_str().unwrap();
    let io=|op:&str,p:&Path|perform(op,p.to_str().unwrap(),local::mac_framework_alias);
    let sample=|t:Target,skip:&[&str]|{
        let dir=root.join(t.as_str());
        let mut log=vec![];
        let mut pending=vec![("test",dir.clone())];
        while let Some((op,path))=pending.pop() {
            let completion=io(op,&path);
            if log.len()<3 {
                vector("source_files",(r,t,&log).ms_bytes(),Err(format!("{op}:{}",path.display())));
            }
            match op {
                "test"|"have" if completion.1==8=>pending.push(("stat",path.clone())),
                "stat" if completion.1==2=>pending.push(("list",path.clone())),
                "stat" if completion.1==3 && t==Target::Macos && path.starts_with(dir.join("Frameworks/macosx"))=>{
                    pending.push(("alia",path.clone()));
                }
                "list"=>{
                    if path==dir && t.is_apple(){pending.push(("have",app.join("modules/Package.resolved")));}
                    for (name,_) in completion.3.iter().rev(){
                        let path=path.join(name.as_ref().unwrap());
                        if !skip.iter().any(|s|path.ends_with(s)){pending.push(("stat",path));}
                    }
                }
                _=>{}
            }
            log.push(completion);
        }
        let mut consulted=BTreeSet::new();
        let expected=file_reference::source_files(&root,t,&mut consulted);
        let mut result=vec![];
        for name in expected.clone().unwrap_or_default(){
            result.push((root.join(&name),0,format!("p{name}")));
            consulted.insert(root.join(name));
        }
        for p in consulted {result.push((p.clone(),1,format!("c{}",p.display())));}
        result.sort_by(|a,b| (a.0.as_os_str(),a.1).cmp(&(b.0.as_os_str(),b.1)));
        let error=expected.clone().err();
        vector("source_files",(r,t,&log).ms_bytes(),Ok(fields(std::iter::once(error.clone().unwrap_or_default()).chain(result.into_iter().map(|v|v.2)))));
        (t,error,expected.unwrap_or_default())
    };
    let interface=local::interface(&app,id).unwrap();
    let assemble=|targets:&[Target],scans:Vec<(Target,Option<String>,Vec<String>)>|{
        let mut schema=interface.clone();
        schema.providers[0].targets.clear();
        let expected=file_reference::add_sources(&root,targets,&mut schema,&mut BTreeSet::new());
        vector("add_sources",(&interface,targets,&scans).ms_bytes(),expected.clone().map(|_|serde_json::to_string(&schema).unwrap()));
        if targets.len()==1 && expected.is_ok() {
            vector("load",(&schema,targets[0]).ms_bytes(),local::load(&app,id,targets[0]).map(|m|{assert_eq!(m,schema);String::new()}));
        }
        schema
    };
    let none=sample(Target::Web,&[]);
    assemble(&[Target::Web],vec![none]);
    vector("add_sources",(&interface,&Target::ALL[..],Vec::<String>::new()).ms_bytes(),Err("scan:0".into()));
    for f in ["ios/Z.swift","ios/A.swift","ios/SDK/Camera/Sources/Camera.swift","ios/SDK/.build/junk","ios/SDK/.swiftpm/config",
              "web/index.mjs","web/lib/other.js","web/node_modules/x.js","web/.git/config",
              "android/Reader.kt","android/Library.jar","android/Camera.aar","android/AndroidManifest.xml","android/SDK/build.gradle.kts",
              "android/SDK/gradle.lockfile","android/SDK/gradle/verification-metadata.xml","android/SDK/src/main/java/app/Decoder.java",
              "android/SDK/.gradle/lock","android/SDK/build/outputs/classes.jar","android/SDK/src/main/java/com/build/Decoder.java"] {put(f);}
    fs::write(app.join("modules/Package.resolved"),"{}").unwrap();
    let ios=sample(Target::Ios,&[".build",".swiftpm"]);
    let web=sample(Target::Web,&["node_modules",".git"]);
    let android=sample(Target::Android,&["SDK/build",".gradle"]);
    for item in [&ios,&web,&android]{assemble(&[item.0],vec![item.clone()]);}
    let all=|web|{
        let scans=vec![ios.clone(),sample(Target::Macos,&[]),sample(Target::Tvos,&[]),android.clone(),web,sample(Target::Linux,&[]),sample(Target::Windows,&[])];
        let schema=assemble(&Target::ALL,scans);
        let defaults=reference::read(text,id).unwrap().0.defaults;
        vector("declaration",(schema,BTreeMap::<String,String>::new(),defaults).ms_bytes(),local::declaration(&app,id));
    };
    all(web);
    put("web/index.ts");
    let ambiguous=sample(Target::Web,&["node_modules",".git"]);
    assemble(&[Target::Web],vec![ambiguous.clone()]);
    all(ambiguous);
    fs::remove_dir_all(root.join("web")).unwrap();
    fs::create_dir(root.join("web")).unwrap();
    symlink(app.join("app.json"),root.join("web/index.mjs")).unwrap();
    sample(Target::Web,&[]);
    fs::remove_file(root.join("web/index.mjs")).unwrap();
    fs::create_dir(root.join("web/index.mjs")).unwrap();
    sample(Target::Web,&[]);
    fs::remove_dir_all(root.join("web")).unwrap();
    let deep=root.join("web").join("a/".repeat(63));
    fs::create_dir_all(&deep).unwrap();
    fs::write(deep.join("x"),"").unwrap();
    assert!(sample(Target::Web,&[]).1.is_none());
    fs::create_dir(deep.join("a")).unwrap();
    fs::write(deep.join("a/y"),"").unwrap();
    assert!(sample(Target::Web,&[]).1.unwrap().contains("too deep"));
    let framework=root.join("macos/Frameworks/macosx/Camera.framework");
    for key in ["A","B"]{
        let version=framework.join("Versions").join(key);
        fs::create_dir_all(version.join("Resources")).unwrap();
        fs::write(version.join("Camera"),"image").unwrap();
    }
    let versions=framework.join("Versions");
    let current=versions.join("Current");
    let alias=|p:&Path,ops:Vec<(&str,&Path)>|{
        let mut log:Vec<Completion>=vec![];
        let name=p.to_str().unwrap();
        for (op,path) in ops{
            if log.is_empty(){vector("mac_framework_alias",(name,&log).ms_bytes(),Err(format!("{op}:{}",path.display())));}
            log.push(io(op,path));
        }
        vector("mac_framework_alias",(name,log).ms_bytes(),local::mac_framework_alias(p).map(|v|v.into_os_string().into_string().unwrap()));
    };
    for key in ["B","Missing","../../..","../Versions/A","A"]{
        symlink(key,&current).unwrap();
        let physical=versions.join(key);
        let mut ops=vec![("stat",versions.as_path()),("link",current.as_path())];
        if !key.contains('/') {ops.push(("stat",&physical));}
        alias(&current,ops);
        assert_eq!(sample(Target::Macos,&[]).1.is_none(),matches!(key,"A"|"B"));
        if key!="A" {fs::remove_file(&current).unwrap();}
    }
    let physical=versions.join("A");
    for (name,dest) in [("Camera","Versions/Current/Camera"),("Resources","Versions/Current/Resources"),("Camera","Versions/A/Camera")]{
        let path=framework.join(name);
        symlink(dest,&path).unwrap();
        let file=physical.join(name);
        let mut ops=vec![("stat",versions.as_path()),("link",current.as_path()),("stat",physical.as_path()),("link",path.as_path())];
        if dest.contains("Current"){ops.push(("stat",&file));}
        alias(&path,ops);
        assert_eq!(sample(Target::Macos,&[]).1.is_none(),dest.contains("Current"));
        fs::remove_file(path).unwrap();
    }
    for p in [&current,&physical,&versions.join("Missing"),&root.join("module.contract")]{
        vector("child",io("stat",p).ms_bytes(),file_reference::child(p.parent().unwrap(),p.file_name().unwrap().to_str().unwrap()).map(|_|String::new()));
    }
    fs::remove_dir_all(app).unwrap();
}
#[path="harvest/mod.rs"] mod harvest;
fn capture_vector(job:&str,src:Vec<u8>,answer:Result<String,String>){
    use std::sync::{Mutex,OnceLock};
    static SEEN:OnceLock<Mutex<BTreeSet<(String,Vec<u8>)>>>=OnceLock::new();
    if SEEN.get_or_init(Default::default).lock().unwrap().insert((job.to_string(),src.clone())){
        vector(job,src,answer);
    }
}
fn local_inputs(){
    harvest::run_tests();
    harvest::release::pin_cases();
    let app=std::env::temp_dir().join("record-cases");
    std::fs::create_dir(&app).unwrap();
    std::fs::write(app.join("app.json"),r#"{"packages":["local/one","local/two"]}"#).unwrap();
    for name in ["one","two"]{
        let dir=app.join("modules").join(name);
        std::fs::create_dir_all(dir.join("ios")).unwrap();
        std::fs::write(dir.join("module.contract"),format!("module:\n  value {name}: boolean\n")).unwrap();
        std::fs::write(dir.join("ios/Source.swift"),name).unwrap();
    }
    for ids in [&[][..],&["local/one","local/two"],&["local/two","local/one"]]{
        harvest::release::capture(&app,Target::Ios,"shop",ids).unwrap();
    }
    assert!(harvest::release::capture(&app,Target::Web,"shop",&["local/one"]).is_err());
    std::fs::remove_dir_all(app).unwrap();
    let groups=(vec![("b","local/second"),("a","local/removed"),("c","another")],vec![("a","third"),("d","local/first")],vec![("e","local/second")]);
    let empty=(vec![("a","local/old")],vec![("a","external")],Vec::<(&str,&str)>::new());
    for plan in [&groups,&empty]{
        let mut actual=exact_plan::Plan::default();
        for &(key,pkg) in plan.0.iter().chain(&plan.1).chain(&plan.2){actual.add_view("tag",(key,pkg),true,&[],"");}
        let map=actual.package_extensions();
        let packages=map.into_values().filter(|v|v.starts_with("local/")).collect::<BTreeSet<_>>();
        for raw in [r#"{"app":{"id":"shop"},"id":"fallback"}"#,r#"{"id":"flat"}"#,"{}"] {
            let doc:Value=serde_json::from_str(raw).unwrap();
            let expected=doc["app"]["id"].as_str().or_else(||doc["id"].as_str())
                .map(|id|fields(std::iter::once(id.to_string()).chain(packages.iter().map(|p|p.to_string()))))
                .ok_or_else(||"local modules need an app.id for a release".to_string());
            vector("inspect",(plan,raw).ms_bytes(),expected.clone());
            vector("release",(plan,raw).ms_bytes(),if packages.is_empty(){Ok(String::new())}else{expected});
        }
    }
}

fn public_items(){
    use DistributionProfile::*;
    for t in Target::ALL{vector("target_as_str",t.ms_bytes(),Ok(t.as_str().into()));}
    for p in [Direct,AppStore,Play,Enterprise,AppDrop,MicrosoftStore,Flatpak]{
        vector("distribution_profile_as_str",p.ms_bytes(),Ok(p.as_str().into()));
    }
    for (a,b) in [("local/media","camera"),("",""),("é","\n🪐")]{
        let key=ResourceKey::new(a,b);
        vector("resource_key_new",(a,b).ms_bytes(),Ok(fields([key.package_id,key.resource_name])));
        let e=SchemaError{code:"module.schema.invalid",path:a.into(),message:b.into(),fix:"change".into()};
        vector("schema_error_display",(e.code,&e.path,&e.message,&e.fix).ms_bytes(),Ok(e.to_string()));
    }
}

fn malformed_cases(){
    let app=std::env::temp_dir().join("bad-manifest");
    std::fs::create_dir(&app).unwrap();
    let id="local/scanner";
    let grants=vec![GrantSpec::Capability{name:"media.camera".into()}];
    let names=vec!["CAMERA".to_owned()];
    let mut schema=sample_media_schema();
    for raw in [b"".as_slice(),b"{",b"[",b"\"",b"0 1",b"{\n  \"app\" }",b"[1,]",b"{\"a\":1,}",b"{1}",
                b"1e500",b"-",b"[1 2]",b"{\"a\":true \"b\":5}",b"\"\\uD800\"",b"\"\\x\"",b"true\n!",b"\"\xff\"",b"\"bad\nchar\""]{
        std::fs::write(app.join("app.json"),raw).unwrap();
        let raw=rows::Raw(raw);
        vector("protocol_routes",raw.ms_bytes(),Err(local::protocol_routes(&app).unwrap_err()));
        vector("apple_access",(id,Target::Ios,&grants,&raw).ms_bytes(),Err(local::apple_access(&app,id,Target::Ios,&grants).err().unwrap()));
        vector("android_permissions",(&schema.package_id,&schema.slices,&names,&raw).ms_bytes(),Err(local::android_permissions(&app,&mut schema,&names).unwrap_err()));
        vector("interface",("/app",id,&raw,Vec::<String>::new()).ms_bytes(),Err(local::interface(&app,id).unwrap_err()));
    }
    std::fs::remove_dir_all(app).unwrap();
}

fn toml_cases() {
    fn check(raw:&str) {
        let schema=ModuleSchema::from_toml(raw);
        let protocol=ProtocolSchema::from_toml(raw);
        vector("module_schema_from_toml",raw,schema.map(|v|serde_json::to_string(&v).unwrap()));
        vector("protocol_schema_from_toml",raw,protocol.map(|v|serde_json::to_string(&v).unwrap()));
    }
    // U+0100 ends in 0x80, U+013F in 0xBF. Carets count bytes.
    for bad in ["A","Ā","Ŀ","က","😀","AĀĿ😀"] {
        check(&format!("slices='{bad}'\n"));
        check(&format!("response_predicates='{bad}'\n"));
    }
    for bad in ["kind='bad'\npackage_id=1", "package_id=1\nkind='bad'", "slices=1\nproviders=false", "providers=false\nslices=1",
                "slices=1\r\n", "slices=1\npackage_id=2", "package_id=2\nslices=1",
                "slices=1\nkind='bad'", "kind='bad'\nslices=1", "slices=[]\nproviders=[{targets=7}]",
                "slices=[{operations=5}]", "slices=[{name='Ā',operations=5}]", "slices=[{name='Ā',operations=5}]\r\n"] {
        check(bad);
    }
    for n in ["0","1","4294967294","4294967295","4294967296","-1","9223372036854775807",
              "9223372036854775808","18446744073709551615","18446744073709551616"] {
        for (kind,field) in [("string","max_bytes"),("list","item={kind='int'},max_len"),
                             ("int","min"),("float","max")] {
            check(&format!("package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n\
                [[shapes]]\nname='Choice'\nfields=[{{name='amount',type={{kind='{kind}',{field}={n}}}}}]\n"));
        }
    }
    // Exercise ModuleSchema directly, including serde error spans.
    let module_case=|raw:&str| vector("module_schema_from_toml",raw,
        ModuleSchema::from_toml(raw).map(|v|serde_json::to_string(&v).unwrap()));
    let prefix="package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    for field in ["doc", "version", "operations", "streams", "allowed_profiles", "shapes", "enums", "activation_roots", "published_values", "views", "coordinators", "response_predicates"] {
        for value in ["1", "false", "\"a\"", "[]", "{}", "[{}]", "[1]", "[true]", "[\"q\"]", "1.0"] {
            module_case(&format!("{prefix}{field}={value}\n"));
        }
    }
    for raw in [
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname=1\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation=true\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='other'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop=42\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='bad'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='request-field'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=false}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=true\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=1\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=[]\n",
        "x=[1,2,]",
        "x=1 2",
        "x=+_1",
        "x=.",
        "[a.b]\n[a]\n",
        "x = \"abc\n",
        "x = [\n1\n2]",
        "x = [true false]",
        "a=1\na.b=2",
        "key = @a",
        "x = [ { a = 1, a = 2 } ]",
        "a.b = 1\na.b = 2",
        "x = { a = b }",
        "x = { \"unterminated }",
        "x = { a = }",
        "x = [1, x]",
        "x = [\n   @\n]",
        "[[foo]]\na = 1\n[foo]",
        "a.b=1\n[a.b]",
        "x=2024-02-30",
        "x=\"a\"y",
        "x=9_223_372_036_854_775_808\ny=-9223372036854775809",
        "x=18446744073709551615\ndoc=18446744073709551616",
        "a=true\na.b=2",
        "a=\"a\"\na.b=2",
        "a=[]\na.b=2",
        "a=1.0\na.b=2",
        "a={a=2}\na.b=2",
        "a=1979-05-27\na.b=2",
        "x=9223372036854775808\n",
        "x=18446744073709551617\n",
        "x=1e8888\n",
        "x=\"a\\xGG\"\n",
        "x=\"a\\u0\"\n",
        "x=\"a\\u{00e9}\"\n",
        "x=1.2.3\n",
        "x=tru\n",
        "x=fals\n",
        "x=t\n",
        "x=abc def\n",
        "x=[[\n",
        "foo=\"a\"\nfoo=\"b\"\n",
        "x = { a = 1, a = 2 }\n",
        "x=[1\n",
        "x=0x\n",
        "x=0o\n",
        "x=0xfG\n",
        "x=0b10q\n",
        "x=0z1\n",
        "[@foo]\n",
        "[[a]\n\n",
        "x=\"\\q\"\n",
        "x=\"a\\\n",
        "x=1 # comment\n",
        "x=1.0e+\n",
        "x=NaN\n",
        "x=1 2\n",
        "x=0b_101\n",
        "x=0o9\n",
        "x=0xG\n",
        "x=0_x1\n",
        "x=2024-02-30\n",
        "x=2024-13-01\n",
        "x=25:00:00\n",
        "x=12:12:66\n",
        "x=\n",
        "x=\"#\n",
        "x=true\nx=false\n",
        "a.b=1\na.b=2\n",
        "x={foo=false}\n[x]\n",
        "x=1\ny=2\nx=3\n",
        "[a]\nb=1\n[a]\nc=2\n",
        "version=9223372036854775808\n",
        "doc=9223372036854775809\n",
        "doc=12:44:23\n",
        "kind=42\n",
        "allowed_profiles=[{direct={}}]\n",
        "allowed_profiles=[{x=1,y=2}]\n",
        "allowed_profiles=[{x=1}]\n",
        "allowed_profiles=[{direct=1}]\n",
        "operations=[{name=\"run\",\"slice\"=\"main\",affinity=\"background\"}]\n",
        "version=18446744073709551616",
        "version=-9223372036854775809",
        "version=-170141183460469231731687303715884105729",
        "version=+9_223_372_036_854_775_808",
        "version=0xFFFFFFFFFFFFFFFF",
        "version=999999999999999999999999999999999999999999999999",
        "x=999999999999999999999999999999999999999999",
        "x=340282366920938463463374607431768211455",
        "doc=340282366920938463463374607431768211455",
        "allowed_profiles=[{direct=[1]}]",
        "allowed_profiles=[{direct={}}]",
        "allowed_profiles=[{direct=1979-05-27}]",
        "allowed_profiles=[{direct=true}]",
        "allowed_profiles=[{direct=\"a\"}]",
        "allowed_profiles=[{direct=[]}]",
        "allowed_profiles=[{direct=1.0}]",
        "allowed_profiles=[{direct={a=2}}]",
    ] { module_case(&format!("{prefix}{raw}")); }
    for raw in [
        "key",
        "a = ",
        "@x = 1",
        "x == true",
        "x=+",
        "x=.1",
        "x=01",
        "x=1.",
        "x=1e",
        "x=0xGG",
        "x=0o9",
        "x=true false",
        "x=\"x\" abc",
        "x=\"abc",
        "x=\"\\q\"",
        "x='a",
        "x=[1,2",
        "x=[1 2]",
        "x={a=1",
        "x={a=1 b=2}",
        "[section",
        "[[section]",
        "[x]\n[x]\n",
        "x=1\nx=2\n",
        "x=1\n[x]\n",
        "x=9223372036854775808",
        "x=falsee",
        "x = # blah",
        "x =\n",
        "x=\"\\uD800\"",
        "x=0b2",
        "x=0b",
        "x=00.5",
        "x=03:88:01",
        "x=\"\"\"a",
        "[ ]",
        "[[ ]]",
        "x=]",
        "x=,",
        "x=[,]",
        "x={=1}",
        "x=[1,,]",
        "x=0x10__20",
    ] { module_case(raw); }
    // Exercise ProtocolSchema directly, including serde error spans.
    let protocol_case=|raw:&str| vector("protocol_schema_from_toml",raw,
        ProtocolSchema::from_toml(raw).map(|v|serde_json::to_string(&v).unwrap()));
    let prefix="package_id='local/demo'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    for field in ["doc", "version", "operations", "streams", "allowed_profiles", "shapes", "enums", "activation_roots", "published_values", "views", "coordinators", "response_predicates"] {
        for value in ["1", "false", "\"a\"", "[]", "{}", "[{}]", "[1]", "[true]", "[\"q\"]", "1.0"] {
            protocol_case(&format!("{prefix}{field}={value}\n"));
        }
    }
    for raw in [
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname=1\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation=true\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='other'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop=42\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='bad'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='request-field'}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=false}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=true\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs={}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=1\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop='eq'\nrhs=[]\n",
        "x=9223372036854775808\n",
        "version=9223372036854775808\n",
        "doc=9223372036854775809\n",
        "doc=12:44:23\n",
        "x=1e8888\n",
        "kind=42\n",
        "allowed_profiles=[{direct={}}]\n",
        "allowed_profiles=[{x=1,y=2}]\n",
        "allowed_profiles=[{x=1}]\n",
        "allowed_profiles=[{direct=1}]\n",
        "operations=[{name=\"run\",\"slice\"=\"main\",affinity=\"background\"}]\n",
        "version=18446744073709551616",
        "version=-9223372036854775809",
        "version=-170141183460469231731687303715884105729",
        "version=+9_223_372_036_854_775_808",
        "version=0xFFFFFFFFFFFFFFFF",
        "version=999999999999999999999999999999999999999999999999",
        "x=999999999999999999999999999999999999999999",
        "x=340282366920938463463374607431768211455",
        "doc=340282366920938463463374607431768211455",
        "allowed_profiles=[{direct=[1]}]",
        "allowed_profiles=[{direct={}}]",
        "allowed_profiles=[{direct=1979-05-27}]",
        "allowed_profiles=[{direct=true}]",
        "allowed_profiles=[{direct=\"a\"}]",
        "allowed_profiles=[{direct=[]}]",
        "allowed_profiles=[{direct=1.0}]",
        "allowed_profiles=[{direct={a=2}}]",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=true}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=[]}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"int-lit\",value=\"x\"}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"int-lit\",value=9223372036854775808}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"str-lit\",value=1}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind=\"int-lit\",value=18446744073709551616}\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=[1]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop={eq={}}\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop={eq=2}\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop={}\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs={kind='int-lit',value=1}\nop=[]\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit',1]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit']\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['bad']\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit',1,2]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
        "[[response_predicates]]\nname='p'\noperation='op'\nlhs=['int-lit',false]\nop='eq'\nrhs={kind='bool-lit',value=true}\n",
    ] { protocol_case(&format!("{prefix}{raw}")); }
    for raw in [
        "response_predicates=1\n",
        "package_id=1\nresponse_predicates=1\n",
    ] { protocol_case(raw); }
    for raw in ["", "kind='app-local'\n","package_id='local/scan'\n", "package_id='x'\nkind='bad'",
        "package_id='x'\nkind='app-local'\nslices=[]\nproviders=[]\n",
        "package_id='x'\nkind='app-local'\nslices=[]\nproviders=[]\n[[operations]]\nname='go'\n",
        "junk","x = ","[[bad","package_id='x'\npackage_id='y'\n","package_id=2\n","#hello\n"] {check(raw);}
    check(r#"package_id="local/foo"
kind="app-local"
providers=[]
slices=[]
doc="""camera \
    preview"""
"#);
    check(r#"# local module with nested rows
package_id = "local/\u0073canner"
kind = 'app-local'
doc = """A multi-line
document"""
version="1.0"
allowed_profiles = [ 'direct', # comment
  "app-drop", ]
[[shapes]]
name = "Result"
fields = [{name="value", type={kind="list",item={kind="named",name="Code"}}}]
[[slices]]
name = "core"
grants = [{kind="capability",name="media.camera"}]
[[providers]]
name = "default"
default_for_targets = ['ios']
[[providers.targets]]
target = 'ios'
supported = true
binding = "path.swift"
[[operations]]
name="scan"
slice="core"
affinity="main"
result={kind="unit"}
[[streams]]
name="scans"
slice="core"
item.kind="string"
contract.kind="latest-value"
[[response_predicates]]
name="ok"
operation="scan"
lhs={kind="request-field",field="count"}
rhs={kind="int-lit",value=1_024}
op="le"
"#);
    for text in ["package_id='local/foo'\nkind='app-local'\nslices=[]\nproviders=[]\n", "package_id='x'\nkind='app-local'\nproviders=[]\nslices=[{name='core'}]\n[[streams]]\nname='go'\nslice='core'\nitem={kind='bytes'}\ncontract={kind='lossless',capacity=0xff}\n","foo = true\n","package_id='x'\nkind=\"invalid\"\nslices=[]\nproviders=[]\n", "package_id='x'\nkind='app-local'\nslices=[1]\nproviders=[]\n"]{check(text);}
    for field in [
        "when=2024-02-29 12:30:45Z","limits=[0o123,0b100,0xff]","x=1__2",
        "x=0x_2","x=0b102","x=1_","x=01","x=+_2","x=bogus","x='abc","x=1,","x='abc' z=3",
        "doc=false","version=5.2","operations='x'","operations=false",
        "operations=[true]","operations=[{}]","allowed_profiles=['other']",
        "shapes=1","enums={}",
    ] {
        check(&format!("package_id='local/foo'\nkind='app-local'\nslices=[]\n{field}\nproviders=[]\n"));
    }
    for schema in [sample_media_schema(),sample_maps_schema(),two_slice_schema(),sample_schema()] {
        let text=toml::to_string(&schema).unwrap();
        assert_eq!(schema,ModuleSchema::from_toml(&text).unwrap());
        check(&text);
    }
}
