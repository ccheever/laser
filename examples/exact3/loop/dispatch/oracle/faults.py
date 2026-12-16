faults = {
    'closure': ('keep[id]=1','keep[id]=2'),
    'tier': ('s.len==6','s.len==5'),
    'daily': ('tier==1 and daily','tier==1 and not daily'),
    'label': (' of ', ' in '),
    'browser': ('lo_dispatch_one_browser()->u32:\n\treturn 1','lo_dispatch_one_browser()->u32:\n\treturn 2'),
    'worker': ('processor-count: ', 'processors: '),
    'processor': ('fast>total/2','fast>=total/2'),
    'setting': ('c>57','c>56'),
    'catalogue': ('floor=5400.0','floor=3600.0'),
    'measured': ('if measured:', 'if not measured:'),
    'duration': ('rem>scale/2','rem>=scale/2'),
    'wrapper': ('defects-', 'defectx-'),
    'interruption': ('reason.len>=11','reason.len>11'),
    'host': ('lo_catalog_hourly_host(u)!=platform','lo_catalog_hourly_host(u)==platform'),
    'publisher': ('if lo_catalog_is_absent(u.publishes): return false','if lo_catalog_is_absent(u.publishes): return true'),
    'group': ('u.requires.count!=0','u.requires.count==0'),
}
faults.update({
    'select':('if position==LO_DISPATCH_NONE','if position!=LO_DISPATCH_NONE'),
    'flags':('s:b"--only"','s:b"--only!"'),
    'stem':('b"0123456789abcdef"','b"ffffffffffffffff"'),
})
