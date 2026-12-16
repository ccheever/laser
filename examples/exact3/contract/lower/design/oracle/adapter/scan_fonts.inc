
pub(super) fn design_fonts(file:&File, attrs:&[Attr], children:bool,
    declared:&std::sync::Arc<super::rows::Declared>) -> (Option<super::rows::Fonts>, bool) {
    let style=|name:&str|file.styles.iter().rfind(|s|s.name==name).map(|s|s.attrs.as_slice());
    let class=design_class(attrs,&style,&[]);
    let known=class.is_ok();
    let rows=class.ok().flatten().map(|(_,rows)|rows).unwrap_or_default();
    let all:Vec<_>=rows.iter().chain(attrs).collect();
    let mut pool=Vec::new();
    let ends:Vec<_>=all.iter().map(|a|{
        pool.extend_from_slice(a.name.as_bytes());
        u32::try_from(pool.len()).unwrap()
    }).collect();
    let mut selected=vec![0;ends.len()];
    let mut info=[0;3];
    let code=crate::ffi::cl_theme_scan_fonts(known,children,0,&pool,&ends,&mut selected,&mut info).unwrap();
    assert_ne!(code,u64::MAX);
    if code==0 {return (None,false);}
    let ids=&selected[info[0] as usize..][..code as u32 as usize];
    let attrs=ids.iter().map(|&i|(*all[i as usize]).clone()).collect();
    let fonts=super::rows::design_font_loan(attrs,info[1]!=0,[declared][info[2] as usize].clone());
    (Some(fonts),code>>32==2)
}

pub(super) fn design_row_font(name:&str, snapshot:&Option<super::rows::Fonts>) -> Option<Option<super::rows::Fonts>> {
    match crate::ffi::cl_theme_scan_font_row(name.as_bytes(),snapshot.is_some()).unwrap() {
        0=>Some(None),
        1=>Some(Some(snapshot.as_ref().unwrap().clone())),
        2=>None,
        _=>unreachable!()
    }
}
