def literal(b):
    return 'b"'+''.join('\\x%02x'%i for i in b)+'"'


def checks(line):
    tag,*a=line.split("\t")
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
