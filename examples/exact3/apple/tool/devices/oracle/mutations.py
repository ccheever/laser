import subprocess
from pathlib import Path

# Each seeded variant must still build and fail a named oracle assertion.
seeds = [
    ("audit M1 prefix equality","a.len>=b.len and a.eq_at(0,b)","a.len>b.len and a.eq_at(0,b)"),
    ("audit M3 version separator","tail[j]!=45","tail[j]!=46"),
    ("audit M5 suffix offset","a.eq_at(a.len-b.len,b)","a.eq_at(0,b)"),
    ("audit M6 error column","offset=i+1","offset=i"),
    ("audit M7 first duplicate","if at_devices_eq(b:, token: t.at(i), key:): found=i+1","if found==0 and at_devices_eq(b:, token: t.at(i), key:): found=i+1"),
    ("audit M4 patch one","if v.patch!=0","if v.patch>1"),
    ("audit M8 trailing comma","if code==32:","if code==132:"),
    ("receipt extra key","if not at_devices_receipt(b:, t:, row: j):","if false and not at_devices_receipt(b:, t:, row: j):"),
    ("receipt missing key","return count==3","return count<=3"),
    ("boolean payload","x.bits!=y.bits and (x.tag==9 or x.tag==10)","x.bits!=y.bits and x.tag>=9"),
    ("missing and null","if b==0: return t.at(a).tag==7","if b==0: return false"),
    ("duplicate submissions","if duplicate: p=at_devices_note","if not duplicate: p=at_devices_note"),
    ("missing result name","result has no name","result name absent"),
    ("missing observations",": missing observations",": observations missing"),
    ("address folding","if at_devices_address(s: a, i:):","if false and at_devices_address(s: a, i:):"),
    ("sorted difference","t.at(wanted.at(pos)), y: key)<0","t.at(wanted.at(pos)), y: key)>0"),
    ("inventory sizing","if size>as_u64(d.len):","if size>=as_u64(d.len):"),
    ("event EOF boundary","if tag>=16:","if tag>16:"),
    ("lease depth","if depth>=128: return at_devices_bad","if false: return at_devices_bad"),
    ("lease terminator","if depth==0 or p==at_devices_bad: return p","if false: return p"),
    ("missing open","if sent==0: return at_devices_join3","if false: return at_devices_join3"),
    ("URL refusal prefix","if base_find(s: text, needle: url, start: 0)<0","if base_find(s: text, needle: url, start: 0)<=0"),
    ("positive PID","pid>0","pid>1"),
    ("label","iOS ","ios "),
    ("predicate","processID ==","processID !="),
    ("version","if i<2: return none","if i<3: return none"),
    ("phone","b\"iPhone\"","b\"iphone\""),
    ("state","b\"Booted\"","b\"booted\""),
    ("availability","t.at(flag).tag==8","t.at(flag).tag==12"),
    ("type support","supportedDeviceTypes","supportedDeviceType"),
    ("version requirement","if version.tag!=6","if version.tag==6"),
    ("build requirement","if build.tag!=6","if build.tag==6"),
    ("syntax","trailing comma","extra comma"),
    ("pin","iOS-26-5","iOS-26-4"),
    ("pool", "member==1 or at_devices_prefix", "member==2 or at_devices_prefix"),
    ("age", "v.major<16", "v.major<=16"),
    ("availability flag", "t.at(available).tag==12","t.at(available).tag==8"),
    ("substring", "best==1 and distinct","best==2 and distinct"),
    ("app tie", "if installed==1", "if installed==2"),
    ("remembered", "return a.remembered","return c.remembered"),
    ("numeric order","return x.minor>y.minor","return x.minor<y.minor"),
    ("default state",'b"\\"Shutdown\\""','b"\\"Booted\\""'),
    ("empty inventory","no available iOS 16+ simulator was found","no simulator was found"),
    ("no match","simulator matches","simulator matched"),
    ("booted override","b\"udid\", value: id","b\"uuid\", value: id"),
    ("app event","org.exact.skeleton","org.exact.nope"),
    ("alert","alertItem","alertItemMissing"),
    ("refused message",'b"Exact refused"', 'b"Exact rejected"'),
    ("timeout"," was logged before"," was seen before"),
    ("signed PID","n>2147483647","n>=2147483647"),
    ("adoption","if pid<=0","if pid<0"),
    ("reap","if phase==4:", "if phase==99:"),
    ("deadline","now>=job[17]","now>job[17]"),
    ("persistence","d[n]=10","d[n]=13"),
    ("claim","unreadable lease","unreadable record"),
    ("expiry","now+3600","now+3601"),
    ("cleanup","if job[20]==2 and job[17]==0","if job[20]==2 and job[17]==1"),
    ("tree wait","now-job[17]>=30000000000","now-job[17]>30000000000"),
    ("installed paths","if size>paths.len-p","if size>=paths.len-p"),
    ("stream handshake","Filtering the log data","filtered messages"),
    ("remembered duplicate","r.ordinal<prior.ordinal","r.ordinal>prior.ordinal"),
    ("runtime order","return a.inventory and","return not a.inventory and"),
    ("source range","start.bits==as_u64(offset)","start.bits!=as_u64(offset)"),
    ("launch pairing","value-=samples[10+i]","value+=samples[10+i]"),
    ("fixture match",'key: b"name", value: fixture','key: b"label", value: fixture'),
    ("ruling control","if seed.len==0: return t.at(1).end==2","if seed.len==0: return t.at(1).end!=2"),
    ("URL entry","connected.tag!=8","connected.tag==8"),
    ("URL result","the app logged no open result","missing open"),
    ("lease key order","y: t.at(keys.at(y)))<=0","y: t.at(keys.at(y)))>=0"),
    ("wire aborts","received!=3 or aborted!=1","received!=3 or aborted!=0"),
    ("resize revision","rev.bits<=1","rev.bits<1"),
    ("core revision","first revision is not 1","revision failure"),
    ("signed zero","if f64_to_bits(x)==f64_to_bits(y):","if x==y:"),
    ("output trim","trim and base_whitespace(code)","not trim and base_whitespace(code)"),
    ("capture output","cannot start simctl","failed to start simctl"),
    ("path components","if x==i or y==j: return x==i and y==j","if x==i or y==j: return false"),
    ("reader","if not at_devices_same(a: left, b: right):","if at_devices_same(a: left, b: right):"),
    ("press","gen.bits==0","gen.bits==1"),
    ("qualification","duplicate case ","repeated case "),
]


def check(source, tests, work, laser, native, run):
    result = {}
    js = str(Path("oracle/wasm.js").resolve())
    for name, old, new in seeds:
        program = source + tests
        assert old in program, old
        (work / "bad.lsrk").write_text(program.replace(old,new,1))
        run([laser,"build","bad.lsrk","--dev","--lean","--target=wasm32","-o","bad.wasm"],env=native)
        p = subprocess.run(["node",js,str(tests.count("pub fn test_")),"bad.wasm"],cwd=work,capture_output=True,text=True)
        if not p.returncode or "Error: laser_test_at_devices_" not in p.stderr:
            raise RuntimeError(f"{name} survived or did not fail an assertion: {p.stderr[-750:]}")
        result[name] = p.stderr.split("Error: laser_test_at_devices_")[1].split()[0]
    print(len(result),"mutations refused",flush=True)
    return result
