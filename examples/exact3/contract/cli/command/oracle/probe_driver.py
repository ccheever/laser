#!/usr/bin/env python3
import json,sys
try:
    json.load(sys.stdin)
except ValueError:
    sys.exit(1)
print('{"Ok":["export { countLetters };\\n","{}","4942433002006f6b"]}')
