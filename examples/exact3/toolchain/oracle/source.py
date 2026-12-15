from pathlib import Path
import shutil

def assemble(root, work):
    files = (root/'payload/order').read_text().split()
    imports, bodies = [], []
    shutil.copyfile(root/'vendor/base/fields.lsrk',work/'fields.lsrk')
    api = 'types json writer names schema unicode update android_sdk core release cohort toolchain'.split()
    policy = [(root/'vendor/api'/(f+'.lsrk')).read_text() for f in api]
    policy.append((root/'payload/policy.lsrk').read_text())
    (work/'policy.lsrk').write_text('\n'.join(policy))
    for f in files:
        for line in (root/'payload'/(f+'.lsrk')).read_text().splitlines():
            if line.startswith('from "'):
                imports.append(line)
                name = line.split('"')[1]
                if name=='policy.lsrk': continue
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
    pe = tests[tests.index("    let mut pe ="):tests.index("    for (component, entry)")]
    (work/'fixtures.rs').write_text(tests[start:end]+'fn images() -> ([u8; 1024],[u8; 1024]) {\n'+pe+'    (pe,dll)\n}\n')
