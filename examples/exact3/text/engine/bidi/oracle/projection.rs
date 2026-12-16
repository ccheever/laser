use crate::items::ItemKind;
use exact_layout::{LayoutUnit,NodeKey,VerticalAlign};
let mut inputs:Vec<String>=["","@@","a @b","a @","a @@_@b","a _@ b","a @\nb"," @ \n@","a\n@@","a \t@ \t@b","a__@","a _@","a \n@b","a\n @__@@","a\u{ad}@b","漢@字","a _@ @ @b","a @ @ \n","a _@ _@b","กข@กข"].iter().map(|s|s.to_string()).collect();
for n in [64,512]{inputs.push("a @@".repeat(n/4));inputs.push("a_".repeat(n/2));}
for (ix,text) in inputs.iter().enumerate(){
    for flags in (1..64u32).step_by(2){
        if ix>=20 && flags!=63 {continue}
        let mut flow=Flow::default();
        let mut data=vec![];
        for (i,c) in text.chars().enumerate(){
            let (c,kind,tag)=match c{
                '@'=>('\u{fffc}',ItemKind::AtomicInline{node:NodeKey::default(),width:LayoutUnit::ZERO,height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,vertical_align:VerticalAlign::Baseline,out_of_flow:true},8),
                '_'=>('\u{2060}',ItemKind::EmptyInline{decorated:false},4),
                '\n'=>(c,ItemKind::ForcedBreak,1),
                '\t'=>(c,ItemKind::Tab,2),
                _=>(c,ItemKind::Text,0)
            };
            data.push([flow.text.len() as u32,c as u32|(tag<<24)]);
            flow.push_raw(c,i..i+1,0,kind);
        }
        flow.finish_indices();
        let white_space=[WhiteSpace::Normal,WhiteSpace::PreWrap,WhiteSpace::BreakSpaces,WhiteSpace::Nowrap][(ix+flags as usize/2)%4];
        let style=[TextStyle{white_space,..Default::default()}];
        let input=crate::work::finish(project_break_input(&flow,&style,flags&8!=0,&mut Default::default()));
        let mut found=tailored(&input.visible.text,CssLineBreakConfig::from(&style[0]),&[]);
        if flags&16==0 {
            found=(1..=input.visible.cells.len()).map(|i|CssBreak{byte:input.visible.byte(i),
                kind:[BreakKind::Soft,BreakKind::Emergency,BreakKind::End,BreakKind::Forced][(i+ix)%4],
                state:Default::default(),after_lookahead:Default::default()}).collect();
        }
        let hanging=if flags&2!=0 {&input.hanging[..]} else {&[]};
        let restored=crate::work::finish(restore_breaks(found.clone(),&input.visible,&input.original,&flow,&style,hanging,
            [flags&2!=0,flags&4!=0,flags&16!=0,flags&32!=0],&mut Default::default()));
        let mut row=vec![flags,white_space as u32,flow.text.len() as u32,data.len() as u32,input.visible.text.len() as u32,
            input.original.len() as u32,input.hanging.len() as u32,found.len() as u32,restored.breaks.len() as u32,restored.cells_read as u32];
        row.extend(data.into_iter().flatten());
        row.extend(input.original.iter().chain(&input.hanging).map(|&n|n as u32));
        for b in found.iter().chain(&restored.breaks){row.extend([b.byte as u32,b.kind as u32]);}
        emit(&row);
    }
}
