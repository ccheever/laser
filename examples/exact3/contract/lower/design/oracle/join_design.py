from pathlib import Path
import sys, shutil
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / 'oracle'))
import join

def build(work):
    shutil.copy(root.parent/'types.lsrk',work/'types.lsrk')
    body = '\n'.join(join.joined(root/p) for p in (root/'sources.txt').read_text().split())
    # Only load the foundation routines needed by the group.
    base = '\n'.join(join.joined(root.parent/'vendor/base'/(p+'.lsrk')).expandtabs(2)
                     for p in ('fields','text','checksum','radix','cursor'))
    schema = root.parent/'vendor/kernel/style/vendor/kernel/schema'
    roles = '\n'.join(join.joined(schema/(p+'.lsrk')).expandtabs(2)
                      for p in ('types','rom','common','build/rows'))
    text = '\n'.join([base, roles, join.joined(root.parent/'types.lsrk'),
                      join.joined(root.parent/'foundation/bytes.lsrk'),
                      join.joined(root.parent/'vendor/forma/core/name.lsrk').expandtabs(2),
                      join.joined(root.parent/'assets/vendor/kernel/style/words.lsrk').expandtabs(2),
                      join.joined(root.parent/'params/text.lsrk'), body])
    return join.import_records(text)
if __name__=='__main__':
    print(build(Path.cwd()))
