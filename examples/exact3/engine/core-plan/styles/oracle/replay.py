def literal(b):
    return 'b"'+''.join('\\x%02x'%i for i in b)+'"'


def checks(line):
    tag,*a=line.split("\t")
    if tag=="open":
        return [f"return cp_open_style_supported({a[0]})=={a[1]}"]
    if tag=="format":
        bits,out=a
        value=bytes.fromhex(out)
        return ["var dst:FixedArray[u8,350]=fixed_new()",
                f"if cp_field_number(bits:{bits},edit dst:dst.as_mut_slice())!={len(value)}: return false",
                f"return dst.as_slice().eq_at(0,{literal(value)})"]
    if tag=="axes":
        word,answer=a
        call=f"cp_styles_translate_parts(text:{literal(bytes.fromhex(word))},edit dst:a.as_mut_slice())"
        lines=["var a:FixedArray[u32,5]=fixed_new()"]
        if answer=="-": return lines+[f"return not {call}"]
        return lines+[f"if not {call}: return false","return "+" and ".join(f"a[{i}]=={n}" for i,n in enumerate(answer.split(",")))]
    if tag=="scene": return scene(*a)
    if tag=="stack": return stack(*a)
    if tag=="level":
        n,valid,whole=a
        return [f"let n=f64_from_bits({n})",f"return cp_field_valid_level(n)=={valid} and cp_styles_whole(n)=={whole}"]
    if tag=="href":
        word,valid=a
        return [f"return cp_styles_href(word:{literal(bytes.fromhex(word))},native:false)=={valid}"]
    if tag=="math":
        word,subtract,answer=a
        return [f'return cp_math_px(value:{literal(bytes.fromhex(word))},prefix:b"calc(",suffix:b"px)",subtract:{subtract})=={answer}']
    if tag=="font":
        number,bits,word,kind,payload,body=a
        return ["var a:FixedArray[u64,3]=fixed_new()",
                f"let status=cp_styles_stage(number:{number},bits:{bits},text:{literal(bytes.fromhex(word))},host:0x41800000,forward:false,edit pending:a.as_mut_slice())",
                "return status==0 and a[0]==0 and a[1]==0 and a[2]==0" if kind=="3" else
                f"return status==1 and a[0]=={kind} and a[1]=={payload} and a[2]=={body}"]
    assert tag in ("colour","literal")
    value,kind,name,answer=a
    raw=bytes.fromhex(value)
    end=len(raw)+4
    statements=["var rows:FixedArray[u32,8]=fixed_new()","rows[1]=4","rows[2]=4",
                f"rows[3]={end}",f"rows[6]={kind}",f"let pool={literal(b'none'+raw)}"]
    if tag=="colour":
        assert answer=="-" or value==answer
        want=0xffffffff if answer=="-" else end<<32|4
        return statements+[f'return cp_colour(pool:,rows:rows.as_slice(),name:b"{name}")=={want}']
    return statements+[f'if cp_fixed_literal(pool:,rows:rows.as_slice(),name:b"none")!={name}: return false',
                       f'return cp_any_token(pool:,rows:rows.as_slice(),name:b"none")=={answer}']


def replay(data):
    tests=[]
    for i,line in enumerate(data.splitlines()):
        body="\n\t".join(checks(line))
        tests.append(f"\n@export_abi\npub fn test_cp_styles_{i}() -> bool:\n\t{body}\n")
    from pathlib import Path
    return "".join(tests)+Path("oracle/refusals.lsrk").read_text()


def stack(word,idx):
    pool=b"Custom,HeavyserifLast"
    fields={"families":[0,12,12,17,17,21],"ends":[1,2,3,4,5,6,7,8,10,13,14],
            "members":[0,1,2,3,4,5,6,7,8,2,9,8,10,8]}
    lines=[]
    for name,values in fields.items():
        lines.append(f"var {name}:FixedArray[u32,{len(values)}]=fixed_new()")
        lines.extend(f"{name}[{i}]={v}" for i,v in enumerate(values))
    lines.append(f"return cp_styles_stack(text:{literal(bytes.fromhex(word))},pool:{literal(pool)},families:families.as_slice(),ends:ends.as_slice(),members:members.as_slice())=={idx}")
    return lines


def scene(kind,style,answer):
    expected=bytes.fromhex(answer)
    blob=bytes.fromhex(style)
    lines=[f'let expected={literal(expected)}',f'let style={literal(blob)}',
           'var kinds:FixedArray[u32,3]=fixed_new()',f'kinds[1]={kind}',f'kinds[2]={kind}',
           'var nodes:FixedArray[u32,15]=fixed_new()', 'nodes[0]=0xffffffff',
           f'nodes[4]={len(blob)}','nodes[7]=2',f'nodes[9]={len(blob)}',
           'nodes[11]=2','nodes[12]=4',f'nodes[14]={len(blob)}',
           'var spans:FixedArray[u64,3]=fixed_new()','var buckets:FixedArray[u32,6]=fixed_new()',
           'var sizes:FixedArray[u32,3]=fixed_new()','var refs:FixedArray[u64,3]=fixed_new()',
           'var scratch:FixedArray[u8,65]=fixed_new()',f'var dst:FixedArray[u8,{len(expected)}]=fixed_new()']
    call='cp_styles_scene(kinds:kinds.as_slice(),nodes:nodes.as_slice(),pool:b"\\xcf\\x80\\xcf\\x80",styles:style,width:320,height:640,edit spans:spans.as_mut_slice(),edit buckets:buckets.as_mut_slice(),edit sizes:sizes.as_mut_slice(),edit refs:refs.as_mut_slice(),edit scratch:scratch.as_mut_slice(),edit dst:dst.as_mut_slice())'
    for buf,n in [("spans",2),("buckets",5),("sizes",2),("refs",2)]:
        part=f"{buf}.as_mut_slice()"
        small=call.replace(part,part+f".take_mut({n})")
        lines+=['buckets[0]=42',f'if {small}!=11 or buckets[0]!=42: return false']
    short=call.replace("dst.as_mut_slice()",f"dst.as_mut_slice().take_mut({len(expected)-1})")
    return lines+[f'if {call}!={len(expected)<<32}: return false',
                  'if not dst.as_slice().eq_at(0,expected): return false',
                  f'if {short}!=11: return false','nodes[5]=1',f'return {call}==13']
