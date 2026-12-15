"""Use the pinned digested, home, path and resolve methods."""
import os
from pathlib import Path
src=(Path(os.environ['RUST_TREE'])/'contract/cli/src/sources.rs').read_text()
start=src.index('    pub(crate) fn digested(')
end=src.index('\n}',start)
Path('source_methods.rs').write_text('impl Sources {\n'+src[start:end]+'\n}\n')
