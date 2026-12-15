// One process contains both the unchanged Forma source as its crate
// root and the public integrated library as an external dependency.
fn compare_input(i:usize,source:&str,entry:&str,a:impl std::fmt::Debug,b:impl std::fmt::Debug){
    let left=format!("{a:?}");
    let right=format!("{b:?}");
    assert_eq!(left,right,"{entry} case {i} {source:?}")
}
fn generated_css(i:usize,next:&mut impl FnMut()->usize)->String{
    let roots=[":root","html",".dark",".theme-dark",".theme-blue",":root, .dark","@theme","@theme inline","@theme default","@theme inline default","@layer ui","@variant dark","@media (prefers-color-scheme: dark)","@media print","",":where(.dark)","body","[data-theme='ocean']","&"];
    let names=["color-a","color-blue-500","primary","radius","shadow","text-x","text-x--line-height","font-a","font-weight-x","spacing-1","leading-2","*","text-*","x","blur-y","a🦋","color-b"];
    let vals=["", "red","#f04","  0 5% 95%","var(--x)","var(--color-a)","initial","INITIAL ","var(--a,1)","calc(1 + 2)","3px","  'x y'","1rem","bad!","🌗","oklch(0.4 0 0)","a\nb","/*","var(","rgb(1, 2, 3)","1.5"];
    let a=roots[next()%roots.len()];let b=roots[next()%roots.len()];
    let key=names[next()%names.len()];let value=vals[next()%vals.len()];
    let byte=char::from((i>>3) as u8);
    let salt=next();
    match i%128{
        0=>format!("@custom-variant dark ({a});\n@theme inline{{--color-a: {value};--{key}:var(--color-a)}}{b}{{--color-a:red}}"),
        1=>format!("{a}{{{b}{{--{key}: {value}; --x: {salt}}}}}"),
        2=>format!("@theme {{--{key}:{value}; --text-x: 1rem; --text-x--line-height:var(--{key})}}"),
        3=>format!(":root{{--primary:{value};--radius: {salt}px}}.theme-blue{{--{key}:var(--primary)}}"),
        4=>format!("@theme default{{--{key}: {value};--color-x:#{:06x}}}@theme{{--color-*:initial}}",salt&0xffffff),
        5=>format!("{a}{{--{key}: {value} {byte}; --x:\n{salt};}}"),
        6=>format!("{a}{{/*{salt}*/--{key}: {value};}}{b}{{--{key}:initial}}"),
        7=>format!("@theme{{--{key}:{value};--{key}:var(--a)}}:root{{--a:{salt}}}"),
        8 if i%2048==8=>format!("{}--x:{value};{}","a{".repeat(63+salt%4),"}".repeat(66)),
        9 if i%2048==9=>format!("{a}{{--{}:{value}}}","n".repeat(253+salt%4)),
        10 if i%2048==10=>format!("{}{{--{key}:{value}}}","x".repeat(4095+salt%3)),
        11 if i%2048==11=>format!(":root{{--{key}:{}}}","t".repeat(4095+salt%3)),
        _=>match salt%6{
            0=>format!("{a}{{{b}{{--{key}:{value} {salt}}}}}"),
            1=>format!("/{byte}*{a}{{{salt}: '{value}\n{byte}'}}"),
            2=>format!("{a}{{/* {salt} */ \n --{key}{byte} {value} }}"),
            3=>format!("{a}{{--{key}:{value}{byte}{salt}}}"),
            4=>format!("@media {salt}{{{a}{{--{key}:{value};}}}}"),
            _=>format!("{a}{{{b}{{x:{value};}} --{salt}: {byte};}}")
        }
    }
}
fn generated_package(i:usize,next:&mut impl FnMut()->usize)->String{
    let names=["--color-bg","--color-surface.body","--spacing-2","--text-body-size","--color-accent","--shadow-x","--color-","--x","--text-v-weight","--color-text-a","--duration-3","--astryx-theme-x-color-y"];
    let values=[r##""#abc""##,r#""2px""#,r#""red""#,r#""var(--x)""#,r#""x  y""#,"0","false","null","[]","{}","[3]",r#""\u1234""#,r#""\n""#,r#""""#];
    let key=names[next()%names.len()];
    let a=values[next()%values.len()];let b=values[next()%values.len()];
    let salt=next();
    match i%16{
        0=>format!(r#"{{"light":{{"{key}":{a}}},"dark":{{"{key}":{b}}},"local":{{"x{salt}":{a}}}}}"#),
        1=>format!(r#"{{"dark":{{"{key}":{b},"u{salt}":{a}}},"light":{{"{key}":{a},"{key}":{b}}}}}"#),
        2=>format!(r#"{{"dark":{{}},"light":{{}},"local":{{"{key}":"{salt}"}}}}"#),
        3=>format!("{{\"light\":{{\"{key}\":\"{}\"}},\n\"dark\":{{}}}}",char::from((i>>4) as u8)),
        4 if i%4096==4=>format!("{{\"light\":{{}},\"dark\":{{\"{key}\":\"{}\"}}}}","a".repeat(4095+salt%3)),
        5 if i%4096==5=>format!("{}{}{}","[".repeat(125+salt%5),a,"]".repeat(128)),
        _=>match salt%5{
            0=>format!(r#"{{"light":{{"{key}":{a}}},"dark":{b},"{salt}":true}}"#),
            1=>format!("{{\"dark\": {b}, \"light\": {{\"{salt}\":{a}"),
            2=>format!(r#"{{"light":[{a},{b}],"local":{salt}}}"#),
            3=>format!("{a}{} {salt}",char::from((i>>4) as u8)),
            _=>format!(r#"{{"{key}":{a},"light":{{"x":{salt}}}}}"#)
        }
    }
}
fn main(){
    let n:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed=7391u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    let d=Design::default();let v=Vocab::default();
    let other=exact_forma::Design::default();let vocab=exact_forma::Vocab::default();
    let mut count=0;
    for i in 0..n{
        let css=generated_css(i,&mut next);
        let json=generated_package(i,&mut next);
        let p=["","a","3.x","app"][next()%4];
        compare_input(i,&json,"astryx",import::astryx::import(&json,p,&d,&v),exact_forma::import::astryx::import(&json,p,&other,&vocab));
        compare_input(i,&css,"shadcn",import::shadcn::import(&css,p,&d,&v),exact_forma::import::shadcn::import(&css,p,&other,&vocab));
        compare_input(i,&css,"tailwind",import::tailwind::import(&css,p,&d),exact_forma::import::tailwind::import(&css,p,&other));
        compare_input(i,&css,"tailwind_with",import::tailwind::import_with(&css,p,&d,&v),exact_forma::import::tailwind::import_with(&css,p,&other,&vocab));
        count+=1
    }
    println!("{count}")
}
