use super::*;
use exact_apple_tool::strings;
use sha2::{Sha256,Digest};
fn note(_: &str) {}
include!("defaults.rs");
include!("options.rs");
include!("recipe.rs");
include!("stock_helpers.rs");
include!("document_ref.rs");
include!("pack_cases.rs");
mod candidate { use super::{folded,Path};include!("reserve.rs"); pub(super) fn add(to:&str,rows:&mut Vec<u8>)->Result<(), &'static str>{reserve(to,rows)} }

fn manifest(i:usize, val:&str, q:&str, seed:usize)->String{
    let key=["name","id","version","buildNumber"][(seed>>10)%4];
    let field=["workerEngine","store","activationPolicy","minimumOS","storeSources"][(seed>>7)%5];
    let size=["width","height","minWidth","minHeight","keepRunning"][(seed>>8)%5];
    let w=match i%24 {
        0=>return format!(r#"{{"{key}":"a","app":{{"{key}":{val}}},"worlds":{{"x":{val}}}}}"#),
        1=>return format!(r#"{{"\u006eame":{q},"name":{val},"start_url":{q},"worlds":{{"x":{q},"x":{val}}}}}"#),
        2=>return format!(r#"{{"launch":[{q},{val}]}}"#),
        3=>return format!(r#"{{"launch":{val}}}"#),
        4=>return format!(r#"{{"protocol_handlers":[{{"protocol":{q}}},false,{{"protocol":{val}}},{{"protocol":{q}}}]}}"#),
        5=>return format!("{{\n \"buildNumber\":{seed},\"version\":{q}\n}}"),
        6=>return format!(r#"{{"launch_handler":{{"client_mode":[{val},"navigate-new"]}},"host":{{"macos":{{"activationPolicy":"accessory"}}}}}}"#),
        7=>return format!("{{\"unknown\":{}{}{} }}","[".repeat(i%132),val,"]".repeat(i%132)),
        8=>return format!("{{\"name\":{q},\"unknown\":{val}"),
        9=>return format!(r#"{{"host":{{"macos":{{"store":true,"storeSources":[{q}]}}}}}}"#),
        10=>return format!("{{\"name\":\"{}\"}}",char::from_u32((seed%128) as u32).unwrap()),
        11=>return format!(r#"{{"version":{q},"name":"\u{:04x}"}}"#,seed%65536),
        12=>format!(r#""workspace":{{"panes":["p","b"],"dividers":["d"],"rows":{q},"documentField":"f","documentTitle":"t","unsavedIndicator":{val}}}"#),
        13=>format!(r#""workspace":[["a","b"],["d"],{q},null,"f","t"]"#),
        14=>format!(r#""workspace":{val}"#),
        15=>format!(r#""workspace":{{"panes":[],"dividers":[],"rows":"r","documentField":"f","documentTitle":"t","x":{val}}}"#),
        16..=18=>format!(r#""{field}":{val},"window":{{"{size}":{val}}}"#),
        19=>format!(r#""window":{{"{size}":{seed}.125}}"#),
        20=>return format!(r#"{{"name":{q},"app":{{"buildNumber":{val}}}}}"#),
        21=>return format!(r#"{{"worlds":{{"x":{q},"y":{val}}}}}"#),
        22=>return format!(r#"{{"id":{q},"start_url":{val}}}"#),
        _=>format!(r#""window":{{"height":{val},"width":{seed}}}"#),
    };
    format!("{{\n\"host\":{{\"macos\":{{{w}}}}}}}")
}

// Every list of zero to seven names, including duplicates in each heap
// position. Use the original validator as the oracle, even for empty lists.
fn launch_lists() -> (usize, usize) {
    let mut total = 0;
    let mut refused = 0;
    for len in 0..=7 {
        for mut n in 0..5usize.pow(len) {
            let names: Vec<_> = (0..len).map(|_| {
                let c = char::from(b'a' + (n % 5) as u8);
                n /= 5;
                c.to_string()
            }).collect();
            let valid = launch::validate(&names).is_ok();
            assert_eq!(valid, k::mac_launch_valid(&pack(&names)).unwrap(), "{names:?}");
            total += 1;
            refused += usize::from(!valid);
        }
    }
    (total, refused)
}

// A single control with a Type binding. The three string rows lend
// button, progress and a non-special value. Exercise every first opcode,
// short operand, exact five-byte prefix and trailing instructions.
fn compare_form(i: usize, r: usize) -> bool {
    use exact_plan::{bytes::Reader, Opcode};
    let op = if i % 2 == 0 { Opcode::Str as u8 } else { (i / 2) as u8 };
    let code = [op, (r % 3) as u8, 0, 0, 0, 40, (r >> 8) as u8, 0];
    let body = &code[..(r >> 12) % (code.len() + 1)];
    let mut reader = Reader::new(body);
    let ty = match reader.u8().ok().and_then(Opcode::from_wire) {
        Some(Opcode::Str) => reader.u32().ok().map(|id| ["button","progress","text"][id as usize]),
        _ => None,
    };
    let expected = !matches!(ty, Some("button" | "progress"));
    let mut p = [0u32; 30];
    p[0] = 14;
    p[1] = 20;
    p[2] = 20;
    p[5] = 20;
    p[6] = 25;
    p[12] = 25;
    p[13] = 30;
    p[14..20].copy_from_slice(&[0,6,6,8,14,4]);
    p[20..25].copy_from_slice(&[10,18,0,body.len() as u32,0]);
    p[27] = 1;
    let tags = std::array::from_fn::<_,15,_>(|index| 10 + index as u32);
    let actual = k::mac_node_features(&p, b"buttonprogresstext", body, &[24], &tags).unwrap();
    assert_eq!(expected, actual & 16 != 0, "form {i} {body:?}");
    expected
}

pub(super) fn compare(){
    let mut forms = 0;
    let (lists, duplicates) = launch_lists();
    let mut seed=0x1252_0041u64;
    let mut count=0;
    let mut invalid=0;
    let mut refused=0;
    let mut pack_refusals=0;
    for i in 0..1_000_000usize {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r=(seed>>32) as usize;
        forms += usize::from(compare_form(i,r));
        let atom=[""," ","\0","\u{2003}","é","e\u{301}","a","z","_","9","~",".","..","x.key","a:","a:: ","\n","a\\b","π","ß","🦀","a/b","\"","a#","app.json","Assets","foo.lproj","a.p8"][r%28];
        let name=match (r>>12)%8{
            0=>atom.to_owned(),1=>format!("a{r}"),2=>format!("{atom}{r}"),3=>format!("x{r}{atom}"),
            4=>format!("{}{}",char::from_u32((r%0x110000) as u32).unwrap_or('�'),atom),
            5=>format!("a{r}.{}",["key","p8","pem","htm","html","lproj"][r%6]),
            6=>format!("{atom}{}",char::from((i%256) as u8)),_=>"x".repeat(if i%4093==0{8192}else{r%50})
        };
        let q=serde_json::to_string(&name).unwrap();
        let vals=["true","false","null","0","-0","-3.5","1e309","1e-400","18446744073709551615","18446744073709551616","[]","{}","[\"x\"]","[null]","\"regular\"","\"accessory\"","\"auto\"","\"navigate-new\"","\"\"","\"\\ud800\"","\"\\ud83d\\ude00\"","\"\\u0000\"","0.0000001",&q];
        pack_refusals+=usize::from(!pack_case(i,r,&q,vals[(r>>15)%vals.len()]));
        let s=manifest(i,vals[(r>>15)%vals.len()],&q,r);
        let stock=MacosAppConfig::parse_json(&s,"A");
        let actual=parse(&s,"A");
        if let (Ok(a),Ok(b))=(&stock,&actual) {
            assert_eq!(dimensions(a),dimensions(b),"{i} {s:?}");
        }
        assert_eq!(stock,actual,"{i} {s:?}");
        let special=[0,1,0x8000000000000000,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000035,0x7fefffffffffffff];
        let bits=special.get(i/4).copied().unwrap_or(seed);
        let mut w=exact_macos::DEFAULT_WINDOW;
        let idx=i%4;
        let mut args=[w.width,w.height,w.min_width,w.min_height];
        args[idx]=f64::from_bits(bits);
        [w.width,w.height,w.min_width,w.min_height]=args;
        let expected=match w.validate(){
            Ok(())=>0,
            Err(e)=>["width","height","minWidth","minHeight"].iter().position(|k|e.contains(&format!("window.{k} "))).map_or(5,|n|n+1)
        };
        let [a,b,c,d]=args.map(f64::to_bits);
        assert_eq!(expected,k::mac_window(a,b,c,d).unwrap() as usize,"{i} {idx} {bits:x}");

        refused+=usize::from(stock.is_err());
        let worlds=serde_json::from_str::<serde_json::Value>(&s).map(|v|v.get("worlds")
            .and_then(|w|w.as_object()).is_some_and(|obj|obj.values().any(|v|v.is_string()))).map_err(|e|e.to_string());
        assert_eq!(worlds,index(&s).map(|p|p[20]!=0),"{i} {s:?}");
        let module=format!(r#"{{"rust":{{"module":{{"package":{q},"package":{}}}}}}}"#,vals[(r>>11)%vals.len()]);
        let expected=serde_json::from_str::<serde_json::Value>(&module)
            .map(|v|v.pointer("/rust/module/package").and_then(|v|v.as_str()).map(str::to_owned)).map_err(|_|());
        let mut dst=vec![0;module.len()];
        let actual=match k::mac_rust_package(module.as_bytes(),&mut vec![0;module.len()],&mut dst).unwrap(){
            -2=>Err(()),-1=>Ok(None),n=>Ok(Some(std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()))
        };
        assert_eq!(expected,actual,"{i} {module:?}");
        let mut names=vec![name.clone()];
        if r&1!=0 {names.push(if r&2!=0{name.clone()}else{"a".into()})}
        let bytes=pack(&names);
        let deployment=(r&16!=0).then_some("14.0");
        let store=(r&32!=0).then_some("digest");
        let sources=&names[..(r>>7)% (names.len()+1)];
        assert_eq!(serde_json::to_vec(&(&names,deployment,&q,store,sources)).unwrap(),
            recipe_bytes(&names,deployment,&q,store,sources),"{i} {names:?}");
        assert_eq!(launch::validate(&names).is_ok(),k::mac_launch_valid(&bytes).unwrap(),"{i} {names:?}");
        let mut c=MacosAppConfig::defaults_for(&name);
        let defaults=defaults(&name);
        assert_eq!(c,defaults,"{i} {name:?}");
        assert_eq!(dimensions(&c), dimensions(&defaults));
        let mut dst=vec![0;name.len()+14];
        let n=k::mac_bundle_id(name.as_bytes(),&mut dst).unwrap() as usize;
        assert_eq!(c.bundle_id.as_bytes(),&dst[..n],"{i} {name:?}");
        if r&8!=0{c.bundle_id=name.clone()}
        assert_eq!(c.validate().is_ok(),k::mac_identity(c.name.as_bytes(),c.bundle_id.as_bytes()).unwrap()==0,"{i} {name:?}");
        c=MacosAppConfig::defaults_for("App");
        c.store=r&4!=0;
        c.store_sources=names;
        assert_eq!(c.validate().is_ok(),k::mac_store(c.store,&bytes).unwrap(),"{i} {name:?}");
        let prefix=["/","app:/","app:/./","./","../","app://","data:text/html,","DATA:text/HtmL;charset=utf-8;base64,","data:text/html;BASE64,","data:text/plain,",""][r%11];
        let ext=[".html",".htm","",".HTML","?","/.html","/a.html"][(r>>16)%7];
        let path=format!("{prefix}{name}{ext}");
        assert_eq!(document(&path).unwrap_or_else(|n|n),k::mac_document(path.as_bytes()).unwrap(),"{i} {path:?}");
        assert_eq!(component(&name).is_ok(),k::mac_component(name.as_bytes()).unwrap(),"{i} {name:?}");
        let key=folded(&name);
        assert_eq!(source_name(&name).is_ok(),k::mac_component(name.as_bytes()).unwrap()&&!k::mac_private(key.as_bytes()).unwrap(),"{i} {name:?}");
        let title=match r%4{
            0=>format!("menu({name}) first"),1=>format!("{name} menu(first)"),
            2=>format!("first\tmenu({name}"),_=>format!("{name} menu(inner)\u{2003}last")
        };
        let token=if r&4==0{"first"}else{"last"};
        assert_eq!(menu(&title,token),k::mac_menu_placement(title.as_bytes(),token.as_bytes(),true).unwrap(),"{i} {title:?}");
        let target=match r%5{
            0=>format!("window-{r}"),1=>format!("_exact_{name}"),2=>format!("cmd+, {name}"),
            3=>format!("_{name}"),_=>name.clone()
        };
        let allowed=target.eq_ignore_ascii_case("_blank")||target.starts_with("_exact_")||
            exact_core_plan::native_tables::appkit_window_name(&target);
        assert_eq!(allowed,k::mac_window_link(1,2,true,target.as_bytes()).unwrap()==7,"{i} {target:?}");
        assert_eq!(exact_core_plan::native_tables::appkit_settings_shortcut(&target),
            k::mac_window_link(1,3,true,target.as_bytes()).unwrap()==9,"{i} {target:?}");
        let status=if r&8==0{"Accepted"}else{&name};
        assert_eq!(!name.trim().is_empty() && status=="Accepted",
            k::mac_accepted(name.as_bytes(),status.as_bytes()).unwrap(),"{i} {name:?} {status:?}");
        let mut reference=BTreeMap::new();
        let mut rows=Vec::new();
        let head=if r&128!=0{"Resources/"}else{"Resources/X/"};
        for path in [format!("{head}{name}"),format!("{head}{key}/child")]{
            let a=reserve(&path,&mut reference);
            let b=candidate::add(&path,&mut rows);
            assert_eq!(a,b,"{i} {path:?}");
            if a.is_err(){break}
        }
        let raw=[b'"',(i%256) as u8,b'"'];
        let mut tape=[0;3];
        let mut slots=[0;22];
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&raw).is_ok(),k::mac_manifest(&raw,&mut tape,&mut slots).unwrap()==0,"{i} {raw:?}");
        if std::str::from_utf8(&raw).is_err(){
            invalid+=1;
            assert_eq!(k::mac_document(&raw).unwrap(),-2);
            assert!(!k::mac_component(&raw).unwrap());
        }
        count+=1;
    }
    println!(r#"{{"seed":"0x12520041","per_entry":{count},"launch_lists":{lists},"duplicate_lists":{duplicates},"form_controls":{forms},"pack_refusals":{pack_refusals},"manifest_refusals":{refused},"invalid_utf8":{invalid}}}"#);
}
