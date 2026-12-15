from geo import wrap
from rules import change
import re

def observe(s,name,dirty):
    def service(m):
        op=3 if m[0].startswith("cold") else 4
        ch="jk" if re.search(r'\bjk\b',m[0]) else "ch"
        solver="jsolver" if ch=="jk" else "csolver"
        space=re.search(r'&(child_space|unstretched|j_un|st_sp|jspace),',m[0])[1]
        run="0" if op==3 else "cold.last_serial()"
        return ("({let result="+m[0]+";events.extend(["+str(op)+",index("+ch+"),"+solver+" as u32]);"
                "events.extend(space_words(&"+space+"));events.extend(p_reply(ctx,"+ch+",result,"+run+"));result})")
    s,count=re.subn(r'(cold.lookup_cached|solve_child_container)\((?:[^()]|\([^()]*\))+\)',service,s)
    assert count==(2 if dirty=="dirty" else 8)
    if dirty!="dirty":
        probe="simple_min_content_width(tree, ch, space.env, cold.leaf_memos, 4)"
        s=change(s,probe,"{let r="+probe+";events.extend([2,di as u32,r.is_some() as u32,raw(r)]);r}")
    s=re.sub(r'ctx.arena.release\((\*?\w+)\);',r'events.extend([5,ctx.arena.with(\1,|f|index(f.node))]);ctx.arena.release(\1);',s)
    s,n=re.subn(r'cold.record_obs\((ColdObs \{.*?\})\);',r'''let obs=\1;
        let run=obs.child_run.unwrap_or(0);
        events.extend([8,index(obs.child),obs.child_solver as u32,obs.ineligible as u32,run as u32,(run>>32) as u32]);
        cold.record_obs(obs);''',s,flags=re.S)
    assert n==(1 if dirty=="dirty" else 2)
    def put(m):
        tag="7" if "old.fragment" in m[2] else "6"
        return ("let p="+m[2]+";events.extend(["+tag+","+m[1]+" as u32,p.offset.x.raw() as u32,p.offset.y.raw() as u32]);"
                "list.replace(ctx.arena,"+m[1]+",p);")
    s,n=re.subn(r'list.replace\(\s*ctx.arena,\s*(\w+),\s*(PlacedChild \{.*?\}),\s*\);',put,s,flags=re.S)
    assert n==2
    s=re.sub(r'list.shift_y_from\(ctx.arena, ([^,]+), (\w+)\);',r'events.extend([9,(\1) as u32,\2.raw() as u32]);\g<0>',s)
    s=change(s,"budget.charge(touched.saturating_mul(4).saturating_add(4));","charge=touched.saturating_mul(4).saturating_add(4);budget.charge(charge);")
    pre="""let d=p_line(s,kids,ctx,m,target_w,old_h,old_bl,list,"""+dirty+""",prev_serial.is_some(),key.is_some());
let mut events=Vec::<u32>::new();let mut charge=0;
let index=|n:NodeKey|kids.iter().position(|&k|k==n).unwrap() as u32;"""
    post="""events.extend([answer.is_some() as u32,charge]);
if let Some(id)=answer{
    ctx.arena.with(id,|f|{
        events.extend([f.size.width.raw() as u32,f.size.height.raw() as u32]);
        events.extend(p_bl(f.baselines));events.extend(p_sides(f.padding));events.extend(p_sides(f.border));
        events.extend([f.proof as u32,(f.key==key.unwrap_or(f.key)) as u32,(f.provisional==provisional) as u32]);
        events.extend([f.overflow.x,f.overflow.y,f.overflow.width,f.overflow.height].map(|x|x.raw() as u32));
    });
    events.push((prev_serial.is_none()||prev_serial==Some(cold.last_serial())) as u32);
}
save_p(12,&d,&events);"""
    return wrap(s,name,0,pre,post)

def wire(body,replace,base):
    for name,dirty in [("patch_column_flex","dirty"),("patch_row_wrap_flex","&[di]")]:
        if replace:
            body=replace(body,name,"p_apply(node,s,space,key,info,kids,provisional,ctx,cold,budget,depth,m,target_w,old_h,old_bl,list,"+dirty+",prev_serial)")
        else:
            i=body.index("fn "+name+"(")
            j=body.index("\n}",i)+2
            body=body[:i]+observe(body[i:j],name,dirty)+body[j:]
    if replace:
        body+="\n"+(base/"adapter/apply.rs").read_text()
    body+="\n"+(base.parents[1]/"item/oracle/adapter/space.rs").read_text().split("fn kind_words")[0]
    return body+"\n"+(base/"adapter/line.rs").read_text()
