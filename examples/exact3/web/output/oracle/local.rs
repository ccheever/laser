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
    audit_vectors(&names);
    for name in names {
        let why=local_delivery::check(name).unwrap_err();
        println!("local {} {}",hex(name.as_bytes()),hex(why.as_bytes()));
    }
}

fn audit_vectors(names:&[&str]) {
    let previous=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    let mut inputs=vec![
        "function","function f(){","for(let carry of a){",
        "[conclude... throw ...λ\t{} function()\nfunction y(idle,x){///\u{200d}/gi\t/*c*/",
        "function carry","function f()","function f(){}","for(let carry of a)","for(let carry of a){}",
        "var","var carry","f(); let send","var land; land","land","/carry/","z /carry/",
        "\x60\x24{/carry/}\x60","\x60\x24{carry:1}\x60","\x60\x24{carry}\x60",
        "/x/z function","'\\","/x/Zcarry","/x/0 carry","/*/carry","/**/carry",
        "for(let carry of a) { } carry","for(let carry of a) {carry}","function(land){land} land",
        "let {x: land} = o; land","let {land: x} = o; land",
        "carry function", "for(var x){", "for(const x){","function(){","function(){}",
        "function (land) { {land;} }", "function (land) { } land", "foo?.land", "let [land",
        "let [land]","var {land}","let {land:other}","let land:","const land","let land;",
        "x...land", "....land", "...land", "x.../carry/", "x. /carry/",
        "a/*x*/land", "/*x**/land", "/[a/]/gi land", "/[a/]/gi", "return /x/land",
        "/*x*/ /land/","'a\\'land'","//x\nland","//x\rland",
        "\u{feff}carry","\u{85}carry","\u{2028}carry","\u{301}carry","\u{345}carry",
        "\u{2167}carry","\u{200c}carry","\u{200d}carry","\u{10ffff}carry","\0carry",
        // Sweep on 3214567e: string, comment, template, operator, scalar and closer boundaries.
        "'x carry'","\"x send\"","\x60x carry\x60","x = /x carry/","/*  carry */","/*xxsend*/","/**/ carry",
        "\x60a\x60 } carry","{ \x60a\x60 } carry","\x60a\x60 }\x60 carry","\x60\x24{a}\x60 } carry",
        "a++ function","a-- function","a++ /carry/","a + + function","a - - function","...","a ...","a... function",
        "\u{1}","\u{1f} carry","\u{7f}","\u{80} carry; carry","\u{84}","\u{82} send; send","\u{a0}carry",
        ")","}","]",") carry","]}) var carry; carry","}} function","{)} function","(}",
        // Names longer than eleven bytes are skipped incrementally by web_local_delivery_part.
        "abcdefghijkcarry","abcdefghijklcarry","abcdefghijklm carry","abcdefghijklmnopqrstuvwxyz0123456789 carry",
        "carry_abcdefghijklmnop send","\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb}\u{3bb} carry",
        "abcdefghijkl\u{200d}carry","abcdefghijklmnopqrstuvwxyz/carry/","var abcdefghijklmnopq, carry; carry",
    ].into_iter().map(String::from).collect::<Vec<_>>();
    for name in names {
        for prefix in ["var ","let ","const ","function "] {
            inputs.push(format!("{prefix}{name}"));
            inputs.push(format!("{prefix}{name}; {name}"));
        }
        inputs.push(format!("let {name}: {name}"));
    }
    for prev in ["(","[","=",":",",",";","!","?","{","|","&","^","~",">","return","throw","case","yield","typeof","function","for","let","x","++","--"] {
        inputs.push(format!("{prev} /carry/"));
    }
    for script in inputs {
        let key=hex(script.as_bytes());
        match std::panic::catch_unwind(||local_delivery::check(&script)){
            Ok(v)=>println!("local_case {} {}",key,hex(v.err().unwrap_or_default().as_bytes())),
            Err(p)=>{
                let text=p.downcast_ref::<String>().unwrap();
                let n:usize=text.split_whitespace().last().unwrap().parse().unwrap();
                assert_eq!(text,&format!("index out of bounds: the len is {n} but the index is {n}"));
                println!("local_panic {key} {n}");
            }
        }
    }
    std::panic::set_hook(previous);
}
