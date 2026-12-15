from pathlib import Path
from advance import change
BASE=Path(__file__).resolve().parent/"adapter"

def trace(src):
    p=src/"layout.rs"
    body=change(p.read_text(),"let reserve=self.reserve_input();","""if self.items.is_empty(){if let Some(e)=self.extras.as_ref(){trace_order(&e.ordered);}}
let reserve=self.reserve_input();""")
    p.write_text(body+"\n"+(BASE/"order_observe.rs").read_text())

def adapt(src,replace):
    p=src/"layout.rs"
    body=change(p.read_text(),"ordered: BTreeMap<(i32, usize), NodeKey>","ordered: OrderedNodes")
    body=change(body,"pending_oof: VecDeque<OutOfFlow>","pending_oof: PendingEntries")
    body=change(body,"ord.and_then(|v| v.first_key_value())\n                .map_or(0, |(&(order, _), _)| order as u32)","ord.map_or(0, |v| v.priority())")
    p.write_text(body+"\n"+(BASE/"order_adapter.rs").read_text())
