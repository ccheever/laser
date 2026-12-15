# The adapter can see the same raw data the API owns. These field accessors
# have no layout decisions and exist only in the scratch workspace.
def access(dst):
    for name,body in {
        "ratio":"impl AspectRatio {pub fn gd_geo_bits(self)->[u32;2] {[self.width.to_bits(),self.height.to_bits()]}}",
        "percentage":"impl AuthoredPercentage {pub fn gd_geo_words(self)->[u32;3] {[self.coeff_lo,self.coeff_hi,self.exponent as u32]}}",
        "style":"impl CalcTable {pub fn gd_geo_table(&self)->(bool,&[CalcExpression]) {(self.compare.is_some(),&self.expressions)}}",
    }.items():
        with (dst/"layout/api/src"/(name+".rs")).open("a") as out:
            print("\n"+body,file=out)
