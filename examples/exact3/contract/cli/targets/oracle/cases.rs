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
    for path in ["", "/", "a/", "a//b", ".", "..", "../..", "../../a", "./a", "a/..", "a\\b", "a:b", "a\0b", "a.b/ok", "a/Å"] {
        for parents in [false, true] {
            let _ = portable_relative(path, parents);
        }
    }
}
