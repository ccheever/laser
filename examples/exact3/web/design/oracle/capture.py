from collections import Counter
import hashlib,json,os
from integrate import tree, dest, execute, work, root

def capture(label,linked):
    # Only the extra capture binary shadows Design. No original tests are changed.
    a=(tree/'web/tests/token_edits.rs').read_text()
    b=(tree/'web/tests/token_shape.rs').read_text()
    a=a.replace('use exact_static_web::{Build, Design};','use exact_static_web::Build;')
    b=b.replace('use exact_static_web::Design;','use super::Design;')
    # The stock resident test stops at text. Harvest all three input rows
    # separately, observing both publications even after that stock failure.
    start=a.index('        assert_eq!(result.exit_code',a.index('fn resident_publications'))
    end=a.index('        let release =',start)
    a=a[:start]+'''        let html=fs::read_to_string(development.join("index.html")).unwrap();
        observe("resident",serde_json::json!([name,element,layout,has_shadow]),
            serde_json::json!([result.exit_code,html.contains(marker),html.contains(mapping),
                               html.matches(include_str!("../src/host-edit-ranges.js")).count()]));
'''+a[end:]
    start=a.index('        assert_eq!(result.exit_code',a.index('        let release =',start))
    a=a[:start]+'''        let html=fs::read_to_string(release.join("index.html")).unwrap();
        observe("release",serde_json::json!(name),serde_json::json!([result.exit_code,html]));
    }
}
'''
    observed=dest/'web/tests/design_capture.rs'
    path=work/(label+'.jsonl')
    path.unlink(missing_ok=True)
    os.environ['DESIGN_CAPTURE']=str(path)
    observed.write_text((root/'oracle/capture.rs').read_text()+'\n'+a+'\nmod shapes {\n'+b+'\n}\n')
    try:
        result=execute(label,linked,extra=['--test','design_capture','--','--test-threads=1'])
    finally:
        observed.unlink()
        del os.environ['DESIGN_CAPTURE']
    assert not result['exit']
    counts=Counter()
    def digest(x):
        return hashlib.sha256(json.dumps(x,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
    lines=['case\tcall\tinput_sha256\toutput_sha256']
    for row in path.read_text().splitlines():
        name,op,inp,answer=json.loads(row)
        counts[op]+=1
        lines.append('\t'.join([name,op,digest(inp),digest(answer)]))
    (work/(label+'.tsv')).write_text('\n'.join(lines)+'\n')
    return dict(result,calls=counts)
