"""One inspected physical view, two independently checked consumers."""
# @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
import hashlib
import json
import struct
import re
import shutil
import subprocess

from check import LASER, compile_lean, require, run
from cursor.model import HERE
from typed.proof import query, replace

# These are the host's independent requests, including protected fields.
HOST = {"dense": ("u32", ["pc"]), "tagged": ("Tagged", ["pc","tag"]),
        "triple": ("Triple", ["pc","tag","origin"]),
        "middle": ("Middle", ["tag","pc","origin"]),
        "last": ("Last", ["tag","origin","pc"])}
SHAPES = tuple(HOST)
BODIES = ("walk","flags","recover","twice")
SCHEDULES = (*BODIES,"offset")


# Little-endian instruction bytes measured before this change (8abe8f8f6).
# Keep an independent control even if all templates change together.
PREVIOUS = {
    "dense_walk":"5594dec2b686640e073cafe200e5cd09388f84c63589e14fa94efaa277dc9e85",
    "dense_flags":"68886a1d718c75d87bbdebcdafeae2c61003ed8930c16f48d97c6f00a3960898",
    "dense_recover":"5226869b3beaa7802929e4d99c9a66390f9becb69fc626299e8cca5c83a777ea",
    "dense_twice":"2a9981d638333612e181af1e045c802240d480ef98474d2f1b1a2cc4e4b32905",
    "tagged_walk":"a6e4707fa8613bae15789f4383cd0ea7add3a05a5fd6389dba6dc0e965bb83e5",
    "tagged_flags":"ff2833a22faf99f9770154164a5ec213f72e41d9a11ba5bd1b99a50e9ad2287f",
    "tagged_recover":"b8abb4eae80778c56c96f8fc11896566d2042f3e3723e1a4ea558fb17ad1c174",
    "tagged_twice":"bf1af9f8b105f98923e4de585c738728e101514b0430b6a0c60b4b9c00cbf4ee",
    # PC-first triple measured at 1b3ba3e67.
    "triple_flags":"766715520cd9971f73a0fe62f3dc626ae7bbc29bcaf40a523290a510c279e0f4",
    "triple_recover":"95790c9e61b23d4c74b961aae0c277e238f0358acdb3fc8db700b72ba7e1cf54",
    "triple_twice":"af79a4294eaf9f26f8ac13b01f5cd334cf6813d7501d185ba861184ef7ffb7fa",
    "triple_walk":"bd12266b9601c2c45b0290706ef277d65fdc0861655653d9386d484ae9cba1fd",
}


def original_words(key, words):
    return hashlib.sha256(struct.pack(f"<{len(words)}I",*words)).hexdigest()==PREVIOUS[key]


def read_placement(report):
    [p] = report["placements"]
    names = [p["record"],p["parameter"],p["field"],*(f["name"] for f in p["fields"])]
    require(all(re.fullmatch(r"[A-Za-z_][A-Za-z_0-9]*",s) for s in names),names)
    require(all(f["type"] in ("u8","u32","u64","i32","i64","f32","f64","bool")
                for f in p["fields"]),p)
    return dict(p,revision=report["source_blake3"])


def lean_data(p):
    cols = [[f[k] for k in ("name","type","offset","size","align")] for f in p["fields"]]
    values = [p[k] for k in ("revision","parameter","index","root","count","edit",
                             "record","field","size","align")]
    return "⟨" + ",".join(map(json.dumps,values)) + ",[" + ",".join(
        "⟨"+",".join(map(json.dumps,c))+"⟩" for c in cols) + "]⟩"


def assertions(shape, p):
    # Check the actual type compiled into both binaries. A u32 is itself
    # the sole member of the dense representation.
    ty = HOST[shape][0]
    checks = [f"    assert!(size_of::<{ty}>()=={p['size']});",
              f"    assert!(size_of::<[{ty};2]>()=={2*p['size']});",
              f"    assert!(align_of::<{ty}>()=={p['align']});"]
    # Report the selected field first even when it has been moved.
    for f in sorted(p["fields"], key=lambda c: c["name"]!=p["field"]):
        key = f["name"]
        dense = ty=="u32" and key=="pc"
        field = "row" if dense else f"row.{key}"
        pos = "0" if dense else f"std::mem::offset_of!({ty},{key})"
        checks.extend([f'    assert!({pos}=={f["offset"]}, "{ty}.{key} offset");',
                       f"    let _: fn({ty})->{f['type']} = |row| {field};"])
    return "const _: () = {\n"+"\n".join(checks)+"\n};\n"


def images(w):
    # The driver varies only the K record declaration. No instruction
    # text or constants are generated here. Each request is private.
    dense = (HERE/"walk.lsrk").read_text()
    (w/"walk.lsrk").write_text(dense)
    logical = query(w/"walk.lsrk",["walk.walk"])
    for name in SCHEDULES:
        shutil.copy(HERE/(name+".lsrm"),w)
    result, views, checks = {}, {}, []
    for shape in SHAPES:
        folder = w/shape
        folder.mkdir()
        spec = folder/"walk.lsrk"
        spec.write_text(dense if shape=="dense" else
                        dense[:dense.index("record Slot ")] + (HERE/(shape+".lsrk")).read_text())
        require(query(spec,["walk.walk"]) == logical,"different logical computation")
        revision = json.loads(run(LASER,"query","layout",spec,"Slot","--json"))["revision"]
        for name in SCHEDULES:
            key = shape+"_"+name
            report = json.loads(run(LASER,"query","entry",spec,w/(name+".lsrm"),
                                    "--symbol-prefix",key+"_","--json"))
            require("physical_placement" in report["pending"] and not report["proved"] and not report["selectable"] and
                    report["alignment"]==32 and report["symbol"]=="_"+key+"_walk"
                    and report["clobbers"]==["x0","x2","x9","x10","x11","x13","x14","nzcv"],key)
            if name == "offset":
                require(report["layout_choices"]==[] and report["layout_variants_checked"]==1 and
                        report["layout_scalar_crosschecks"]==[False] and len(report["words"])==40,key)
            else:
                [choice] = report["layout_choices"]
                require(report["layout_variants_checked"]==2 and
                        report["layout_scalar_crosschecks"]==[False,False] and
                        choice["taken"]==(HOST[shape][1][0]!="pc"),key)
            p = read_placement(report)
            require(p["revision"]==revision and p==views.setdefault(shape,p),key)
            (w/(key+".json")).write_text(json.dumps(report,indent=2))
            result[key] = report["words"]
            if key in PREVIOUS:
                require(original_words(key,result[key]),("historical image differs",key))
        checks.append(assertions(shape,p))
    (w/"layouts.rs").write_text("".join(checks))
    for name in BODIES:
        words = result["triple_"+name]
        # The only new word in either image is the explicit ADD.
        for column,shape in enumerate(("middle","last"),1):
            require(result[shape+"_"+name]==[0x91000042+(column<<12), *words], (shape,name))
    return result,views


def statements(root, shape, view):
    spec = root/shape/"walk.lsrk"
    revision = json.loads(run(LASER,"query","layout",spec,"Slot","--json"))["revision"]
    columns = HOST[shape][1]
    lane = columns.index("pc")
    return [f"def placement : Placement := {lean_data(view)}",
            f'def revision := "{revision}"',
            f"def prior : List String := {json.dumps(columns[:lane])}",
            f"def extra : List String := {json.dumps(columns[lane+1:])}",
            "theorem layoutOK : Layout placement revision prior extra := by unfold Layout; decide +kernel",
            "def lane := Field.ofLane (placement.size/4) prior.length (by decide)"]


def reject_host(w, title, src, p):
    d = w/title
    d.mkdir()
    (d/"layouts.rs").write_text(assertions("tagged",p))
    (d/"record_slots.rs").write_text(src)
    test = subprocess.run(["rustc","+1.99.1","--edition=2024","--crate-type=lib","--emit=metadata",
                           "record_slots.rs"],cwd=d,capture_output=True,text=True)
    (d/"result.txt").write_text(test.stderr)
    if title=="wrapper":
        require(test.returncode==1 and "error[E0308]" in test.stderr and
                "expected `u32`, found `Wrapper`" in test.stderr,test.stderr[:650])
    else:
        require(test.returncode==1 and "error[E0080]" in test.stderr and
                "Tagged.pc offset" in test.stderr,test.stderr[:600])


def refusals(w, views, images):
    spec = w/"tagged"/"walk.lsrk"
    original = spec.read_text()
    machine = (w/"twice.lsrm").read_text()
    bad = w/"changes"
    bad.mkdir()
    def inspect(name,source=original,body=machine,fail=None):
        k = bad/(name+".lsrk")
        m = bad/(name+".lsrm")
        k.write_text(source)
        m.write_text(body)
        out = run(LASER,"query","entry",k,m,"--json",fail=fail)
        return json.loads(out) if fail is None else None

    offset = (w/"offset.lsrm").read_text()
    inspect("offsetTooFar",body=replace(offset,"sizeof(Slot)*i","sizeof(Slot)*i+16384"),
            fail="index must be an integer in range")
    old = inspect("implicit",replace(original,"@export_abi\n",""))
    require(old["words"]==images["tagged_twice"] and not old["selectable"],"implicit pub ABI")
    run(LASER,"query","entry",spec,w/"twice.lsrm","--proof-input","--with-source",
        fail="record placement requires a separate physical proof")
    inspect("parameter",replace(original,"code: Slice[u8]","n: i32, code: Slice[u8]"),
            fail="expected u32, u64 or u32 views")
    changed = inspect("changed",body=replace(machine,"cmp size,#256","cmp size,#255"))
    require(not original_words("tagged_twice",changed["words"]),"historical control insensitive")
    swapped = replace(original,"pc: u32 at 0\n\ttag: u32 at 4","tag: u32 at 0\n\tpc: u32 at 4")
    # Keep the original words deliberately, even when the real layout
    # would have selected the prefix. The placement must still fail.
    bare = replace(machine,"\t\tcomptime if offsetof(Slot.pc)!=0:\n\t\t\tadd pcs,pcs,#(offsetof(Slot.pc))\n","")
    a = inspect("swapped",swapped,bare)
    # Same K source, including two records of identical size and layout.
    both = original+"\n"+(HERE/"tagged.lsrk").read_text().replace("Slot","Other")
    b = inspect("bystander",both,machine.replace("Slot","Other"))
    c = inspect("rebound",body=machine.replace("=Slot.pc","=Slot.tag"))
    for report in (a,b,c):
        require(report["words"]==images["tagged_twice"],"same-word control changed code")
    inspect("wrongType",replace(original,"pc: u32","pc: i32"),fail="must match the element type")
    inspect("unbound",both,replace(machine,"sizeof(Slot)","sizeof(Other)"),"requires a place binding")
    for count in (63,64,65):
        row = f"record Slot size {count*4} align 4:\n\tpc: u32 at 0\n"
        row += "".join(f"\tx{i}: u32 at {4*i}\n" for i in range(1,count))
        text = original[:original.index("record Slot ")]+row
        report=inspect("step"+str(count),text,fail=None if count==63 else "index must be an integer in range [-256, 255]")
        if report:
            require(report["rows"][12]["memory"]["offset"]==252,report["rows"][12])

    slots = (w/"record_slots.rs").read_text()
    reject_host(w,"konly",slots,read_placement(a))
    rust = slots.replace("    pub pc: u32,\n    pub tag: u32,",
                         "    pub tag: u32,\n    pub pc: u32,",1)
    require(slots!=rust,"host swap")
    reject_host(w,"rustonly",rust,views["tagged"])
    # A reference to this field coerces to &u32. Require the exact type.
    wrapper = slots.replace("pub tag: u32,", "pub tag: Wrapper,",1)+"""
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct Wrapper(u32);
impl std::ops::Deref for Wrapper {
    type Target = u32;
    fn deref(&self) -> &u32 { &self.0 }
}
"""
    reject_host(w,"wrapper",wrapper,views["tagged"])

    # Ask Lean to reject the actual claims, even with identical code.
    good = views["tagged"]
    controls = [read_placement(r) for r in (a,b,c)]
    controls.extend([dict(good,count=1),dict(good,root=0),dict(good,edit=False)])
    lines = ["import Physical","open PCs.Machine"]
    for p in controls:
        # Supply the correct source revision for the changed layout too.
        lines.append(f'example : ({lean_data(p)} : Placement) ≠ expected "{p["revision"]}" [] ["tag"] := by decide +kernel')
    lines.append(f'example : ({lean_data(good)} : Placement) ≠ expected "{a["source_blake3"]}" [] ["tag"] := by decide +kernel')
    proof = w/"proof"
    (proof/"Incorrect.lean").write_text("\n".join(lines)+"\n")
    compile_lean(proof,"Incorrect")
