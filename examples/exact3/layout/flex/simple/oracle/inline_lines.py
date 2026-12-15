from rules import change

def wire(s,replace,base):
    i=s.index("        let item_extras")
    j=s.index("    // Pass 3:")
    if replace:
        t=(base/"adapter/lines.rs").read_text()
    else:
        t="""let count=lines.as_slice().len();
        let row=i_pass(10,m,Some(lines.last_mut()),Some(it),single_line as u32,0);
"""+s[i:j]
        t=change(t,"        n += 1;","""        let mut result=support::i_line(cur).to_vec();
        result.push((count!=lines.as_slice().len()) as u32);save_i(10,&row,&result);
        n += 1;""")
        t=change(t,"    if a == 0 {","""    let mut used=InlineTrace(11,i_pass(11,m,None,None,a as u32,first_hyp).to_vec(),vec![0]);
    if a == 0 {""")
        t=change(t,"    // Pass 2:", """    used.2=vec![1,used_main.raw() as u32];drop(used);
    // Pass 2:""")
        t=change(t,"        let capacity =", "        let d=i_pass(12,m,Some(line),None,used_main.raw() as u32,0);let capacity =")
        t=change(t,"let mut shares =","""let [lo,hi]=i_wide(free);save_i(12,&d,&[1,lo,hi]);let mut balance=free;
                let mut shares =""")
        t=change(t,"                    let share =","""                    let step=i_pass(13,m,None,Some(it),0,balance);
                    let share =""")
        t=change(t,"i32);\n                }","""i32);
                    balance-=share;let [lo,hi]=i_wide(balance);save_i(13,&step,&[it.target.raw() as u32,lo,hi]);
                }""")
        for tag,mode in enumerate(["true","false"],2):
            call=f"resolve_line_flex(&mut items[line.start..line.end], capacity, {mode}, a)?;"
            t=change(t,call,f"let [lo,hi]=i_wide(capacity);save_i(12,&d,&[{tag},lo,hi]);"+call)
        t=change(t,"        }\n    }\n\n", "        }else{save_i(12,&d,&[0,0,0]);}\n    }\n\n")
    s=s[:i]+t+s[j:]
    i=s.index("    let natural_cross =")
    j=s.index("    // Re-layout")
    if replace:
        t=(base/"adapter/packing.rs").read_text()
    else:
        t="""    let mut extent=InlineTrace(11,i_pass(11,m,None,None,b as u32,cross_sum).to_vec(),vec![0]);
"""+s[i:j]
        t=change(t,"    let inner =", "    extent.2=vec![1,used_cross.raw() as u32];drop(extent);let inner =")
        t=change(t,"        line.offset =","""        let step=i_pack_pass(m,line,used_cross,cross_cursor,cross_sum,s,li,num_lines,single_line);
        line.offset =""")
        t=change(t,"i64::from(c_gap[b].raw());","""i64::from(c_gap[b].raw());
        let [lo,hi]=i_wide(line.offset);let [x,y]=i_wide(cross_cursor);
        save_i(14,&step,&[line.cross.raw() as u32,lo,hi,x,y]);""")
    return s[:i]+t+s[j:]
