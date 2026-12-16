import os,shutil
from pathlib import Path
work=Path(os.environ["AT_WORK"])
tool=work/"exact3/apple/tool"
p=tool/"src/admit.rs"
shutil.copyfile("oracle/adapter/loans.rs",work/"loans.rs")
shutil.copyfile("oracle/harvest.rs",tool/"src/sample.rs")
p.write_text((Path(os.environ["RUST_TREE"])/"apple/tool/src/admit.rs").read_text()+'\n#[cfg(test)]\n#[path="sample.rs"]\nmod sample;\n')
