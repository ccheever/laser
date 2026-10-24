# T3 base goldens

The base fixtures (`fixtures/{public,withheld}/*.ops`) under T3: `save` writes image version 2 and a version-2 empty image loads, so four goldens per set change. Generated with `KV_FEATURES=T3 python3 tools/oracle.py`. Grade T3 results against these, not the base goldens.
