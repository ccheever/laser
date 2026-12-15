from rules import change

def observe(text,again):
    lc="Some(final_line_cross)" if again else "None"
    before="let mut r=InlineTrace(15,i_cross(tree,it,m,guard.ids[idx].is_some(),"+lc+"),vec![0]);\n"
    output="r.2=vec![1];r.2.extend(support::i_pack(it));"
    if again:
        text=text.replace("continue;",output+"continue;")
        text=change(text,"reads_incoming_percent(tree, it.node, b, 8)","""{save_i(15,&r.1,&[5,8]);let x=reads_incoming_percent(tree,it.node,b,8);r.1[96]=x as u32;x}""")
    else:
        text=change(text,"measure_leaf_cross(a, col_max_content, it, tree, space.env, cold.leaf_memos)?;","""
                save_i(15,&r.1,&[3]);r.2.clear();
                measure_leaf_cross(a, col_max_content, it, tree, space.env, cold.leaf_memos)?;
                r.1[97]=1;r.1[113..].copy_from_slice(&support::i_pack(it));""")
    stretch="Some(final_cross)" if again else "None"
    text=change(text,"let child_space = child_layout_space(","save_i(15,&r.1,&[2,main_border.raw() as u32,i_opt("+stretch+")]);r.2.clear();let child_space = child_layout_space(")
    text=change(text,"if !oof_empty {","""r.1[97]=1;r.1[98..113].copy_from_slice(&i_loan(it,sz,ov,bl,pr,oof_empty));
            if !oof_empty {r.2=vec![4];""")
    return before+text+output+"drop(r);\n"

def wire(s,replace,base):
    start=s.index("    // Pass 3:")
    i=s.index("            main_used +=",start)
    j=s.index("            let outer_cross",i)
    k=s.index("        }\n        line_cross = line_cross.max(line_ascent",j)
    end=s.index("\n    }",k)
    if replace:
        call=(base/"adapter/cross.rs").read_text()
        t=call.replace("LINE_CROSS","None")+"""
            let state=i_totals(line_cross,line_ascent,line_descent,main_used,cross_sum);
            let next=i_add(&i_acc(Some(it),m,state,li));
            line_cross=u(next[0]);line_ascent=(next[1]!=0).then_some(u(next[2]));line_descent=u(next[3]);
            main_used=i_read(&next[4..]);
        }
        let state=i_totals(line_cross,line_ascent,line_descent,main_used,cross_sum);
        let next=i_add(&i_acc(None,m,state,li));
        line.cross=u(next[0]);line.ascent=(next[1]!=0).then_some(u(next[2]));line.descent=u(next[3]);
        line.main_used=i_read(&next[4..]);cross_sum=i_read(&next[6..]);"""
    else:
        totals="i_totals(line_cross,line_ascent,line_descent,main_used,cross_sum)"
        t="let previous="+totals+";\n"+observe(s[i:j],False)
        t+="let row=i_acc(Some(it),m,previous,li);"+s[j:k]+"save_i(16,&row,&"+totals+");\n"
        t+="        }\n        let row=i_acc(None,m,"+totals+",li);"+s[k+9:end]+"save_i(16,&row,&"+totals+");"
    s=s[:i]+t+s[end:]
    i=s.index("            if !it.is_container()",s.index("    // Re-layout"))
    j=s.index("\n        }\n    }",i)
    t=call.replace("LINE_CROSS","Some(final_line_cross)") if replace else observe(s[i:j],True)
    return s[:i]+t+s[j:]
