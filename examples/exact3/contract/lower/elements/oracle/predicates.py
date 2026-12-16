"""Private projection contracts. Keep test inputs independent of K tables."""
def cases():
    names=['','min-width','max-width','min-height','width','height','vertical-align','color-scheme',
        'keyboardgeometrychange','navigationKey','navigationBack','navigate','historyswipe','navigationHistory',
        ':active ','-exact-press-opacity-to','document','-exact-hit-slop','columns','text','format','start',
        'class','class','position','position','swipeTrailing','gesture','virtualized','transform','font','display']
    attrs=[(n,{20:'relative',24:'static'}.get(i,''),{20:1,22:2,24:1,28:3}.get(i,0),i) for i,n in enumerate(names)]
    attrs.extend((name,'',0,code) for name,code in [('max-height',3),(':hover ',14),(':focus-visible ',14),(':active',0),(':hover',0),(':focus-visible',0),('column-width',18),('column-count',18),('value',21),('font-size',30),('flex',31),('popover',31),('flex-direction',31),('flex-basis',31),('flex-grow',31),('-exact-hit-slop-x',17),('-exact-hit-slo',0),('virtualized',0)])
    attrs.extend([('format','timer',1,20),('format','countdown',1,20),('format','clock',1,0),('format','relative',2,0),('position','static',2,25),('position','relative',1,25)])
    test='\npub fn test_cl_elements_attrs() -> bool:\n  facets fuel\n'
    for name,value,kind,code in attrs:
        test+=f'  if cl_elements_attr(name: b"{name}",value: b"{value}",kind: {kind})!={code}: return false\n'
    test+='  if cl_elements_attr(name: b"\\xff",value: b"",kind: 0)!=CL_NONE: return false\n  if cl_elements_attr(name: b"",value: b"\\xff",kind: 0)!=CL_NONE: return false\n'
    for i in range(33):
        role=1 if i==30 else 2 if i in (1,2,4,24,25,31) else 0
        test+=f'  if cl_elements_text_role({i})!={role}: return false\n'
    return test+'  return true\n'
