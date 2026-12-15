    let longhand=contract_lower::tags::rows(&bare(row));
    let codes=|rs:&[StyleId]|rs.iter().map(|x|*x as u32).collect::<Vec<_>>();
    let code=crate::fe::cli_row_check(property.as_bytes(),row.as_bytes(),said.unwrap_or("").as_bytes(),
        state.unwrap_or("").as_bytes(),said.is_some(),state.is_some(),&codes(&rows),&codes(&longhand),
        rows.iter().any(|r|r.affects_layout()),plain(&a.value)).unwrap();
    let named=|s:Option<&str>,r:&str|match s{
        Some(s)=>format!("`{r}` in `:{s}`"),
        None=>format!("`{r}`"),
    };
    match code {
        0=>Ok(()),
        1=>Err(format!("the attribute there is {}, not {}: the file moved under the selection; select it again",named(said,property),named(state,row))),
        2=>Err(layout(property)),
        3=>{
            let line=&all[a.span.line as usize-1];
            let current=value_range(all,a,&format!("`{property}`")).map(|(from,close)|line[from..close].to_string()).unwrap_or_else(|why|format!("… ({why})"));
            Err(format!("`{row}` is written in the shorthand `{property}={current}`: set-row edits `{property}`, its whole value"))
        }
        4=>Err(format!("`{row}` is no style row but a prop or a handler: set-row edits a row; edit it in the source")),
        5=>Err(format!("`{row}` is written as an expression: edit it in the source, or at a param's or token's rung where it reads one")),
        _=>panic!("bad K row check {code}"),
    }
