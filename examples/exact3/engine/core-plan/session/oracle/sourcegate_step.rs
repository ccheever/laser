use exact_core_plan::{Counts,ROOT_FONT};
struct View {package:&'static str}
struct Plan {resources:Vec<()>,fetches:Vec<()>,views:Vec<View>}
impl Plan {fn str(&self,s:&'static str)->&'static str{s}}
include!("original_sourcegate.rs");
pub(super) fn cases(){
    let keys=["","opcode.Send","opcode.Sendx","opcode.Sen","opcode.FailureResource",
        "opcode.FailureResourceX","opcode.FailureResourc","opcode.FailureMutation",
        "prop.datetime","prop.datetim","prop.datetimex","command.setRootFontSize",
        "command.setRootFontSizeX","local/","地"];
    for bits in 0u32..32 {
        for &key in &keys {
            for package in ["","local","local/","local/pkg","Local/pkg","opcode.Send","prop.datetime","local/北"] {
                let mut used=Counts::default();
                used.insert(key.to_owned(),usize::from(bits&16!=0));
                let p=Plan{resources:vec![();usize::from(bits&1!=0)],fetches:vec![();usize::from(bits&2!=0)],views:vec![View{package}]};
                let data=bits&4!=0;
                let selection=if bits&8!=0 {ROOT_FONT}else{0};
                let source=data && uses_data(&p,&used);
                let failed=data && used.contains_key("opcode.FailureResource");
                let live=used.contains_key("prop.datetime");
                let root=selection&ROOT_FONT!=0 && exact_core_plan::sets_root_font(&used);
                let flags=u64::from(source)+2*u64::from(failed)+4*u64::from(live)+8*u64::from(root);
                super::record_bytes(&format!("sourcegate_step_{bits}"),242,format!("{key}{package}").as_bytes(),
                    &[],&[bits.into(),key.len() as u64,selection.into()],0,&[flags]);
            }
        }
    }
}
