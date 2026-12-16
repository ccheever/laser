#[path="abi/catalog.rs"]
mod cell_abi;

type Variants = [(String, Vec<String>)];
type Rows = Vec<Vec<(String, String)>>;

pub(crate) fn catalog(variants:&Variants) -> (Rows,Vec<u32>) {
    let mut text=Vec::new();
    let mut ends=Vec::new();
    let mut data=Vec::new();
    for (name, options) in variants {
        data.push(ends.len().try_into().unwrap()); data.push(options.len().try_into().unwrap());
        text.extend_from_slice(name.as_bytes());
        ends.push(text.len().try_into().unwrap());
        for v in options {
            data.push(ends.len().try_into().unwrap());
            text.extend_from_slice(v.as_bytes());
            ends.push(text.len().try_into().unwrap());
        }
    }
    let mut dst=vec![0;data.len().max(1)];
    let mut varied=vec![0;ends.len()+1];
    loop {
        let n=cell_abi::cli_catalog(&text,&ends,&mut data,&mut dst,&mut varied).unwrap();
        if n==-1 && dst.len()<u32::MAX as usize {
            dst.resize(dst.len().saturating_mul(2).min(u32::MAX as usize),0);
            continue;
        }
        assert!(n>=1);
        let owned=|i:u32| {
            let start=if i==0 {0}else{ends[i as usize-1]};
            std::str::from_utf8(&text[start as usize..ends[i as usize] as usize]).unwrap().to_owned()
        };
        let rows:Rows=if dst[0]==0 {vec![vec![]]} else {
            dst[1..n as usize].chunks_exact(2*dst[0] as usize)
                .map(|row|row.chunks_exact(2).map(|p|(owned(p[0]),owned(p[1]))).collect()).collect()
        };
        varied.truncate(rows.len());
        return (rows,varied);
    }
}

/// Return the default row followed by each single-property variation.
pub fn cells(variants:&Variants)->Rows {
    catalog(variants).0
}
