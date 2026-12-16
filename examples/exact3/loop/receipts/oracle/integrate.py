from check import *
from adapter.install import install
filters=["receipt::tests::","tests::controls::","tests::receipts::","hourly::receipt_audit::"]
def launch():
    dst=overlay("adapter")
    entries=install(dst,work)
    (work/"entries.json").write_text(json.dumps(entries))
    env=environment(work,"adapter",LO_PORT_DIR=str(work))
    result=run(cargo[:-1]+["--no-run","--message-format=json-render-diagnostics"],dst,env=env)
    binary,=[json.loads(s)["executable"] for s in result.splitlines() if s.startswith("{") and json.loads(s).get("executable")]
    shutil.copy(binary,work/"receipt_suite")
    return work/"receipt_suite",dst
if __name__=="__main__":
    binary,dst=launch()
    if "suite" in sys.argv:
        sys.exit(subprocess.call([binary,*filters,"--test-threads=1"],cwd=dst/"loop"))
