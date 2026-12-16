from pathlib import Path

def replay():
    body=["@export_abi","pub fn test_ses_origin_drain() -> bool:",
          "\tvar cell: FixedArray[u32,1]=fixed_new()",
          "\tif ses_origin_observe(edit slot: cell.as_mut_slice().take_mut(0))!=0: return false"]
    for i,row in enumerate(Path("oracle/observe.tsv").read_text().splitlines()):
        a,b,c,d,r=row.split()
        body.extend([f"\tcell[0]={i+1}",
              f"\tif ses_origin_observe(edit slot: cell.as_mut_slice())!={i+1}: return false",
              f"\tif ses_origin_drained(outstanding: {a}, unsaved: {b}, unstored: {c}, failed: {d})!={str(r=='1').lower()}: return false",
              "\tif ses_origin_observe(edit slot: cell.as_mut_slice())!=0: return false"])
    return "\n".join(body)+"\n\treturn true\n"
