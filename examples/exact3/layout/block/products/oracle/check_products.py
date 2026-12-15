from packets import *
from build_products import source
import sys
name="products"
fixture=Path("products/oracle/stock.bin.xz")
def program():return source()+Path("products/oracle/test.lsrk").read_text()
def assigned():
    for filename in ["tests/paid_by_use.rs","tests/grid_contributions.rs","tests/grid_fit_content.rs","tests/wrapped_flex.rs","tests/features/named_grid_lines.rs"]:
        import os
        code=(Path(os.environ["RUST_TREE"])/"layout/block"/filename).read_text()
        names=re.findall(r"#\[test\]\s*fn (\w+)",code)
        yield from names

def record(name):
    import packets,os
    try:counts,data=packets.record(name)
    finally:(tmp/"reference/layout/block/tests/product_records.rs").unlink(missing_ok=True)
    names=set(assigned())
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",data)
    rows=[b"test "+key+b" ... "+log for key,log in zip(parts[1::2],parts[2::2])
          if key.decode().split("::")[-1] in names or key.startswith((b"case_",b"product_boundaries"))]
    assert len(rows)==len(names)+7,(len(names),len(rows))
    return counts,b"".join(rows)

def main(mode):
    if mode=="capture":
        counts,data=record(name)
        raw,stats=collect(data,16)
        print(counts,stats["operations"],stats["observed"],len(raw))
        fixture.write_bytes(lzma.compress(raw))
    elif mode=="mutate":
        print(wasm(name,program(),lzma.decompress(fixture.read_bytes()),16))
    elif mode=="replay":
        print(replay(name,program(),lzma.decompress(fixture.read_bytes()),16))
    else:check()

changes={'text-free factory': ['if id==4: d[0]=3', 'if id==4: d[0]=1'],
 'text-only factory': ['if id==5: d[0]=2', 'if id==5: d[0]=1'],
 'register block': ['if id==0: d[1]=1', 'if id==0: d[1]=0'],
 'add flex': ['if id==1: d[1]=3', 'if id==1: d[1]=1'],
 'add grid': ['if id==2: d[1]=7', 'if id==2: d[1]=3'],
 'add columns': ['if id==3: d[1]=8', 'if id==3: d[1]=0'],
 'session': ['d[2]=1\n\td[3]=1\n\td[4]=160*64', 'd[2]=2\n\td[3]=1\n\td[4]=160*64'],
 'root width': ['d[4]=160*64', 'd[4]=160*63'],
 'column width': ['d[4]=80*64', 'd[4]=81*64'],
 'first budget': ['d[5]=64\n\nfn lb_product_text', 'd[5]=63\n\nfn lb_product_text'],
 'tree termination': ['index>3 or (index==3 and not deep)', 'index>=3 or (index==3 and not deep)'],
 'nested handles': ['d[1]=index\n\t\tif (id==1', 'd[1]=1\n\t\tif (id==1'],
 'grid outer': ['if id==2 and index==1: d[2]=LA_DISPLAY_GRID', 'if id==2 and index==1: d[2]=LA_DISPLAY_BLOCK'],
 'flex inner': ['id==2 and index==2', 'id==2 and index==1'],
 'text packing': ['as_u32(text[i])<<((i%4)*8)', 'as_u32(text[i])<<((i%4)*7)'],
 'leaf string': ['b"small layout"', 'b"small Layout"'],
 'column count': ['d[5]=2\n\t\t\td[6]=8', 'd[5]=3\n\t\t\td[6]=8'],
 'column gap': ['d[6]=8\n\t\t\td[7]=1', 'd[6]=7\n\t\t\td[7]=1'],
 'fill auto': ['d[6]=8\n\t\t\td[7]=1', 'd[6]=8\n\t\t\td[7]=0'],
 'sibling height': ['index==3: d[4]=7', 'index==3: d[4]=8'],
 'second paragraph': ['b"text only"', 'b"text Only"'],
 'poll again': ['d[1]=64\n\telse if poll==1', 'd[1]=63\n\telse if poll==1'],
 'shape refusal': ['poll==1 and id!=3 and id!=4', 'poll==1 and id!=3'],
 'wrong offset': ['row.read_u32_le(20)!=44*64', 'row.read_u32_le(20)!=43*64'],
 'refusal': ['poll!=2: d[0]=4', 'poll!=2: d[0]=2'],
 'negative size': ['magnitude=0-%raw', 'magnitude=raw'],
 'decimal point': ['fraction!=0: let _=lb_product_byte', 'fraction==0: let _=lb_product_byte'],
 'fraction precision': ['0..<6:\n\t\tif fraction==0', '0..<5:\n\t\tif fraction==0'],
 'output delimiter': ['edit d:,v: 151', 'edit d:,v: 150'],
 'bad packet': ['row.len<96 or dst.len<16: return false\n\tlet op=row.read_u32_le(0)\n\tlet id',
                'row.len<95 or dst.len<16: return false\n\tlet op=row.read_u32_le(0)\n\tlet id'],
 'unknown registration': ['if id>5: return false', 'if id>6: return false']}
def check():
    from run import compiler_pin,commands
    from products_integration import bypass
    target=Path(name,"evidence.json")
    target.unlink(missing_ok=True)
    pin=compiler_pin()
    counts,data=record(name)
    raw,stats=collect(data,16)
    del data
    assert raw==lzma.decompress(fixture.read_bytes())
    stats["recorded_suite"]=counts
    stats.update(validate(name,program(),raw,16,changes))
    extra=7
    result,link=native(name,[["lib","frame_call"],["geometry","lb_new_metrics"]],counts,extra)
    result["rung2"]=stats
    details=result["rung3"]
    cases={}
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",(tmp/"parity-block.log").read_bytes())
    for test,log in zip(parts[1::2],parts[2::2]):
        calls=Counter(x.decode() for x in re.findall(rb"lb-products (\w+)",log))
        if calls:cases[test.decode()]=dict(calls)
    selected={}
    for n in assigned():
        k,=[k for k in cases if k.split("::")[-1]==n]
        assert stats["by_case"][k] and cases[k]["frame_call"]
        selected[k]=cases[k]
    assert len(selected)==12
    details["assigned"]=selected
    details["cases"]=cases
    details["bypasses"]=refuse(link,bypass)
    from links import exercise
    details["examples"]=exercise(link)
    assert compiler_pin()==pin
    result["commands"]=commands
    target.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print("Wrote",target)
if __name__=="__main__":main(sys.argv[1] if len(sys.argv)>1 else "check")
