fn use_fix_to_diagnostic_fix(file_display:&str, orig_text:&str, lines:&[crate::sources::UseLine]) -> Option<DiagnosticFix> {
    let updated=crate::sources::apply_use_lines(orig_text,lines);
    let first=lines.first().map_or("",|l|&l.text);
    let mut title=vec![0;first.len()+40];
    let mut span=[0;3];
    let n=cli_k::report::cli_use_edit(orig_text.as_bytes(),updated.as_bytes(),first.as_bytes(),
        u32::try_from(lines.len()).unwrap(),&mut span,&mut title).unwrap();
    if n==0 { return None; }
    title.truncate(usize::try_from(n).unwrap());
    Some(single_edit_fix(String::from_utf8(title).unwrap(),FixApplicability::MachineApplicable,
        file_display,orig_text,span[0] as usize,span[1] as usize,updated[span[0] as usize..span[2] as usize].to_owned()))
}
