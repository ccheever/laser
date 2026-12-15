"""Replace only the selected pure predicates in the scratch workspace."""
from pathlib import Path
src=Path("workspace/engine/core/src")

def replace(text,old,new):
    assert text.count(old)==1,old
    return text.replace(old,new)

p=src/"splices.rs"
s=replace(p.read_text(),"""    if pending.base != turn.base
        || pending.parent != turn.parent
        || !advances(pending, &turn)
""","""    let a=pending.base;
    let b=turn.base;
    let accepted=core_k::core_splice_accepts(
        a.acknowledged, a.frozen.is_some(), a.frozen.unwrap_or_default(), a.head, pending.parent.bits(),
        b.acknowledged, b.frozen.is_some(), b.frozen.unwrap_or_default(), b.head, turn.parent.bits(), turn.head,
    ).unwrap();
    // Preserve the original test-only fault injection at equal heads.
    #[cfg(test)]
    let accepted=if pending.replays {
        a==b && pending.parent==turn.parent && advances(pending,&turn)
    } else { accepted };
    if !accepted
""")
s=replace(s,"""        if index
            .checked_add(count)
            .is_none_or(|end| end > p.order.len())
        {""","""        if !core_k::core_splice_range(index,count,p.order.len()).unwrap() {""")
s=replace(s,"""                let len = u32::try_from(insert.len()).map_err(|_| CoreFault::IntegerOverflow)?;
                (p.order.len() - count)
                    .checked_add(len)
                    .ok_or(CoreFault::IntegerOverflow)?;""","""                match core_k::core_splice_width(p.order.len(),count,insert.len() as u64).unwrap() {
                    0=>(),
                    16=>return Err(CoreFault::IntegerOverflow),
                    _=>return Err(CoreFault::StaleBase),
                }
                let len=insert.len() as u32;""")
s=replace(s,"if *dest == index || count == 0 {","if !core_k::core_order_visible(count,index,*dest).unwrap() {")
p.write_text(s)
p=src/"order_tree.rs"
s=replace(p.read_text(),"(count != 0 && index != dest_after_removal)","core_k::core_order_visible(count,index,dest_after_removal).unwrap()")
p.write_text(s)
a=s.index("        let grows = self.len()")
b=s.index("        let end = index == self.len();",a)
p.write_text(s[:a]+"""        let single=self.storage.single();
        let initial=core_k::core_order_admit(false,self.len(),self.rendered_len(),index,rendered_width).unwrap();
        let placed_by_locator=!single && initial==0;
        let check=if !placed_by_locator && self.storage.location(handle.slot).is_some() {
            core_k::core_order_admit(true,self.len(),self.rendered_len(),index,rendered_width).unwrap()
        } else { initial };
        match check {
            0 => (),
            10 => return Err(CoreFault::OutOfBounds),
            16 => return Err(CoreFault::IntegerOverflow),
            18 => return Err(CoreFault::StaleBase),
            _ => unreachable!(),
        }
"""+s[b:])
