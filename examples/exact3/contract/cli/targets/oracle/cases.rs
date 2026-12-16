// Inputs for branches not covered by the two integration modules.
#[test]
fn targets_boundaries() {
    use crate::preflight::{check_packages, Issues, PackageRequirements, PackageUse, ModuleRequirements};
    use serde_json::json;
    use std::path::Path;
    let module = ModuleRequirements::read(&json!({
        "name":"demo/pkg~",
        "operations":[
            {"name":"go","slice":"b","grants":[{"kind":"capability","name":"media.camera"}]},
            {"name":"stop","slice":"b","grants":[{"kind":"url-origin","capability":"net","arg":"url"}]},
            {"name":"load","slice":"a","grants":[{"kind":"path-prefix","capability":"fs","arg":"path"}]}
        ],
        "config":{"web":{"api":{"type":"env","required":true,"missing":"no-api"},
                         "x":{"type":"string","required":true},"q":{"type":"integer"},
                         "b":{"type":"boolean"},"d":{"type":"object"},"n":{"type":"number"},
                         "a":{"type":"array"},"f":{"type":"bool"},"u":{"type":"other"}},
                  "ios":{"api":{"type":"env","required":true}}},
        "targetRefusals":{"web":"not here","zos":"unknown"},
        "slices":{"b":{"targetRefusals":{"android":"not there","web":"blocked"},
                        "grants":[{"kind":"capability","name":"media.camera"}],
                        "requiredConfigKeys":["to/ken~"],"usageDescriptions":["camera"],
                        "androidPermissions":["camera"]},
                  "a":{"requiredConfigKeys":["password"]}},
        "targetRequirements":{"web":{"requiredConfigKeys":["auth"]}}
    })).unwrap();
    let module = PackageRequirements::Module(module);
    let interface = PackageRequirements::interface(&json!({
        "names":[{"source":"go","grants":["a","b"]}]
    })).unwrap();
    let package = |metadata| PackageUse {
        name: "demo/pkg~", metadata: Some(metadata),
        operations: ["go","stop","load"].into_iter().collect(),
    };
    for key in ["", "local/one", "a~b~1/", "É/山", "\0~", "/~"] {
        crate::targets_trace::record("segment",key.as_bytes(),crate::preflight::segment(key).as_bytes());
    }
    let mut seed = 0x7d12ba41u32;
    for i in 0..18 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut value = json!({"config":{"demo/pkg~":{"to/ken~":"\u{2003}", "Password":"bad", "xyz":"foo"},
                                         "Demo/pkg~":{},"wrong":{}},
                              "permissions":{"camera":" "},"apple":{"permissions":{"camera":null}}});
        value["packages"] = match i % 6 {
            0 => json!(["x","local/Invalid","x","demo/pkg~",null]),
            1 => json!({"demo/pkg~":{"web":{"api":{"env":" "},"x":"","b":1,"d":false,
                        "q":3.5,"n":true,"a":"s","f":[],"u":5,"X~":true,"API":"ok"}}}),
            2 => json!({"demo/pkg~":{"web":{"api":{"env":"OK"},"q":-2,"x":"ok","n":2.5,"a":[],
                "d":{},"b":true,"f":false,"u":null},"other":{"what":42}}}),
            3 => json!({"z":{},"local/ok":{},"local/0":{},"local/\"q":{}}),
            4 => json!(["local/one"]),
            _ => Value::Null,
        };
        if seed & 1 != 0 { value["grants"]=json!(["b","media.camera"]); }
        if seed & 2 != 0 { value["host"]=json!({"web":null,"android":{},"tvos":{}}); }
        let target = [None, Some("ios"),Some("android"),Some("web"),Some("zos")][i%5];
        let manifest = crate::Manifest {json:value,id:String::new(),name:String::new(),declared:true};
        let mut out = vec![];
        check_packages(&mut Issues::new(Path::new("app.json"), &mut out), &manifest, target,
            &[package(&module)], &[package(&interface)], seed&4!=0);
    }
    for config in [json!({"demo/pkg~":{"to/kn~":"bad"}}),json!({})] {
        let manifest = crate::Manifest {
            json:json!({"packages":["demo/pkg~"], "config":config}),id:String::new(),name:String::new(),declared:true
        };
        let mut out = vec![];
        check_packages(&mut Issues::new(Path::new("app.json"), &mut out), &manifest, Some("linux"),
            &[PackageUse{name:"demo/pkg~", metadata:Some(&module),operations:BTreeSet::new()}], &[], true);
    }
    for path in ["", "/", "a/", "a//b", ".", "..", "../..", "../../a", "./a", "a/..", "a\\b", "a:b", "a\0b", "a.b/ok", "a/Å"] {
        for parents in [false, true] {
            let _ = portable_relative(path, parents);
        }
    }
}

#[test]
fn targets_mixed_slices() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/preflight/app.contract");
    let (mut plan,map) = crate::compile_path_all(&file,true).unwrap();
    let template = plan.modules[0].clone();
    plan.modules.clear();
    for req in ["legacy", "schema:", "schema:alpha:x", "schema:beta:x", "schema:alpha:x", "schema:alpha:y", "schema::", "schema:a:b:c"] {
        let mut row = template.clone();
        row.request=StrId(plan.strings.len() as u32);
        plan.strings.push(req);
        plan.modules.push(row);
    }
    let _ = reached_module_slices(&plan);
    for mode in 0..6 {
        let _ = check_target_with(&plan,"web",map.as_ref().map(|m|m.parts().1),&file,|name,_| match mode {
            0 => None,
            1 => Some(json!({"name":"other","kind":"module-schema"})),
            2 => Some(json!({"name":name,"kind":"interface"})),
            3 => Some(json!({"name":name,"kind":"module-schema","targetRefusals":{"web":"unsupported"}})),
            4 => Some(json!({"name":name,"kind":"module-schema","slices":{
                "alpha":{"targetRefusals":{"web":"missing"}},
                "beta":{"targetRefusals":{"web":"beta"}},
                "":{"targetRefusals":{"web":false}}}})),
            _ => Some(json!({"name":name,"kind":"module-schema"})),
        });
    }
}

#[test]
fn targets_fields() {
    use crate::{PreflightDiagnostic, preflight::{PackageRequirements, transport}, targets_trace::{record, field}};
    for key in ["matches", "when", "omitted", "refuse", "other"] {
        let _ = PackageRequirements::interface(&json!({"grants":"inherited","names":[
            {"source":"first","send":"second","event":"third"},
            {"send":"call","grants":{"*":{"line":"send",key:false}}},
            {"event":"yes","grants":{"*":[null,"a","b",7]}},
            {"event":"optional","grants":null},
            {"source":"optout","grants":[]},
            {"send":"bad","grants":{"*":{"line":[]}}},
            {"event":"scoped","grants":{"try":"ignored"}},{}
        ]})).unwrap();
    }
    for pointer in ["", "/packages/a~1b", "/x\u{0000}/é"] {
        for name in [None, Some(""), Some("a/\n\"b")] {
            let d=PreflightDiagnostic {code:"manifest-id".into(), file:"é/app.json".into(),
                pointer:pointer.into(),remedy:"fix \"now\"\n".into(), name:name.map(String::from)};
            let input=transport::diagnostic(&d);
            let mut fields = Vec::new();
            for (key,value) in d.to_json().as_object().unwrap() {
                field(&mut fields,key);
                field(&mut fields,value.as_str().unwrap());
            }
            record("diagnostic",&input,&fields);
            let error=d.compile_error();
            let mut output=Vec::new();
            let phase=field(&mut output,error.pass);
            let id=field(&mut output,&error.id);
            let message=field(&mut output,&error.message);
            output.extend([phase,id,message,0,0,0,1].into_iter().flat_map(u32::to_le_bytes));
            record("compile",&input,&output);
        }
    }
}

#[test]
fn targets_ranges() {
    for version in ["0.0.1","0.1.4","1.2.3","v2.0.0","3.4.5","=1.2.0"] {
        for range in ["", "1.x", "0.X", "1.2.*", "v2", "<1", ">=1.2 <=2", "1.2.3 - 3.4", "1 - 2", "~1", "^0.0.1", "^0.1", "^0.1.2","^1.0", "1.2 >=1", ">= 1.0.0 < 2", "*", "x", "1 || ^2", ">1.0.1", "not-a-range", "1.0.0", "0.*", "=v2.0.0"] {
            let _ = satisfies(version,range);
        }
    }
}

#[test]
fn targets_provider_order() {
    let path=std::env::temp_dir().join(format!("targets-{}",std::process::id()));
    std::fs::create_dir(&path).unwrap();
    let dependencies=json!({"dependencies":{"@demo/view":"*","instrument":"*","a":"*","b":"*","c":"*"}});
    std::fs::write(path.join("package.json"),dependencies.to_string()).unwrap();
    let app=path.canonicalize().unwrap();
    for named in [None, Some("@demo/view/sub"), Some("a/impl"), Some("@other/pkg/web"), Some("missing")] {
        let interface=SelectedDeclaration {
            name:"instrument".into(), file:Default::default(),root:Default::default(),version:"1.0.0".into(),
            json:Value::Null,digest:String::new(),owner:None,endorsed:Vec::new(),
        };
        let manifest=crate::Manifest {
            id:String::new(), name:String::new(),declared:true,
            json:json!({"implementations":{"instrument":{"web":named}}}),
        };
        for limit in 0..=2 {
            let mut selected=0;
            let _=select_installed_provider(&app,&manifest,&interface,|_| false,|name| {
                if name=="b" || selected==limit {return None;}
                selected+=1;
                Some(WebProvider{
                    identity:ProviderIdentity{name:name.into(),digest:String::new()},
                    file:Default::default(),declaration:Value::Null,
                })
            });
        }
    }
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn targets_declarations() {
    for value in [json!({"operations":[
        {"name":"go","slice":"b"},{"name":"skip","slice":"ok"},
        {"name":[-1,2.5,"a\n"],"slice":{"nested":[true,null,false]}},
        {},{"name":"a\"\u{0000}","slice":"é!"}
    ],"slices":{"ok":null}}),Value::Null] {
        for error in [None, Some("bad shape".to_owned())] {
            let _=crate::preflight::declaration_issues(Path::new("x"),&value,error.as_ref());
        }
    }
    let mut rows=Vec::new();
    for file in ["file","file/a","file/z/","file/./z", "./file", "../file", "/file", "file/z"] {
        for (code,pointer,remedy,name) in [("b","","",None),("a","1","",None),("a","","1",None),
                                          ("a","","",Some("x")),("a","","",Some("")),("a","","",None)] {
            rows.push(crate::PreflightDiagnostic{
                code:code.into(),file:file.into(),pointer:pointer.into(),remedy:remedy.into(),name:name.map(String::from)
            });
        }
    }
    let input=crate::preflight::transport::ordered(&rows);
    let mut rows=rows.iter().collect::<Vec<_>>();
    let initial=rows.clone();
    rows.sort_unstable();
    rows.dedup();
    let output=rows.iter().flat_map(|x| (initial.iter().position(|v| v==x).unwrap() as u32).to_le_bytes()).collect::<Vec<_>>();
    crate::targets_trace::record("ordered",&input,&output);
}

#[test]
fn targets_queries() {
    use crate::preflight::{selected_targets,lists_package,transport::query};
    use crate::targets_trace::record;
    for value in [json!({"host":{"web":{},"ios":null,"other":2},"packages":["a","a",null]}),
        json!({"host":{"macos":{},"android":{},"linux":{},"tvos":{},"windows":{}},"packages":{"abc":0}}),Value::Null] {
        let manifest=crate::Manifest{json:value,id:String::new(),name:String::new(),declared:true};
        for name in ["a","abc",""] {
            record("listed",&query(&manifest.json,Some(name)),&[u8::from(lists_package(&manifest,name))]);
        }
        for target in [None, Some("web"), Some("other")] {
            let bytes=selected_targets(&manifest.json,target).into_iter().map(|name| {
                if target.is_some() {255} else { MODULE_TARGETS.iter().position(|v| *v==name).unwrap() as u8 }
            }).collect::<Vec<_>>();
            record("hosts",&query(&manifest.json,target),&bytes);
        }
    }
}
