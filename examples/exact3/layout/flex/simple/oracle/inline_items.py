from inline_gate import section
from rules import change

def wire(src,body,replace,base):
    support=src/"simple_inline/support.rs"
    with support.open("a") as f:
        f.write("\n"+(base/"adapter/pack.rs").read_text())
        if replace:f.write("\n"+(base/"adapter/unpack.rs").read_text())
    a,s,b=section(body,"solve_simple_flex_items")
    i=s.index("        if cs.display")
    j=s.index("        let base = if let Some(base)")
    if replace:
        child=(base/"adapter/item.rs").read_text()
    else:
        child="""let mut step=InlineTrace(8,i_child(ch,&cinfo,s,m,calc),vec![0]);
"""+s[i:j].replace("            continue;","            step.2[0]=2;continue;").replace("        let pad =", "        step.1[137]=leaf_src.is_some() as u32;let pad =")+"""
        step.2[0]=1;step.2.extend(support::i_pack(it));
        step.2[38]=min_content_main.raw() as u32;
        step.2.extend([i_opt(opt_base),automatic_min as u32,is_sole_flex as u32]);
        drop(step);
"""
    s=s[:i]+child+s[j:]
    import inline_natural
    s=inline_natural.wire(s,replace,base)
    import inline_lines
    s=inline_lines.wire(s,replace,base)
    import inline_cross
    s=inline_cross.wire(s,replace,base)
    import inline_place
    s=inline_place.wire(s,replace,base)
    if replace:b+="\n"+(base.parents[1]/"layout/oracle/adapter/finish_adapter.rs").read_text()
    import inline_publish
    s=inline_publish.wire(src,s,replace,base)
    return a+s+b
