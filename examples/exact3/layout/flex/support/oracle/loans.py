from geo import wrap
def wire(body,replace,base):
    body+="\n"+(base/"adapter/loans.rs").read_text()
    space="loan_space(item_basis,c_inner,c_definite,a,b,it,main_border,stretched_cross)"
    item=base.parents[1]/"item/oracle/adapter"
    if replace:
        read=(item/"read.rs").read_text()
        body+="\n"+read[read.index("fn unpack_available"):read.index("fn unpack_input")]
        body+="\n"+(base/"adapter/hold.rs").read_text()
        edits={
          "set":"edit_hold(25,&mut self.ids[idx],id.0,self.arena);",
          "take":"edit_hold(26,&mut self.ids[idx],0,self.arena)",
          "drop":"for slot in self.ids.iter_mut(){edit_hold(27,slot,0,self.arena);}",
          "push":"""let q=loan(28,&loan_lines(self));
if let Self::One([first])=self{
    let mut v=Vec::with_capacity(q[1] as usize);
    v.push(*first);*self=Self::Many(v);
}
let Self::Many(v)=self else{unreachable!()};
if v.capacity()<(q[1] as usize){v.reserve_exact(q[1] as usize-v.len());}
v.push(line);
assert_eq!(v.len(),q[0] as usize);""",
          "prebuilt_info":"read_fragment(loan(29,&loan_info(arena,id,cs)))",
          "child_layout_space":f"unpack_space(&loan(30,&{space}),Writing::default(),env)"}
        for name,code in edits.items():body=replace(body,name,code)
    else:
        read=(item/"space.rs").read_text()
        body+="\n"+read[:read.index("fn kind_words")]
        body=body.replace("self.arena.release(old);","released=Some(old); self.arena.release(old);")
        body=wrap(body,"set",0,"let d=loan_input(self.ids[idx],id.0);let mut released=None;",
             "let mut q=loan_input(self.ids[idx],0);q[2]=released.is_some() as u32;q[3]=released.unwrap_or_default().0;save_s(25,&d,&q);")
        body=wrap(body,"take",0,"let d=loan_input(self.ids[idx],0);",
             "let mut q=loan_input(self.ids[idx],0);q[4]=answer.is_some() as u32;q[5]=answer.unwrap_or_default().0;save_s(26,&d,&q);")
        old="""if let Some(id) = slot.take() {
                self.arena.release(id);
            }"""
        assert body.count(old)==1
        body=body.replace(old,"""let d=loan_input(*slot,0);let mut released=None;
            if let Some(id) = slot.take() {
                released=Some(id);self.arena.release(id);
            }
            let mut q=loan_input(*slot,0);q[2]=released.is_some() as u32;q[3]=released.unwrap_or_default().0;save_s(27,&d,&q);""")
        body=wrap(body,"push",0,"let d=loan_lines(self);","save_s(28,&d,&loan_lines(self));")
        body=wrap(body,"prebuilt_info",0,"let d=loan_info(arena,id,cs);",
                  "save_s(29,&d,&loan_fragment(answer.0,answer.1,answer.2,answer.3,answer.4 as u32));")
        body=wrap(body,"child_layout_space",0,"let d="+space+";","save_s(30,&d,&space_words(&answer));")
    return body
