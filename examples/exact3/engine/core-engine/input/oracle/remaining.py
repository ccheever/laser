"""Count exact original lines retained in the test bridge, excluding test modules."""
from difflib import SequenceMatcher
from pathlib import Path
import os
from adapter import install

src=Path(os.environ["RUST_TREE"])/install.pkg/"src"
for name,patch in [
    ("input",install.inputs),("submit",install.submit),("input_scroll",install.scroll),
    ("reorder",install.reorder),("host_commands",install.host)
]:
    text=(src/(name+".rs")).read_text()
    original=text.splitlines()
    stop=next((i for i,line in enumerate(original) if line.startswith("#[cfg(all(test,")),len(original))
    installed=patch(text).splitlines()
    kept=[i for a,b,n in SequenceMatcher(None,original,installed,autojunk=False).get_matching_blocks()
          for i in range(a,a+n) if i<stop]
    code=[i for i in kept if original[i].strip() and not original[i].strip().startswith("//")]
    print(name,len(original),stop,len(kept),len(code))
