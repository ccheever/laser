"""Include the original private node interning method in the observer."""
from pathlib import Path
import os

source = (Path(os.environ["RUST_TREE"])/"game/core/src/authoring.rs").read_text()
body = source[source.index("        fn push(&mut self, node: Node)"):source.index("        fn members(&mut self, fields:")]
Path("describe_push.rs").write_text("trait Intern { fn push(&mut self, node: Node) -> u32; }\nimpl Intern for Description {\n" + body + "}\n")
