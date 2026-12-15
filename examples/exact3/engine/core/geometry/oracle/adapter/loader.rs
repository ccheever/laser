use super::{CoreFault, MiniPlan, OpcodeTable, Value};
use crate::{layout_seam::{LayoutKind,Constraints},style_ir::{StyleSite,StyleIr}};
use alloc::vec::Vec;

pub struct PlanLoader;
impl PlanLoader {
    pub fn load<'a>(bytes: &'a [u8], table: &OpcodeTable) -> Result<MiniPlan<'a>, CoreFault> {
        let mut words=Vec::new();
        // One three-word row per constant (at least five bytes), and
        // six words per node (over 90 bytes). The header costs 20 bytes.
        let len=4+bytes.len()/5*3;
        words.try_reserve_exact(len)?;
        words.resize(len,0);
        let status=core_k::core_vm_load(bytes,table.0.len()>2,&mut words).unwrap();
        if status!=0 {return Err(super::k_fault(status));}
        let (a,b,c,n)=(words[0] as usize,words[1] as usize,words[2] as usize,words[3] as usize);
        let mut constants=Vec::new();
        constants.try_reserve_exact(n)?;
        for row in words[4..4+n*3].chunks_exact(3){
            constants.push(if row[0]==1 {
                let start=row[1] as usize;
                Value::Text(core::str::from_utf8(&bytes[start..start+row[2] as usize]).unwrap())
            } else {
                Value::Int((u64::from(row[1])|(u64::from(row[2])<<32)) as i64)
            });
        }
        let mut layout=Vec::new();
        if c<bytes.len(){
            layout.try_reserve_exact(b-a)?;
            for row in words[4+n*3..].chunks_exact(6).take(b-a){
                let offset=row[4] as usize;
                let style=StyleIr::decode(&bytes[offset..offset+row[5] as usize])?;
                layout.push(super::layout::NodeLayout{
                    kind:LayoutKind::ALL[row[0] as usize],
                    parent:(row[1]!=u32::MAX).then_some(row[1]),
                    space:Constraints::new(row[2] as i32,row[3] as i32),
                    site:StyleSite::new(style),
                });
            }
        }
        Ok(MiniPlan{constants,nodes:&bytes[a..b],code:&bytes[b..c],layout})
    }
}
