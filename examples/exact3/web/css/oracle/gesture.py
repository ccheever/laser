"""Link the events group's own bytecode predicate in the isolated CSS check."""
from pathlib import Path as P
import re


def provider():
    source=P("../events/event_view.lsrk").read_text()
    return re.search(r"(?m)^@export_abi\npub fn web_events_view_declares\b.*(?:\n\t.*)*",source)[0]+"\n"


def adapter():
    text=P("oracle/adapter/motion.rs").read_text()
    assert text.count("crate::events::binding_declares_gesture(")==1
    text=text.replace("crate::events::binding_declares_gesture(","binding_declares_gesture(")
    provider=P("../events/oracle/adapter/events.rs").read_text()
    bridge=re.search(r"(?m)^pub\(crate\) fn binding_declares_gesture\(.*?\n}",provider,re.S)[0]
    return text+"\n"+bridge.replace("pub(crate) fn","fn").replace("let v = view(p);","let v = crate::plan_view::view(p);")+"\n"
