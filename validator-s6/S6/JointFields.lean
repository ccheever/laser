import S6.Helpers.Emit

/-!
[observed] `Surface.Target.write` puts an assigned field first in its record.
[inferred] Callers that have assigned a State field may therefore have the same
field values in a different list order. The frozen `Entry.emit` is unchanged.
This additional contract permits any field order with identical named reads.
`emit_fields_iff_canonical` relates it to the original contract at an explicitly
normalized Scope. Normalization preserves the heap, initialization, loans,
readonly roots, reservations, and every other parameter read. No source run is
assumed. The supplementary contract is for composition; all sixteen frozen
contracts and their theorems remain available without alteration.
-- @ref LLP 0002.003.001#8-the-s6-pilot — explicit adapter for the source record update representation.
-/
namespace S6.Joint
open Validator Validator.Showcase.FragmentV1 Surface Pilot
open Validator.Showcase.FragmentV1.Lexer Hoare Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

namespace FieldEntry

def state (entry : Scope) (s : LexState) : Prop :=
  ∃ fields, machineRead entry.context entry.loans "s" = .ok (.record fields) ∧
    ∀ name, getField (.record fields) name = getField (.record (stateFields s)) name

def canonicalScope (entry : Scope) (s : LexState) : Scope :=
  {entry with context := entry.context.set "s" (.record (stateFields s))}

theorem read_set_record (ctx : Surface.Context) (name : String) (fields : List (String × Val)) :
    (ctx.set name (.record fields)).read name = .ok (.record fields) := by
  simp [Surface.Context.set,Surface.Context.read,List.find?,Bind.bind,Except.bind,Pure.pure,Except.pure]

@[simp] theorem canonical_other (different : name≠"s") :
    machineRead (canonicalScope entry s).context (canonicalScope entry s).loans name = machineRead entry.context entry.loans name := by
  simp only [canonicalScope,machineRead,read_set_other _ _ _ _ different]

theorem state_no_loan {entry : Scope} (read : machineRead entry.context entry.loans "s" = .ok (.record fields)) : entry.loans.contains "s"=false := by
  unfold machineRead at read
  split at read
  · cases read
  · rename_i clear;exact Bool.eq_false_iff.mpr clear

theorem canonical_read (h : state entry s) :
    machineRead (canonicalScope entry s).context (canonicalScope entry s).loans "s" = .ok (.record (stateFields s)) := by
  obtain ⟨fields,read,_⟩ := h
  simp only [canonicalScope,machineRead,state_no_loan read,Bool.false_eq_true,ite_false,read_set_record]

end FieldEntry
namespace Entry

def emit_fields (a : EntryInput) (c : Config) (entry : Scope) : Prop :=
  ∃ (s : LexState) (kind first last col available : Nat),
    Tokens a c ∧ s.Bounded a ∧ TokenPrefix a c s.ntok ∧ Credit a s.ntok available ∧
    kind ≤ 41 ∧ first ≤ last ∧ last ≤ a.n ∧
    1 ≤ col ∧ col + (last-first) ≤ a.n+1 ∧ (s.nref = 0 → 1 ≤ available) ∧
    Inputs c ([("kind@937", u32 kind), ("begin@948", u64 first),
      ("end@961", u64 last), ("col@972", u64 col)] ++ s.values "s@989") ∧
    tokens a entry ∧ FieldEntry.state entry s ∧
    machineRead entry.context entry.loans "kind" = .ok (Val.nat .u32 kind) ∧
    machineRead entry.context entry.loans "begin" = .ok (Val.nat .size first) ∧
    machineRead entry.context entry.loans "end" = .ok (Val.nat .size last) ∧
    machineRead entry.context entry.loans "col" = .ok (Val.nat .size col) ∧
    entry.readonly.contains "s" = false ∧ heap c entry


theorem emit_fields_iff_canonical : emit_fields a c entry ↔
    ∃ s, FieldEntry.state entry s ∧ emit a c (FieldEntry.canonicalScope entry s) := by
  constructor
  · intro contract
    obtain ⟨s,kind,first,last,col,available,tokens,bounded,prefixTokens,credit,hk,hb,hf,hc,hcol,avail,
      inputs,tokRead,stateRead,kindRead,firstRead,lastRead,colRead,writable,mem,init⟩ := contract
    refine ⟨s,stateRead,s,kind,first,last,col,available,tokens,bounded,prefixTokens,credit,hk,hb,hf,hc,hcol,avail,inputs,
      ?_,FieldEntry.canonical_read stateRead,?_,?_,?_,?_,writable,mem,init⟩
    · simpa [Entry.tokens] using tokRead
    · simpa using kindRead
    · simpa using firstRead
    · simpa using lastRead
    · simpa using colRead
  · rintro ⟨s,sourceState,contract⟩
    obtain ⟨t,kind,first,last,col,available,tokens,bounded,prefixTokens,credit,hk,hb,hf,hc,hcol,avail,
      inputs,tokRead,stateRead,kindRead,firstRead,lastRead,colRead,writable,mem,init⟩ := contract
    have canonicalRead := FieldEntry.canonical_read sourceState
    have equality : (.record (stateFields s) : Val) = .record (stateFields t) := Except.ok.inj (canonicalRead.symm.trans stateRead)
    obtain ⟨fields,read,agree⟩ := sourceState
    have actual : FieldEntry.state entry t := ⟨fields,read,fun name => (agree name).trans (congrArg (fun v => getField v name) equality)⟩
    refine ⟨t,kind,first,last,col,available,tokens,bounded,prefixTokens,credit,hk,hb,hf,hc,hcol,avail,inputs,
      ?_,actual,?_,?_,?_,?_,writable,mem,init⟩
    · simpa [Entry.tokens] using tokRead
    · simpa using kindRead
    · simpa using firstRead
    · simpa using lastRead
    · simpa using colRead

#print axioms emit_fields_iff_canonical
end Entry
#print axioms FieldEntry.read_set_record
#print axioms FieldEntry.canonical_other
#print axioms FieldEntry.state_no_loan
#print axioms FieldEntry.canonical_read
end S6.Joint
