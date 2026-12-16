# The aggregate includes the private sum types in its ordered join. Exercise
# the identical public page implementation through real sibling imports too.
mkdir -p graph
cd graph
python3 - "$VIEWS/../oracle" <<'PY'
from pathlib import Path
import sys
sys.path.insert(0,sys.argv[1])
from imports import provider
Path("fields.lsrk").write_text(provider(["GcRect"]))
PY
cat "$VIEWS/../vendor/game/data/current/"{primitives,text}.lsrk > text.lsrk
{
    echo 'from "fields.lsrk" import GcRect'
    echo 'from "text.lsrk" import gd_utf8'
    sed -n '/^fn gc_views_match(/,/^$/p' "$VIEWS/view.lsrk"
    cat "$VIEWS/anchors.lsrk"
} > anchors.lsrk
cp "$VIEWS/oracle/anchor_graph.lsrk" app.lsrk
"$LASER" test app.lsrk --target=native64 | tee native.log
"$LASER" build app.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgraph.a > build.log
"$LASER" build app.lsrk --lean --release --target=wasm32 -o graph.wasm
node --input-type=module <<'JS' | tee wasm.log
import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync("graph.wasm"))
const p=k.memory.grow(1)*65536
const mem=new DataView(k.memory.buffer)
mem.setUint32(p,0xffffffff,true)
assert.equal(k.laser_gc_views_graph(p),0)
assert.equal(mem.getUint32(p,true),0)
console.log("anchor imports passed on wasm32")
JS
cd ..
