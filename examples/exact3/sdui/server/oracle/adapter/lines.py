def lines(raw):
    a=raw.index("        let trimmed = line.trim()")
    b=raw.index("        match op {",a)
    raw=raw[:a]+"""
        let counts=[0,self.cells.len() as u32,self.tables.len() as u32,
            self.tables.iter().map(|table|table.rows.len() as u32).sum(),
            self.calcs.len() as u32,self.series.len() as u32,self.nodes.len() as u32];
        let Some((v,status))=read_line(line,line_no,self.done,&counts)? else {return Ok(vec![])};
        let obj=v.as_object().unwrap();
        let op=obj["op"].as_str().unwrap();
"""+raw[b:]
    for name,limit in [("cells","CELLS"),("nodes","SANDBOXED_NODES"),("calcs","CALCS"),("tables","TABLES"),("series","SERIES")]:
        raw=raw.replace("if self."+name+".len() >= MAX_"+limit+" {","if status==7 {",1)
    raw=raw.replace("if total_rows >= MAX_TABLE_ROWS_TOTAL {","if status==7 {",1)
    a=raw.index("                let init = match kind")
    b=raw.index("                let idx = self.cells.len()",a)
    raw=raw[:a]+"""
                let init=cell_value(kind,obj.get("value")).ok_or_else(|| JsonlDiagnostic::new(
                    line_no,op,"kind","UNKNOWN_KIND",format!("unknown cell kind '{kind}'"),
                    format_did_you_mean(suggest_closest(kind,CANONICAL_CELL_KINDS.iter().copied()))))?;
"""+raw[b:]
    a=raw.index("                let bytes = try_encode_frame(")
    b=raw.index("                Ok(vec![StreamFrame",a)
    return raw[:a]+"""
                let mut bytes=vec![0;512];
                let r=line_ffi::ss_screen_builder_try_encode_init(self.id.as_bytes(),self.title.as_bytes(),0,true,&mut bytes).unwrap();
                if r as u32!=0{
                    return Err(JsonlDiagnostic::new(line_no,op,"title","BUDGET_EXCEEDED",
                    "init frame exceeded wire limits: BudgetExceeded",Some("keep id <= 64 B and title <= 256 B UTF-8".into())))
                }
                bytes.truncate((r>>32) as usize);
"""+raw[b:]
