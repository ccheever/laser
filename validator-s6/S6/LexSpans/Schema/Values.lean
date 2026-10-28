import S6.ScanLine.State
import S6.ScanLine.Plain.Syntax

/-!
[inferred] A name schema for State records, preserved through nested source
calls without changing record order or discarding unknown-field observations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — retain State schema after the scan_line call.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def sizeNames : List String := ["ntok","nref","depth","base","seen"]

def SizeValue (value : Val) : Prop := ∃ bits : BitVec 64, value = .scalar .size (.bits .w64 bits)

def FieldType (name : String) (value : Val) : Prop := name ∈ sizeNames → SizeValue value

def DeepOK : Val → Prop
  | .record fields => ∀ pair ∈ fields, pair.1 ∈ stateNames ∧ FieldType pair.1 pair.2 ∧ DeepOK pair.2
  | .scalar kind (.bits width _) => width = kind.width
  | .bool _ | .unit | .optionSize _ | .option32 _ | .buffer _ => True
  | _ => False
termination_by value => sizeOf value
decreasing_by
  simp_wf
  have member := List.sizeOf_lt_of_mem ‹pair ∈ fields›
  have sndSize : sizeOf pair.2 < sizeOf pair := by cases pair; simp +arith
  omega

def ValueOK : Val → Prop
  | .record fields => ∀ pair ∈ fields, pair.1 ∈ stateNames ∧ FieldType pair.1 pair.2 ∧ DeepOK pair.2
  | .scalar kind (.bits width _) => width = kind.width
  | .bool _ | .unit | .optionSize _ | .option32 _ | .buffer _ => True
  | _ => False

theorem deep_iff_value : DeepOK value ↔ ValueOK value := by
  cases value <;> simp only [DeepOK,ValueOK]
  rename_i kind raw
  cases raw <;> simp only [DeepOK,ValueOK]

end S6.LexSpans.Schema
