def install(src, folder, method):
    p=src/"percentage.rs"
    s=p.read_text().replace("    exponent: i32,\n}", "    pub(crate) exponent: i32,\n}",1)
    p.write_text(s.replace("    const fn from_parts", "    pub(crate) const fn from_parts",1)
                  .replace("    const fn coefficient", "    pub(crate) const fn coefficient",1))
    p=src/"style.rs"
    s=p.read_text().replace("pub struct CalcTable {","""pub struct CalcTable {
    pub(crate) header:Box<[u64;3]>,
    rows:Vec<u32>,""")
    s=method(s,"insert",body="self.install_program(&expression.tree_bits(0),0).unwrap()")
    s=method(s,"get",body="&self.expressions[id.0 as usize]")
    s=method(s,"resolve",start=s.index("impl CalcTable"),body="""
        let mut dst=[0;2];
        assert!(tree_k::la_tree_calc_resolve(&*self.header,&self.rows,self.session(),id.0,
            basis.raw(),round as u32,&mut dst).unwrap());
        match dst[1] {0=>Ok(LayoutUnit::from_raw(dst[0])),1=>Err(UnitDiagnostic::NanInput),_=>unreachable!()}""")
    p.write_text(s+(folder/"calcs.rs").read_text())
    p=src/"calculation.rs"
    s=method(p.read_text(),"insert_value",body="self.install_value(value,2).unwrap()")
    s=method(s,"insert_length",body="self.install_value(value,3)")
    p.write_text(s+(folder/"program.rs").read_text())
    p=src/"incremental.rs"
    s=method(p.read_text(),"intern_calc",body="""
        finished!(self, "intern_calc", "turn", "batch of writes", "layout");
        self.tree.calc.install_program(&expr.tree_bits(0),1).unwrap()""")
    p.write_text(s)
    p=src/"incremental/rollback.rs"
    p.write_text(p.read_text().replace("self.tree.calc.expressions.pop();",
                                       "self.tree.calc.pop_row(self.state.txn.calculations);"))
