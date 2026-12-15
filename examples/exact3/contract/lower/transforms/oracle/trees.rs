#[path="tx_tree.rs"]
mod tx_tree;

fn tree_cases(v:&mut String) {
    use contract_syntax::{Node,Expr,Span,Attr,BinOp};
    use crate::{a11y_merge,chrome,swipe_rows};
    use projection::add;
    let span=Span::default();
    let mut details=String::new();
    chrome_cases(v);
    let s=|name:&str|Expr::Str(name.into(),span);
    let var=|name:&str|Expr::Ident(name.into(),span);
    let attr=|name:&str,value|Attr{name:name.into(),value,written:true,span};
    let el=|tag:&str,attrs,children|Node::Element{tag:tag.into(),positional:vec![],attrs,children,span,instance:3};
    let text=|e|Node::Element{tag:"text".into(),positional:vec![e],attrs:vec![],children:vec![],span,instance:4};
    let each=|body|Node::Each{tag:1,var:"e".into(),index:None,list:Expr::Call("stack".into(),vec![var("nav")],span),key:var("e"),body,span};
    let when=|then,otherwise|Node::When{tag:2,cond:Expr::Binary(BinOp::Eq,Box::new(Expr::Member(Box::new(var("e")),"name".into(),span)),Box::new(s("page")),span),then,otherwise,span};
    let label=||attr("aria-label",s("name"));
    let merge=||attr("a11y-merge",Expr::Bool(true,span));
    let a=||text(s("a"));
    let b=||text(var("x"));
    let mut cases=vec![
        el("row",vec![],vec![a()]),
        el("row",vec![attr("a11y-merge",s("true"))],vec![]),
        el("row",vec![attr("a11y-merge",Expr::Bool(false,span))],vec![a()]),
        el("row",vec![merge(),label()],vec![]),
    ];
    for children in [
        vec![],vec![a()],vec![b()],vec![a(),a()],vec![a(),b()],vec![b(),a()],vec![b(),b()],
        vec![text(s(""))],vec![text(s("")),a()],vec![when(vec![a()],vec![])],vec![when(vec![a()],vec![b()])],
        vec![each(vec![a()])],vec![el("image",vec![attr("alt",s("img"))],vec![])],
        vec![el("button",vec![label()],vec![a()])],vec![el("row",vec![merge()],vec![a()])],
        vec![el("row",vec![attr("aria-hidden",s("true"))],vec![a()])],
        vec![el("row",vec![attr("role",s("switch"))],vec![a()])],
        vec![el("row",vec![attr("display",s("flex"))],vec![a()])],
        vec![el("row",vec![attr("display",s("none"))],vec![a()])],
        vec![el("row",vec![label()],vec![a()])],
    ] {cases.push(el("column",vec![merge()],children));}
    for node in cases{
        let mut view=vec![node];
        let t=tx_tree::Tree::from(&view,span);
        let needs=a11y_merge::needs_pass(&view);
        let r=a11y_merge::lower_a11y_merge(&mut view);
        writeln!(details,"{view:?} {r:?}").unwrap();
        let err=r.err().unwrap_or_default();
        let mut counts=[0u32;3];
        for n in Node::walk(&view){
            if let Node::Element{attrs,..}=n{
                for a in attrs.iter().filter(|a|!a.written){
                    if a.name=="aria-hidden"{counts[0]+=1;}
                    if a.name=="aria-label"{counts[1]+=1;}
                }
            }
        }
        counts[2]=u32::try_from(err.len()).unwrap();
        let msg=err.first().map_or(String::new(),|e|hex(e.message.as_bytes()));
        writeln!(v,"a11y\t{}\t{}\t{}\t{needs}\t{}\t{msg}",hex(&t.data),words(&t.rows),words(&t.attrs),words(&counts)).unwrap();
    }
    for value in [s(""),s("static"),var("dynamic")] {
        for children in [vec![],vec![a()],vec![b()]] {
            let item=Node::Use{name:"Title".into(),args:vec![attr("value",value.clone())],children,span};
            let mut view=vec![el("column",vec![merge()],vec![item])];
            let mut t=tx_tree::Tree::from(&view,span);
            let template=var("value");
            let templates=[("Title".to_owned(),Some(template.clone()))].into();
            let resolved=contract_syntax::inline::subst_values(&template,&[("value".to_owned(),value.clone())].into());
            t.rows[3*12+10]=u32::try_from(t.exprs.len()).unwrap();
            if let Expr::Str(text,_)=&resolved{t.rows[3*12+11]=add(&mut t.data,text.as_bytes());}
            let r=a11y_merge::lower_a11y_merge_with_templates(&mut view,Some(&templates));
            writeln!(details,"{view:?} {r:?}").unwrap();
            let Node::Element{attrs,..}=&view[0] else {unreachable!()};
            let mode=match attrs.iter().find(|a|a.name=="aria-label").map(|a|&a.value) {
                Some(Expr::Str(..))=>1,Some(_)=>2,None=>0,
            };
            assert_eq!(mode==0,r.is_err());
            writeln!(v,"template\t{}\t{}\t{}\t{mode}",hex(&t.data),words(&t.rows),words(&t.attrs)).unwrap();
        }
    }
    for i in 0..15 {
        let routes=if i==0{String::new()}else{format!("routes nav\n  page \"/\" {}\n\n",if i==1{"Other"}else{"Page"})};
        let file=contract_syntax::parse(&format!("{routes}component Page:\n  chrome:\n    title = \"Hello\"\n    scroll-edge = primary\n    tab-bar = {}\n  view:\n    text(\"hi\")\n",if i==2{"visible"}else if (7..13).contains(&i){"false"}else{"true"})).unwrap();
        assert_eq!(chrome::needs_pass(&file),!file.names.vnext().unwrap().chrome.is_empty());
        let mut scroll=vec![];
        if i==5{scroll.push(attr("id",s("scroll")));}
        if i==11{scroll.push(attr("overflow-y",s("hidden")));}
        let children=if i==3{vec![]}else{vec![el(if i==6{"list"}else{"scroll"},scroll,vec![])]};
        let root=if i==10{vec![]}else{vec![el("column",vec![],children)]};
        let mut arm=when(root,vec![]);
        let route=if i==12 {"other"} else {"page"};
        if let Node::When{cond:Expr::Binary(_,_,r,_),..}=&mut arm { **r=s(route); }
        // The same route condition at root or after a closed stack loop
        // must not receive the edits of a condition inside the loop.
        let mut view=match i {
            13=>vec![arm],
            14=>vec![each(vec![]),arm],
            _=>vec![each(vec![arm])],
        };
        if i==8||i==9{
            view.push(el("row",vec![attr("role",s("tablist")),attr("display",if i==8{s("grid")}else{var("vis")})],vec![]));
            if let Node::Element{instance,..}=view.last_mut().unwrap(){*instance=0;}
        }
        let mut t=tx_tree::Tree::from(&view,span);
        let mut decls=vec![];
        let mut rt=vec![];
        for (name,d) in &file.names.vnext().unwrap().chrome{
            let tab=match d.tab_bar{Some(Expr::Bool(true,_))=>1,Some(Expr::Bool(false,_))=>2,Some(_)=>3,None=>0};
            decls.extend([add(&mut t.data,name.as_bytes()),d.scroll_edge_primary as u32,if d.title.is_some(){0}else{u32::MAX},u32::MAX,tab]);
        }
        for r in file.routes.iter().flat_map(|x|&x.rows){
            rt.extend([add(&mut t.data,r.component.as_ref().unwrap().as_bytes()),add(&mut t.data,r.name.as_bytes())]);
        }
        for (id,node) in tx_tree::index(&view).iter().enumerate(){
            match node{
                Some(Node::Each{..})=>t.rows[id*12+10]=1,
                Some(Node::When{..})=>t.rows[id*12+10]=add(&mut t.data,route.as_bytes()),
                Some(Node::Element{attrs,..})=>t.rows[id*12+11]=(crate::overflow::Overflow::of(attrs,"scroll").scrolls_y()!=Some(false)) as u32,
                _=>{}
            }
        }
        let r=chrome::lower_chrome(&mut view,&file);
        writeln!(details,"{view:?} {r:?}").unwrap();
        let err=r.err().unwrap_or_default();
        let mut counts=[0u32;6];
        for n in Node::walk(&view){
            if let Node::Element{tag,attrs,..}=n{
                if tag=="head"{counts[2]+=1;}
                for a in attrs.iter().filter(|a|!a.written){
                    match a.name.as_str(){"id"=>counts[0]+=1,"navigationScroll"=>counts[1]+=1,"navigationBar"=>counts[3]+=1,"display"=>counts[4]+=1,_=>{}}
                }
            }
        }
        counts[5]=u32::try_from(err.len()).unwrap();
        let msg=err.first().map_or_else(||"-".into(),|e|hex(e.message.as_bytes()));
        writeln!(v,"chrome\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{msg}",hex(&t.data),words(&t.rows),words(&t.attrs),words(&decls),words(&rt),file.routes.is_some(),words(&counts)).unwrap();
    }
    for mask in 0..32 {
        let mut attrs=vec![attr("color",s("black"))];
        for (bit,a) in [attr("delete",var("remove")),attr("disabled",Expr::Bool(true,span)),attr("id",s("item")),attr("testId",s("first")),attr("-exact-row-look",s("row"))].into_iter().enumerate(){
            if mask&(1<<bit)!=0{attrs.push(a);}
        }
        let view=vec![el("row",attrs.clone(),vec![a()])];
        let t=tx_tree::Tree::from(&view,span);
        let kept=swipe_rows::stray(&attrs);
        let indices=kept.as_ref().map(|xs|xs.iter().map(|a|u32::try_from(attrs.iter().position(|b|a==b).unwrap()).unwrap()).collect::<Vec<_>>()).unwrap_or_default();
        let cells=swipe_rows::cells(&view);
        let warning=swipe_rows::unplaced(&view,&[]);
        let expanded=swipe_rows::expand_row_deletes(&[el("list",vec![],view.clone())],&[]);
        writeln!(details,"{cells:?} {warning:?} {expanded:?}").unwrap();
        let mut sizes=vec![];
        if let Some(nodes)=cells{
            for n in Node::walk(&nodes){
                if let Node::Element{attrs,..}=n{sizes.push(u32::try_from(attrs.len()).unwrap());}
            }
        }
        let msg=warning.first().map_or(String::new(),|e|hex(e.message.as_bytes()));
        writeln!(v,"swipe\t{}\t{}\t{}\t{}\t{}\t{}\t{msg}",hex(&t.data),words(&t.rows),words(&t.attrs),kept.is_some(),words(&indices),words(&sizes)).unwrap();
    }
    for i in 0..10 {
        let content=||el("row",vec![attr("id",s("main"))],vec![a()]);
        let children=match i{
            0=>vec![],
            1=>vec![content(),content()],
            2=>vec![when(vec![content()],vec![content()])],
            3=>vec![each(vec![content()])],
            4=>vec![el("column",vec![],vec![content()])],
            _=>vec![content()],
        };
        let mut attrs=vec![attr("swipeContent",s("main"))];
        if i==5{attrs.push(attr("padding",s("10")));}
        if i==6{attrs.push(attr("class",s("active")));}
        if i==7{attrs.push(attr("swipeContent",s("different")));}
        if i==8{attrs.push(attr("delete",var("go")));}
        let node=el(if i==8{"row"}else{"scroll"},attrs,children);
        let mut t=tx_tree::Tree::from(std::slice::from_ref(&node),span);
        for (j,e) in t.exprs.iter().enumerate(){
            t.attrs[j*4+3]=u32::try_from(t.exprs.iter().position(|v|e==v).unwrap()).unwrap();
        }
        let styled=swipe_rows::grouped(&node,&|n,swiped|{
            let mut copy=n.clone();
            if let Node::Element{attrs,..}=&mut copy{
                attrs.insert(0,attr("ua:grouped-row-separator",s("separator")));
                attrs.insert(0,attr("ua:padding-left",s("inset")));
                attrs.push(attr("was-swiped",Expr::Bool(swiped,span)));
            }
            copy
        });
        writeln!(details,"{styled:?}").unwrap();
        let count=Node::walk(std::slice::from_ref(&styled)).filter(|n|matches!(n,Node::Element{attrs,..} if attrs.iter().any(|a|a.name=="was-swiped" && matches!(a.value,Expr::Bool(true,_))))).count();
        let mode=if count==0{0}else if matches!(styled,Node::Element{ref attrs,..} if attrs.iter().any(|a|a.name=="swipeTrailing")){1}else{2};
        writeln!(v,"grouped\t{}\t{}\t{}\t{mode}\t{count}",hex(&t.data),words(&t.rows),words(&t.attrs)).unwrap();
    }
    fs::write(env::var("TRANSFORM_DETAILS").unwrap(),details).unwrap();
}

#[path="chrome_input.rs"]
mod chrome_input;

fn chrome_cases(v: &mut String) {
    use contract_syntax::{Expr,Attr,Span};
    let sp=Span::default();
    let lit=|s:&str| Expr::Str(s.into(),sp);
    let id=|s:&str| Expr::Ident(s.into(),sp);
    let attr=|s:&str,value| Attr{name:s.into(),value,written:true,span:sp};
    for slot in ["nav","other"] {
        for name in ["stack","tabs","other"] {
            for e in [Expr::Call(name.into(),vec![id(slot)],sp),
                Expr::Call(name.into(),vec![id(slot),id(slot)],sp),
                Expr::Member(Box::new(id(slot)),name.into(),sp)] {
                let mut data=vec![];
                let mut rows=vec![];
                chrome_input::expression(&mut data,&e,&mut rows);
                let kind=if crate::routes::is_stack_list(&e,"nav") {1}
                    else if matches!(&e,Expr::Member(_,field,_) if field=="tabs" && slot=="nav") {2} else {0};
                writeln!(v,"loop\t{}\t{}\t{kind}",hex(&data),words(&rows)).unwrap();
            }
        }
    }
    let choice=|a,b| Expr::Ternary(Box::new(id("flag")),Box::new(a),Box::new(b),sp);
    for value in [lit(") clip"),lit("hidden"),lit("visible"),lit("clip"),lit("hidden visible"),lit("clip visible"),
        lit("  calc(1 + 2)\tclip"),lit("unset"),lit("  "),Expr::None(sp),id("dynamic"),
        choice(lit("hidden clip"),lit("clip visible")),choice(lit("hidden"),lit("auto")),
        Expr::Let{name:"k".into(),value:Box::new(id("any")),body:Box::new(lit("hidden")),span:sp}] {
        for key in ["overflow", "overflow-y", "overflowX", "overflow-x","overflowY","width"] {
            let attrs=vec![attr("overflow",lit("clip visible")),attr(key,value.clone())];
            let mut data=vec![];
            let rows=chrome_input::overflow_input(&mut data,&attrs);
            let yes=u32::from(crate::overflow::Overflow::of(&attrs,"scroll").scrolls_y()!=Some(false));
            writeln!(v,"vertical\t{}\t{}\t{yes}",hex(&data),words(&rows)).unwrap();
        }
    }
}
