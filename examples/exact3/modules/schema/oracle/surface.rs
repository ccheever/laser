// Graphs constructed through the plan API exercise the public release
// boundary, including empty selections. Compare the full byte streams.
use exact_module_schema::*;
include!("inputs.inc");
fn main(){
    public_entries();
    let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let app=std::env::temp_dir().join(format!("surface-{}-{nonce}",std::process::id()));
    std::fs::create_dir(&app).unwrap();
    let mut plan=exact_plan::Plan::default();
    assert!(local::release(&app,&plan,Target::Ios).unwrap().is_none());
    std::fs::write(app.join("app.json"),r#"{"app":{"id":"shop"},"packages":["local/one","local/two"]}"#).unwrap();
    for name in ["two","one"]{
        let dir=app.join("modules").join(name);
        std::fs::create_dir_all(dir.join("ios")).unwrap();
        std::fs::write(dir.join("module.contract"),format!("module:\n  value {name}: boolean\n")).unwrap();
        std::fs::write(dir.join("ios/Source.swift"),name).unwrap();
    }
    for (key,pkg) in [("init","external"),("one","local/one"),("two","local/two"),("two","external")] {
        plan.add_view("app-view",(key,pkg),true,&[],"");
        let inspection=local::inspect(&app,&plan,Target::Ios).unwrap();
        println!("{}",serde_json::to_string(&inspection).unwrap());
        let release=local::release(&app,&plan,Target::Ios).unwrap();
        println!("{}",serde_json::to_string(&release).unwrap());
    }
    let toml="package_id='local/one'\nkind='app-local'\nslices=[]\nproviders=[]\n";
    for text in [toml,"","kind='app-local'","package_id='x'\nkind='bogus'"] {
        println!("{}",serde_json::to_string(&ModuleSchema::from_toml(text)).unwrap());
        println!("{}",serde_json::to_string(&ProtocolSchema::from_toml(text)).unwrap());
    }
    let reversed="</application><application>";
    let panics=std::panic::catch_unwind(||android::assemble_android_manifest(reversed,[])).is_err();
    assert!(panics);
    println!("{panics}");
    let bad=BundleContribution::AndroidManifestFragment{path:"bad.xml".into(),xml:"".into()};
    println!("{}",android::assemble_android_manifest(reversed,[&bad]).unwrap_err());
    for (lo,hi) in [("inf","-inf"), ("nan","-inf"), ("-nan","+nan"), ("+inf","nan"), ("-0.0","0.0")] {
        let src=audit_float(lo,hi);
        let res=std::panic::catch_unwind(||{
            for m in [ModuleSchema::from_toml(&src).unwrap(),ProtocolSchema::from_toml(&src).unwrap().schema] {
                let TypeRef::Float{min:Some(a),max:Some(b)}=m.published_values[0].ty else{panic!()};
                for (n,t) in [(a,lo),(b,hi)] {
                    let x=t.parse::<f64>().unwrap();
                    assert!(x.is_nan() && n.is_nan() || x.to_bits()==n.to_bits());
                }
            }
        });
        res.unwrap();
        println!("float {lo} {hi} ok");
    }
    // The resolver has no reason to construct Rust schemas or nodes.
    // In this process the adapter's Lease::unpack will fail if called.
    std::env::set_var("SCHEMA_REQUIRE_LEASE","1");
    let published=toml::to_string(&sample_media_schema()).unwrap();
    println!("pinned {:?}",pinned_declaration(&published).unwrap());
    println!("invalid pinned {:?}",pinned_declaration("bad").unwrap_err());
    let one=app.join("modules/one/module.contract");
    let two=app.join("modules/two/module.contract");
    std::fs::write(&two,"type Entry = { name: string }\nmodule:\n  value active: boolean\n").unwrap();
    std::fs::write(&one,"use Entry from \"local/two\"\nmodule:\n  value item: Entry\n  view test-panel:\n    prop enabled: boolean = false\n    prop title: string = \"hello\"\n").unwrap();
    println!("leased {}",local::declaration(&app,"local/one").unwrap().replace('\n'," "));
    let paths=local::inputs(&app,"local/one").unwrap();
    assert!(paths.contains(&two.canonicalize().unwrap()));
    println!("inputs {:?}",paths.iter().map(|p|p.strip_prefix(app.canonicalize().unwrap()).unwrap()).collect::<Vec<_>>());
    std::fs::write(&two,"module:\n  value active: boolean\n").unwrap();
    println!("missing {}",local::declaration(&app,"local/one").unwrap_err().replace(app.canonicalize().unwrap().to_str().unwrap(),"<app>"));
    std::env::remove_var("SCHEMA_REQUIRE_LEASE");
    for (index,src) in audit_depth().into_iter().enumerate(){
        std::fs::write(app.join("modules/one/module.contract"),src).unwrap();
        let res=std::panic::catch_unwind(||local::interface(&app,"local/one"));
        let result=res.unwrap().map(|m|serde_json::to_string(&m).unwrap())
            .map_err(|e|e.replace(app.to_str().unwrap(),"<app>"));
        println!("depth {index} {result:?}");
    }
    std::fs::remove_dir_all(app).unwrap();
}

include!("surface_fixtures.inc");
include!("surface_private.inc");

fn public_entries() {
    use closure::{ArtifactKind, ClosureError, EmbedMode, SymbolRef};
    let schema = sample_media_schema();
    let target = Target::Ios;
    let slice = &schema.slices[0];
    let provider = &schema.providers[0];
    let op = &schema.operations[0];
    println!("{}", schema_wire(&schema));
    println!("{:?}", schema.default_provider(target));
    println!("{:?}", schema.provider(&provider.name));
    println!("{:?}", schema.slice(&slice.name));
    println!("{:?}", slice.adapter_sources(target));
    let mut with_sources=slice.clone();
    with_sources.contributions.push(BundleContribution::AdapterSources {
        target,paths:vec!["ios/Provider.swift".to_owned()]
    });
    println!("{:?}",with_sources.adapter_sources(target));
    let mut refused=provider.targets[0].clone();
    refused.supported=false;
    refused.refusal_reason=Some("unavailable".into());
    println!("{:?}",refused.refusal_for_slice(&slice.name));
    println!("{:?}", provider.targets[0].refusal_for_slice(&slice.name));
    println!("{:?}", effective_resources(&schema, op));
    println!("{:?}", export::package_short_name("@exact//x"));
    println!("{:?}", export::package_short_name("@exact/media"));
    println!("{:?}", export::type_string(&TypeRef::Bool, &Default::default()));
    println!("{}", codegen::swift_type(&TypeRef::Bool, true));
    // Cross loan boundaries within a word, on a separator and inside UTF-8.
    for suffix in ["lower", "-lower", "🍎lower"] {
        let text = "a".repeat(65535) + suffix + &"b".repeat(131072);
        let result = codegen::pascal_slug(&text);
        println!("{} {} {}",result.len(), &result[65532..65542],
                 result[65542..].bytes().all(|c| c == b'b'));
    }
    println!("{}", codegen::pascal_slug("scan-demo"));
    println!("{}", local::view_tag("local/scan", "camera-view"));
    println!("{} {}", valid_scheme("scan+demo"), valid_scheme("3bad"));
    println!("{} {}", target.is_apple(), DistributionProfile::Direct.as_str());
    println!("{}", ArtifactKind::MainExecutable.as_str());
    let embed = EmbedMode::Standalone;
    println!("{} {:?}", embed.swift_module_alias(), embed.xcframework_name());
    println!("{:?}", EmbedMode::EmbedSingleAbi.xcframework_name());
    let symbol = SymbolRef::Operation{package_id:schema.package_id.clone(),name:op.name.clone()};
    println!("{} {} {}", symbol.kind_tag(), symbol.package_id(), symbol.symbol_name());
    println!("{}", ClosureError{code:"check",subject:"scan".into(),message:"err".into(),fix:"fix".into()});
    println!("{}", SchemaError{code:"check",path:"scan".into(),message:"err".into(),fix:"fix".into()});
    let pred = ResponsePredicate{name:"size".into(),operation:op.name.clone(),lhs:PredicateTerm::IntLit{value:1},
        op:PredicateOp::Le, rhs:PredicateTerm::IntLit{value:2},admission:true};
    println!("{}", evaluate_response_predicate(&pred,&Default::default(),&serde_json::Value::Null));
    let protocol=ProtocolSchema{schema,response_predicates:vec![pred]};
    println!("{:?}",protocol.validate());
    println!("{:?}",protocol.predicates_for(&symbol.symbol_name()));
}
