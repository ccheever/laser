use contract::{CompileError, edits};
use contract_syntax::{Span,lex_raw::{scan_raw,RawKind}};
use cssparser::{Parser,ParserInput};
include!("reference.rs");
mod adapted{
    use super::Span;
    include!("span_adapter.rs");
    include!("sha_adapter.rs");
}
mod css_adapted{
        include!("css_adapter.rs");
        pub fn ends(v:&Value)->(u32,u32){(v.first,v.last)}
}

struct Seed(u64);
impl Seed {
    fn draw(&mut self,n:usize)->usize{
        self.0^=self.0<<13;
        self.0^=self.0>>7;
        self.0^=self.0<<17;
        (self.0 as usize)%n
    }
    fn string(&mut self,words:&[&str])->String{
        let mut s=String::new();
        for _ in 0..self.draw(10){
            s.push_str(words[self.draw(words.len())]);
        }
        s
    }
}

fn compare_css(s:&str,decl:bool,mut budget:usize) {
    let mut input=ParserInput::new(s);
    let mut parser=Parser::new(&mut input);
    if let Ok(t)=parser.next_including_whitespace_and_comments(){
        let kind=if t.is_parse_error(){255}else{css::kind(t.serialization_type())};
        let mut end=[0];
        let got=cli_k::css_tokens::cli_css_token(s.as_bytes(),0,&mut end).unwrap();
        assert_eq!(got,kind,"token {s:?}");
        if kind!=255 { assert_eq!(end[0] as usize,parser.position().byte_index(),"end {s:?}"); }
    }
    let mut a=css::Scope::new();
    let mut b=css_adapted::Scope::new();
    a.insert("--x",css::resolve("2",&[],false,&mut 8).unwrap());
    b.insert("--x",css_adapted::resolve("2",&[],false,&mut 8).unwrap());
    let mut left=budget;
    let expected=css::resolve(s,&[a],decl,&mut left).map(|v|(css::ends(&v),v.text,v.changed,v.reads));
    let actual=css_adapted::resolve(s,&[b],decl,&mut budget).map(|v|(css_adapted::ends(&v),v.text,v.changed,v.reads));
    assert_eq!((actual,budget),(expected,left),"resolve {s:?} decl={decl}");
}

fn compare_fix(id:&str,text:&str,slate:bool){
    let e=CompileError{pass:"type",id:id.into(),message:String::new(),span:Span::at(1,1,2,0),file:None,related:Box::new([])};
    let mut meta=[0;3];
    let mut tmp=[0;4096];
    let mut dst=[0;8192];
    let mut stack=[0;512];
    let out=if slate{
        cli_k::slate::cli_slate_legacy_fix(id.as_bytes(),text.as_bytes(),1,1,2,&mut stack,&mut meta,&mut dst,&mut tmp).unwrap()
    } else{
        cli_k::calls::cli_edits_calls(id.as_bytes(),text.as_bytes(),1,1,2,&mut meta,&mut dst,&mut tmp).unwrap()
    };
    let fixes=edits::fixes_for_error(&e,"app",text);
    let expected=fixes.first().map(|f|{
        let r=&f.files[0].replacements[0];
        (r.start,r.end,r.text.as_bytes(),f.title.as_bytes())
    });
    let answer=(out>0).then(||(meta[0] as usize,meta[1] as usize,&dst[..meta[2]as usize],&dst[meta[2]as usize..out as usize]));
    assert!(out>=0,"{text:?}");
    assert_eq!(answer,expected,"{id} {text:?}");
    if slate{
        let n=cli_k::slate::cli_record_copy_replacement(text.as_bytes(),1,1,2,&mut stack,&mut meta,&mut dst).unwrap();
        assert_eq!((n>0).then(||&dst[..n as usize]),expected.map(|x|x.2),"{text:?}");
    }
}

fn compare_local(id:&str,text:&str,message:&str,suggest:bool){
    let end=text.lines().next().map_or(1,|line|line.len()as u32+1);
    let e=CompileError{pass:"type",id:id.into(),message:message.into(),span:Span::at(1,1,end,0),file:None,related:Box::new([])};
    let mut meta=[0;3];
    let mut tmp=[0;2048];
    let mut dst=[0;4096];
    let mut stack=[0;128];
    let n=if suggest{
        cli_k::suggest::cli_edits_suggest(id.as_bytes(),text.as_bytes(),1,1,end,message.as_bytes(),
            u32::MAX,&[],&mut stack,&mut meta,&mut dst,&mut tmp).unwrap()
    }else{
        cli_k::renames::cli_edits_renames(id.as_bytes(),text.as_bytes(),1,1,end,message.as_bytes(),
            &mut meta,&mut dst,&mut tmp).unwrap()
    };
    let fixes=edits::fixes_for_error(&e,"app",text);
    let expected=fixes.first().map(|f|{
        let r=&f.files[0].replacements[0];
        (r.start,r.end,r.text.as_bytes(),f.title.as_bytes())
    });
    let actual=(n>0).then(||(meta[0]as usize,meta[1]as usize,&dst[..meta[2]as usize],&dst[meta[2]as usize..n as usize]));
    assert!(n>=0,"{text:?}");
    assert_eq!(actual,expected,"{id} {text:?} {message:?}");
}

mod original {
    use contract_syntax::{SyntaxError,Span,lex_raw::{scan_raw,RawKind}};
    include!("original_location.rs");
    pub fn locate(before:&str, after:&str, l:u32,c:u32)->(u32,u32,u32,String){
        let err=original_location(before,after,SyntaxError{id:"x",message:"why?".into(),span:Span::at(l,c,c+2,0)});
        (err.span.line,err.span.col,err.span.end_col,err.message)
    }
}

fn compare_location(src:&str,l:u32,c:u32) {
    let after=format!("\n  {src}");
    let mut a=[0;1024];
    let mut b=[0;1024];
    let mut stack=[0;128];
    let mut meta=[0;3];
    let mut dst=[0;128];
    let n=cli_k::location::cli_edits_location(src.as_bytes(),after.as_bytes(),b"why?",l,c,c+2,&mut a,&mut b,&mut stack,&mut meta,&mut dst).unwrap();
    let want=original::locate(src,&after,l,c);
    let msg=std::str::from_utf8(&dst[..n as usize]).unwrap();
    assert_eq!((meta[0],meta[1],meta[2],msg),(want.0,want.1,want.2,want.3.as_str()),"{src:?} {l} {c}");
}

fn main(){
    let mut seed=Seed(0x5f15d222a2);
    let mut count=0;
    let mut tokens=0;
    let mut invalid=0;
    while tokens<1_000_000 {
        let index=count%256;
        let mut css=seed.string(&["var(--x)","VAR(--y,","[","(",")","]","{","}","1","1e","@","#","+","--","-",".","%","e","\"","'","\\","\\6e ","/","*","/*","*/"," ","url(","url(a)","env(","attr(","inherit","revert-layer","rgb(","--x",",","=","\n","\r","\0","\t","é","🌠"]);
        if count%7==0 {css.insert(0,char::from(index as u8));}
        if count%1024==0 {css=format!("{}x{}","(".repeat(65),")".repeat(65));}
        compare_css(&css,seed.draw(2)==1,seed.draw(12));
        tokens+=usize::from(!css.is_empty());
        let expr=seed.string(&["x","y","é","a","b","9","_",".","z=1","(","[","]","{","}",")","\\","\"a,b\"","//"," ","\t",",","\n","\r","--x","\"","="]);
        let line=seed.draw(5) as u32;
        let col=seed.draw(25) as u32;
        let end=seed.draw(25) as u32;
        let span=Span::at(line,col,end,0);
        assert_eq!(adapted::span_byte_range(&expr,span),edits::span_byte_range(&expr,span),"{expr:?} {span:?}");
        assert_eq!(adapted::sha256_revision(&expr),edits::sha256_revision(&expr),"{expr:?}");
        let scan=scan_raw(&expr).iter().any(|t|t.kind==RawKind::Ident && t.text(&expr).starts_with("--"));
        assert_eq!(cli_k::styles::cli_migrate_source(expr.as_bytes(),&mut [0;512]).unwrap(),i32::from(scan),"{expr:?}");
        compare_fix("type-legacy-record-copy",&format!("R({expr}, x=2)"),true);
        let (id,s)=match seed.draw(4){
            0=>("syntax-method-form",format!("map({expr}, x)")),
            1=>("syntax-method-form",format!("length({expr})")),
            2=>("syntax-brace-call-parens",format!("text {expr} //end")),
            _=>("lower-list-virtualized",format!("list({expr})")),
        };
        compare_fix(id,&s,false);
        let (id,text)=match count%4{
            0=>("syntax-nested-optional",format!("{expr}T??")),
            1=>("lower-unknown-tag",format!("{expr}hstack")),
            2=>("type-unknown-method",format!("{expr}.contains(x)")),
            _=>("syntax-renamed-attr",format!("{expr}size")),
        };
        compare_local(id,&text,&expr,false);
        let (id,text,msg)=match count%5{
            0=>("syntax-no-out-member",format!("{expr}out"),expr.clone()),
            1=>("type-refinement-unproved",expr.clone(),format!("satisfies `{expr}..5`")),
            2=>("type-match-nonexhaustive",format!("match x {expr}"),format!("missing arm(s): `{expr}`, `A`")),
            3=>("type-hole",expr.clone(),format!("typed hole `?` (x): expected `x`; candidates: [{expr}]; in scope: (none)")),
            _=>("analyze-undeclared-capability",format!("app uses [{expr}]"),format!("declare `{expr}`"))
        };
        compare_local(id,&text,&msg,true);
        compare_location(&expr,line,col);
        let mut dst=[0;1024];
        let n=cli_k::wire::cli_edits_quote(expr.as_bytes(),&mut dst).unwrap();
        assert_eq!(&dst[..n as usize],serde_json::to_string(&expr).unwrap().as_bytes(),"{expr:?}");
        if index>=128 {
            let bad=[index as u8];
            assert!(std::str::from_utf8(&bad).is_err());
            assert_eq!(cli_k::span::cli_span_byte_range(&bad,1,1,2,&mut [0;2]).unwrap(),-2);
            assert_eq!(cli_k::styles::cli_migrate_source(&bad,&mut [0;1]).unwrap(),-2);
            invalid+=1;
        }
        count+=1;
    }
    println!("tokens={tokens} css={count} spans={count} sha={count} scans={count} calls={count} slate={count} copies={count} renames={count} suggestions={count} locations={count} quotes={count} invalid={invalid}");
}
