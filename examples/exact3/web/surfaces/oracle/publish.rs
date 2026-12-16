use exact_static_web::{sdui,chunk_api,sanitize};
use std::collections::{BTreeMap,BTreeSet};

fn h(bytes:&[u8])->String {bytes.iter().map(|b|format!("{b:02x}")).collect()}
fn packed(files:&BTreeMap<String,Vec<u8>>)->Vec<String>{
    files.iter().flat_map(|(key,value)|[h(key.as_bytes()),h(value)]).collect()
}
fn snapshot(mut files:BTreeMap<String,Vec<u8>>,docs:BTreeSet<String>){
    let mut src=packed(&files);
    src.extend(docs.iter().map(|s|h(s.as_bytes())));
    let n=files.len();
    reference::attach(&docs,&mut files).unwrap();
    println!("files\t{n}\t{}\t{}",src.join(","),packed(&files).join(","));
}

fn main(){
    let fresh="if(fresh||node.getAttribute(name)!==String(value))node.setAttribute(name,value);";
    let plain="if(node.getAttribute(name)!==String(value))node.setAttribute(name,value);";
    for src in ["",fresh,plain,&format!("é{plain}{fresh}{plain}"),&format!("{}{fresh}",reference::rewrite_dynamic_styles_to_cssom(plain)),&plain[..plain.len()-1]]{
        println!("css\t{}\t{}",h(src.as_bytes()),h(reference::rewrite_dynamic_styles_to_cssom(src).as_bytes()));
    }
    for html in [
        "<head></head><p\x0cstyle='a:b'\x0cclass='z'>",
        "<head></head><p\x0cstyle='a:b'>", "<head></head><p\x0bstyle='a:b'>",
        "<head></head><p>", "<head></head><p style='a:b'>",
    ] {
        println!("hoist\t{}\t{}",h(html.as_bytes()),h(reference::hoist(html).as_bytes()));
    }
    for html in [
        "<head><script\r>x</script></head>", "<head><script\x0b>x</script></head>",
        "<head><style\r>x</style></head>", "<head><stylex>x</style></head>",
        "<script data-src>x</script>", "<script data-src='a'>x</script>",
        "<head><script src>x</script></head>", "<head><script src='a'>x</script></head>",
        "<head><script data-src>x</script></head>", "<head><script data-src=foo>x</script></head>",
        "<script\x0c>x</script>", "<style\x0c>x</style>",
    ] {
        let script=html.contains("<script");
        let bodies=reference::blocks(html,script);
        let hashes=bodies.into_iter().map(|body|sdui::stream::sha256_b64(body.as_bytes())).collect::<String>();
        println!("blocks\t{script}\t{}\t{}",h(hashes.as_bytes()),h(html.as_bytes()));
    }
    let samples=[
        "", "<head></head><div style='  a:b ' class=\"o\"><span STYLE = \"a:b\"/>",
        "<head><style>.x{}</style></head><p CLASS='Hi' a='>' style='&quot;&amp;&lt;&gt;&apos;&#39;&#x27;&#X27;'>",
        "<head></head><input z=42 style='&#0;&#x10FFFF;&#x110000;&#55296;&#xDFFF;&#xZZ;&#x;&#;&#x+41;&#00012;&#4294967296;&x;&amp'/>",
        "<head></head><p style=\"&#x1F600;&#X3C;/sTyLe&gt;<!--\">é",
        "<head></head><p style='&#xD7ff;&#xe000;&#x7f;&#x80;&#x800;&#xFFFF;&#x10000;'>",
        "<script><div style='x'></script><style><p style='zz'></style><span style=xx>",
        "<head></head><p style='x' style='y'><p style='x'><p style='y'><p style=''>",
        "<head></head><!a style='z'></b style='u'><input disabled style='x'/>",
        "<h style='x'><body><x style='a'", "<head></head><p x='style=\"a\"'\tstyle = ' xyz '>\n",
        "<head></head><stylexx><script foo='>' style='q'>", "<head></head><a style='a' class='c'/><p style='b'/>"
    ];
    for html in samples {
        println!("hoist\t{}\t{}",h(html.as_bytes()),h(reference::hoist(html).as_bytes()));
    }
    snapshot(BTreeMap::new(),BTreeSet::new());
    let mut files=BTreeMap::new();
    let mut docs=BTreeSet::new();
    for (i,html) in samples.iter().enumerate(){
        let path=format!("p{i}.html");
        docs.insert(path.clone());
        files.insert(path,html.as_bytes().to_vec());
    }
    docs.insert("missing".into());
    docs.insert("bad".into());
    files.insert("bad".into(),vec![255]);
    files.insert("regions/bad.js".into(),vec![255]);
    files.insert("regions/x.mjs".into(),plain.as_bytes().to_vec());
    files.insert("sdui/chart.mjs".into(),vec![]);
    let mut src=plain.to_owned();
    let mut path="regions/0.js".to_owned();
    for i in 1..=6 {
        files.insert(path.clone(),src.as_bytes().to_vec());
        src=format!("{path} sha256-{}",sdui::stream::sha256_b64(src.as_bytes()));
        path=format!("regions/{i}.js");
    }
    let path="é\".html".to_owned();
    docs.insert(path.clone());
    files.insert(path,format!(r#"<head><style>x</style><style>x</style><script>y</script><script>y</script><script src="a">a</script><script type="application/json">x</script><scriptx>ignored</scriptx><script title=">">{fresh}</script></head>regions/0.js {src}<script unfinished"#).into_bytes());
    snapshot(files,docs);
}
