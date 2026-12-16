"""Compare the same Rust module, including Vec state after catch_unwind."""
from pathlib import Path
from itertools import product
import os, subprocess, json

s = Path(os.environ['S'])
fixtures = (s/'fixtures.rs').read_text().split('#[path=')[0]
original = Path(os.environ['RUST_TREE'])/'gpu/bake/src/coordinate_one.rs'
(s/'profile_input.rs').write_text(fixtures+f'#[path="{original}"] mod original;\n')
spirv, = [p for row in (s/'artifacts').read_text().splitlines()
          for p in json.loads(row).get('filenames', [])
          if Path(p).name.startswith('libspirv-') and p.endswith('.rlib')]
deps = sorted({'-Ldependency='+str(Path(p).parent)
               for row in (s/'artifacts').read_text().splitlines()
               for p in json.loads(row).get('filenames', [])
               if p.endswith(('.rlib','.dylib','.so'))})
rows = []
for debug, checked in product(('no','yes'), repeat=2):
    subprocess.run(['rustc','-O','--edition=2024','oracle/profile.rs',
                    '-Cdebug-assertions='+debug,'-Coverflow-checks='+checked,
                    *deps,'--extern','spirv='+spirv,'-L',str(s),'-lstatic=bake',
                    '-L',str(s/'stream'),'-lstatic=streaming','-o',str(s/'profile')],check=True)
    d, c, count, panics = subprocess.check_output([s/'profile'],text=True).split()
    assert (d=='true')==(debug=='yes') and (c=='true')==(checked=='yes')
    assert 0<int(panics)<int(count)
    rows.append(dict(debug=d=='true', overflow_checks=c=='true', comparisons=int(count), panics=int(panics)))
print(json.dumps(rows))
