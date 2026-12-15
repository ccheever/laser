from pathlib import Path
import os,subprocess,json
work=Path(os.environ['TMPDIR'])
src=Path(os.environ['RUST_TREE'])/'web/src'
for name,file in [('PRIVATE_POLICY','policy.rs'),('BINDINGS','publication.rs'),('PRIVATE_HISTORY','history.rs'),('PRIVATE_BUNDLE','bundle.rs'),('PRIVATE_TAG','tag.rs')]:
    os.environ[name]=str(work/file)
os.environ['HAPTIC_JS']=str(src/'press-haptic.js')
p=work/'scale.rs'
p.write_text(Path('oracle/modules.rs').read_text().split('fn main()')[0]+Path('oracle/scale.rs').read_text())
subprocess.run(['rustc','--edition=2021','-O','-Awarnings',p,'@'+str(work/'rust.args'),'-L',work,'-lstatic=publication','-o',work/'scale'],check=True)
count=int(subprocess.check_output([work/'scale'],text=True))
assert count==1000000
result=dict(region_combinations=3*(1<<17),generated_modules=count,generated_embed_usage=count,generated_summaries=count,
            command='python3 -B oracle/scale.py',compiler_pin=os.environ['K_PIN'],
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
print(result)
Path('scale.json').write_text(json.dumps(result,indent=2)+'\n')
