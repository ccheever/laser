from pathlib import Path
here=Path(__file__).parent
p=Path("vector/src/record.rs")
s=p.read_text()
plans=(here.parent/"plans.rs").read_text()
errors=(here.parent/"fixture.rs").read_text()
p.write_text(s[:s.index("const KAPPA")]+s[s.index("/// Runtime ceilings"):s.index("/// Conservative upper")]+
             errors[errors.index("const ERRORS"):]+
             plans[plans.index("fn segments("):plans.index("fn measure(")].replace("fn record(","pub(crate) fn record(")+
             (here/"record.rs").read_text())
p=p.with_name("lib.rs")
s=p.read_text()
p.write_text(s[:s.index("pub fn bake(")]+(here/"bake.rs").read_text())
p=p.with_name("lower.rs")
s=p.read_text()
s=s[:s.index("fn view_box(")]+(here/"lower.rs").read_text()+s[s.index("fn num("):]
p.write_text(s[:s.index("/// A length in user units:")]+s[s.index("fn prop_name("):])
