"""Capture compiler requests at the point each Swift variant is ready."""
from stock import *
import re
import shutil
from hashlib import sha256
from fields import lines,src,tests


def program():
    s=lines(src/"modal_sheet_bounds.rs")
    code=s(36,49)+" ) -> Result<String> {\n"+s(51,111)+"Ok(id) }\n"
    code+=s(345,351).replace("&exact_apple_tool::build::Product","&str")
    code+="pub fn bounds()->Result<()> {\n"+s(357,366)+s(368,619)
    code+="let mut device=ModalBoundsSim;\n"
    calls=re.findall(r'run_probe\(&mut device, &\w+, &\[[^\]]*\]\)\?',s(624,750))
    assert len(calls)==19
    code+=";\n".join(calls)+"; Ok(()) }\n"
    code=code.replace("tmp.path()", 'Path::new("bounds")').replace('../../../swift/','apple/swift/')
    m=lines(tests/"navigation.rs")
    modal=m(487,633)+"let product=id;\n"+m(642,644)+m(648,655).replace('std::process::id()', '41')
    modal+=m(657,657)+"let mut device=modal_sheet_bounds::ModalBoundsSim;\n"+m(663,663)+m(665,667)+"} Ok(()) }\n"
    modal+=m(684,686)+m(690,693)
    return (here/"sheet.rs").read_text().replace("// BOUNDS",code).replace("// MODALS",modal).replace("exact_apple_tool::","crate::")


def harvest():
    folder=work/"sheet"
    folder.mkdir(exist_ok=True)
    (folder/"inputs.rs").write_text(program())
    for path in [src/"applier_helpers.rs",src/"ModalBoundsHarness.swift"]:
        shutil.copyfile(path,folder/path.name)
    if not (folder/"apple").exists():
        (folder/"apple").symlink_to(tests.parents[1],target_is_directory=True)
    subprocess.run(["rustc","--edition=2021","inputs.rs","-o","inputs"],cwd=folder,check=True)
    data=subprocess.check_output([folder/"inputs"],cwd=folder,text=True)
    files=[]
    for line in data.splitlines():
        op,*args=line.split("\t")
        if op!="swift":continue
        index=int(args.pop(0))
        assert index==len(files)
        files.append({word:sha256((folder/f"case-{index}"/word).read_bytes()).hexdigest()
                      for word in args if word.endswith(".swift")})
    assert len({tuple(d.values()) for d in files})==len(files)
    print(len(files),"distinct Swift inputs",len(data.splitlines()),"requests")
    (work/"sheet-files.json").write_text(json.dumps(files,indent=2)+"\n")
    (work/"sheet.tsv").write_text(data)


if __name__=="__main__":harvest()
