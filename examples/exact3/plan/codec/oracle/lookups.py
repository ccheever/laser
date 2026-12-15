"""Emit K cases from the pinned Rust table lookup observations."""

def tests(vectors):
    lines=vectors.splitlines()
    assert len(lines)==264
    test=['pub fn test_plan_codec_constants() -> bool:', '\tfacets no_gc']
    for key,value in zip(['TABLE_COUNT','MAX_TABLE_ROWS','HEADER_EXT_FEATURES','HEADER_COMPILER_IDENTITY'],lines[0].split()):
        test.append(f'\tif PLAN_{key}!={value}: return false')
    for name,row in zip('base component frames paginated core optional all'.split(),lines[1:8]):
        low,high=row.split()
        test.append(f'\tif not plan_mask_equal(a: plan_schema_{name}_mask(), b: PlanMask(low: {low}, high: {high})): return false')
    test.append('\treturn true')
    for line in lines[8:]:
        i,name,digest=line.split()
        test.extend([f'pub fn test_plan_codec_id_{i}() -> bool:', '\tfacets no_gc',
                     '\tvar buf: FixedArray[u8,64]=fixed_new()',
                     f'\tif plan_table_name(id: {i}, edit dst: buf.as_mut_slice())!={len(name)}: return false',
                     f'\tif not buf.as_slice().eq_at(0,b"{name}"): return false',
                     f'\treturn plan_codec_table_digest({i})=={digest}'])
    return '\n'.join(test)+'\n'
