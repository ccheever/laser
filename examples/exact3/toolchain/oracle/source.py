from pathlib import Path
import shutil

def assemble(root, work):
    files = (root/'payload/order').read_text().split()
    imports, bodies = [], []
    for f in files:
        for line in (root/'payload'/(f+'.lsrk')).read_text().splitlines():
            if line.startswith('from "'):
                imports.append(line)
                name = line.split('"')[1]
                origin = root/name if name=='types.lsrk' else root/'vendor/base'/name
                shutil.copyfile(origin, work/name)
            else:
                bodies.append(line)
        bodies.append('')
    src = '\n'.join(imports + bodies)
    (work/'xtc.lsrk').write_text(src)
    return src

def fixtures(tree, work):
    tests = (tree/'toolchain/src/payload_tests.rs').read_text()
    start = tests.index('fn build_elf64(')
    end = tests.index('#[test]', start)
    (work/'fixtures.rs').write_text(tests[start:end])
