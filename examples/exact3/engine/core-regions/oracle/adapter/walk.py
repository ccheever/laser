from pathlib import Path

def install(path,gated):
    forest="forest" if gated else "self"
    code=path.read_text()
    cursor=Path("oracle/adapter/walk.rs").read_text()
    cursor=(cursor.replace("FOREST",forest).replace("GROUP","group" if gated else "at")
        .replace("INSIDE","crate::count32(self.inside)?" if gated else "0")
        .replace("UPDATE","self.inside=words[1] as usize;" if gated else "")
        .replace("RESTORE","self.inside=initial as usize;" if gated else "")
        .replace("PATH","super::child_path" if gated else "child_path"))
    a=code.index("        for (position, (_, site))",code.index("    fn append("))
    b=code.index("            match site",a)
    code=code[:a]+cursor+code[b:]
    if gated:
        a=code.index("                                let open = (action - 1)")
        b=code.index("                            _ => unreachable!()",a)
    else:
        a=code.index("                        None => self.append(",a)
        b=code.index("                    }\n                    rows.push(node);",a)
    descend="""
                            child=*id;
                            count=crate::count32(FOREST.tree.children(Group::Node(child)).len())?;
                            if count!=0 {
                                event=EVENT;
                                parents.push(node);
                                continue 'walk;
                            }
""".replace("FOREST",forest).replace("EVENT","action+1" if gated else "2")
    code=code[:a]+(descend+"                                break;\n                            }\n" if gated else "                        None=>{"+descend+"                        }\n")+code[b:]
    code=code.replace('address(&path, &format!("s{slot_idx}"))',("super::" if gated else "")+"components::link_path(&path,b's',*slot_idx)")
    start=code.index("        let Some(arm) =",code.index("    fn arm("))
    end=code.index("        let prefix =",start)
    code=code[:start]+"""        let range=PLAN.regions[i].arms;
        let id=regions_k::ffi::cr_arm(range.start,range.len,crate::count32(BRANCH)?).unwrap();
        if id==u32::MAX {return Ok(())}
        let arm=exact_plan::ArmsId(id);
""".replace("PLAN","self.p" if gated else "p").replace("BRANCH","branch" if gated else "at.branch")+code[end:]
    path.write_text(code)
