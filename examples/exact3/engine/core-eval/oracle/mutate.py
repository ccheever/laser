import os, pathlib, subprocess
root=pathlib.Path(os.environ["S"])
src=(root/"ce.lsrk").read_text()
mutations=[
 ("b+16","b+0","order"),
 ("p.low=56320","p.low=56321","slice"),
 ("return as_i64(ce_length","return 1+as_i64(ce_length","index_split"),
 ("op==96 or op==39","op==96 or op==40","replace"),
 ("amp;","amp!","escape"),
 ("i: cut)>=53","i: cut)>53","numbers"),
 ("return f64_to_bits(x)|sign","return f64_to_bits(x)","vec_rem"),
]
for old,new,test in mutations:
    assert old in src,old
    path=root/"fault.lsrk"
    body=src
    if test.startswith("vec_"):
        subprocess.run(["python3","oracle/replay.py",test[4:]],check=True)
        body=(root/"replay.lsrk").read_text()
    path.write_text(body.replace(old,new,1))
    result=subprocess.run([os.environ["LASER"],"test",path],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:500])
    assert result.returncode and "test_ce_"+test in result.stdout
    print("refused "+test)
