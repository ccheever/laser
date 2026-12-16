"""Use the shared isolated mutation runner with the scroll operations."""
import sweep

sweep.specs["scroll"]=("scroll_check","scroll.jsonl","insets scroll stage reply_step")
sweep.sweep("scroll")
