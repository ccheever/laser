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
