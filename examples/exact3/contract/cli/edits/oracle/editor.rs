include!("original_editor.rs");
include!("loan.rs");
include!("editor_inputs.rs");
#[cfg(generated)]
include!("inline_bytes.rs");

fn check(src:&str,file:&File){
    let loan=AstLoan::from_file(file);
    let (meta,text)=match original(src,file){
        Ok(None)=>([0;4],String::new()),
        Ok(Some(out))=>([1,0,0,0],out),
        Err(e)=>([2,e.span.line,e.span.col,e.span.end_col],e.message),
    };
    #[cfg(not(generated))]
    println!("{}",serde_json::json!([src,loan.bytes,loan.rows,meta,text]));
    #[cfg(generated)] {
        let (got,bytes)=inline_bytes(src,&loan);
        assert_eq!((got,bytes),(meta,text.into_bytes()),"{src}");
    }
}

const SPECIAL:[u64;8]=[0,1<<63,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,1,0x8000000000000001,0x7fefffffffffffff];
fn number(src:&str,file:&mut File,bits:u64){
    let Node::Element{attrs,..}=&mut file.components[0].view[0] else {panic!()};
    let span=attrs[0].value.span();
    attrs[0].value=Expr::Number(f64::from_bits(bits),span);
    check(src,file);
}
fn parse_raw(src:&str)->File{
    contract_syntax::parse_source_partial_raw(src,0).unwrap_or_else(|mut p|panic!("{src}: {:?}",p.errors.remove(0)))
}
fn main(){
    let source="component App:\n  view:\n    column --n=1:\n      text \"x\" width=\"var(--n)\"\n";
    let mut numeric=parse_raw(source);
    #[cfg(not(generated))]
    {
        for src in inputs() {check(&src,&parse_raw(&src));}
        for i in 0..9 {
            let mut file=parse_raw(source);
            let node=&mut file.components[0].view[0];
            let Node::Element{attrs,span,..}=node else {panic!()};
            let attr=attrs[0].clone();
            let span=*span;
            match i {
                0=>file.names.extents.clear(),
                1=>attrs[0].name="hover --n".to_owned(),
                2=>*node=Node::WithStyle{attrs:vec![attr],body:vec![],span},
                3=>file.styles.push(contract_syntax::ast::StyleDecl{name:"Reusable".into(),
                    base:None,params:vec![],attrs:vec![],reduced_motion:vec![attr],span}),
                4=>attrs.push(attr),
                5=>file.styles.push(contract_syntax::ast::StyleDecl{name:"Reusable".into(),
                    base:None,params:vec![],attrs:vec![Attr{name:"color".into(),..attr}],reduced_motion:vec![],span}),
                6=>{file.names.extents.insert(attr.span,Span::at(4,1,32,0));},
                7=>attrs[0].value=Expr::Template(vec![],attr.span),
                _=>attrs[0].value=Expr::Template(vec![TemplatePart::Expr(attr.value)],attr.span),
            }
            check(source,&file);
        }
        let commented=source.replace("--n=1:","--n=1: // note");
        let mut file=parse_raw(&commented);
        let Node::Element{attrs,..}=&file.components[0].view[0] else{panic!()};
        file.names.extents.insert(attrs[0].span,Span::at(3,1,24,0));
        check(&commented,&file);
        let siblings="component App:\n  view:\n    column:\n      column --a=\"red\":\n        text \"A\" color=\"var(--a)\"\n      column --b=\"green\":\n        text \"B\" color=\"var(--b)\"\n      text \"C\" color=\"var(--b)\"\n";
        check(siblings,&parse_raw(siblings));
        for bits in SPECIAL {number(source,&mut numeric,bits);}
        for (attrs,read) in [
            ("--x=\"red\"","color=\"var(--x)\""),
            ("--x=\"var(--y)\" --y=\"blue\"","color=\"var(--x)\""),
            ("--x=\"var(--y)\" --y=\"var(--x)\"","color=\"red\""),
            ("--x=\"var(--y)\"","color=\"var(--x)\""),
            ("--x=\"red\"","class=\"a\""),
            ("--x=\"red\"","color=true"),
            ("--x=\"red\"","color=2"),
            ("--x=\"red\"","color=\"plain\""),
            ("--x=\"red\"","color=\"var(--absent, red)\""),
            ("--x=``","color=\"var(--x)\""),
            ("--x=\"green\"","color=`var(--x)`"),
            ("--x=\"red\"","color=``"),
            ("--x=\"red\"","color=`${n}`"),
            ("--x=\"red\"","color=\"var(--x, var(--x))\""),
            ("","color=\"var(--x)\""),
        ]{
            let src=format!("component App:\n  view:\n    column {attrs}:\n      text \"x\" {read}\n");
            check(&src,&parse_raw(&src));
        }
    }
    #[cfg(generated)]
    {
        let count=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
        let src="component App:\n  view:\n    column --x=\"red\":\n      text \"x\" color=\"var(--x)\"\n";
        let mut file=parse_raw(src);
        for i in 0..count {
            let bits=SPECIAL.get(i).copied().unwrap_or((i as u64).wrapping_mul(0x9e3779b97f4a7c15));
            number(source,&mut numeric,bits);
            let Node::Element{attrs,..}=&mut file.components[0].view[0] else {panic!()};
            let span=attrs[0].value.span();
            let text=match i%5 {
                0=>format!("#{i:06x}"),1=>format!("var(--x, {i})"),
                2=>format!("rgb(1, 2, {i})"),3=>format!("var(--absent{i})"),_=>format!("{i}π"),
            };
            attrs[0].value=Expr::Str(text,span);
            check(src,&file);
        }
        println!("editor={count} numbers={count}");
    }
}
