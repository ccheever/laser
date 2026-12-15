def instrument(text):
    traces = {
        "unit": 'record(format!("unit {raw}"));',
        "add_fr_weight": 'record(format!("add {sum} {weight}"));',
        "share": 'record(format!("share {total} {weight} {denominator}"));',
        "expand": 'record(format!("expand {} {space} {sum} {weight} {}", self.0.to_bits(), base.raw()));',
    }
    for name, line in traces.items():
        marker = f"fn {name}("
        assert text.count(marker)==1
        pos=text.index("{",text.index(marker))+1
        text=text[:pos]+"\n    "+line+"\n"+text[pos:]
    return text

def hooks(text):
    for name in ("new", "counting_breadth", "value", "apply_single_track_base", "single_track_limit", "apply"):
        text=text.replace(f"fn {name}(",f"fn reference_{name}(",1)
    return text

def expose(dst):
    for name,extra in [
        ("percentage", """impl AuthoredPercentage {
            pub fn gd_words(self) -> [u32;3] { [self.coeff_lo,self.coeff_hi,self.exponent as u32] }
        }"""),
        ("style", """impl CalcTable {
            pub fn gd_data(&self) -> (&[CalcExpression],bool) { (&self.expressions,self.compare.is_some()) }
        }""")]:
        with (dst/f"layout/api/src/{name}.rs").open("a") as f:
            f.write("\n"+extra+"\n")
