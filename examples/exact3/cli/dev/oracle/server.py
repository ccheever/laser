"""Install only verified replacements in the isolated Cargo workspace."""
from pathlib import Path


def install(oracle, path):
    text=path.read_text()
    def adapter(name):
        return (oracle/'adapter'/(name+'.rs')).read_text()+'\n'
    text=text[:text.index('fn read_routes(')]+adapter('route')+text[text.index('struct ConnectionGuard'):]
    text=text[:text.index('fn allowed_host(')]+''.join(adapter(s) for s in ('http','serve','assets','response'))
    i=text.index('write_response(')
    j=text.index(');',i)+2
    text=text[:i]+'send_response(&mut stream, 503, 13, b"Too many concurrent connections", None, false);'+text[j:]
    path.write_text(text)
