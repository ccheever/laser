"""One independent compiler mutation check against committed vectors."""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path
from audit import audit
from portable import packet_test
from publication import admission_code, linked, packed_queue, source_code, sources, worker_code
from queue import literal

unit=sys.argv[1]
laser=os.environ["LASER"]
tmp=tempfile.TemporaryDirectory()
d=Path(tmp.name)


def test(code):
    path=d/"case.lsrk"
    path.write_text(audit(code))
    subprocess.run([laser,"test",path],check=True)


def wasm(code,script,*args):
    path=d/"case.lsrk"
    path.write_text(audit(code))
    subprocess.run([laser,"build",path,"--target=wasm32","--lean","--release","-o",d/"case.wasm"],check=True)
    subprocess.run(["node","oracle/"+script+".mjs",d/"case.wasm",*args],check=True)


if unit in ("owner","native_store"):
    src=d/"queue.lsrk"
    # The initial structure is private. Expose one test-only comparison
    # to the same pristine state used by the loaned queue.
    code=sources(["types","price","native_store","queue","owner"])
    code+="""
	fn initial() -> bool:
		let fresh=ch_init()
		return s.free==fresh.free and s.spare==fresh.spare and s.phase==fresh.phase and s.lane==fresh.lane and s.held==fresh.held and s.paid==fresh.paid and s.sized==fresh.sized and s.settling==fresh.settling and s.stopped==fresh.stopped and s.closing==fresh.closing and s.run==fresh.run and s.barrier==fresh.barrier and s.debt==fresh.debt
"""
    src.write_text(audit(code))
    subprocess.run([laser,"build",src,"--lean","--release","--owner","ChQueue","--emit-abi",d/"q","--static-lib",d/"libq.a"],check=True)
    os.environ["K_QUEUE"]=str(d/"q/queue.rs")
    subprocess.run(["rustc","-O","--edition=2021","oracle/mutation.rs","-L",d,"-lstatic=q","-o",d/"run"],check=True)
    subprocess.run([d/"run"],input=b"".join(
        ("new\n"+"".join(" ".join(map(str,row))+"\n" for row in trace)).encode() for trace in json.loads(Path("oracle/traces.json").read_text())),check=True)
elif unit in ("queue","session","packed","types"):
    wasm(packed_queue(),"packed")
    test(packed_queue()+Path("oracle/packed.lsrk").read_text())
elif unit=="payload":
    from opened import payload_tests
    test(linked("slab")+payload_tests(True))
elif unit=="price":
    from prices import price_test
    test(price_test(Path("oracle/price.txt").read_text().splitlines()))
elif unit=="admission":
    reason=json.loads(Path("oracle/packets.jsonl").read_text().splitlines()[8])
    msg=("collection descriptor: "+reason).encode()
    code=admission_code()
    # Exercise both paths through the production gate in one build.
    gate="pub fn ch_admit("
    invalid=gate+code.split(gate)[1]
    invalid=invalid.replace("ch_admit(", "ch_invalid_catalog(").replace("binding:,", "binding: 999,")
    test(code+invalid+Path("oracle/admission.lsrk").read_text()+f"""
pub fn test_ch_bad() -> bool:
	var dst: FixedArray[u8, 320]=fixed_new()
	let n=ch_invalid_catalog(target: b"native", edit dst: dst.as_mut_slice())
	return n=={(len(msg)<<32)+110} and dst.as_slice().eq_at(0, {literal(msg)})
""")
elif unit in ("build","schema","reason","view","source","page"):
    test(source_code()+packet_test(Path("oracle/packets.jsonl").read_text())+Path("oracle/directives.lsrk").read_text())
elif unit in ("lib","link","canonical","slab"):
    name="slab" if unit=="slab" else "canonical"
    code=linked(name)
    body=Path("oracle/link.lsrk").read_text().replace("EXPECTED_ROOT",str(name=="slab").lower())
    body=body.replace("EXPECTED_WIDTH","9" if name=="slab" else "1").replace("EXPECTED_CANCEL","23" if name=="slab" else "62")
    test(code+body)
    wasm(code,"linked",str(int(name=="slab")))
else:
    from worker import worker_tests
    test(worker_code()+worker_tests(Path("oracle/worker.jsonl").read_text()))
