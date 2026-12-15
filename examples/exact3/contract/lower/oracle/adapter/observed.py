"""Log the first completed call to each binding in each test process."""
import re


def observed(source):
    def instrument(match):
        name=match['name']
        return match[0]+'''
    static OBSERVED: std::sync::Once = std::sync::Once::new();
    OBSERVED.call_once(|| {
        if let Some(dir) = std::env::var_os("CL_JOIN_TRACE") {
            std::fs::write(std::path::Path::new(&dir).join("'''+name+'''"), "ok").unwrap();
        }
    });
'''
    pattern=r'    let st = unsafe \{ laser_(?P<name>cl_\w+|ct_collections_shape)\([^\n]*\n    LaserError::from_status\(st\)\?;\n'
    result,n=re.subn(pattern,instrument,source)
    exports=re.findall(r'^pub fn (cl_\w+|ct_collections_shape)\(',source,re.M)
    if not exports or n!=len(exports):
        raise ValueError(f'Observed {n} of {len(exports)} lowered bindings')
    return result
