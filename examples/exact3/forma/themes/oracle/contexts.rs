fn contexts(){
    for first in ["@media (prefers-color-scheme: 'dark')","@variant \"dark\"","@layer ui","@theme","@theme default","@theme inline default","@variant DARK","@media (prefers-color-scheme: DARK)","@media print",":root",".dark","@theme inline","@themeish"]{
        for other in ["","@media dark","@layer x",".x","@variant dark","@theme inline","&.dark"]{
            let mut context=vec![first.to_owned()];
            if other!=""{context.push(other.to_owned())}
            let block=import::Block{context,decls:vec![]};
            let mut s=vec![];
            for key in &block.context{string(&mut s,key)}
            for dark in [None,Some("(.unusual)".into())]{
                let want=import::tailwind::context(&block,dark.clone());
                row(16,&s,dark.as_deref().unwrap_or_default().as_bytes(),&want);
            }
            row(17,&s,&[],&import::shadcn::context(&block,None))
        }
    }
    for text in [format!(":root{{--{}:a;}}","a".repeat(255)),format!("\n.{}{{--t:b;}}","x".repeat(4096)),format!("{}--x:a;{}",".a{\n".repeat(65),"}".repeat(65))]{
        let (_,deep)=import::css_read(&text);
        for d in deep{
            let mut b=vec![];
            string(&mut b,"(not read)");string(&mut b,&d.prelude);string(&mut b,"");u(&mut b,0);
            string(&mut b,&format!("not read: {} (line {})",d.why,d.line));
            let mut x=(d.line as u32).to_le_bytes().to_vec();x.extend(d.prelude.as_bytes());
            row(18,d.why.as_bytes(),&x,&b)
        }
    }
}
