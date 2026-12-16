"""Run the same private probe while the full crate builds, using the pinned bodies."""
import os, re, subprocess
from pathlib import Path

def bootstrap(work, tree):
    src = tree/'session'
    h = (src/'src/selection.rs').read_text()
    host = (src/'host/src/selection.rs').read_text()
    # Remove the serde-only annotations from the three data definitions.
    def structure(name):
        s = re.search(r'pub struct '+name+r' \{.*?\n}',host,re.S)[0]
        return ('' if name=='Identity' else '#[derive(Debug)]\n') + re.sub(r' +#\[serde.*?\]\n','',s)
    def item(file, signature):
        text=(src/file).read_text()
        start=text.index(signature)
        return text[start:text.index('\n}',start)+2]
    body = '\n'.join([
        'mod exact_session_host {pub mod selection {',*(structure(n) for n in ('Identity','SourceIdentity','Place')),
        item('host/src/selection.rs','impl std::fmt::Debug for Identity'),'}}',
        item('src/lib.rs','pub(crate) fn digest('),'mod api {',item('api/src/lib.rs','pub fn checkpoint('),'}',
        'mod probe {use crate::exact_session_host::{self,selection::Identity};',
        h[h.index('struct Edit {'):h.index('impl<E:')],Path('oracle/history.rs').read_text(),
        'pub fn run(){print!("{}",selection_history_vectors())}} fn main(){probe::run()}'])
    (work/'bootstrap.rs').write_text(body)
    subprocess.run(['rustc','-Awarnings','--edition=2021',work/'bootstrap.rs','-o',work/'probe'],check=True)
    return subprocess.check_output([work/'probe'],text=True)

if __name__=='__main__':
    print(bootstrap(Path(os.environ['LANE_ROOT'])/'scratch/k',Path(os.environ['LANE_ROOT'])/'rust'),end='')
