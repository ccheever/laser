import json
import os
from pathlib import Path


def streams(work,rust,run):
    env=dict(os.environ,CARGO_TARGET_DIR=str(work.parent/'optimized'),CARGO_PROFILE_RELEASE_LTO='false')
    log=run(['cargo','build','--offline','--locked','--release','-p','serde_json',
             '--message-format=json'],cwd=rust,env=env)
    libs=[Path(f) for line in log.splitlines() if line.startswith('{')
          for f in json.loads(line).get('filenames',[]) if f.endswith('.rlib')]
    lib=next(p for p in libs if p.name.startswith('libserde_json'))
    original=(rust/'apple/tool/src/build/canvas.rs').read_text()
    a=original.index('fn product_archive(')
    (work/'original_archive.rs').write_text(original[a:original.index('\n}',a)+2])
    (work/'streams.rs').write_bytes(Path('oracle/streams.rs').read_bytes())
    (work/'writer.rs').write_text(Path('oracle/adapter/product.rs').read_text().split('fn arguments')[0])
    (work/'archive.rs').write_bytes(Path('oracle/adapter/archive.rs').read_bytes())
    run(['rustc','--edition=2021','-O','-Cpanic=abort','--extern',f'serde_json={lib}',
         *[f'-Ldependency={d}' for d in sorted({p.parent for p in libs})],
         'streams.rs','-L.','-lstatic=canvas','-o','streams'])
    return int(run(['./streams']))


if __name__=='__main__':
    from check import work,rust,run
    print(streams(work,rust,run))
