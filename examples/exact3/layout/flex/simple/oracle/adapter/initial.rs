let mut bounds=ScrollContent::default();
let mut head=[0;24];
let mut header=i_publish(s,calc,m,inner,n,cold.recording_obs(),None,key.is_some(),false,false,kids.len(),&bounds);
flex_k::fx_i_publish(&header,&mut head).unwrap();
let size=LayoutSize{width:u(head[0]),height:u(head[1])};
let prev_keep_serial=flex_prev_keep_serial(node,space,&info,head[2] as usize,provisional,ctx,cold);
header[56]=prev_keep_serial.is_some() as u32;
flex_k::fx_i_publish(&header,&mut head).unwrap();
let my_serial=match head[3]{0=>0,1=>cold.alloc_serial(),_=>prev_keep_serial.unwrap()};
let mut placed=ChildList::with_hint(head[2] as usize);
let mut baselines=Baselines::default();
let (mut first_aligned,mut last_aligned,mut proved)=(false,false,true);
let mut can_bookmark=head[4]!=0 && patch::can_bookmark_flex_column(s,m,inner[1]);
for (li,line) in lines.as_slice().iter().enumerate(){
    let mut main_cursor=0i64;
    let mut auto_idx=0usize;
    for idx in line.start..line.end{
        let it=&mut items[idx];
