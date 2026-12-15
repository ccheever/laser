import os,re,pathlib
s=pathlib.Path(os.environ['TMPDIR'])
src=(pathlib.Path(os.environ['LANE_ROOT'])/'rust/sdui/wire/tests/sdui_wire.rs').read_text()
names=re.findall(r'#\[test\]\s*fn (\w+)\(',src)
assert len(names)==src.count('#[test]')==6
src=src.replace('//!','//').replace('#[test]','').replace('use exact_sdui_wire::','use crate::tap::')
src=src.replace('decode_x3wd(&ok_node, &mut zero_items)','tap::zero_items(&ok_node, &mut zero_items)')
for name in ['surface','tone','emphasis','spacing','align','unpack']:
    method=name if name=='unpack' else name+'_from_name'
    src=src.replace('StylePreset::'+method,'tap::'+method)
with (s/'cases.rs').open('w') as f:
 print('mod cases { use super::tap;',src,file=f)
 print('pub fn harvest(){',file=f)
 for i,name in enumerate(names):
  print(f'super::record(0,{i},b"{name}",&[],0,&[],&[]); {name}();',file=f)
 print('}}',file=f)
