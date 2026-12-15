fn encode_blocks(blocks:&[import::Block],deep:&[import::Deep])->Vec<u8>{
    let mut out=Vec::new();
    for b in blocks{
        u(&mut out,1);
        u(&mut out,b.context.len() as u32);
        for s in &b.context{string(&mut out,s)}
        u(&mut out,b.decls.len() as u32);
        for (n,v) in &b.decls{string(&mut out,n);string(&mut out,v)}
    }
    for d in deep{
        u(&mut out,2);u(&mut out,d.line as u32);
        string(&mut out,&d.prelude);string(&mut out,d.why)
    }
    out
}
fn styles(i:usize,next:&mut impl FnMut()->usize)->String{
    let mut s=String::new();
    let parts=["{","}","/*","/**/","*","/","\\","\\\n","\\{","*/","\n","/*\n*/","\r","'","\"","[","]","(",")",";"," ","a","--x:",":","--a:1;","--","@theme"," \u{85}","\u{2003}","\0","🦭","字","--x:{;};","--a:var(--x);","@layer x{"];
    if i%2048<3{
        let n=63+i%2048;
        return format!("/*\n*/{}@theme{{--x: 1;}}{}",".x{".repeat(n),"}".repeat(n))
    }
    if i%2048<6{
        return format!(".x{{ --{}: {};}}","z".repeat(253+i%2048-3),"v".repeat(4095+i%2048-3))
    }
    if i%2048<9{
        return format!("\n/*a\nb*/ /**/{}{{ --x: 2;}}","a".repeat(4095+i%2048-6))
    }
    if i%2048<12{
        return format!(".x{{ --{}:{}{} ;}}","x".repeat(255),"(".repeat(31+i%2048-9),")".repeat(31+i%2048-9))
    }
    s.push_str(["","@theme{",":root{--x:","@x{.a{--a:1;","--blue: {","/*\n*/"][next()%6]);
    for _ in 0..next()%29{s.push_str(parts[next()%parts.len()])}
    s.push_str(["","}",";--y:2}","}}","*/ \n@theme{}"][next()%5]);
    s
}
