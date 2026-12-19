-- @ref LLP 0049.017.011#checking-the-consumer-once
import Carry
import Relate

namespace Trail
open ArmBlock ArmBlock.Link Laser.Portable

-- All machine data are arguments. Nothing is chosen by proof search.
class Binding where
  writer : LinkedEntry
  reader : LinkedEntry
  caller : Caller
  entries : List LinkedEntry

abbrev writer [b : Binding] := b.writer
abbrev reader [b : Binding] := b.reader
abbrev caller [b : Binding] := b.caller
abbrev linkedEntries [b : Binding] := b.entries

-- Every obligation is checked again for each binding. Even two
-- definitions with the same signature may have different clobbers.
class Sites [Binding] : Prop where
  pair : placedEntries linkedEntries = true ∧ writer.apart reader
  calls : caller.checked linkedEntries = true ∧
    connects caller.ops writer reader ∧ writer ∈ linkedEntries ∧ reader ∈ linkedEntries ∧
    permitted writer = true ∧ permitted reader = true ∧
    writer.frame.scalar 30 = false ∧ reader.frame.scalar 29 = false ∧
    reader.frame.scalar 30 = false
end Trail
