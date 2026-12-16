// Reference fragments use the original Rust function bodies. The stand-ins
// carry only the fields these functions read from parsed syntax and Restore.
#[allow(dead_code)]
enum Op { Restore{line:u32,remove:u32,lines:Vec<String>,newline:bool}, Other }
#[derive(Clone,Copy)]
struct Span {line:u32,col:u32,end_col:u32}
impl Span {fn span(&self)->Span{*self}}
struct Attr {span:Span,value:Span}
include!("bodies.rs");
#[path="abi/forma_edit.rs"] mod k;
fn hex(s:&str)->String{s.as_bytes().iter().map(|x|format!("{x:02x}")).collect()}
fn check(a:&str,b:&str,emit:bool){
    let mut dst=vec![0;6*a.len()+20];
    let n=k::cli_string_literal(a.as_bytes(),&mut dst).unwrap();
    assert_eq!(&dst[..usize::try_from(n).unwrap()],string_literal(a).as_bytes(),"{a:?}");
    let (d,cut)=scan(a);
    let cut=cut.map_or(u32::MAX,|v|v as u32);
    let mut pair=[0;2];
    assert_eq!(k::cli_history_scan(a.as_bytes(),&mut pair),Ok(2));
    assert_eq!(pair,[d as u32,cut],"{a:?}");
    assert_eq!(k::cli_depth(a.as_bytes()),Ok(depth(a) as i64),"{a:?}");
    assert_eq!(k::cli_edit_param_word(a.as_bytes()),Ok(word(a)),"{a:?}");
    assert_eq!(k::cli_history_overlap(a.as_bytes(),b.as_bytes()),Ok(overlap(a,b) as i64),"{a:?} {b:?}");
    let op=inverse(a,b);
    let Op::Restore{line,remove,ref lines,newline}=op else{panic!()};
    let mut m=[0;6];
    assert_eq!(k::cli_inverse(a.as_bytes(),b.as_bytes(),&mut m),Ok(6));
    assert_eq!([m[0],m[1],m[2],m[5]],[line,remove,lines.len() as u32,newline as u32],"{a:?} {b:?}");
    let put=lines.join("\n");
    assert_eq!(put,&a[m[3] as usize..m[4] as usize],"{a:?} {b:?}");
    let n=k::cli_restore(b.as_bytes(),put.as_bytes(),line,remove,m[2],m[5],&mut dst).unwrap();
    let expected=restore(b,&op).unwrap();
    assert_eq!(&dst[..usize::try_from(n).unwrap()],expected.as_bytes(),"{a:?} {b:?}");
    let diff=file_diff("x",a,b);
    dst.resize(diff.len(),0);
    assert_eq!(k::cli_file_diff(b"x",a.as_bytes(),b.as_bytes(),&mut dst),Ok(diff.len() as i64));
    assert_eq!(dst,diff.as_bytes(),"{a:?} {b:?}");
    if emit{
        println!("L\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{line}\t{remove}\t{}\t{}\t{}\t{}\t{}",hex(a),hex(b),d as u32,cut,depth(a),word(a),overlap(a,b) as i64,lines.len(),hex(&put),newline as u32,hex(&expected),hex(&diff));
    }
}
fn range(s:&str,k:u32,start:u32,end:u32,same:bool,emit:bool){
    let attr=Attr{span:Span{line:1,col:k+1,end_col:k+1},value:Span{line:if same {1}else{2},col:start+1,end_col:end+1}};
    let expected=value_range(&[s.to_owned()],&attr,"R");
    let mut pair=[0;2];
    let code=match expected {
        Ok((a,b))=>{pair=[a as u32,b as u32];2},
        Err(e) if e=="R: its parentheses close on another line: edit it by hand"=>-5,
        Err(e)=>{assert_eq!(e,"R is written over more than one line: edit it by hand");-4}
    };
    let mut got=[0;2];
    assert_eq!(k::cli_value_range(s.as_bytes(),k,start,end,same,false,&mut got),Ok(code),"{s:?} {start} {end}");
    assert_eq!(got,pair,"{s:?} {start} {end}");
    if emit{println!("R\t{}\t{k}\t{start}\t{end}\t{same}\t{code}\t{}\t{}",hex(s),pair[0],pair[1])}
}
fn main(){
    let inputs=["","\n","\n\n","a","a\n","a\nb","a\nb\nc\n","a\nx\nc","_","_x-42","1","-a","é","x/y","//x","((a)","(\")\\\"//\")// (","))(","💬//","border","border-top","border-bottom-color","border-left-color","border-right","border-style","border-spacing","border-collapse","border-image","border-radius","border-width","border-left-top"];
    for (i,x) in inputs.iter().enumerate(){check(x,inputs[(i+3)%inputs.len()],true)}
    for (a,b) in [("a\nb\nc","a\nx\nc"),("a","a\n"),("a\n","a"),("",""),("a\nb","a"),("a","a\nb"),("a\na","a\na\na"),("b\nx","x"),("border-left","border-left-color"),("border","border-right"),("border-top","border-left-top"),
        ("border-left-bottom","border-bottom"),("border-bottom","border-left-bottom"),
        ("border-left-bottom","border-left"),("border-right-bottom","border-bottom"),
        ("border-bottom-top","border-top"),("border-right-left","border-right")] {check(a,b,true)}
    for (s,k,x,y,same) in [("x=1",4,3,3,true),("x=1",4,2,3,true),("x=1",0,2,3,true),("x= (1 )",0,4,5,true),("x=\t-(2\t)",0,5,6,true),("x=(1",0,3,4,true),("x=-",0,2,3,true),("x=-  ",0,2,5,true),("x=1",0,2,3,false),("x=1",0,2,4,true),("x=1",1,0,3,true),("x=1",0,3,2,true),("x=\u{a0}1",0,4,5,true),("x=\"(//\" y=(2",0,2,7,true)] {range(s,k,x,y,same,true)}
    if std::env::args().any(|x|x=="sweep"){
        let mut seed=0x7949d05eu32;
        let mut next=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;seed as usize};
        let grammar=["\n","\r"," ","\t","(",")","\\","//","\"","é","😀","\0","x","-","=","border-","right","top","left","_","0","\u{80}"];
        let mut cases=0;
        for i in 0..1_000_000{
            let mut s=String::new();
            for _ in 0..next()%12 {s.push_str(grammar[next()%grammar.len()]);}
            let b=if i%2==0{inputs[next()%inputs.len()]}else{&s[s.char_indices().nth(next()%5).map_or(s.len(),|x|x.0)..]};
            if i%16==0 {
                let sides=["top","right","bottom","left"];
                let a=format!("border-{}-{}",sides[next()%4],sides[next()%4]);
                let b=format!("border-{}",sides[next()%4]);
                check(&a,&b,false);
            } else { check(&s,b,false); }
            let start=s.char_indices().nth(next()%5).map_or(s.len(),|x|x.0);
            let end=s.char_indices().nth(next()%8).map_or(s.len(),|x|x.0);
            range(&s,0,start as u32,end as u32,next()%5!=0,false);
            cases+=1;
        }
        println!("sweep {cases}");
    }
}
