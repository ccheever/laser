"""Cut out the same five wrappers for the Rust control and the mixed build."""
from pathlib import Path
import re

adapter=Path(__file__).resolve().parent/'adapter/dispatch.rs'
names=re.findall(r'^pub fn (\w+)\(',adapter.read_text(),re.M)
assert len(names)==5

def split(source):
    stock=[]
    for name in names:
        start=source.index('pub fn '+name+'(')
        end=source.index('\n}',start)+2
        stock.append(source[start:end])
        # Keep a function's attributes and documentation with its body.
        start=source.rindex('\n\n',0,start)+2
        source=source[:start]+source[end+1:]
    return '\n'.join(stock),source+'\n'+adapter.read_text()
