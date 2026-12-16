# Use the original lookup and pricing closures, including their first-match
# ordering. Pull the final four expressions directly from the report.
a=main.index("    let times = |percent")
b=main.index('    println!("\\n## Bars',a)
c=main.index("    let join = |rows:")
d=main.index("    println!(",c)
e=main.index("        wide / narrow,",d)
f=main.index("    );",e)
ref="""fn original(copied:&[(Cell,copies::Times)],joined:&[joins::Row],big:u32)->[f64;14] {
"""+main[a:b]+main[c:d]+"""
    let (wide,narrow)=(added(1,false,512),added(1,false,64));
    [added(1,true,512),wide,narrow,journal(1,false,512),journal(1,false,64),
     added(100,true,512),added(100,true,64),journal(100,true,512),journal(100,true,64),
"""+main[e:f]+",wide.min(narrow)]\n}\n"
a=main.index("        let same =")
b=main.index("        let ms =",a)
ref+="""fn prior(all:&[(Cell,copies::Times)],cell:Cell,times:&copies::Times)->f64 {
"""+main[a:b]+"        base\n}\n"
body=(here/"oracle/adapter/prices.rs").read_text()
(out/"report.rs").write_text(ref+body[body.index("fn copy_time("):])
os.environ["REPORT_SOURCE"]=str(out/"report.rs")
rustc("price_check.rs","price_check","-C","link-arg="+str(out/"native.o"))
prices,prior=map(int,run(out/"price_check").stdout.split())
assert prices==14*4096
evidence["prices"]=dict(seed="52611a73",tables=4096,comparisons=prices,baselines=prior)
