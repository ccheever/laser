use exact_apple_tool::{Failure,Result,launch::Mark};
use serde_json::{Value,json};
include!("private_launch.rs");

pub fn harvest() {
    for s in ["0000FFFF-000000000000FFFF","00001111-00aa00bb00cc00dd","12345678-1234-1234-1234-1234567890ab",
              &"ab01".repeat(10),"","0000FFFF","0000FFFF-000000000000FFFG","iPhone","----",
              "0000FFFF-000000000000FFFF ","a phone of mine","org.example.core","org.example.seed",
              "-a.b",".app","a.","a-b.2.X","/a/path.app","a_0.b","a..b","a.é","stage","launch","Stage"] {
        let args=[s.into()];
        println!("{}",json!(["id",s,is_identifier(s),is_bundle_identifier(s),exact_apple_tool::launch::Command::of(&args).map(|v|v as u32).unwrap_or(u32::MAX)]));
    }
    for raw in ["0000FFFF-000000000000FFFF","12345678-1234-1234-1234-1234567890ab",&"ab01".repeat(10)] {
        for j in [0,8,13,18,23,raw.len()-1] {
            let mut s=raw.to_owned();
            s.replace_range(j..j+1,if &raw[j..j+1]=="-" {"A"} else {"-"});
            println!("{}",json!(["id",s,is_identifier(&s),is_bundle_identifier(&s),u32::MAX]));
        }
    }
    let console=include_str!("console.txt");
    let asked="core-cold-3";
    let mark=console.split_inclusive('\n').find(|s| s.contains(MARK)).unwrap();
    let whole=mark.trim_end();
    let mut lines=console.split_inclusive('\n').map(|s|s.to_owned()).collect::<Vec<_>>();
    lines.extend(["a line of the console".into(),format!("prefix {whole}\r\n"),whole.into(),whole[..whole.len()-5].into(),
        mark.replace("\"launchProxyMs\":","\"launchProxyMs\":9"),mark.replace(asked,"core-cold-4"),
        mark.replace("launchProxyMs","ms"),mark.replace("presentTargetUnix","t"),mark.replace("processStartUnix","s"),
        mark.replace("\"product\":\"core\"","\"product\":7"),mark.replace("core\"","co\\u0072e\""),
        format!("{whole} trailing\n"),"exact-launch-mark [\n".into(),"exact-launch-mark []\n".into(), "exact-launch-mark {\n".into()]);
    let base=r#"{"launch":"core-cold-3","product":"core","processStartUnix":1,"presentTargetUnix":2,"launchProxyMs":1000}"#;
    for v in ["1000","999.9","0","null","false","-2","[1000]","1e3","1e400","18446744073709551615","{}","\"1000\""] {
        lines.push(format!("prefix {MARK}{}\n",base.replace("1000",v)));
    }
    for extra in [r#""launch":"other""#,r#""product":"two""#,r#""launchProxyMs":0"#,r#""x":{"launch":3}"#] {
        lines.push(format!("{MARK}{},{} }}\n",&base[..base.len()-1],extra));
    }
    for line in lines {
        let mut words=[0;3];
        let mut product=String::new();
        let code=match mark_in(&line,asked) {
            None=>0,Some(Ok(m))=>{words=[m.process_start.to_bits(),m.present_target.to_bits(),m.ms.to_bits()];product=m.product;7}
            Some(Err(e))=>{
                let error=String::from(e);
                ["no processStartUnix","no presentTargetUnix","no launchProxyMs","difference is not","cut a launch","mark of another"]
                    .iter().position(|s| error.contains(s)).unwrap()+1
            }
        };
        println!("{}",json!(["console",line,asked,code,words,product]));
    }
}

pub fn driver() {
    use exact_apple_tool::launch::*;
    for cmd in [Command::Stage,Command::Launch] {
        println!("{}",json!(["template",cmd as u32,cmd.template().join(" ")]));
    }
    for nonce in [0u64,0x0123456789abcdef] {
        let name=format!("{nonce:016x}");
        for (i,(round,arm)) in schedule().into_iter().enumerate() {
            println!("{}",json!(["name",i,nonce,request(round,arm,&name)]));
        }
    }
    for count in 0..=3{
        for (status,ended) in [None,Some(false),Some(true)].into_iter().enumerate(){
            for whole in [false,true]{
                let marks=(0..count).map(|_|Ok(Mark{product:"core".into(),launch:"test".into(),process_start:1.,present_target:2.,ms:1000.})).collect();
                let expected=match finish_marks(marks,ended,whole).map_err(String::from) {
                    Ok(_)=>7,Err(e)=>8+[REFUSED,SECOND,FAILED,UNENDED].iter().position(|s|*s==e).unwrap()
                };
                println!("{}",json!(["end",count,status,whole,expected]));
            }
        }
    }
}
