from source import library, tie
from mutations import batches
import collections, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve() if os.environ.get("RUST_TREE") else None
laser = os.environ["LASER"]
evidence = dict(exact3=os.environ.get("EXACT3_PIN"),
                host=platform.platform(), runs=[])
def run(*args, cwd=work, reject=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    label = " ".join(str(a) for a in args).replace(laser,"$LASER").replace(str(work),"$WORK").replace(os.environ["CARGO_TARGET_DIR"],"$TARGET").replace(str(root),"$CRATE")
    evidence["runs"].append(dict(command=label, exit=p.returncode))
    if (p.returncode != 0) != reject or (reject and "FAIL test_kh_" not in (p.stdout+p.stderr)):
        print(p.stdout[-3000:],p.stderr[-3000:])
        raise RuntimeError(label)
    return p.stdout if args[0]=="cargo" else p.stdout+p.stderr

def corpus():
    # Keep both the oracle package and its workspace lock untouched.
    ref = work/"stock"
    if not ref.exists():
        shutil.copytree(rust,ref,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    examples=ref/"plan/kernel-helpers/examples"
    examples.mkdir(exist_ok=True)
    for f in [*Path("oracle").glob("*.rs"),Path("oracle/adapter/pack.rs"),Path("oracle/adapter/edit.rs"),Path("oracle/adapter/views.rs"),Path("oracle/adapter/analysis.rs")]:
        if f.stem=="covered":
            (examples/f.name).write_text((ref/"plan/kernel-helpers/src/head.rs").read_text()+"\n"+f.read_text())
        else:
            shutil.copyfile(f,examples/f.name)
    data=run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=ref)
    (work/"vectors.tsv").write_text(data)
    if data!=Path("oracle/vectors.tsv").read_text():
        raise ValueError("Rust results changed, inspect $WORK/vectors.tsv")
    return [line.split("\t") for line in data.splitlines()]

def literal(h):
    return 'b"'+''.join('\\x%02x'%x for x in bytes.fromhex(h))+'"'

def replay(rows):
    tests=[]
    for i,(tag,data,value,expected) in enumerate(rows):
        pre=""
        scratch="var j: FixedArray[u32,1536]=fixed_new()\n\tvar d: FixedArray[u8,256]=fixed_new()\n\t"
        dst="var dst: FixedArray[u8,512]=fixed_new()\n\t"
        if tag=="field":
            pre=dst+f"let n=kh_field(index:{value},edit dst:dst.as_mut_slice())\n\t"
            call=f"gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})"
            value="true"
        elif tag=="events":
            call=f"(gr_eq(a:KH_REPLAYED,b:{literal(data)}) and gr_eq(a:KH_WAITS,b:{literal(expected)}) and KH_WOKEN.len==1 and KH_WOKEN[0]=={value})"
            value="true"
        elif tag=="syntax":
            pre=dst+scratch+f'let n=kh_syntax(s:{literal(data)},edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit dst:dst.as_mut_slice())\n\t'
            call=f'gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})'
            value="true"
        elif tag=="handle":
            pre=dst+scratch.replace("256","1024")+f'let wire={literal(data)}\n\tlet exp={literal(expected)}\n\tlet tag:u32={value}\n\t'+"""var buf: FixedArray[u8,1024]=fixed_new()
	var bad: FixedArray[u8,256]=fixed_new()
	let raw=wire.tail(4).take(wire.read_u32_le(0))
	let a=wire.tail(4+raw.len)
	let reply=a.tail(4).take(a.read_u32_le(0))
	let b=a.tail(4+reply.len)
	let s=b.tail(4).take(b.read_u32_le(0))
	let p=b.tail(4+s.len)
	let request=kh_atom_face_paint(p:,key:p.take(24),saved:b"",s:,reply:b"",tuple:0,column:0,mode:0,edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit buf:buf.as_mut_slice(),edit bad:bad.as_mut_slice(),edit dst:dst.as_mut_slice())
	if as_u32(request>>32)!=(0x80000000|tag) or as_u32(request)!=raw.len: return false
	if not gr_eq(a:raw,b:buf.as_slice().take(raw.len)): return false
	let r=kh_atom_face_paint(p:,key:p.take(24),saved:b"",s:,reply:,tuple:0,column:0,mode:2,edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit buf:buf.as_mut_slice(),edit bad:bad.as_mut_slice(),edit dst:dst.as_mut_slice())
	if as_u32(r)!=exp.read_u32_le(0) or not kh_is(p:exp,a:0,text:dst.as_slice().take(as_u32(r))): return false
	"""
            call='gr_eq(a:bad.as_slice().take(as_u32(r>>32)),b:exp.tail(4+as_u32(r)))'
            value="true"
        elif tag=="scoped":
            # Rust's resolved reads a token exactly when K's name test holds.
            call=f'(kh_token_named(s:{literal(data)})!=0)'
            value=str(value=="1").lower()
        elif tag=="paint":
            pre=dst+scratch.replace("256","1024")+f'let wire={literal(data)}\n\tlet exp={literal(expected)}\n\t'+"""var buf: FixedArray[u8,1024]=fixed_new()
	var bad: FixedArray[u8,256]=fixed_new()
	let s=wire.tail(4).take(wire.read_u32_le(0))
	let p=wire.tail(4+s.len)
	let r=kh_atom_face_paint(p:,key:p.take(24),saved:b"",s:,reply:b"",tuple:0,column:0,mode:0,edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit buf:buf.as_mut_slice(),edit bad:bad.as_mut_slice(),edit dst:dst.as_mut_slice())
	if as_u32(r)!=exp.read_u32_le(0) or not kh_is(p:exp,a:0,text:dst.as_slice().take(as_u32(r))): return false
	"""
            call='gr_eq(a:bad.as_slice().take(as_u32(r>>32)),b:exp.tail(4+as_u32(r)))'
            value="true"
        elif tag=="unset":
            call=f'kh_unsets(id:{value},text:{literal(data)},column:0)'
            value=str(expected=="01").lower()
        elif tag=="style":
            pre=f'let p={literal(data)}\n\tvar v: FixedArray[u64,1]=fixed_new()\n\t'
            pre+='let tag=kh_set_style(id:p.read_u32_le(0),p:p.tail(8),column:0,stacks:2,initial:p.read_u32_le(4),named:false,edit payload:v.as_mut_slice())\n\t'
            if int(value) in (2,3,6): pre+=f'if v[0]!={int.from_bytes(bytes.fromhex(expected),"little")}: return false\n\t'
            call="tag"
        elif tag=="truncate":
            data=bytes.fromhex(data)
            n=int.from_bytes(data[:8],"little")
            retained=int(expected,16)
            pre=f"""var rows: FixedArray[u32,3]=fixed_new()
	rows[0]={data[8]}
	rows[1]=3
	let used=kh_truncate(edit rows:rows.as_mut_slice(),n:{n})
	if rows[0]!={retained}: return false
	"""
            call="used"
            value="4294967295" if int(value) else str(3*retained)
        elif tag=="mode_limit":
            pre=f"""let w={literal(data)}
	var digits: FixedArray[u32,66]=fixed_new()
	let r=kh_set_plan_style(p:w.tail(8+w.read_u32_le(4)),value:w,id:211,tuple:0,profiles:0,written:false,edit digits:digits.as_mut_slice())
	"""
            call="((r>>4)&1)"
        elif tag=="plan_style":
            pre=f'let w={literal(data)}\n\t'+"""let id=w.read_u32_le(0)
	let v=w.tail(12).take(w.read_u32_le(8))
	let p=w.tail(12+v.len)
	var digits: FixedArray[u32,2]=fixed_new()
	var payload: FixedArray[u64,1]=fixed_new()
	let r=kh_set_plan_style(p:,value:v,id:,tuple:0,profiles:0,written:w.read_u32_le(4)!=0,edit digits:digits.as_mut_slice())
	var code: u64=r
	if r!=8 and r!=9:
		code=0
		let t=kh_set_style(id:,p:v,column:0,stacks:2,initial:0,named:false,edit payload:payload.as_mut_slice())
		if t==0: code=8
		if t==1: code=9
	"""
            call="code"
        elif tag=="mode":
            pre=f'let w={literal(data)}\n\t'+"""let p=w.tail(12+w.read_u32_le(8))
	var digits: FixedArray[u32,2]=fixed_new()
	let r=kh_set_plan_style(p:,value:w.tail(4),id:211,tuple:0,profiles:0,written:w.read_u32_le(0)!=0,edit digits:digits.as_mut_slice())
	var bits: u64=0
	if r!=9: bits=kh_written(bits:,id:211,written:w.read_u32_le(0)!=0)
	"""
            pre+=f'if bits!={int(expected,16)<<19}: return false\n\t'
            call='(r>>32)'
        elif tag=="theme":
            pre=dst+f'let p={literal(data)}\n\tlet exp={literal(expected)}\n\tlet tuple: u32={value}\n\t'+"""var j: u32=0
	for i in 0..<4:
		let r=kh_theme_entry(p:,key:p.take(24),saved:b"",i:,tuple:,edit dst:dst.as_mut_slice())
		let flags=as_u32(r>>32)
		var count: u32=1
		if i==0 or i==3: count=2
		let limit=count
		for k in 0..<limit:
			if (flags&(1<<k))==0:
				if exp.read_u32_le(j)!=KH_NO: return false
				j+=4
			else:
				if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(r))): return false
				j+=4+as_u32(r)
	"""
            call="j"
            value="exp.len"
        elif tag=="typeface":
            pre=dst+f'let p={literal(data)}\n\tlet exp={literal(expected)}\n\t'+"""var j: u32=0
	for i in 0..<"""+value+""":
		let r=kh_theme_entry(p:,key:p.take(24),saved:b"",i:,tuple:0,edit dst:dst.as_mut_slice())
		if (as_u32(r>>32)&1)==0:
			if exp.read_u32_le(j)!=KH_NO: return false
			j+=4
		else:
			if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(r))): return false
			j+=4+as_u32(r)
	"""
            call="j"
            value="exp.len"
        elif tag=="edits":
            pre=dst+f'let wire={literal(data)}\n\tlet exp={literal(expected)}\n\t'+"""let actions=wire.tail(4).take(wire.read_u32_le(0))
	let p=wire.tail(4+actions.len)
	let key=p.take(24)
	var a: FixedArray[u8,512]=fixed_new()
	var b: FixedArray[u8,512]=fixed_new()
	var slots: FixedArray[u32,1]=fixed_new()
	slots[0]=1
	var at: u32=0
	var used: u32=0
	var j: u32=0
	while at<actions.len:
		let size=actions.read_u32_le(at)
		let token=actions.tail(at+4).take(size)
		let r=kh_edit_token(p:,key:,saved:a.as_slice().take(used),token:,edit dst:b.as_mut_slice())
		if as_u32(r>>32)!=exp.read_u32_le(j): return false
		used=as_u32(r)
		at+=size+4
		j+=4
		let table=kh_theme_entry(p:,key:,saved:b.as_slice().take(used),i:0,tuple:1,edit dst:dst.as_mut_slice())
		if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(table))): return false
		j+=4+as_u32(table)
		if kh_theme_cache(key:,owner:key,slots:slots.as_slice(),tuple:1)!=1+exp.read_u32_le(j): return false
		j+=4
		let len=used
		for i in 0..<len: a[i]=b[i]
	"""
            call="j"
            value="exp.len"
        elif tag=="frames":
            pre=dst+f'let p={literal(data)}\n\tlet exp={literal(expected)}\n\tlet ok: u32={value}\n\t'+"""var rules: FixedArray[u8,256]=fixed_new()
	let n=kh_keyframes(p:,edit dst:rules.as_mut_slice())
	let bytes=rules.as_slice().take(n)
	var state: FixedArray[u8,1]=fixed_new()
	var frames: FixedArray[f64,160]=fixed_new()
	var values: FixedArray[f64,13056]=fixed_new()
	var curves: FixedArray[f64,512]=fixed_new()
	var meta: FixedArray[u32,9]=fixed_new()
	var j: u32=0
	if true:
		var r=kh_resolve(rules:bytes,name:b"bounce",edit state:state.as_mut_slice(),done:KH_NO,parsed:0,edit dst:dst.as_mut_slice())
		if true:
			if (r>>63)!=1: return false
			if not kh_is(p:bytes,a:10,text:dst.as_slice().take(as_u32(r>>32)&2147483647)): return false
			let code=kh_parse_frames(s:dst.as_slice().take(as_u32(r>>32)&2147483647),links:0,edit frames:frames.as_mut_slice(),edit values:values.as_mut_slice(),edit curves:curves.as_mut_slice(),edit meta:meta.as_mut_slice())
			var parsed: u32=2
			if code==0: parsed=1
			if parsed!=2-ok: return false
			r=kh_resolve(rules:bytes,name:b"bounce",edit state:state.as_mut_slice(),done:as_u32(r),parsed:,edit dst:dst.as_mut_slice())
		if as_u32(r>>32)!=exp.read_u32_le(j): return false
		j+=4
		if ok==0:
			if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(r))): return false
			j+=4+as_u32(r)
		else:
			j=kh_compare_frames(exp:,pos:j,frames:frames.as_slice(),values:values.as_slice(),meta:meta.as_slice())
			if j==KH_NO: return false
		let missing=kh_resolve(rules:bytes,name:b"absent",edit state:state.as_mut_slice(),done:KH_NO,parsed:0,edit dst:dst.as_mut_slice())
		if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(missing))): return false
		j+=4+as_u32(missing)
	if true:
		var r=kh_resolve(rules:bytes,name:b"bounce",edit state:state.as_mut_slice(),done:KH_NO,parsed:0,edit dst:dst.as_mut_slice())
		if as_u32(r>>32)!=exp.read_u32_le(j): return false
		j+=4
		if ok==0:
			if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(r))): return false
			j+=4+as_u32(r)
		else:
			j=kh_compare_frames(exp:,pos:j,frames:frames.as_slice(),values:values.as_slice(),meta:meta.as_slice())
			if j==KH_NO: return false
		let missing=kh_resolve(rules:bytes,name:b"absent",edit state:state.as_mut_slice(),done:KH_NO,parsed:0,edit dst:dst.as_mut_slice())
		if not kh_is(p:exp,a:j,text:dst.as_slice().take(as_u32(missing))): return false
		j+=4+as_u32(missing)
	"""
            call="j"
            value="exp.len"
        elif tag=="wake":
            pre=dst+f'let p={literal(data)}\n\tvar q: FixedArray[u32,2048]=fixed_new()\n\tvar reads: FixedArray[u8,1024]=fixed_new()\n\t'
            pre+='let n=kh_wake(p:,edit q:q.as_mut_slice(),edit reads:reads.as_mut_slice(),edit dst:dst.as_mut_slice())\n\t'
            call=f'gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})'
            value="true"
        elif tag=="prop":
            pre=dst+f'let p={literal(data)}\n\tlet r=kh_prop_value(id:p.read_u32_le(0),p:p.tail(4),edit dst:dst.as_mut_slice())\n\t'
            if int(value)>>32==7 and (int.from_bytes(bytes.fromhex(expected),'little')&0x7fffffffffffffff)>0x7ff0000000000000:
                pre+='if (dst.as_slice().read_u64_le(0)&0x7fffffffffffffff)<=0x7ff0000000000000: return false\n\t'
            elif expected: pre+=f'if not gr_eq(a:dst.as_slice().take({len(expected)//2}),b:{literal(expected)}): return false\n\t'
            if int(value)>>32==4:
                # Text output fits exactly in its own length and not in one less.
                n=int(value)&0xffffffff
                pre+=f'if kh_prop_value(id:p.read_u32_le(0),p:p.tail(4),edit dst:dst.as_mut_slice().take_mut({n}))!=r: return false\n\t'
                if n>0: pre+=f'if kh_prop_value(id:p.read_u32_le(0),p:p.tail(4),edit dst:dst.as_mut_slice().take_mut({n-1}))==r: return false\n\t'
            call="r"
        elif tag=="members":
            pre=f'let s={literal(data)}\n\tlet exp={literal(expected)}\n\tvar dst: FixedArray[u32,192]=fixed_new()\n\t'+"""let n=kh_runtime_family_members(s:,edit dst:dst.as_mut_slice())
	var j: u32=0
	for k in 0..<n:
		let start=dst[3*k]
		if not kh_is(p:exp,a:j,text:s.tail(start).take(dst[3*k+1]-start)): return false
		j+=4+exp.read_u32_le(j)
		if dst[3*k+2]!=exp.read_u32_le(j): return false
		j+=4
	"""
            call="j"
            value="exp.len"
        elif tag=="intern":
            pre=f'let p={literal(data)}\n\tlet exp={literal(expected)}\n\t'+"""var rows: FixedArray[u32,32]=fixed_new()
	var names: FixedArray[u8,64]=fixed_new()
	var order: FixedArray[u32,16]=fixed_new()
	var at: u32=0
	var j: u32=0
	while at<p.len:
		let size=p.read_u32_le(at)
		let compiled=p.read_u32_le(at+size+4)
		if size==0:
			if kh_truncate(edit rows:rows.as_mut_slice(),n:as_u64(compiled))==KH_NO: return false
		else:
			if kh_intern(edit rows:rows.as_mut_slice(),edit names:names.as_mut_slice(),s:p.tail(at+4).take(size),compiled:as_u64(compiled))!=exp.read_u32_le(j): return false
			j+=4
		at+=size+8
		let n=kh_interned(rows:rows.as_slice(),names:names.as_slice(),edit order:order.as_mut_slice())
		if n!=exp.read_u32_le(j): return false
		j+=4
		for mode in 0..<2:
			for i in 0..<n:
				var k=i
				if mode==1: k=order[i]
				var start: u32=0
				if k>0: start=rows[2*k-1]
				let end=rows[2*k+1]
				if not kh_is(p:exp,a:j,text:names.as_slice().tail(start).take(end-start)): return false
				j+=end-start+4
				if mode==1:
					if rows[2*k+2]!=exp.read_u32_le(j): return false
					j+=4
	"""
            call="j"
            value="exp.len"
        elif tag=="stack":
            pre=f'let p={literal(data)}\n\tlet n=p.read_u32_le(0)\n\t'
            call="kh_plan_stack(p:p.tail(4+n),family:p.tail(4).take(n))"
        elif tag=="binding":
            pre=f'let wire={literal(data)}\n\t'+"""let id=wire.read_u32_le(0)
	let n=wire.read_u32_le(24)
	let s=wire.tail(28).take(n)
	let p=wire.tail(28+n)
	var bits: u32=0
	if kh_names_font_token(p:,s:,varying:false): bits=1
	if kh_inherited_varying(p:,s:,id:,kind:wire.read_u32_le(8),node:wire.read_u32_le(4)): bits+=2
	let flags=kh_family_binding(p:,value:wire.tail(12),id:)
	if (flags&1)!=0: bits+=4
	var index=KH_NO
	if (flags&2)!=0:
		var rows: FixedArray[u32,3]=fixed_new()
		var names: FixedArray[u8,64]=fixed_new()
		index=kh_intern(edit rows:rows.as_mut_slice(),edit names:names.as_mut_slice(),s:,compiled:as_u64(kh_count(p:,t:19)))
	"""
            pre+=f'if index!={int.from_bytes(bytes.fromhex(expected),"little")}: return false\n\t'
            call="bits"
        elif tag in ("head","inactive","tabs","covered"):
            mode=("head","inactive","tabs","covered").index(tag)
            exp=bytes.fromhex(expected)
            def word():
                nonlocal exp
                v=int.from_bytes(exp[:4],"little")
                exp=exp[4:]
                return v
            # The answer each run must give, in its slots and text.
            checks=[]
            if tag=="head":
                value=7
                for index in range(5):
                    n=word()
                    if n==4294967295: checks.append(f'SLOTS[{index}]!=0')
                    else:
                        checks.append(f'SLOTS[{index}]==0 or not kh_is(p:TEXT.as_slice(),a:SLOTS[{index}],text:{literal(exp[:n].hex())})')
                        exp=exp[n:]
                for index in (5,6):
                    checks.append(f'SLOTS[{index}]!={word()}')
            if tag=="tabs":
                for index in range(int(value)):
                    checks.append(f'SLOTS[{index}]!={word()}')
            def verify(slots,text):
                return ''.join(f'if {c.replace("SLOTS",slots).replace("TEXT",text)}: return false\n\t' for c in checks)
            pre=f'let p={literal(data)}\n\tvar q: FixedArray[u32,608]=fixed_new()\n\tvar t: FixedArray[u8,1024]=fixed_new()\n\tvar slots: FixedArray[u32,32]=fixed_new()\n\tlet result=kh_walk(mode:{mode},p:,edit q:q.as_mut_slice(),edit t:t.as_mut_slice(),edit dst:slots.as_mut_slice())\n\t'
            pre+=verify('slots','t')
            # The same transcript from the smallest scratch, growing on
            # request, one reply per call and all at once.
            for n,single in ((1,'true'),(2,'false')):
                pre+=f'var q{n}: FixedArray[u32,608]=fixed_new()\n\tvar t{n}: FixedArray[u8,1024]=fixed_new()\n\tvar d{n}: FixedArray[u32,32]=fixed_new()\n\t'
                pre+=f'if kh_resubmit(mode:{mode},single:{single},p:,edit q:q{n}.as_mut_slice(),edit t:t{n}.as_mut_slice(),edit dst:d{n}.as_mut_slice())!=result: return false\n\t'
                pre+=verify(f'd{n}',f't{n}')
            call='result'
        elif tag in ("pins","pairs","symbol"):
            pre=f'let data={literal(data)}\n\tlet size=data.read_u32_le(0)\n\tlet p=data.tail(4+size)\n\tlet s=data.tail(4).take(size)\n\t'
            if tag=="symbol":
                pre+=dst+'let n=kh_icon_source(p:,id:1,text:s,edit dst:dst.as_mut_slice())\n\t'
                call=f'gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})'
                value="true"
            else:
                pre+='var digits: FixedArray[u32,130]=fixed_new()\n\t'
                call=f'kh_window_with(p:,base:5,pins:s,pairs:{str(tag=="pairs").lower()},edit digits:digits.as_mut_slice())'
                if int(value)==2<<32:
                    call=f"({call}>>32)"
                    value="2"
        elif tag in ("older","tuples","icon"):
            call="kh_"+("icon_of" if tag=="icon" else tag)+"("+literal(data)+")"
            if tag=="older": value=str(bool(int(value))).lower()
        elif tag in ("parse","json","tokens","shape","structure","digest","batch","snapshot","notice"):
            pre=dst+f'let p={literal(data)}\n\t'
            if tag in ("shape","digest","batch","snapshot","notice"):
                pre+='var tmp: FixedArray[u8,1024]=fixed_new()\n\t'
            if tag in ("batch","snapshot","notice"):
                mode=("batch","snapshot","notice").index(tag)
                start=int(value)
                writer=f'kh_batch(mode:{mode},shape:b"s",old:p.take({start}),fresh:p.tail({start}),edit tmp:tmp.as_mut_slice(),edit dst:dst.as_mut_slice())'
            elif tag=="parse":
                pre+=scratch.replace("1536","4096").replace("256","512")
                writer='kh_edit_parse(s:p,edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit dst:dst.as_mut_slice())'
            elif tag in ("shape","digest"):
                writer=f'kh_{tag}(p:,edit tmp:tmp.as_mut_slice(),edit dst:dst.as_mut_slice())'
            elif tag=="structure":
                pre+='var q: FixedArray[u32,2048]=fixed_new()\n\tvar body: FixedArray[u8,2048]=fixed_new()\n\t'
                writer='kh_structure(p:,edit q:q.as_mut_slice(),edit tmp:body.as_mut_slice(),edit dst:dst.as_mut_slice())'
            else:
                fn="kh_tokens" if tag=="tokens" else "kh_edit_json"
                writer=f'{fn}(p:,edit dst:dst.as_mut_slice())'
            pre+=f'let n={writer}\n\tif n!={len(expected)//2}: return false\n\t'
            if tag in ("json","tokens","batch","snapshot","notice") and len(expected)>0:
                # Every destination one byte or more too short is refused.
                short=writer.replace('edit dst:dst.as_mut_slice()','edit dst:dst.as_mut_slice().take_mut(k)')
                pre+=f'''for k in 0..<n:
		if {short}!=KH_NO: return false
	'''
            if tag=="structure":
                # Every shorter body either refuses or gives the same digest.
                pre+=f'''var small: FixedArray[u8,64]=fixed_new()
	for k in 0..<{len(data)//2+8}:
		let r=kh_structure(p:,edit q:q.as_mut_slice(),edit tmp:body.as_mut_slice().take_mut(k),edit dst:small.as_mut_slice())
		if r!=KH_NO and (r!=n or not gr_eq(a:small.as_slice().take(r),b:dst.as_slice().take(n))): return false
	'''
            call=f'gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})'
            value="true"
        elif tag=="profile":
            pre='var rgb: FixedArray[u32,2]=fixed_new()\n\t'
            pre+=f'let s={literal(data)}\n\tlet t=sc_trim(s)\n\t'
            pre+=f'if not gr_eq(a:s.tail(t.a).take(t.b-t.a),b:{literal(expected)}): return false\n\t'
            call='kh_face_color(raw:s,edit dst:rgb.as_mut_slice())'
        elif tag in ("role","color"):
            pre='var rgb: FixedArray[u32,2]=fixed_new()\n\t'
            color="kh_face_color(raw:" if tag=="color" else "kh_role_colour(s:"
            pre+=f'if {color}{literal(data)},edit dst:rgb.as_mut_slice())!={value}: return false\n\t'
            call='(as_u64(rgb[0])|(as_u64(rgb[1])<<32))'
            value=int.from_bytes(bytes.fromhex(expected),'little')
        elif tag=="map_error":
            pre=dst+scratch+f'let n=kh_map_error(s:{literal(data)},edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit dst:dst.as_mut_slice())\n\t'
            call=f'gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})'
            value="true"
        elif tag=="style_bits":
            # The f64 bits K stores at each setter request, against serde's.
            pre=scratch.replace("1536","4096").replace("256","512")+f'let s={literal(data)}\n\tlet exp={literal(expected)}\n\t'+"""var status=kh_style_table(s:,reply:0,edit j:j.as_mut_slice(),edit d:d.as_mut_slice())
	var at: u32=0
	var budget=s.len
	while status==7:
		if budget==0: return false
		budget-=1
		let row=j[2]
		if j[j[j[row+2]+3]]==4:
			if at+8>exp.len: return false
			if (as_u64(j[row+9])|(as_u64(j[row+10])<<32))!=exp.read_u64_le(at): return false
			at+=8
		status=kh_style_table(s:,reply:1,edit j:j.as_mut_slice(),edit d:d.as_mut_slice())
	if status!=0: return false
	"""
            call="at"
            value="exp.len"
        elif tag=="styles":
            pre=scratch+f'''let s={literal(data)}
	var status=kh_style_table(s:,reply:0,edit j:j.as_mut_slice(),edit d:d.as_mut_slice())
	var budget=s.len
	while status==7:
		if budget==0: return false
		budget-=1
		status=kh_style_table(s:,reply:{2 if int(value)==8 else 1},edit j:j.as_mut_slice(),edit d:d.as_mut_slice())
	if status!={value}: return false
	'''
            if expected:
                for index,key in enumerate(bytes.fromhex(expected).split(b',')):
                    pre+=f'if kh_style_get(j:j.as_slice(),d:d.as_slice(),name:{literal(key.hex())})!={index}: return false\n\t'
            call='kh_style_get(j:j.as_slice(),d:d.as_slice(),name:b"unknown")' if expected else '0'
            value=4294967295 if expected else 0
        elif tag in ("value","faces","encode","decode"):
            pre=dst
            if tag=="decode":
                pre+=scratch
                writer=f'kh_decode(s:{literal(data)},edit j:j.as_mut_slice(),edit d:d.as_mut_slice(),edit dst:dst.as_mut_slice())'
            elif tag=="encode":
                writer=f'kh_encode(p:{literal(data)},edit dst:dst.as_mut_slice())'
            else:
                fn="kh_from_value" if tag=="value" else "kh_atom_faces"
                writer=f'{fn}(p:{literal(data)},a:0,edit dst:dst.as_mut_slice())'
            pre+=f'let n={writer}\n\t'
            if expected:
                pre+=f'if n!={len(expected)//2}: return false\n\t'
                call=f'gr_eq(a:dst.as_slice().take({len(expected)//2}),b:{literal(expected)})'
                value='true'
            else:
                call='n'
                value=int(value)<<32
        elif tag=="unknown":
            call=f"kh_from_name({literal(data)})"
        elif tag=="units":
            call=f"kh_uses_units(p:{literal(data)},bits:0)"
        elif tag=="scan":
            # Deeply nested tool faces need more than the usual scratch.
            cells,size=(4096,512) if b'[[[[[[[[' in bytes.fromhex(data) else (1024,128)
            pre=f'let p={literal(data)}\n\tvar j: FixedArray[u32,{cells}]=fixed_new()\n\tvar d: FixedArray[u8,{size}]=fixed_new()\n\t'
            pre+='var bits=kh_uses(p:,edit j:j.as_mut_slice(),edit d:d.as_mut_slice())\n\t'
            raw=bytes.fromhex(data)
            if b'":[[' in raw and b'[[[[[[[[' not in raw:
                # A decoration table literal: every smaller scratch asks
                # for more (all ones) or gives the same bits.
                pre+=f'''for k in 0..<{min((cells-24)//12+1,size+1,len(raw))}:
		let r=kh_uses(p:,edit j:j.as_mut_slice().take_mut(12*k+24),edit d:d.as_mut_slice().take_mut(k))
		if r!=0xffffffffffffffff and r!=bits: return false
	'''
            pre+='if kh_runtime_kept(p): bits=bits|KH_KEPT\n\tif kh_offers_tools(p:,edit j:j.as_mut_slice(),edit d:d.as_mut_slice())==1: bits=bits|KH_TOOLS\n\t'
            # A single tool with an empty object needs two bytes and four JSON cells.
            raw=bytes.fromhex(data)
            word=lambda i:int.from_bytes(raw[i:i+4],"little")
            if word(76)==1:
                at=word(word(0)+4*word(word(72)))
                if word(at)==2 and raw[at+4:at+6]==b"{}":
                    for cells,size,result in [(48,2,1),(47,2,4294967295),(48,1,4294967295)]:
                        pre+=f"if kh_offers_tools(p:,edit j:j.as_mut_slice().tail_mut({1024-cells}),edit d:d.as_mut_slice().tail_mut({128-size}))!={result}: return false\n\t"
            call="bits"
        elif tag in ("cap","display","beyond"):
            pre='var dst: FixedArray[u8,512]=fixed_new()\n\t'
            if tag=="cap":
                pre+=f'let c=kh_from_name({literal(data)})\n\tif c!={value}: return false\n\tlet bits=kh_with_cap(bits:0,cap:c)\n\tif kh_is_empty(bits) or kh_next(bits:,start:0)!=c: return false\n\t'
                writer="kh_name(cap:c,edit dst:dst.as_mut_slice())"
            else:
                mask=value if tag=="display" else f'kh_beyond(bits:{value},linked:{int.from_bytes(bytes.fromhex(data),"little")})'
                writer=f'kh_display(bits:{mask},edit dst:dst.as_mut_slice())'
            pre+=f'let n={writer}\n\tif n!={len(expected)//2}: return false\n\t'
            call=f'gr_eq(a:dst.as_slice().take(n),b:{literal(expected)})'
            value="true"
        elif tag=="panel":
            n=len(expected)//8
            ids=[int.from_bytes(bytes.fromhex(expected[j:j+8]),"little") for j in range(0,len(expected),8)]
            pre=f'let p={literal(data)}\n\tvar dst: FixedArray[u32,64]=fixed_new()\n\tif kh_panel_sites(p:,edit dst:dst.as_mut_slice())!={n}: return false\n\t'
            # Exactly n slots hold the sites; one fewer is refused.
            pre+=f'if kh_panel_sites(p:,edit dst:dst.as_mut_slice().take_mut({n}))!={n}: return false\n\t'
            if n>0: pre+=f'if kh_panel_sites(p:,edit dst:dst.as_mut_slice().take_mut({n-1}))!=KH_NO: return false\n\t'
            for j,x in enumerate(ids):
                pre+=f'if dst[{j}]!={x}: return false\n\t'
            pre+=f'if kh_bound_prop(p:,prop:21)!={str(int(value)>1).lower()}: return false\n\t'
            call='kh_wakelock_bound(p)'
            value=str(bool(int(value)&1)).lower()
        elif tag=="grant":
            call=f"kh_with_grants(bits: 0,s: {literal(data)})"
        else:
            raise ValueError(tag)
        tests.append(f'pub fn test_kh_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\t{pre}return {call}=={value}\n')
    return '\n'.join(tests)

def build_k():
    pin=os.environ["K_PIN"]
    assert re.fullmatch("[0-9a-f]{40}",pin)
    evidence["compiler"]=pin
    evidence["binary_sha256"]=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
    src=library()
    # The colour port keeps Rust's tie of equal f64 extrema per target
    # (x86-64 keeps the right operand, AArch64 the numeric minimum). Ask
    # the pinned rustc on this machine and check the joined constant.
    probe=work/'tie.rs'
    probe.write_text('use std::hint::black_box as b;\nfn main(){ for (x,y) in [(0.0f64,-0.0f64),(-0.0,0.0)] { print!("{} {} ",b(x).min(b(y)).is_sign_negative() as u8,b(x).max(b(y)).is_sign_negative() as u8); } }\n')
    run('rustc','--edition=2024','-O',str(probe),'-o',str(work/'tie'))
    ties=run(str(work/'tie')).split()
    right=ties==['1','1','0','0']
    assert right==('x86_64' in tie()) and (right or ties==['1','0','1','0']),ties
    evidence["tie"]=dict(rustc_min_max=' '.join(ties),joined=tie())
    evidence["library_sha256_by_target"]={m:hashlib.sha256(library(m).encode()).hexdigest() for m in ('x86_64','aarch64')}
    (work/"kh.lsrk").write_text(src)
    info=run(laser,"build","kh.lsrk","--release","--lean","--emit-abi","abi","--static-lib","libkh.a")
    approved,total,residual=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',info).groups())
    evidence['lean']=dict(approved=approved,total=total,residual=residual)
    evidence["library_sha256"]=hashlib.sha256(src.encode()).hexdigest()
    return src

def replay_k(rows,src):
    # Everything that needs only the K and the committed Rust results:
    # the three-arm suite, the refused mutations and the Wasm replay.
    private=Path("oracle/private.lsrk").read_text()
    for repro in sorted(Path('repro').glob('*.lsrk')):
        private+='\n'+repro.read_text()
    test_src=src+'\n'+Path('oracle/frame_check.lsrk').read_text()
    suite=test_src+'\n'+replay(rows)+'\n'+private
    names=re.findall(r'(?m)^pub fn (test_kh_\w+)\(',suite)
    assert len(names)==len(rows)+len(re.findall(r"(?m)^pub fn test_kh_",private))
    evidence["vectors"]=dict(collections.Counter(r[0] for r in rows))
    evidence["private"]=len(names)-len(rows)
    (work/"suite.lsrk").write_text(suite)
    # Loaded hosts can pass the default five minutes (update 7).
    result=run(laser,"test","suite.lsrk","--native-timeout-ms","3600000")
    print(result,flush=True)
    assert f"{len(names)}/{len(names)} passed" in result
    evidence['three_arm']=len(names)
    for labels,mutant in batches(test_src,rows,replay):
        first=labels[0][0]
        print('Checking mutations',first,'to',labels[-1][0],flush=True)
        filename=f'mutants{first}.lsrk'
        (work/filename).write_text(mutant)
        out=run(laser,'test',filename,reject=True)
        failed={int(n) for n in re.findall(r'FAIL test_kh_fault(\d+)_',out)}
        missing=[(i,old) for i,old in labels if i not in failed]
        if missing: raise ValueError(f'Surviving mutations {missing}')
        evidence.setdefault("refused",[]).extend(old for _,old in labels)
    run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=1048576',*[x for name in names for x in ('--wasm-export','laser_'+name)])
    evidence['wasm']=int(run('node',str(root/'oracle/wasm.js'),str(len(names))))
    print(evidence['lean'],evidence['wasm'],flush=True)

def check():
    assert rust and evidence['exact3']
    evidence["rustc"]=run("rustc","--version").strip()
    run('rustc','--edition=2024',str(root/'oracle/generated/unicode.rs'),'-O','-o','unicode')
    toggles=run(str(work/'unicode'))
    frozen=re.search(r'KH_ESCAPES: Slice\[u8\]=b"([^"]+)"',Path("debug.lsrk").read_text())[1]
    assert frozen==toggles,"Rust Debug table changed"
    evidence["unicode"]=dict(toggles=len(toggles)//16,first=127,last=0x10ffff)
    rows=corpus()
    src=build_k()
    if sys.argv[1:]==["bench"]:
        os.environ["KH_ABI"]=str(work/"abi/kh.rs")
        run("cargo","rustc","--offline","--locked","--release","-p","exact-plan-kernel-helpers","--example","bench","--","-L",str(work),cwd=work/"stock")
        result=run(str(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/bench"))
        print(result)
        (work/"baseline.csv").write_text(result)
        return
    replay_k(rows,src)
    from integrate import integrate
    evidence["integration"]=integrate(rust,work,run)
    print(evidence["integration"],flush=True)
    from generated import differential
    evidence['generated']=differential(rust,work,run)
    assert hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()==evidence['binary_sha256']
    assert library()==src
if __name__=="__main__":
    if sys.argv[1:]==["k-only"]:
        # The committed Rust results stand in for a Rust tree.
        rows=[line.split("\t") for line in Path("oracle/vectors.tsv").read_text().splitlines()]
        replay_k(rows,build_k())
        (work/'k-only.json').write_text(json.dumps(evidence,indent=2)+'\n')
    else:
        try:
            check()
            evidence['main_pass']=True
        finally:
            if len(sys.argv)==1: (work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
