pub(crate) fn surface_colors<'a>(plan:&'a Plan,code:Code)->Checked<Vec<(&'static str,&'a str)>> {
    use crate::expr_k as k;
    let bytes=plan.code(code);
    if !exact_plan::bytecode::instructions(bytes).flatten().any(|i| i.op==Opcode::Str &&
        k::web_dataset_color(plan.str(exact_plan::StrId(i.args[0] as u32)).as_bytes()).unwrap()!=0) {
        return Ok(vec![]);
    }
    let mut out=vec![];
    for Word{name,range} in layout_words(plan,code,Default::default())? {
        let id=k::web_dataset_color_value(name.as_bytes(),&bytes[range]).unwrap();
        if id==-4 { continue; }
        let property=contract_lower::part_colors::property(name.strip_prefix("data-").unwrap()).unwrap();
        if id==-5 { return Err(format!("{property} needs literal colors")); }
        out.push((property,plan.str(exact_plan::StrId(u32::try_from(id).unwrap()))));
    }
    Ok(out)
}
