from inputs import imports,production
from check import native, OUT
p=OUT/'ledger.lsrk'
p.write_text(imports+production('ledger'))
print(native(p))
