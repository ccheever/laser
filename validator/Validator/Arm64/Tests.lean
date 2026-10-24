import Validator.Arm64
import Validator.Arm64.Cases
import Validator.Arm64.ExecTests
import Validator.Arm64.MaskTests
import Validator.Arm64.ProofTests

open Validator Validator.Arm64 Validator.Arm64.Tests

private def checkDecodes : IO Nat := do
  let mut failures := 0
  for (asm, word, want) in decodeCases do
    let got := decode word
    unless got == some want do
      failures := failures + 1
      IO.eprintln s!"decode {asm}: {hex word}: got {repr got}, expected {repr want}"
  for (asm, word) in rejectCases do
    unless (decode word).isNone do
      failures := failures + 1
      IO.eprintln s!"unsupported {asm}: {hex word}: {repr (decode word)}"
  for word in reservedCases do
    unless (decode word).isNone do
      failures := failures + 1
      IO.eprintln s!"reserved {hex word}: {repr (decode word)}"
  return failures

def main : IO UInt32 := do
  let mut failures ← checkDecodes
  for (name, passed) in execCases do
    unless passed do
      failures := failures + 1
      IO.eprintln s!"exec: {name}"
  for (name, passed) in maskCases do
    unless passed do
      failures := failures + 1
      IO.eprintln s!"mask: {name}"
  IO.println s!"{decodeCases.length} positive / {rejectCases.length + reservedCases.length} negative decode cases, {execCases.length} execution cases, {maskCases.length} mask cases, {failures} failures"
  return if failures == 0 then 0 else 1
