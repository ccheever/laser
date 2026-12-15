mod stock {
    use super::*;
    use sha2::{Sha256,Digest};
    use exact_apple_tool::strings;
    include!("stock_helpers.rs");

    pub(super) fn collect(){
        let mut file=std::fs::File::create("extra.tsv").unwrap();
        let mut vector=|key:&str,s:&str,answer:&str|{
            writeln!(file,"{key}\t{}\t{}",hex(s.as_bytes()),hex(answer.as_bytes())).unwrap();
        };
        for key in ["","unknown","value.style.field_sizing","style.backdrop_filter","list.window-insets",
            "handlers.event.transformgeometry","handlers.refresh-target","value.prop.navigationDetent",
            "value.prop.navigationGrabber","prop.navigationDetent","prop.navigationGrabber","prop.refreshing-target",
            "an error in prop.navigationDetent and also list.window-insets"] {
            let (key_result,hint)=exact_macos::format_refusal_guidance(key);
            let expected=key_result.map(|k|k+"\0"+&hint.unwrap()).unwrap_or_default();
            vector("admit",key,&expected);
        }
        for size in [0,1,3,55,56,57,63,64,65,127,128,129,1024]{
            let s="a".repeat(size);
            vector("prebuilt",&s,&sha256_hex(s.as_bytes()));
        }
        for release in [true,false] {
            let flags=["-explicit-module-build","-cache-compile-job","-cas-path","-pch-output-dir"];
            let help=flags.join("\u{2003}\t");
            for s in [help.clone(),String::new(),help.replace(flags[0],"other"),help.replace(flags[1],"other"),
                help.replace(flags[2],"-cas-path-other"),help.replace(flags[3],"other"),format!(" {help}\n")]{
                let result=swift_job_flags(Path::new("work dir"),release,&s).join("\0");
                vector(if release {"release"} else {"development"},&s,&result);
            }
        }
        for name in [""," ",".","~foo","a.b","a."," a","a ","a b","a:b","a\\b","\u{85}","\u{2003}x","ab\u{2000}","a\0b",
            ".exact",".git",".git-credentials",".ssh",".aws",".netrc",".npmrc",".env",".secrets","secrets",
            "secrets.json","secrets.slot0.json","secrets.slot1.json","credentials.json","app.json",".env.dev",
            ".secrets.user","x.key","x.p8","x.p12","x.pfx","x.pem","key","file.pemx","safe","é"]{
            vector("component",name,if component(name).is_ok(){"true"}else{"false"});
            if component(name).is_ok(){
                vector("private",&folded(name),if source_name(name).is_err(){"true"}else{"false"});
            }
        }
        for root in ["plan.bin","origin.plan","app.ibc","vectors.bin","font-stacks.json","assets","webviews","delivery.json",
                     "delivery-assets.json","info.plist","infoplist.strings","coderesources","_codesignature","en.lproj","ok","my.assets"]{
            let r=reserve(&format!("Resources/{root}"),&mut std::collections::BTreeMap::new());
            vector("reserved",root,if r.is_err(){"true"}else{"false"});
        }
        let app=Path::new("reader_inputs");
        std::fs::create_dir_all(app.join("sub")).unwrap();
        for path in ["message.html","sub/a.htm",".html","x.HTML","x.htm"]{
            std::fs::write(app.join(path),path).unwrap();
        }
        for source in ["message.html","/message.html","app:/message.html","./message.html","app:/./sub/a.htm","sub/a.htm",
            "Data:Text/HTML,hello","data:text/html;charset=UTF-8,x","data:text/html;base64,YQ==","data:text/html;charset=utf-8;base64,",
            "data:text/html","data:text/plain,x","//message.html","../a.html","sub/../message.html","sub/./a.htm",
            "sub//a.htm","message.html#ref","x.htm?y","https://test","x.HTML",".html","x.htm"]{
            let plan=contract::compile(&format!("component App:\n  view:\n    iframe \"{source}\" sandbox=\"\" width=480\n")).unwrap();
            let response=reader::documents(&plan,app,false);
            let choice=match response{
                Err(_)=>-2,
                Ok(items) if items.is_empty()=>-1,
                Ok(items)=>i64::try_from(source.len()-items[0].1.len()).unwrap()
            };
            vector("documents",source,&choice.to_string());
        }
    }
}
