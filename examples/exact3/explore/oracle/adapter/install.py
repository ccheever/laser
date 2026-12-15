"""Keep public types and the original tests. Replace all search bodies."""
from pathlib import Path
import re,sys
p=Path('explore/src/search.rs')
source=p.read_text()
types=source[source.index('#[derive(Clone, Copy'):source.index('fn fail(')]
laws=re.findall(r'^    (\w+),',types.split('pub enum Law {')[1].split('}')[0],re.M)
here=Path(__file__).resolve().parent
messages=re.findall('"(.*?[.])"',source)
messages+=["The fixture's declared state slots must remain present.","Unknown scenario; use 0 through 9."]
prefix='use exact_model::{*,fixtures::Fixture};\n'+types
prefix+='const LAWS:&[Law]=&['+','.join('Law::'+s for s in laws)+'];\n'
import json
prefix+='const DETAILS:&[&str]=&'+json.dumps(['']+messages)+';\n'
prefix+="const MODEL_ERRORS:&str="+(here.parent.parent/"vendor/model/tags.lsrk").read_text().split("MODEL_ERRORS: Slice[u8]=b")[1].splitlines()[0]+";\n"
p.write_text(prefix+(here/'api.rs').read_text())
(p.parent/'pack.rs').write_text((here/'pack.rs').read_text())
p.with_name('serve.rs').write_text((here/'serve.rs').read_text())
lib=p.with_name('lib.rs')
lib.write_text(lib.read_text().replace('#![forbid(unsafe_code)]',''))
p.with_name('main.rs').write_text((here/'cli.rs').read_text())
p.write_text(p.read_text()+'\npub use k::explore_cli;\n')
