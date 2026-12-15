#[path="local_delivery.rs"]
mod local_delivery;

fn local_vectors() {
    for s in [
        "", "// carry\n", "/* send */", "/* carry", "'carry' + \"send\"",
        "function call({key:send}) {send()}", "function call(send) {send()} send()",
        "const {carry: other}=o; carry()", "let [carry]=v; carry", "var carry; carry",
        "for(const carry of all){carry()} carry()", "for(const carry of all){carry()}",
        "function carry(){return carry}", "function (carry){return carry}",
        "{ let send; {send()} }", "{let send} send", "obj.carry(); obj?.send",
        "{carry:true, encode: 1}", "{carry}", "list(...carry)", "carry$",
        "return /[a/]|carry/gi", "case /send/:", "a / carry / b",
        "a++ / send", "a-- / carry", "throw /carry/", "typeof /encode/",
        "yield /send/", "λcarry a\u{200c}send \u{200d}carry", "π\u{2003}carry",
        "send/* */ encode", "a=/'[a]\\/carry/; release()", "function f([send]){send()}",
        "`send`", "`raw \u{24}{carry()}`", "`a\u{24}{{k:`b\u{24}{send}`}}`",
        "'a\\'send'", "let [send", "a?.carry", "if(a){requestFor()}", "encode(1);carry()",
    ] {
        let why=local_delivery::check(s).err().unwrap_or_default();
        println!("local {} {}",hex(s.as_bytes()),hex(why.as_bytes()));
    }
    let source=include_str!("mutation.js");
    let mut names=vec!["routeGates","requestFor","carry","encode"];
    for part in source.split("/*delivery{*/").skip(1) {
        if let Some((text,_))=part.split_once("/*}else{*/") {
            for fun in text.split("function ").skip(1) {
                names.push(fun.split('(').next().unwrap());
            }
        }
    }
    for name in names {
        let why=local_delivery::check(name).unwrap_err();
        println!("local {} {}",hex(name.as_bytes()),hex(why.as_bytes()));
    }
}
