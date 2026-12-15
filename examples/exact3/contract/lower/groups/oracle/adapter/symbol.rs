    use crate::group_bridge::*;
    let Node::Element{tag,positional,..}=node else{return None};
    let mut w=Wire::default();let p=w.start(1,tag);
    let mut source="";
    match positional.first(){
        Some(Expr::Str(s,_))=>{source=s;w.leaf(12,s)}
        Some(Expr::Template(parts,_))=>match parts.first(){
            Some(TemplatePart::Text(s))=>w.leaf(35,s),
            _=>w.leaf(20,""),
        }
        _=>w.leaf(20,""),
    }
    if let Some(cx)=cx{
        for icon in &cx.icons{let j=w.start(0,&icon.name);w.leaf(0,&icon.sf);w.end(j)}
    }
    w.end(p);
    match scalar(86,&w){
        0=>None,1=>Some("symbol"),2=>Some("chevron.forward"),3=>Some("checkmark"),
        4=>Some("info.circle"),5=>Some(&source[7..]),6=>Some(&source[10..]),
        i=>Some(exact_kernel_style::generated::SYMBOL_ROLES[(i-100) as usize])
    }
