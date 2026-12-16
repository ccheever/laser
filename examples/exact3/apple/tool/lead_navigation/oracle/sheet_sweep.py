"""Isolate the compiler and launch schedules."""
import sweep

sweep.specs["sheet"]=("sheet_check","sheet.tsv","sheet sheet_run")
sweep.sweep("sheet")
