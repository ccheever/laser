"""Replay two previously missed edits and verify the recorded sampling inputs."""
import sys
from regression import selection
from sampling.mutate import targeted as exercise
from seeded import targeted as recorded
from sweep import verify


def targeted(laser,dest,source,tests,run,report,complete):
    report["kmutate"]=verify()
    report["selection"]=selection(laser,dest,source,run,complete)
    # Only the stock comparison mode may reuse the pinned seed run.
    check=recorded if sys.argv[1:]==["compare"] else exercise
    check(laser,dest,source,tests,run,report,complete)
