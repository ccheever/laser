"""Isolate navigation controller command comparisons."""
import sweep

sweep.specs["controller"]=("controller_check","controllers.jsonl","controller tabs")
sweep.sweep("controller")
