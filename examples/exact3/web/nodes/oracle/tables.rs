fn main() {
    attributes();
    edges();
    use nodes::Disposition as N;
    use props::{Disposition::*, Target};
    let emit = |family, id, label: &str, row| {
        let (kind, text) = match row {
            N::Element(tag, ns) => (if ns == nodes::SVG {1} else {0},tag),
            N::Behaviour(reason) => (2,reason),
            N::NotYet(reason) => (3,reason),
        };
        println!("{family}\t{id}\t{label}\t{kind}\t{text}");
    };
    for kind in NodeType::ALL {
        emit("node",kind as u32,&format!("{kind:?}"),nodes::disposition(kind));
    }
    for kind in ControlKind::ALL {
        emit("control",kind as u32,&format!("{kind:?}"),nodes::control_row(kind));
    }
    for id in PropId::ALL {
        let (kind, name, printer, target, tags) = match props::disposition(id) {
            Attribute(name,p,t) => {
                let tags=if let Target::Svg(tags)=t {tags} else {""};
                let target = match t {
                    Target::Any=>0,Target::Input=>1,Target::FormControl=>2,Target::Disableable=>3,
                    Target::Field=>4,Target::Value=>5,Target::Button=>6,Target::HtmlButton=>7,
                    Target::Dialog=>8,Target::TableHeader=>9,Target::Image=>10,Target::Media=>11,
                    Target::Video=>12,Target::Link=>13,Target::Svg(_)=>14
                };
                (0,name,p as u32,target,tags)
            }
            List(n,p)=>(1,n,p as u32,0,""),
            AtSite(n,_) =>(2,n,0,0,""),
            Text =>(3,"",0,0,""),
            Element =>(4,"",0,0,""),
            Route =>(5,"",0,0,""),
            Metadata(n)=>(6,n,0,0,""),
            Elsewhere(n)=>(7,n,0,0,""),
            Inert(n)=>(8,n,0,0,""),
            Behaviour(n)=>(9,n,0,0,""),
            NotYet(n)=>(10,n,0,0,"")
        };
        println!("prop\t{}\t{}\t{}\t{}\t{}\t{}\t{}",id as u32,id.name(),kind,name,printer,target,tags);
    }
}

fn attributes() {
    use props::Target::*;
    for id in PropId::ALL {
        let props::Disposition::Attribute(name,printer,target)=props::disposition(id) else { continue };
        let tag = match target {
            Input|FormControl|Disableable|Field|Value=>"input",Image=>"img",Media|Video=>"video",
            Svg(tags)=>tags.split_ascii_whitespace().next().unwrap(),Button|HtmlButton=>"button",
            Dialog=>"dialog",TableHeader=>"th",Link=>"use",Any=>"div"
        };
        let svg = matches!(target,Svg(_)|Link);
        for (authored,text) in prop_values(printer,id) {
            let ty=match printer {
                props::Printer::Number=>2,
                props::Printer::Boolean|props::Printer::Presence|props::Printer::InversePresence=>1,
                _=>0
            };
            let raw=authored.trim_matches('"');
            let attribute = if matches!(
                printer,
                props::Printer::Presence | props::Printer::InversePresence
            ) {
                if (text == "true") == (printer == props::Printer::Presence) {
                    format!(" {name}")
                } else {
                    String::new()
                }
            } else {
                format!(" {name}=\"{}\"", escape(&text))
            };
            println!("attr\t{}\t{}\t{}\t{tag}\t{raw}\t{attribute}",id as u32,svg as u32,ty);
        }
    }
}

fn edges() {
    for prefix in ["", "pre", "a", "é"] {
        for suffix in ["", "b", "a", "é"] {
            let edges=IdText::Edges{prefix:prefix.into(),suffix:suffix.into()};
            for name in ["","a","b","ab","pre","preb","pré","é","éa","éé","abca"] {
                let keyed=name.strip_prefix(prefix).and_then(|r|r.strip_suffix(suffix)).is_some();
                println!("edges\t{name}\t{prefix}\t{suffix}\t{}\t{}",edges.could_be(name) as u8,keyed as u8);
            }
        }
    }
}
