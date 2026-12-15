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
]
for old,new,test in mutations:
    assert old in src,old
    path=root/"fault.lsrk"
    path.write_text(src.replace(old,new,1))
    result=subprocess.run([os.environ["LASER"],"test",path],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(result.stdout[:500])
    assert result.returncode and "test_ce_"+test in result.stdout
