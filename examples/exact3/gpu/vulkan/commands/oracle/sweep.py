import sys
sys.path.insert(0,"../oracle")
units=sys.argv[1:]
sys.argv[1:]=[]
import extra
for file in units: extra.sweep(file)
