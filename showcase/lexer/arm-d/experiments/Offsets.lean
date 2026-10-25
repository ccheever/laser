import Validator.Lower.FragmentV1Alloc.Labelled.F17

-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — independently check the PC-to-function map against compiler labels
open Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1Alloc

def main : IO Unit := do
  for fn in lexerS3.functions do
    match labelOffset lexerLabels17.1 (functionLabel fn.name) with
    | .ok offset => IO.println s!"{fn.name}\t{offset}"
    | .error e => throw (IO.userError (reprStr e))
