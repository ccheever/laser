fn parse(source: &str) -> Result<Content, String> {
    let out = stock_parse(source)?;
    let mut input = pieces(source)?;
    let fields = input.fields.iter().map(String::as_str).collect::<Vec<_>>();
    let links = std::cell::RefCell::new(String::new());
    out.links_allowed(|s| {
        links.borrow_mut().push_str(&format!("{:010}{s}", s.len()));
        true
    });
    for (mode, site, answer) in [
        (0, 0, out.html(None, None)),
        (1, 17, out.html(Some(17), None)),
        (2, 17, out.rows(17)),
        (3, 0, out.data(0)),
        (4, 0, links.into_inner()),
    ] {
        input.words[0] = mode;
        input.words[1] = site;
        crate::observe::record(30, &input.words, &fields, &answer);
    }
    Ok(out)
}
#[test]
fn shapes_extra_content_vectors() {
    for s in [
        "",
        "text",
        "[`\u{2029}𐐀](<x>)</script>[z](http://a)**2b8a9e37a3](mailto:a@b)",
        "\n",
        "**bold**\n\n> quote",
        "> - [ ] list\n> - [x] two",
        "```\na\nb\n```",
        "[a](HTTP://example.org/i) [b](tel:1212) [c](mailto:z) [ab](/p#i)",
        "a\t\u{2028}\u{2029}-->\"\\\u{0001}&<>'",
        "## *α* ~~red~~\n\n`cmd`",
        "1. one\n2. two\n    - nested",
    ] {
        parse(s).unwrap();
    }
}

// Keep these synthetic attribute inputs below URL resolution. They exercise
// escaping of control characters and schemes at the presentation boundary.
#[test]
fn shapes_extra_attributes() {
    for href in [
        "httpx:local",
        "httpsX",
        "http",
        "a\r\nb",
        "x\u{0008}\u{000c}",
    ] {
        let mut node = Node::new("a");
        node.attrs.insert("href".into(), href.to_owned());
        node.text = Some("-->".into());
        let content = Content { nodes: vec![node] };
        crate::observe::record(30, &[2, 4, 8, 0], &["-->", href, "", ""], &content.rows(4));
    }
}

#[test]
fn shapes_extra_links() {
    let base=url::Url::parse("https://markup.invalid/").unwrap();
    for href in ["x","/","/p","../a","./","?","#","?x=z","#t","é","!","[",";","\u{7f}","α/b?c#d","/a//b"] {
        assert_eq!(base.join(href).unwrap().scheme(),"https");
        crate::observe::record(64,&[],&[href],"A");
    }
    for href in ["","//","//[","//host","http://a","mailto:a","tel:8","foo:","a:b","\\","/\\host","a b","a\tb","\u{1f}x","a\0"] {
        crate::observe::record(64,&[],&[href],"Q");
    }
    fn original(atom:bool, is_link:bool, href:&str, admitted:bool, scheme:&str)->Result<bool,String>{
        // STOCK LINK
        Ok(link)
    }
    for (atom,is_link,href) in [(true,true,"x"),(false,false,"x"),(false,true,""),(false,true,"  \u{3000}"),(false,true,"\u{2003}a  b\r\n"),(false,true,"μ"),(false,true," /a "), (false,true,"x"),(false,true,"\ta"),(false,true,"a ")] {
        let mut a=[atom as u32,is_link as u32,0];
        let event=match original(atom,is_link,href,true,"https"){
            Ok(true)=>format!("Q{}",href.trim()),
            Ok(false)=>"S".into(),
            Err(e)=>format!("E{e}")
        };
        crate::observe::record(34,&a,&[href,""],&event);
        if event.starts_with('Q'){
            for scheme in ["http","https","tel","mailto","ftp","httpx","mailto:","tel1",""]{
                for allowed in [false,true] {
                    a[2]=1+allowed as u32;
                    let ok=original(atom,is_link,href,allowed,scheme).unwrap();
                    crate::observe::record(34,&a,&[href,scheme],if ok {"A"}else{"S"});
                }
            }
        }
    }
}
