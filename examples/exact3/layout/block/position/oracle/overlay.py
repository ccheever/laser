from pathlib import Path
import runpy
here=Path(__file__).resolve().parent
base=here.parent.parent
def read(name):return (here/(name+".rs")).read_text()
def wrap(s,name,before,after):
    i=s.index("{",s.index("fn "+name+"("))+1
    j=s.index("\n    }",i)
    return s[:i]+before+"let result=(||{"+s[i:j]+"})();"+after+"result"+s[j:]

def install(work,record,extra=False):
    p=work/"layout/block/src/positioned.rs"
    s=p.read_text().replace("enum Stage {","#[derive(Clone,Copy)]\nenum Stage {")
    align=(base/"flow/oracle/adapter/align.rs").read_text().split("fn justify_tag")[0]
    common=align+read("adapter/input")
    if record:
        runpy.run_path(str(base/"geometry/oracle/metric_overlay.py"))["expose"](work)
        with (p.parent/"geometry.rs").open("a") as f:
            f.write((base/"geometry/oracle/adapter/sizing.rs").read_text())
        s=wrap(s,"new_with_clearance","let input=new_input(entry,containing,clearance,tree.style(entry.node),tree.calc_table());","record(input,new_result(&result));")
        s=wrap(s,"step","let before=step_input(self,ctx.tree.style(self.entry.node),[0,0]);let mut answer=[0;2];",
               "let mut input=before;input[180..188].copy_from_slice(&bytes(&answer));record(input,step_result(self,&result));if let PositionedStep::Ask(Question{kind:QuestionKind::Intrinsic(v),..})=&result {let mut o=[0;32];o[..2].copy_from_slice(&optional(v.percent_basis[0]));o[2..4].copy_from_slice(&optional(v.percent_basis[1]));o[4..6].copy_from_slice(&optional(v.definite_block));record(intrinsic_input(self,ctx),o);}")
        s=s.replace("let offer = self.inline_offer();","answer=[w(v.min_content),w(v.max_content)];let offer = self.inline_offer();")
        s=s.replace("return PositionedStep::Place(","answer=[w(size.width),w(size.height)];return PositionedStep::Place(")
        s=wrap(s,"seeded_static_entry","let input=seed_input(self,e,cb);","record(input,seed_result(result));")
        s+=common+read("record")
    else:
        s=s[:s.index("fn has_non_stretch")]+common+read("adapter/box")
    p.write_text(s)
    runpy.run_path(str(here/"frame_overlay.py"))["frame"](work,record)
    if extra:p.write_text(p.read_text()+read("extra"))
