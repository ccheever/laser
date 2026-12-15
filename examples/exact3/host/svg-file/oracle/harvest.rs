fn sniff(s: &[u8]) -> bool {
    let v=exact_svg_file::sniff(s);
    println!("VECTOR {v}:{}",s.iter().map(|b|format!("{b:02x}")).collect::<String>());
    v
}

#[test]
fn bounds() {
    for s in ["","<svg","<svg>","<svg\u{2005}","<!--","<?","<!doctype","<!-- --> <svg/>","<svg:svgx","<?x?><!doctype><svg/>"] {
        sniff(s.as_bytes());
    }
    for i in 4091..4094 {
        sniff(format!("{}<svg>"," ".repeat(i)).as_bytes());
    }
    sniff(format!("{}é<svg>"," ".repeat(4095)).as_bytes());
    let mut x=77u32;
    for _ in 0..32 {
        x=x.wrapping_mul(1664525).wrapping_add(1013904223);
        sniff(&[60,115,118,103,(x>>24) as u8]);
    }
}
use exact_svg_file::{xml::{Tokens,Event},Error};
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn field(dst:&mut Vec<u8>,s:&str){
    dst.extend((s.len() as u32).to_le_bytes());
    dst.extend(s.as_bytes());
}
fn tokenize(s:&str)->Result<Tokens,Error>{
    let answer=exact_svg_file::xml::tokenize(s);
    let mut v=vec![];
    match &answer{
        Err(e)=>{v.push(255);v.extend((e.line as u32).to_le_bytes());field(&mut v,&e.message);}
        Ok(t)=>{
            v.push(t.has_doctype as u8+2*t.has_cdata as u8);
            for ev in &t.events{
                match ev{
                    Event::Start{name,attrs,empty,line}=>{
                        v.push(1+*empty as u8);v.extend((*line as u32).to_le_bytes());field(&mut v,name);
                        for (key,value) in attrs{v.push(4);field(&mut v,key);field(&mut v,value);}
                    }
                    Event::End{name,line}=>{v.push(3);v.extend((*line as u32).to_le_bytes());field(&mut v,name);}
                    Event::Text(text)=>{v.push(5);field(&mut v,text);}
                }
            }
        }
    }
    println!("XML {}:{}",hex(s.as_bytes()),hex(&v));
    answer
}
fn natural(s:&[u8])->Option<exact_svg_file::Natural>{
    let n=exact_svg_file::natural(s);
    let mut v=vec![];
    if let Some(n)=n{
        v.push(n.width.is_some() as u8 + 2*n.height.is_some() as u8 + 4*n.view_box.is_some() as u8);
        let (w,h)=n.size();
        for f in [n.width.unwrap_or_default(),n.height.unwrap_or_default()].into_iter().chain(n.view_box.unwrap_or_default()).chain([w,h]){
            v.extend(f.to_le_bytes());
        }
    }
    println!("SIZE {}:{}",hex(s),hex(&v));
    n
}

#[test]
fn more(){
    for s in ["","x","<a","<a/","<a x>","<a x=z>","<a x='","<a>&","<a>&#xD800;","<a>&#1114112;","<a>&#X+10FFFF;&#000;+&lt;&gt;&quot;&apos;</a>","<a>&#x1f642;</a>","</","</x>","<!","<!DOCTYPE","<!doctype [>","<!--","<?","<![CDATA[","<a>\n\n</ a >","<!DOCTYPE a []><a/>","<svg><style>ab</style></svg>"]{
        let _=tokenize(s);
    }
    for u in ["","pt","mm","Q","cm","pc","px","in","em","rem","vw","%"] {
        natural(format!("<svg width=' 2.71 {u}' viewBox='5 x 2 7 11'/>").as_bytes());
    }
    for s in ["<svg:svg height='3px'/>","<svg width='0' width='3'/>","<svg width='1e90'/>","<svg viewBox='0 0 2 4 5'/>","<svg viewBox='0 0 inf 2'/>","<svg viewBox='0 0 0 2'/>","<svg width='&bad;'/>","<svg:svgfoo/>"]{
        natural(s.as_bytes());
    }
}
