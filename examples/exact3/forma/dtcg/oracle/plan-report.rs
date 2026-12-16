    for n in [defs.len(),mapped,unmapped.len()]{u(&mut out,n as u32);}
    for d in unmapped{
        for value in [d.block,d.name,d.value,d.why,d.token.unwrap_or_default()]{field(&mut out,&value);}
    }
    for (i,answer) in why.iter().enumerate(){
        if answer.is_none(){u(&mut out,i as u32);}
    }
    Ok(out)
}
