"""Install the published value loans in the disposable product only."""
from pathlib import Path
import re
here=Path(__file__).parent

def apply(s,name,replace):
    if name=='rows.rs':
        s=replace(s,'    key: Value,\n    item: Value,\n    payload: Payload,','    batch: Batch,\n    payload: Payload,')
        s=replace(s,'key: self.key.clone(),','key: self.key(),')
        s=replace(s,'item: self.item.clone(),','item: self.item(),')
        s=replace(s,'key: kept.key.clone(),','key: kept.key(),')
        s=replace(s,'item: item.unwrap_or(&kept.item).clone(),','item: item.cloned().unwrap_or_else(||kept.item()),')
        s=replace(s,'&kept.item,','&kept.item(),')
        s=replace(s,'&self.kept[old_idx].item,','&self.kept[old_idx].item(),')
        s=replace(s,"fn compared<'k>(kept: &Recurring<'_>, old: &'k Kept) -> &'k Value", "fn compared(kept: &Recurring<'_>, old: &Kept) -> Value")
        s=replace(s,'    &old.item\n','    old.item()\n')
        s=replace(s,'equivalent(compared(&kept, old),','equivalent(&compared(&kept, old),')
        s=replace(s,'                    k.key,\n                    k.item,','                    k.key(),\n                    k.item(),')
        s+='\n'+(here/'cohort.rs').read_text()
    if name=='remade.rs':
        s=replace(s,'key: kept.key.clone(),','key: kept.key(),')
        s=replace(s,'item: kept.item.clone(),','item: kept.item(),')
    if name in ('rows.rs','remade.rs'):
        nested='nested' if name=='rows.rs' else 'hook.found'
        s,n=re.subn(r'key: keyed.key,\s*item: keyed.item,', f'batch: Batch::new().publish(keyed.key,keyed.item,keyed.bytes,r.bytes,keyed.own,{nested}.len()),',s)
        assert n==(2 if name=='rows.rs' else 1)
    return s
