"""Bypass the selected Rust bodies only inside the scratch suite."""
from pathlib import Path
import hashlib, os, subprocess

here=Path(__file__).parent

def splice(source,first,end,part):
    start=source.index(first)
    return source[:start]+(here/part).read_text()+'\n'+source[source.index(end,start):]

def install(work,rust):
    tree=work/'tree'
    assert (tree/'.cli-scratch-copy').exists()
    src=Path('contract/cli/src')
    digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
    def read(name):
        return (rust/src/(name+'.rs')).read_text()
    def write(name,body):
        (tree/src/(name+'.rs')).write_text(body+f'\n// Native library {digest}\n')
    pages=splice(read('route_pages'),'fn validate_segment','fn validate_typed_param','segment.rs')
    write('route_pages',pages)
