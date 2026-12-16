"""Select original declarations once. No source is generated from Rust."""
from pathlib import Path
import re


def take(file,*names):
    text=Path("vendor/core",file+".lsrk").read_text()
    result=[]
    for name in names:
        pattern=r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) '+name+r'\b.*\n(?:\t.*\n)*'
        hit,=re.findall(pattern,text,re.M)
        result.append(hit)
    return "\n".join(result)+"\n"


def vm():
    return take("types","CORE_ALLOCATION_REFUSED","CORE_MALFORMED_RECORD","CoreSpan","CoreProgress","CoreWireKind","CoreFieldDesc","CoreTypeDesc","CoreFieldValue")+take("loader","CORE_PLAN_MAGIC")+take("eligibility","CORE_NO_PARENT")+take("kind","CORE_LAYOUT_KINDS","core_kind_wire","core_kind_form","core_kind_text","core_kind_leaf","core_kind_child")+take("admission","core_admission_compare")+take("wire","core_codec_tag","core_codec_width","core_codec_span","core_codec_prefix","core_codec_write","core_binary_codec_encode")+take("layout","core_plan_schema")


def validate():
    assert vm().rstrip()+"\n"==Path("vendor/core/vm.lsrk").read_text()
    t=Path("vendor/num/lib.lsrk").read_text()
    assert Path("vendor/num/selected.lsrk").read_text()==t[t.index("@export_abi\nfn num_parse_f32"):t.index("@export_abi\nfn num_roundtrip")]+t[t.index("fn num_css("):]
    for name in ["bound","bound_types"]:
        p=Path("../shared/"+name+".lsrk")
        if p.exists(): assert p.read_bytes()==Path("vendor",p.name).read_bytes()
    for fragment in Path("vendor/providers.lsrk").read_text().strip().split("\n\n"):
        p=Path("../paint/rows.lsrk" if "cp_paint" in fragment else "../display/styles.lsrk")
        if p.exists(): assert fragment in p.read_text()
