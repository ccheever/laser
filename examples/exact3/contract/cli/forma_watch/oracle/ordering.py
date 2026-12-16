"""Reuse the isolated module runner with only the text import."""
import new_sweep
new_sweep.groups['ordering']=['ordering']
if __name__=='__main__': print(new_sweep.sweep('ordering'))
