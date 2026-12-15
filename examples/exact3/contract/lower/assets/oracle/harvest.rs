use contract_lower::LowerError;
use contract_syntax::{Expr,File,Span,Attr};
use exact_kernel_style::PropId;
use sha2::{Digest,Sha256};
use std::io::{self,BufRead};

fn hex(s: &[u8]) -> String {s.iter().map(|b|format!("{b:02x}")).collect()}
fn words(s: &[u32]) -> String {hex(&s.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())}
fn decode(s:&str)->Vec<u8> {
    (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}
mod sounds;
mod bundled;
mod icon_svg;
mod images;
mod vocab;
mod color_profile;
mod icons;
mod fonts;
include!("err.rs");

#[derive(Default)]
struct Rows(Vec<(String,String,String)>);
impl Rows {
    fn color_profile(&mut self,n:&str,s:&str,i:&str) {
        self.0.push((n.into(),s.into(),i.into()));
    }
}
#[derive(Default)]
struct Lowerer<'a> {
    font_files:Vec<(PathBuf,PathBuf,u64,Option<SystemTime>)>,
    font_stacks:BTreeMap<String,StacksId>,declared_fonts:BTreeMap<String,DeclaredFont>,
    b:Rows, errors:Vec<LowerError>, marker:std::marker::PhantomData<&'a ()>
}
fn profiles() {
    for values in [
        vec![],vec![("src","a")],vec![("src","")],vec![("src","?")],
        vec![("other","a"),("src","a"),("src","b"),("src",""),("rendering-intent","bad")],
        vec![("rendering-intent","perceptual"),("src","x"),("rendering-intent","saturation")],
        vec![("rendering-intent","relative-colorimetric"),("src","brand.icc")],
        vec![("rendering-intent","absolute-colorimetric"),("src","y")],
        vec![("rendering-intent","?"),("rendering-intent","Perceptual")]
    ] {
        let mut file=File::default();
        let mut text=String::new();
        let mut rows=vec![];
        let attrs=values.iter().enumerate().map(|(i,&(name,x))|{
            let mut span=Span::default(); span.line=u32::try_from(i).expect("asset offset exceeds u32")+1;
            text.push_str(name);
            rows.push(u32::try_from(text.len()).expect("asset offset exceeds u32"));
            text.push_str(x);
            rows.extend([u32::try_from(text.len()).expect("asset offset exceeds u32"),u32::from(x!="?")]);
            Attr{name:name.into(),value:if x=="?" {Expr::None(span)} else {Expr::Str(x.into(),span)},written:true,span}
        }).collect();
        file.color_profiles.push(contract_syntax::ColorProfileDecl{name:"--brand".into(),attrs,span:Span::default()});
        let mut l=Lowerer::default();
        let _scope=l.declare_color_profiles(&file);
        let mut result=vec![u32::MAX;2];
        if let Some((_,src,intent))=l.b.0.first() {
            for (i,(k,v)) in values.iter().enumerate() {
                if *k=="src" && v==src {result[0]=u32::try_from(i).expect("asset offset exceeds u32")}
                if *k=="rendering-intent" && v==intent {result[1]=u32::try_from(i).expect("asset offset exceeds u32")}
            }
        }
        for e in l.errors {
            let at=e.span.line.wrapping_sub(1);
            result.push(at);
            let name=values.get(at as usize).map_or("",|x|x.0);
            println!("colorerr\t{}\t{}\t{}",hex(name.as_bytes()),at==u32::MAX,hex(e.message.as_bytes()));
        }
        println!("color\t{}\t{}\t{}",hex(text.as_bytes()),words(&rows),words(&result));
    }
}
fn hints() {
    for p in PropId::ALL {
        let name=p.name();
        let wire=images::hint(name).map_or(0,|p|p as u32);
        println!("hint\t{}\t{}",hex(name.as_bytes()),wire);
        let Some((allowed,_))=p.image_hint() else {continue};
        let mut ends=vec![];
        let mut all=String::new();
        for v in allowed {all.push_str(v); ends.push(u32::try_from(all.len()).expect("asset offset exceeds u32"));}
        for tag in [1u8,2] {
            let good=allowed[0];
            for (a,b) in [(good,good),("BAD",good),(good,"BAD"),("BAD","BAD")] {
                let span=Span::default();
                let subject=Box::new(Expr::None(span));
                let some=Box::new(Expr::Str(a.into(),span));
                let none=Box::new(Expr::Str(b.into(),span));
                let expr=if tag==1 {Expr::Ternary(subject,some,none,span)}
                    else {Expr::Match{subject,var:"v".into(),some,none,span}};
                let mut input=vec![tag];
                for x in [a,b] {
                    input.push(0);
                    input.extend(u32::try_from(x.len()).unwrap().to_le_bytes());
                    input.extend(x.as_bytes());
                }
                let err=images::check_value(p,allowed,&expr,span).err().map(|e|e.message).unwrap_or_default();
                println!("value\t{}\t{}\t{}\t{}\t{}",hex(name.as_bytes()),hex(all.as_bytes()),words(&ends),hex(&input),hex(err.as_bytes()));
            }
        }
        for value in allowed.iter().copied().chain(["BAD","", &allowed[0].to_uppercase()]) {
            let span=Span::default();
            let expr=Expr::Str(value.into(),span);
            let err=images::check_value(p,allowed,&expr,span).err().map(|e|e.message).unwrap_or_default();
            let mut input=vec![0];
            input.extend((u32::try_from(value.len()).expect("asset offset exceeds u32")).to_le_bytes());
            input.extend(value.as_bytes());
            println!("value\t{}\t{}\t{}\t{}\t{}",hex(name.as_bytes()),hex(all.as_bytes()),words(&ends),hex(&input),hex(err.as_bytes()));
        }
    }
    for name in ["class","loading","fetchpriority","decoding","-exact-safe-area-extend","Loading"] {
        for tag in ["image","column"] {
            let attrs=["class",name].map(|s|Attr{name:s.into(),value:Expr::None(Span::default()),written:true,span:Span::default()});
            let e=images::check_tag(tag,&attrs).err().map(|e|e.message).unwrap_or_default();
            println!("tag\t{}\t{}\t{}",hex(tag.as_bytes()),hex(name.as_bytes()),hex(e.as_bytes()));
        }
    }
}
fn main() {
    profiles();
    declarations();
    hints();
    icons::observe();
    fonts::observe();

    for line in io::stdin().lock().lines().map(Result::unwrap) {
        let (tag,s)=line.split_once('\t').unwrap();
        let b=decode(s);
        match tag {
            "wav"=>match sounds::parse(&b) {
                Ok(w)=>println!("wav\t{s}\t{}\t{}\t{}\t\t{:x}",w.frames,w.rate,w.channels,Sha256::digest(&b)),
                Err(e)=>println!("wav\t{s}\t0\t0\t0\t{}\t",hex(e.as_bytes()))
            },
            "raster"=>println!("raster\t{s}\t{}",bundled::sniff(&b)),
            "path"=>bundled::observe(std::str::from_utf8(&b).unwrap()),
            _=>panic!()
        }
    }
}
mod symbols;
mod cx {
    use crate::icons::{Resolved,Target};
    #[derive(Default)]
    pub struct LowerCx {
        pub icons:Vec<Resolved>,pub targets:Vec<Target>,pub icon_paths:Option<Vec<std::path::PathBuf>>,
        pub icons_used:Vec<String>,pub icons_computed:bool,pub icons_refused:Vec<String>,
    }
}
use exact_plan::{FamiliesId,StacksId,StackMemberKind};
use std::{path::{Path,PathBuf},collections::BTreeMap,time::SystemTime};
mod font_axes;
struct DeclaredFont {stack:StacksId,faces:Vec<(u16,bool)>}
impl Rows {
    fn font_family(&mut self,_:&str,_:&[exact_plan::builder::Face<'_>])->FamiliesId{FamiliesId(0)}
    fn font_stack(&mut self,_:&[(StackMemberKind,Option<FamiliesId>)])->StacksId{StacksId(8)}
    fn sound(&mut self,name:&str,frames:u32,rate:u32,channels:u8,digest:&str){
        self.0.push((name.into(),format!("{frames} {rate} {channels}"),digest.into()));
    }
}
fn declarations(){
    use contract_syntax::{FontDecl,FontFaceDecl,SoundDecl};
    let span=Span::default();
    for (index,path) in ["a.ttf","a.TTF","a.woff2","assets/.ttf","assets/font.txt","assets/../a.otf","/a.ttf","fonts/face.otf","assets/f.WoFf2","a.OTF/."].into_iter().enumerate() {
        let mut file=File::default();
        file.fonts.push(FontDecl{name:"Example".into(),span,faces:vec![FontFaceDecl{weight:None,italic:false,source:path.into(),span}]});
        let mut l=Lowerer::default();
        let e=l.declare_fonts(&file,(index>0).then(||Path::new("."))).unwrap_err();
        println!("fontdecl\t{}\t{}\t{}\t{}",hex(path.as_bytes()),index>0,e.id=="lower-font-format",hex(e.message.as_bytes()));
    }
    std::fs::create_dir_all("media/assets").unwrap();
    std::fs::write("media/assets/test.wav",b"bad").unwrap();
    for (index,path) in ["a","a","assets/../clip.wav","/clip","not/clip.wav","assets/test.wav"].into_iter().enumerate(){
        let mut file=File::default();
        file.sounds.push(SoundDecl{source:path.into(),span});
        let mut l=Lowerer::default();
        let e=l.declare_sounds(&file,(index>0).then(||Path::new("media"))).unwrap_err();
        println!("sounddecl\t{}\t{}\t{}\t{}",hex(path.as_bytes()),index>0,e.id=="lower-sound-format",hex(e.message.as_bytes()));
    }
}
