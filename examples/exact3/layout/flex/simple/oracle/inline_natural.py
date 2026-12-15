from rules import change

def wire(s,replace,base):
    i=s.index("        let base = if let Some(base)")
    j=s.index("        let item_extras =",i)
    if replace:
        return s[:i]+(base/"adapter/natural.rs").read_text()+s[j:]
    t=s[i:j]
    t=change(t,"min_content_main = patch::auto_min_for_opt_base(", "r.2.clear();save_i(9,&r.1,&[2]);min_content_main = patch::auto_min_for_opt_base(")
    t=change(t,"            }\n            base\n","""                r.1[99]=1;r.1[100]=min_content_main.raw() as u32;
            }
            base
""")
    t=change(t,"block_has_only_abs_children(tree, cinfo.children)","""{r.2.clear();save_i(9,&r.1,&[8]);let ok=block_has_only_abs_children(tree,cinfo.children);r.2.push(0);r.1[98]=ok as u32;ok}""")
    t=change(t,"let max_w = simple_max_content_width(","r.2.clear();save_i(9,&r.1,&[3]);let max_w = simple_max_content_width(")
    t=change(t,"                (max_w - edges[0])","                r.1[99]=1;r.1[100]=max_w.raw() as u32;(max_w - edges[0])")
    t=change(t,"                let child_id = resolve_flex_child_container(","""                let available=match probe_space.available[b]{Available::Definite(v)=>Some(v),_=>None};
                r.2.clear();save_i(9,&r.1,&[4,if probe_space.fixed[b].is_some(){1}else if available.is_some(){2}else{0},raw(available),probe_space.ignore_own_size[b] as u32]);
                let child_id = resolve_flex_child_container(""")
    t=change(t,"                if !oof_empty ||","""                r.1[99]=1;r.1[100..115].copy_from_slice(&i_loan(it,sz,ov,bl,pr,oof_empty));
                if !oof_empty ||""")
    t=change(t,"ctx.arena.release(child_id);","r.2=vec![7];ctx.arena.release(child_id);")
    for index,known in enumerate(["[None, known_b]","[Some(known_w), None]","[None, None]","[Some(fit_w), None]"]):
        x=t.index(known+",")
        y=t.rindex("let (",0,x)
        z=t.index(")?;",x)+3
        suff="2" if index==3 else ""
        words="nat_h"+suff+".raw() as u32,bl"+suff+".is_some() as u32,raw(bl"+suff+")"
        output="r.1[115..119].copy_from_slice(&[1,"+words+"]);"
        if index!=3:output="r.1[99..105].copy_from_slice(&[1,min_w.raw() as u32,max_w.raw() as u32,"+words+"]);"
        t=t[:y]+"let [w,h]="+known+";r.2.clear();save_i(9,&r.1,&["+str(6 if index==3 else 5)+",i_opt(w),i_opt(h)]);"+t[y:z].replace("(_, _, nat_h, bl)","(min_w,max_w,nat_h,bl)")+output+t[z:]
    return s[:i]+"""let mut r=InlineTrace(9,i_natural(it,m,cs,cdeps,opt_base,automatic_min,is_sole_flex,min_content_main),vec![0]);
"""+t+"""r.2=vec![1];r.2.extend(support::i_pack(it));drop(r);
"""+s[j:]
