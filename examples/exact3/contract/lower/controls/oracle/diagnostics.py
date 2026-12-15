"""Inject a different incorrect blame handle at each K diagnostic constructor."""
from check import *
def diagnostics():
    sites=[]
    def inject(m):
        sites.append(m[0])
        return f'cl_controls_error(edit dst:, at: {1_000_000+len(sites)}, fmt: b"lower-'
    mutant=re.sub(r'cl_controls_error\(edit dst:, at:[^,]*, fmt: b"lower-',inject,program())
    assert sites
    (work/'markers.lsrk').write_text(mutant)
    run('markers',laser,'build','markers.lsrk','--release','--lean','--static-lib','libmarkers.a','--emit-abi','marker_abi')
    main=(here/'compare.rs').read_text().replace('abi/controls.rs','marker_abi/markers.rs')
    main=main.replace('let mut errors = 0;', 'let mut seen = std::collections::BTreeSet::new();')
    main=main[:main.index('            if errors <')] + '''
            assert_eq!(dst[0],255);
            assert_eq!(dst[5..],want[5..]);
            let changed=u32::from_le_bytes(dst[1..5].try_into().unwrap());
            assert!(changed>1000000 && changed<=1000000+SITES);
            seen.insert(changed);
            rows+=1;
        }
    }
    for i in 1..=SITES {if !seen.contains(&(1000000+i)){println!("missing marker {i}")}}
    println!("{rows} changed replies from {} distinct diagnostic sites",seen.len());
    assert_eq!(seen.len(),SITES);
}
'''
    main=main.replace('SITES',str(len(sites)))
    (work/'markers.rs').write_text(main)
    run('markers_link','rustc','--edition=2024','-O','markers.rs','-L','.','-l','static=markers')
    result=run('diagnostics','./markers',here/'vectors.tsv')
    print(result)
    return dict(commands=commands[2],result=result.strip())
if __name__=='__main__':diagnostics()
