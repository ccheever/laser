from pathlib import Path
import os, shutil, re, collections

def prepare(work):
    web=Path(os.environ.get("PUBLICATION_WEB", "..")).resolve()
    latest=sorted((web.parent/'base/snapshot').iterdir())[-1]
    for src in Path('vendor/base').glob('*/*.lsrk'):
        assert src.read_bytes()==(latest/src.name).read_bytes(), src
        shutil.copyfile(src,work/src.name)
    print('base snapshot',latest.name,flush=True)
    for src in [web/'types.lsrk',web/'pages/root.lsrk',web/'embed/route_embed.lsrk',
                web/'sanitize/sanitize.lsrk',*(web/'sanitize/vendor/contract').glob('*.lsrk')]:
        shutil.copyfile(src,work/src.name)
    output=web/'output'
    document=(output/'document.lsrk').read_text()
    delivery=(output/'delivery.lsrk').read_text()
    # Match the lead's side module without maintaining a local copy.
    files=work/'file_map.lsrk'
    if files.exists() or files.is_symlink(): files.unlink()
    shutil.copyfile(web/'shared/file_map.lsrk',files)
    (work/'document.lsrk').write_text('from "text.lsrk" import base_validate\n'
        'from "sanitize.lsrk" import web_escape_inline_style\n'+
        delivery[:delivery.index('fn web_output_prefix')]+document)
    history=((web/'history/bytes.lsrk').read_text()+'\n'+(web/'history/route_window.lsrk').read_text()+
             '\n'+(web/'history/tab_keys.lsrk').read_text().split('@export_abi\npub fn web_tab_install')[0])
    use,history_body=history.split('// The first refusal',1)
    use_lines=[]
    for name,symbols in re.findall(r'from "(.+)" import (.+)',use):
        symbols=[sym for sym in symbols.split(', ') if re.search(r'\b'+sym+r'\b',history_body)]
        if symbols:
            use_lines.append(f'from "{name}" import '+', '.join(symbols))
    (work/'route_window.lsrk').write_text('\n'.join(use_lines)+'\n// The first refusal'+history_body)
    imports={}
    body=[]
    paths=list(map(Path,Path('order').read_text().splitlines()))
    assert set(Path('.').glob('*.lsrk')) == {p for p in paths if p.parent==Path('.')}
    for path in paths:
        for line in path.read_text().splitlines():
            match=re.fullmatch(r'from "(.+)" import (.+)',line)
            if match:
                imports.setdefault(match[1],set()).update(match[2].split(', '))
            else:
                body.append(line)
    symbols=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_]\w*)', '\n'.join(body))
    collisions=[n for n,k in collections.Counter(symbols).items() if k>1]
    if collisions:
        raise ValueError('duplicate publication declarations '+str(collisions))
    print('unique publication declarations',len(symbols),flush=True)
    return '\n'.join([f'from "{file}" import '+', '.join(sorted(names)) for file,names in imports.items()]+body)+'\n'

if __name__=='__main__':
    dest=Path(os.environ['TMPDIR'])
    (dest/'publication.lsrk').write_text(prepare(dest))
