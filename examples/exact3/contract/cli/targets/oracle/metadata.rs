use serde::Deserialize;
use serde_json::{json,Value};
use exact_module_schema::GrantSpec;
use std::collections::BTreeMap;
use preflight::transport::Wire;

#[derive(Default)]
struct Answer(Vec<u8>);
impl Answer {
    fn count(&mut self,n:usize) {self.0.extend((n as u32).to_le_bytes());}
    fn text(&mut self,s:&str) {self.count(s.len());self.0.extend(s.as_bytes());}
    fn grants(&mut self,list:&[GrantSpec]) {
        self.count(list.len());
        for v in list {
            match v {
                GrantSpec::Capability{name}=>{self.count(9);self.text(name);}
                GrantSpec::UrlOrigin{capability,arg}=>{self.count(10);self.text(capability);self.text(arg);}
                GrantSpec::PathPrefix{capability,arg}=>{self.count(11);self.text(capability);self.text(arg);}
            }
        }
    }
    fn config(&mut self,cfg:&LegacyConfig) {
        self.count(cfg.len());
        for (host,fields) in cfg {
            self.text(host);
            self.count(fields.len());
            for (name,row) in fields {
                self.text(name); self.text(&row.kind);
                self.count(row.missing.is_some() as usize);
                if let Some(value)=&row.missing { self.text(value); }
            }
        }
    }
    fn strings(&mut self,values:&[String]) {
        self.count(values.len());for s in values {self.text(s);}
    }
    fn refusals(&mut self,items:&BTreeMap<String,String>) {
        self.count(items.len());
        for (k,v) in items {self.text(k);self.text(v);}
    }
    fn rows(&mut self,items:&BTreeMap<String,Requirements>) {
        self.count(items.len());
        for (key,row) in items {
            self.text(key);
            self.grants(&row.grants);
            self.strings(&row.required_config_keys);
            self.strings(&row.usage_descriptions);
            self.strings(&row.android_permissions);
            self.refusals(&row.target_refusals);
        }
    }
}
fn main() {
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut random=Random(0xf16a_7b39_42cd_7a98);
    let mut out=vec![0;4096];
    let mut seen=0;
    for i in 0..count {
        let a=random.text(i);
        let b=random.text(i+79);
        let grant=match i%3 {
            0=>json!({"kind":"capability","name":a}),
            1=>json!({"kind":"url-origin","capability":b,"arg":a}),
            _=>json!({"kind":"path-prefix","capability":a,"arg":b})
        };
        let row=json!({"name":a,"grants":[grant],"slice":b});
        let mut v=json!({
            "name": if i%2==0 {"local/demo"}else{"pkg"},
            "operations":[row],"names":[{"source":b,"grants":[a,b]}],
            "config":{"macos":{"opt":{"type":a,"required":[true],"missing":b}}},
            "streams":{"s":{"name":"stream","slice":b}},
            "publishedValues":{"p":{"name":"value","slice":b}},
            "views":{"v":{"name":"view","slice":b}},
            "slices":{"core":{"grants":[grant],"requiredConfigKeys":[a]}},
            "targetRequirements":{"web":{"usageDescriptions":[a,b],"androidPermissions":[b],"targetRefusals":{"ios":a}}},
            "targetRefusals":{"web":b}
        });
        match i%21 {
            1=>v["operations"][0]["grants"][0]["kind"]=json!("unsupported"),
            2=>v["operations"][0]["slice"]=Value::Null,
            3=>v["config"]["macos"]["opt"]["missing"]=Value::Null,
            4=>v["views"]["v"]=Value::Null,
            5=>v["slices"]=json!([]),
            6=>v["operations"]=json!([]),
            7=>v["operations"][0]["name"]=json!(false),
            8=>v["config"]=json!({}),
            9=>v["targetRequirements"]=json!({}),
            10=>v["slices"]["core"]["requiredConfigKeys"]=json!([null]),
            11=>v["targetRefusals"]=json!({"web":1}),
            12=>v["names"]=Value::Null,
            13=>v=json!({}),
            14=>v["config"]["macos"]["opt"]["type"]=Value::Null,
            15=>v["operations"][0]["grants"][0]=json!({"kind":"path-prefix","arg":"a"}),
            16=>{v["config"]["macos"]["opt"].as_object_mut().unwrap().remove("missing");},
            17=>v["config"]["macos"]["opt"]["missing"]=json!(true),
            _=>()
        }
        let mut input=Wire(Vec::new());
        input.frame(8,|w|w.value(&v));
        let mut module=Answer::default();
        if let Ok(m)=ModuleRequirements::read(&v) {
            module.count(m.operations.len());
            for op in m.operations {
                module.text(&op.operation.name);
                module.grants(&op.operation.grants);
                module.text(&op.slice);
            }
            module.config(&m.config);
            module.rows(&m.slices);
            module.refusals(&m.target_refusals);
            module.rows(&m.target_requirements);
        }
        let project=|answer:Result<PackageRequirements,String>| {
        let mut interface=Answer::default();
        if let Ok(PackageRequirements::Interface(p))=answer {
            let split=p.operations.partition_point(|op|op.alternatives.is_empty());
            interface.count(split);
            for op in &p.operations[..split] {
                interface.text(&op.name);
                interface.grants(&op.grants);
            }
            interface.config(&p.config);
            for op in &p.operations[split..] {
                interface.text(&op.name);
                interface.strings(&op.alternatives);
            }
        }
            interface.0
        };
        let interface=project(PackageRequirements::interface(&v));
        let provider=project(PackageRequirements::provider(&v));
        if input.0.len()*2>out.len(){out.resize(input.0.len()*2,0);}
        for (name,expected) in [("metadata",module.0),("interface_rows",interface),("provider_rows",provider)] {
            let n=if name=="metadata" {cli_k::cli_targets_metadata(&input.0,&mut out)}
                else if name=="provider_rows" {cli_k::cli_targets_provider_rows(&input.0,&mut out)}
                else {cli_k::cli_targets_interface_rows(&input.0,&mut out)}.unwrap();
            assert_eq!(n,expected.len()as i64,"{i} {name} {v}");
            assert_eq!(&out[..n as usize],expected,"{i} {name} {v}");
            if i<32 {vector(name,&input.0,&[],&expected);}
        }
        preflight_cases(i,&a,&b,&v,&mut out);
        seen+=1;
    }
    for malformed in [b"\x01\0\0\0\xff".as_slice(), b"", b"\x08", b"\xff\xff\xff\xff\x08",
                      b"\x07\0\0\0\x08\x02\0\0\0\x01\xff"] {
        assert_eq!(cli_k::cli_targets_metadata(malformed,&mut out).unwrap(),-2);
        assert_eq!(cli_k::cli_targets_interface_rows(malformed,&mut out).unwrap(),-2);
        assert_eq!(cli_k::cli_targets_provider_rows(malformed,&mut out).unwrap(),-2);
        for kind in ["bad_metadata","bad_interface_rows","bad_provider_rows"] {
            vector(kind,malformed,&[],&[]);
        }
    }
    println!("passed {seen}");
}

use std::path::{Path,PathBuf};
use contract::{CompileError,MODULE_TARGETS};

struct Manifest { json:Value }

fn preflight_cases(i:usize,a:&str,b:&str,value:&Value,out:&mut Vec<u8>) {
    let path=Path::new(a);
    let shape=(i%2==0).then(||b.to_owned());
    let mut packet=Wire(Vec::new());
    packet.frame(8,|w|{w.value(value);w.option(shape.as_deref());});
    let mut expected=Answer::default();
    for issue in declaration_issues(path,value,shape.as_ref()) {
        expected.text(&issue.code);
        expected.text(&issue.pointer);
        expected.text(&issue.remedy);
    }
    out.resize(out.len().max(512+expected.0.len()+8*(a.len()+b.len())),0);
    let n=cli_k::cli_declaration_issues(&packet.0,out).unwrap();
    assert_eq!(n,expected.0.len()as i64,"{i} {value}");
    assert_eq!(&out[..n as usize],expected.0,"{i} {value}");
    let mut host=json!({});
    for (j,key) in MODULE_TARGETS.iter().enumerate() {
        if i&(1<<j)!=0 { host[key]=json!(false); }
    }
    let packages=match i%4 {
        0=>json!([a,null,b,a]),
        1=>json!({a:[],b:{}}),
        2=>json!([b]),
        _=>Value::Null,
    };
    let manifest=Manifest{json:json!({"host":host,"packages":packages})};
    packet.0.clear();
    packet.frame(8,|w|{w.value(&manifest.json);w.string(a);});
    assert_eq!(cli_k::cli_preflight_lists(&packet.0).unwrap(),lists_package(&manifest,a),"{i} {a:?} {}",manifest.json);
    let target=(i%3==0).then_some(a);
    packet.0.clear();
    packet.frame(8,|w|{w.value(&manifest.json);w.option(target);});
    let n=cli_k::cli_preflight_targets(&packet.0,out).unwrap();
    let names=out[..n as usize].iter().map(|&id|if id==255 {target.unwrap()} else {MODULE_TARGETS[id as usize]}).collect::<Vec<_>>();
    assert_eq!(names,selected_targets(&manifest.json,target),"{i} {}",manifest.json);

    let diagnostic=PreflightDiagnostic{
        code:if i%3==0 {"manifest-test".into()}else{a.into()},
        file:path.into(),pointer:b.into(),remedy:a.into(),name:shape
    };
    packet.0.clear();
    packet.frame(8,|w|w.frame(8,|w|{w.string(&diagnostic.code);w.string(&diagnostic.pointer);}));
    assert_eq!(cli_k::cli_has_manifest_refusal(&packet.0).unwrap(),
               has_manifest_refusal(std::slice::from_ref(&diagnostic)),"{i} {diagnostic:?}");
    packet.0.clear();
    packet.frame(8,|w|{
        w.string(&diagnostic.code);w.string(a);w.string(b);w.string(a);w.option(diagnostic.name.as_deref());
    });
    let mut expected=Answer::default();
    let json=diagnostic.to_json();
    for (key,value) in json.as_object().unwrap(){
        expected.text(key);expected.text(value.as_str().unwrap());
    }
    let n=cli_k::cli_preflight_diagnostic_to_json(&packet.0,out).unwrap();
    assert_eq!(&out[..n as usize],expected.0,"{i} {diagnostic:?}");
    let error=diagnostic.compile_error();
    let n=cli_k::cli_preflight_compile_error(&packet.0,out).unwrap() as usize;
    let word=|pos:usize|u32::from_le_bytes(out[pos..pos+4].try_into().unwrap())as usize;
    let string=|slot:usize| {
        let start=word(n-28+4*slot);
        std::str::from_utf8(&out[start+4..start+4+word(start)]).unwrap()
    };
    assert_eq!((string(0),string(1),string(2)),(error.pass,error.id.as_str(),error.message.as_str()),"{i} {a:?} {b:?}");
    assert_eq!((word(n-16),word(n-12),word(n-8),word(n-4)),(0,0,0,1));
}
