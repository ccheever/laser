#!/usr/bin/env python3
"""[observed] Copy original statement bytes; replace only namespace and proof."""
import hashlib
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
PKG = HERE.parents[1]
ROOT = PKG.parent
RAW = ROOT / 'raw/ck1m'
RAW.mkdir(parents=True, exist_ok=True)
head = '''import CheckCost.Mirror.Function

-- @ref LLP 0010.002#3-stages — each mirror snapshot reuses its ordinary proof.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option maxRecDepth 10000
set_option maxHeartbeats 400000

'''
audit = '''import CheckCost.Mirror.Snapshots
import Validator.Lower.FragmentV1.CertificateLexerParts
import Lean

open Lean Meta
set_option maxRecDepth 10000
set_option maxHeartbeats 400000

-- [observed] Structural Expr equality, including every referenced constant.
run_meta do
  let constants := (← getEnv).constants
'''
records = []
for i in range(18):
    name = f'lowered{i:02d}'
    original = ROOT / f'validator/Validator/Lower/FragmentV1/CertificateLexerParts/F{i:02d}.lean'
    content = original.read_text()
    statement = re.search(r'theorem '+name+r'\s*:(.*?)\s*:= by', content, re.S).group(1)
    original_name = 'ConcreteCertificate.' + name
    replacement = 'CheckCost.Mirror.' + name
    # Preserve the exact source span following the colon, including whitespace.
    head += f'theorem {name} :{statement} := by\n'
    head += f'  rw [lowerFunctionState_eq, Lower.FragmentV1Alloc.lexerLowered{i:02d}_eq]\n  rfl\n'
    head += f'#print axioms {name}\n\n'
    audit += f'  unless (constants.find! `{original_name}).type == (constants.find! `{replacement}).type do\n'
    audit += f'    throwError "statement differs: {name}"\n'
    records.append({'original': original_name, 'replacement': replacement,
                    'source': str(original.relative_to(ROOT)),
                    'statement_sha256': hashlib.sha256(statement.encode()).hexdigest()})
head += 'end CheckCost.Mirror\n'
audit += '  logInfo "exact statement expression matches: 18"\n'
(HERE / 'Snapshots.lean').write_text(head)
(HERE / 'Audit.lean').write_text(audit)
(HERE / 'facts.json').write_text(json.dumps(records, indent=2)+'\n')
