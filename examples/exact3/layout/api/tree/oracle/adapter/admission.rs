fn k_admission(s:&BoxStyle, t:&TextStyle, class:u32)->Option<LayoutRefusal>{
    let mut d=[0u32;27];
    d[..5].copy_from_slice(&[s.display as u32,s.writing.mode as u32,s.writing.direction as u32,t.white_space as u32,class]);
    for (i,v) in s.size.into_iter().chain(s.min_size).chain(s.max_size).chain([s.flex_basis]).enumerate(){
        if let LengthValue::Keyword(k)=v {d[5+i]=k as u32+1}
    }
    if let Some(p)=&t.properties {
        d[12]=1;
        d[13]=t.line_height.is_some() as u32;
        d[14]=match p.indent.amount {
            LengthValue::Auto=>0,
            LengthValue::Px(v)=>{d[15]=v.to_bits();1},
            LengthValue::Percent(_)=>2,
            LengthValue::AuthoredPercent(_)=>3,
            LengthValue::Calc(_)=>4,
            LengthValue::Keyword(_)=>5,
        };
        d[16]=p.indent.hanging as u32;
        d[17]=p.indent.each_line as u32;
        d[18]=p.transform.case as u32;
        d[19]=p.transform.full_width as u32;
        d[20]=p.transform.full_size_kana as u32;
        d[21]=p.tab_size.is_some() as u32;
        match p.tab_size {
            None=>(),
            Some(crate::TabSize::Spaces(x))=>d[23]=x.to_bits(),
            Some(crate::TabSize::Length(x))=>{d[22]=1; d[24]=x.raw() as u32;},
        }
        d[25]=p.line_height_number.is_some() as u32;
        d[26]=p.line_height_number.map_or(0,f32::to_bits);
    }
    match tree_k::la_tree_project_admission(&d).unwrap(){
        0=>None,
        1=>Some(LayoutRefusal::UnsupportedWritingMode),
        tag=>Some(LayoutRefusal::UnlinkedSolver(["text-transform","text-indent","tab-size","line-height",
            "min-content","max-content","fit-content","stretch","content"][tag as usize-3])),
    }
}
fn k_class(c:u32)->TextClass {
    match c {0|1=>TextClass::Space,2=>TextClass::Newline,3=>TextClass::Visible,_=>unreachable!()}
}
fn k_flag(op:u32,child:NodeKey)->Option<(NodeKey,bool)>{
    match op {0|1=>None,2=>Some((child,false)),3=>Some((child,true)),_=>unreachable!()}
}

fn k_class_pages(bytes:&[u8])->[u64;2] {
    let mut state=[0;2];
    for page in bytes.chunks(16384) {
        match tree_k::la_tree_class_page(&mut state,page).unwrap() {
            1=>(),
            2=>break,
            _=>unreachable!()
        }
    }
    state
}
