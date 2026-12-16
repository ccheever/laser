"""Remove unused desktop resolution edges from the disposable headless graph."""
from collections import Counter
import re

def detached(path):
    # Never write through a symlink to the reference checkout.
    assert path.is_symlink(), path
    source=path.resolve()
    path.unlink()
    path.mkdir()
    for item in source.iterdir():
        (path/item.name).symlink_to(item)

def trim(game):
    # Cargo resolves every workspace member, even unused desktop targets.
    # Neither the native host nor Greybox's own dev targets are compiled.
    detached(game/'native')
    for parent in ['native','fixtures/greybox']:
        p=game/parent/'Cargo.toml'
        text=p.read_text()
        if p.is_symlink(): p.unlink()
        p.write_text(re.sub(r'^(winit|x11rb) = .+\n','',text,flags=re.M))
    path=game/'Cargo.lock'
    assert path.is_symlink()
    head,*rows=path.read_text().split('[[package]]\n')
    packages={}
    for row in rows:
        name,version=re.match(r'name = "([^"]+)"\nversion = "([^"]+)"',row).groups()
        if name in ('exact-game-native','exact-game-greybox'):
            row=re.sub(r'^ "(?:winit|x11rb)(?: [^"]+)?",\n','',row,flags=re.M)
        # Those desktop edges also enabled cc's parallel and ndk's
        # raw-window-handle features. Keep the original checksums.
        if name=='cc':
            row=row.replace(' "jobserver",\n','').replace(' "libc",\n','')
        if name=='ndk':
            row=row.replace(' "raw-window-handle",\n','')
        packages[name+' '+version]=row
    # Preserve the exact source, version and checksum of each reachable
    # package. Only duplicate names need versions on lockfile edges.
    by_name={key.split()[0]:key for key in packages}
    stack=[key for key,row in packages.items() if '\nsource = ' not in row]
    live=set()
    while stack:
        key=stack.pop()
        if key in live: continue
        live.add(key)
        for dep in re.findall(r'^ "([^"]+)",$',packages[key],re.M):
            stack.append(by_name.get(dep,dep))
    names=Counter(k.split()[0] for k in live)
    def edge(m):
        return ' "'+m[1]+'",' if names[m[1]]==1 else m[0]
    result=[head]
    for key,row in packages.items():
        if key in live:
            result.append(re.sub(r'^ "([^ "]+) [^"]+",',edge,row,flags=re.M))
    lock='[[package]]\n'.join(result).rstrip()+'\n'
    assert '"x11rb' not in lock and '"winit"' not in lock
    path.unlink()
    path.write_text(lock)
