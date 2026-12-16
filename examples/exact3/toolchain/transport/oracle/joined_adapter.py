"""Run the shared audit with the three additional entries in storage/NOTES.md."""
from pathlib import Path
import runpy
import sys

adapter = Path(__file__).resolve().parents[2]/'oracle/adapter'
sys.path.insert(0, str(adapter))
import audit

# Retain the entire lead contract, including every unreached binding.
audit.CONTRACT.update({'xtc_place_chain', 'xtc_cache_pack', 'xtc_cache_payload'})
runpy.run_path(str(adapter/'run.py'), run_name='__main__')
