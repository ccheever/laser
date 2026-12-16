"""One consumer in the copied mutation graph. Never trust a compile error as success."""
import os,subprocess,sys
laser=os.environ['LASER']
client=sys.argv[1]
r=subprocess.run([laser,'run',client,'--entry','pc_shared_test'],stdout=subprocess.PIPE,text=True)
if r.returncode or r.stdout.strip()!='0':sys.exit(1)
if '--full' in sys.argv:
    subprocess.run([laser,'build',client,'--target=wasm32','--dev','--lean','-o','suite.wasm'],check=True)
    subprocess.run(['node','shared.mjs','suite.wasm'],check=True)
