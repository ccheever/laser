import re,json
from pathlib import Path

def cases(tool):
    build=tool/'src/build'
    tests=tool/'tests'
    window=(build/'window_hooks_tests.rs').read_text()
    detents,paint,pad,reorder,reveal=re.findall(r'r#"(.*?)"#',window,re.S)[1:]
    plain=re.findall(r'contract::compile\(\s*("(?:[^"\\]|\\.)*")',window)
    inputs=[detents,paint,reorder,reorder.replace('transparent','auto'),reveal,
            reveal.replace('    scrollIntoView("feed", 199, block="end")\n',''),
            (tool/'../../apps/hello/app.contract').read_text()]
    inputs.extend(json.loads(x) for x in plain)
    padding=(tests/'navigation/window_padding.contract').read_text()
    inputs.append(padding)
    inputs.append(padding.replace('h1 "Places"', 'input type="search" aria-label="Find"'))
    inputs.append(reveal.replace('scrollIntoView("feed", 199, block="end")','scrollBy("feed", 0, 80)'))
    inputs.extend(padding.replace(pad,'padding=0').replace('transparent',v) for v in ('transparent','auto','none'))
    inputs.extend(re.findall(r'r#"(component App.*?)"#',(build/'scroll_hooks_tests.rs').read_text(),re.S))
    inputs.append(re.search(r'r##"(.*?)"##',(tests/'motion_ios.rs').read_text(),re.S)[1])
    inputs.append(inputs[-1].replace(' -exact-press-opacity=0.72',''))
    inputs.append(inputs[-1].split('    button press=toggle')[0])
    inputs.extend(s for s in re.findall(r'r#"(.*?)"#',(tests/'scroll_edge.rs').read_text(),re.S) if s.startswith(('style','component')))
    return '['+',\n'.join('r####"'+s+'"####' for s in inputs)+']'

def harness(tool,root):
    build=tool/'src/build'
    (build/'windows_cases.in').write_text(cases(tool))
    (build/'windows_reference.rs').write_bytes((root/'oracle/harvest.rs').read_bytes())
    (build/'windows_columns.rs').write_bytes((root/'oracle/adapter/columns.rs').read_bytes())
    views=(root/'../selection/oracle/adapter/views.rs').read_text().split('// exact-core-link')[0]
    (build/'windows_views.rs').write_text(views)
    with (build/'swift_hooks.rs').open('a') as f:
        for name in ['windows_reference','windows_columns','windows_views']:
            f.write(f'\n#[path="{name}.rs"] mod {name};\n')
