"""Extract only Rust type declarations. Materialize constant values from K."""
from pathlib import Path
import ctypes as c
import re, os
d=Path(os.environ["OUT_DIR"])
dest=d/"integration/adapter"
rust=Path(os.environ["RUST_TREE"])/"layout/unit/src"
with (dest/"types.rs").open("w") as out:
    for f in ("lib.rs","distribution.rs"):
        for match in re.finditer(r'(?m)^(?:#\[derive\([^\n]+\n)?pub (?:struct|enum) \w+(?:\(i\d+\);| \{[^}]*\})',(rust/f).read_text()):
            declaration=match[0].replace("    #[default]\n","")
            # Keep only nominal declarations. Rust formats fieldless names
            # and FlexItem's float fields. All comparable values go to K.
            derives="Clone, Copy"
            if re.search(r"pub (?:enum (?:Rounding|DistributionRule|UnitDiagnostic)|struct FlexItem) ",declaration):
                derives+=", Debug"
            print(re.sub(r"#\[derive\([^)]*\)\]",f"#[derive({derives})]",declaration),file=out)
class Slice(c.Structure):
    _fields_=[("p",c.c_void_p),("n",c.c_uint32)]
lib=c.CDLL(str(d/"unit.dylib"))
with (dest/"constants.rs").open("w") as out:
    for name,ty,v in re.findall(r'^const LU_(\w+): (\w+)=(.*)$',Path("lib.lsrk").read_text(),re.M):
        if name=="CONVERSION_COUNT": n=int(v)
        if name in ("SCALE","FIT_ALLOWANCE"): print(f"pub const {name}: {ty}={v};",file=out)
        elif name in ("MAX","MIN","ZERO","SUM_ZERO"): print(f"const LU_{name}: {ty}={v};",file=out)
    print("pub const CONVERSION_TABLE: &[ConversionSite] = &[",file=out)
    for i in range(n):
        dst=c.create_string_buffer(128)
        result=(c.c_uint32*3)()
        assert lib.laser_lu_conversion(i,Slice(c.addressof(dst),len(dst)),result)==0
        a,b,m=result
        site=dst.raw[:a].decode()
        source=dst.raw[a:a+b].decode()
        mode=["Trunc","Floor","Ceil","NearestAway"][m]
        print(f'ConversionSite{{site:"{site}",source:"{source}",rounding:Rounding::{mode}}},',file=out)
    print("];",file=out)
