"""Feed the original registration helper and K the same callback outcomes."""
import os
import re
from runtime import hits, instrument

def registration(run,here,work,game,args,info):
    path=here/"oracle"
    src=(game/"save-check/tests/registration.rs").read_text()
    original=src[src.index("fn refusal("):src.index("#[test]")]
    # Keep every closure, test body and assertion. The direct migration
    # test uses no refusal helper and runs through core_cases instead.
    names=[name for name,body in re.findall(r"^fn (\w+)\(\) \{(.*?)^\}",src,re.M|re.S)
           if "refusal(||" in body]
    assert "seeded_registration_panic_is_refused" in names
    driver=src.replace(original,"mod original { use super::*; pub "+original+"}\n").replace("#[test]","")
    driver+=(path/"registration.rs").read_text()
    driver+='\nfn invoke(case:&str){match case {\n'
    for name in names:
        driver+='"'+name+'"=>'+name+'(),\n'
    driver+='_=>unreachable!()}}\n'
    out=work/"registration"
    out.mkdir(exist_ok=True)
    (out/"driver.rs").write_text(driver)
    (out/"port.lsrk").write_text((here/"vendor/base/007/text.lsrk").read_text()+"\n"+(path/"registration.lsrk").read_text())
    run(os.environ["LASER"],"build","port.lsrk","--release","--lean","--emit-abi","abi",
        "--static-lib","libregistration.a",cwd=out)
    old=os.environ["PORT_ABI"]
    name="gsc_registration"
    (out/"answers.rs").write_text((path/"answers.rs").read_text())
    instrument(out,[name],challenge=True)
    binary=out/"observe"
    run(*args,out/"driver.rs","-O","-C","debug-assertions=yes","-C","overflow-checks=yes",
        "-C","link-arg="+str(out/"libregistration.a"),"-o",binary,cwd=game)
    os.environ["PORT_ABI"]=old
    from answers import challenge
    info["registration_refused_stock_answers"]=challenge(run,[name],[binary,"answer"],out)
    data=bytearray()
    refused={}
    for case in names+["examples"]:
        result=run(binary,case).stdout
        assert hits(result)=={name}
        rows=bytes.fromhex(re.search(r"^rows=([a-f0-9]+)$",result,re.M).group(1))
        if case.startswith("seeded_"):
            assert rows==bytes([3])+bytes(17)
        data.extend(rows)
        os.environ["PORT_SKIP_ENTRY"]=name
        try:
            test=run(binary,case,allow=True)
        finally:
            del os.environ["PORT_SKIP_ENTRY"]
        assert test.returncode and "@skip="+name+"\n" in test.stdout and name not in hits(test.stdout)
        refused[case]=test.returncode
    count=pos=0
    while pos<len(data):
        pos+=18+int.from_bytes(data[pos+10:pos+14],"little")+int.from_bytes(data[pos+14:pos+18],"little")
        count+=1
    assert pos==len(data)
    (out/"vectors.txt").write_text(f"gsc_registration {count} {data.hex()}\n")
    output=run(binary,"generated").stdout
    assert hits(output)=={name}
    n=int(re.search(r"^generated=(\d+)$",output,re.M).group(1))
    assert n>=1000000
    info["generated"][name]=n
    info["registration"]=dict(inputs=names,rows=count,refused=refused)
    print("Registration helper",len(names),"cases",count,"vectors",n,"generated",flush=True)
