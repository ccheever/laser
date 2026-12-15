# Select the identical argument projection for observation and substitution.
from geo import wrap
def operations():
    yield 0,"from_opt","[v.is_some() as u32,raw(v)]","answer.0 as u32","Self(x as i32)"
    yield 1,"some","[u.raw() as u32,0]","answer.0 as u32","Self(x as i32)"
    yield 2,"get","[self.0 as u32,0]","raw(answer) as u64 | ((answer.is_some() as u64)<<32)","(x>>32!=0).then_some(s_unit(x as u32))"
    yield 3,"is_some","[self.0 as u32,0]","answer","x!=0"
    yield 4,"unwrap_or","[self.0 as u32,default.raw() as u32]","answer.raw() as u32","s_unit(x as u32)"
    yield 6,"set_flag","[self.flags as u32,bit as u32,on as u32]","self.flags","self.flags=x as u8;"
    for i,name in enumerate("stretch basis_definite is_leaf is_container measured_unconstrained measured_constrained has_ratio needs_auto_min obs_content_main obs_reused_prev".split()):
        f="self.flags" if i<8 else "self.obs_flags"
        args=f"{f} as u32,{1<<(i%8)}"
        yield 5,name,"["+args+"]","answer","x!=0"
        yield 6,"set_"+name,"["+args+",on as u32]",f,f+"=x as u8;"
    yield 7,"clamp","[border.raw() as u32,self.min[axis].raw() as u32,self.max[axis].0 as u32]","answer.raw() as u32","s_unit(x as u32)"
    yield 8,"margin_sum","[self.margin[0].raw() as u32,self.margin[1].raw() as u32,self.margin[2].raw() as u32,self.margin[3].raw() as u32,axis as u32]","answer","x as i64"
    yield 9,"auto_side","[self.auto_margin as u32,side as u32]","answer","x!=0"
    yield 10,"baseline_unclamped","[baseline.is_some() as u32,raw(baseline),cap.0 as u32,req.is_some() as u32,raw(req)]","answer","x!=0"
    yield 11,"ratio_transfer","s_ratio(r,cs,edges,to,from)","answer.raw() as u32","s_unit(x as u32)"
    yield 12,"resolve_border_axis","s_length(value,basis,box_sizing,edge,calc)","match answer {None=>0u64,Some(None)=>1u64<<32,Some(Some(x))=>(2u64<<32)|x.raw() as u32 as u64}","match x>>32 {0=>None,1=>Some(None),_=>Some(Some(s_unit(x as u32)))}"
    yield 13,"all_zero_edges","s_lengths(edges)","answer","x!=0"
    yield 14,"non_scrolling_overflow","style_words(s,[None;2],None,&CalcTable::default(),false)","answer","x!=0"
    yield 15,"clamp","[v.raw() as u32,self.c_min[axis].raw() as u32,self.c_max[axis].is_some() as u32,raw(self.c_max[axis])]","answer.raw() as u32","s_unit(x as u32)"

def wire(body,replace):
    for op,name,args,answer,decode in operations():
        ordinal=int(op==15)
        if replace:
            body=replace(body,name,f"let x=flex_k::fx_compact({op},&{args}).unwrap();{decode}",ordinal)
        else:
            body=wrap(body,name,ordinal,"let before="+args+";",f"s_single({op},&before,({answer}) as u64);")
    return body
