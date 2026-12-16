from pathlib import Path
import shutil


def join(group, work):
    base = group/'vendor/base'
    for f in base.glob('*.lsrk'):
        shutil.copyfile(f, work/f.name)
    shutil.copyfile(group.parent/'shared/shared.lsrk', work/'shared.lsrk')
    shutil.copyfile(group.parent/"shared/diagnostics.lsrk", work/"diagnostics.lsrk")
    paths = [group/'imports.lsrk', base/'codec.lsrk']
    schema = group/'vendor/modules/schema'
    paths += [schema/(name+'.lsrk') for name in ['wire', 'rows', 'unicode', 'debug', 'local']]
    paths.append(group/'vendor/contract/syntax/spelling.lsrk')
    paths += [group/f for f in (group/'ORDER').read_text().split()]
    return '\n'.join(path.read_text().expandtabs(2) for path in paths)


if __name__ == '__main__':
    import sys
    work = Path(sys.argv[1])
    (work/'targets.lsrk').write_text(join(Path.cwd(), work))
