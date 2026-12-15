from pathlib import Path
import shutil,os
work=Path(os.environ["TMPDIR"])
tool=work/"exact3/apple/tool"
examples=tool/"examples"
examples.mkdir(exist_ok=True)
shutil.copyfile("oracle/fixtures.rs",examples/"ordering_cases.rs")
shutil.copyfile("oracle/reference.rs",examples/"ordering_ref.rs")
