import os,shutil
from pathlib import Path
work=Path(os.environ["AT_WORK"])
tool=work/"exact3/apple/tool"
p=tool/"src/admit.rs"
shutil.copyfile("oracle/adapter/loans.rs",work/"loans.rs")
shutil.copyfile("oracle/harvest.rs",tool/"src/sample.rs")
p.write_text((Path(os.environ["RUST_TREE"])/"apple/tool/src/admit.rs").read_text()+'\n#[cfg(test)]\n#[path="sample.rs"]\nmod sample;\n')
# The authoring helpers normally write a fresh directory per process.
# Extract their text construction and keep a stable manifest path.
directory=tool/"tests/scene_admission"
cases=(directory/"cases.rs").read_text()
body=cases[cases.index("    let mut text = FIXTURE"):cases.index('    let path = dir.join("app.contract");')]
colour=(directory/"colour.rs").read_text()
first=colour.index("    use exact_kernel_style::style::roles")
border=colour[first:colour.index("    colour_products(",first)]
border=border.replace('let source = colour_source("inset-role", &format!', 'format!').replace('dark.0))?;', 'dark.0)')
with (tool/"src/sample.rs").open("a") as out:
    out.write('''
mod scenes {
const FIXTURE:&str=include_str!("../tests/scene_admission/app.contract");
fn scene_text(keep:&[&str],retained:usize,cold_light:bool,routes:&str,scroll:bool)->String {
'''+body+'\ntext\n}\nfn border_text()->String{\n'+border+'\n}\n'+Path("oracle/scenes.rs").read_text()+'\n}\n')
