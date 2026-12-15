from pathlib import Path
import shutil,os
work=Path(os.environ["TMPDIR"])
tool=work/"exact3/apple/tool"
examples=tool/"examples"
examples.mkdir(exist_ok=True)
src=(tool/"src/build/publication.rs").read_text()
part=src[src.index("pub(super) fn app_url_scheme"):src.index("pub fn outcome(")]
(examples/"publication.in").write_text("mod publication { use super::*;\n"+part+"}\nuse publication::*;\n")
shutil.copyfile("oracle/wire.rs",examples/"wire.in")
shutil.copyfile("oracle/fixtures.rs",examples/"ordering_cases.rs")
shutil.copyfile("oracle/reference.rs",examples/"ordering_ref.rs")
