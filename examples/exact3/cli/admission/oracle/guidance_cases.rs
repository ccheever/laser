use std::{hint::black_box,time::Instant};
mod k{include!(env!("XCLI_BINDINGS"));}
mod typed {
    use super::k;
    include!("guidance.rs");
}
fn original(key:&str,preview:bool)->Option<String>{
    if preview {None} else {exact_macos::format_refusal_guidance(key).1}
}
fn main(){
    let keys=include_str!("guide_keys").lines().collect::<Vec<_>>();
    let mut items=vec![String::new(),"unsupported.λ".to_string(),"regions.container".into(), "style.field_sizing".into()];
    for key in &keys{
        items.push(key.to_string());
        items.push(format!("text {key} after 💡"));
        items.push(format!("\0{key}\0"));
        items.push(key[..key.len()-1].to_string());
        for second in &keys{items.push(format!("error {key}, then {second}"))}
    }
    let tasks:Vec<_>=std::env::args().collect();
    if tasks.len()>1{
        let preview=tasks[1]=="preview";
        let entry=if tasks[2]=="adapter"{typed::platform_guidance}else{original};
        let begin=Instant::now();
        for _ in 0..64{
            for item in &items {black_box(entry(black_box(item),black_box(preview)));}
        }
        println!("{} {}",begin.elapsed().as_nanos(),items.len()*64);
        return
    }
    for preview in [false,true]{
        for item in &items{
            let expected=original(item,preview);
            let actual=typed::platform_guidance(item,preview);
            if std::env::var_os("XCLI_GUIDANCE_CONTROL").is_some(){
                println!("{}",u32::from(expected!=actual));
            }else{
                assert_eq!(expected,actual);
                println!("{}",serde_json::json!([item,preview,expected]));
            }
        }
    }
}
