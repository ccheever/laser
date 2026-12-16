use contract::{edits::fixes_for_error,CompileError};
use contract_syntax::Span;
use serde_json::json;
fn emit(id:&str,text:&str,line:u32,a:u32,b:u32,msg:&str){
    let e=CompileError{pass:"type",id:id.into(),message:msg.into(),span:Span::at(line,a,b,0),file:None,related:Box::new([])};
    let fixes=fixes_for_error(&e,"app",text);
    assert!(fixes.len()<=1);
    let row=fixes.first().map(|f|{
        let r=&f.files[0].replacements[0];
        assert_eq!(f.applicability.as_str(),"machine-applicable");
        (r.start,r.end,&r.text,&f.title)
    });
    println!("{}",json!([id,text,line,a,b,msg,row]));
}
fn main(){
    for s in ["hstack","vstack","divider","span","img","image","unknown","hstack-","hstack2",""]{
        emit("lower-unknown-tag",s,1,1,1,"");
    }
    for id in ["lower-unknown-attr","lower-renamed-attr","type-unknown-prop","syntax-renamed-attr","ignored"]{
        for s in ["size","fontSize","fontWeight","background","press-scale","-exact-press-color","other"," .size="]{
            emit(id,s,1,1,1,"");
        }
    }
    for s in ["a??","a?", "??", "a ??","x?? ??","?a??","x-y??", "x: a_b9[]??","x: list<T>??","z:é??","a??\nb??", "b\nx??"]{
        emit("syntax-nested-optional",s,1,1,2,"");
    }
    for id in ["type-unknown-method","type-refused-idiom","type-unknown-name","type-unknown-field","type-member-non-record","syntax-refused-idiom","syntax-method-call","unrelated"]{
        for s in ["Math.floor","Math.round(x)","Math.ceil(1)","x.contains(y)","x.replace(z)","x.substring(x)"]{
            emit(id,s,1,1,3,"");
        }
    }
    for s in ["Math.floor x", "123456Math.floor","1234567Math.floor","12.contains(","1.contains(",".contains( abc","Math.ceil(Math.floor", "x.contains( .substring(", "x.replace (",""]{
        for a in [1,11,12]{
            emit("type-unknown-method",s,1,a,a,"");
        }
    }
    emit("type-refused-idiom","abc\nabcde.replace(\nxyz",2,1,1,"try replaceAll");
    emit("type-refused-idiom","abc\nabcde.replace(\nxyz",2,1,1,"try something");
    emit("syntax-nested-optional","x",2,1,1,"");
}
