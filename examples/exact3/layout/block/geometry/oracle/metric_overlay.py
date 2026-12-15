from pathlib import Path
here=Path(__file__).resolve().parent


def expose(work):
    # Accessors expose the stock private words only inside the scratch copy.
    api=work/"layout/api/src"
    extra={
        "percentage":"impl AuthoredPercentage { pub fn lb_words(self)->[u32;3]{[self.coeff_lo,self.coeff_hi,self.exponent as u32]} }",
        "ratio":"impl AspectRatio { pub fn lb_bits(self)->[u32;2]{[self.width.to_bits(),self.height.to_bits()]} }",
        "style":"impl CalcTable { pub fn lb_rows(&self)->(bool,&[CalcExpression]){(self.compare.is_some(),&self.expressions)} }",
    }
    for name,body in extra.items():
        with (api/(name+".rs")).open("a") as dst:
            dst.write("\n"+body+"\n")


def metrics(work, record):
    expose(work)
    p=work/"layout/block/src/geometry.rs"
    src=p.read_text()
    start=src.index("{",src.index("pub fn new("))
    end=src.index("\n    }",start)
    if record:
        body="let v=(||{"+src[start+1:end]+"\n})(); lb_metrics_record(s,sp,calc,&v); v"
    else:
        body="lb_new_metrics(s,sp,calc)"
    src=src[:start+1]+body+src[end:]
    if not record:
        # Both callers have been replaced. Omit the private Rust helpers
        # as well, so there is no unused path back to their bodies.
        for signature,closing in [("fn physical_sides(","\n}"),("fn apply_aspect_ratio(","\n    }")]:
            first=src.index(signature)
            pos=src.rfind("#[inline]",0,first) if "physical" in signature else src.rfind("#[cold]",0,first)
            assert pos>=0 and first-pos<60
            last=src.index(closing,first)+len(closing)
            src=src[:pos]+src[last:]
    src+="\n"+(here/"adapter/sizing.rs").read_text()
    src+=(here/("metric_record.rs" if record else "adapter/metrics.rs")).read_text()
    p.write_text(src)
