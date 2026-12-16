"""Isolate the hostless controls, probe reads and shard exclusions."""
import sweep

sweep.specs["probe"]=("phase_check","phase.jsonl","control probe shards")
sweep.sweep("probe")
