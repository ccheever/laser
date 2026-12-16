from native import work, build, sp, json, os
sp.run(["python3","oracle/stock.py"],check=True)
build()
cmd=json.loads((work/"rustc.json").read_text())
sp.run(cmd+["oracle/bench.rs","-o",work/"bench","-L",work,"-lstatic=gdr"],check=True,env={**os.environ,"CARGO_PKG_NAME":"gdr-bench"})
sp.run([work/"bench"],check=True)
