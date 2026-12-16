from pathlib import Path
from workspace import method

def install(src):
    p=src/"style.rs"
    s=p.read_text().replace("pub(crate) expressions: Vec<CalcExpression>,",
        "pub(crate) expressions: Vec<CalcExpression>, pub(crate) txn_rows: Vec<u32>,")
    p.write_text(method(s,"insert",start=s.index("impl CalcTable {"),
                        body="self.txn_install(expression.into(),false,true).unwrap()"))
    p=src/"calculation.rs"
    s=p.read_text()
    if "fn install(&mut self, value: CalcValue," in s:
        s=s[:s.index("    fn install(&mut self, value: CalcValue,")]+s[s.index("    pub fn upper_bound("):]
    s=method(s,"insert_length",body="self.txn_install(value,true,false)")
    s=method(s,"insert_value",body="self.txn_install(value,false,false).unwrap()")
    p.write_text(s+Path(__file__).with_name("calcs.rs").read_text())
