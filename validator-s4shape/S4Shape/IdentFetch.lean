import S4Shape.IdentReadExec

-- @ref LLP 0002.003#118-s4-the-route — certify the table predicate model against actual memory loads.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def classValue (i : Nat) : Byte := if wordByte i then 1 else 0
def letterValue (i : Nat) : Byte := if letterByte i then 1 else 0

def shapeFetch (a : EntryInput) (m : Mem) (buf : Name) (i : Nat) (field : Name) : EvalM Value :=
  if buf = "$shapeClassTable" then
    if field = "value" ∧ i < 256 then .ok (.bits .w8 (classValue i)) else .error "class table index"
  else if buf = "$shapeLetterTable" then
    if field = "value" ∧ i < 256 then .ok (.bits .w8 (letterValue i)) else .error "letter table index"
  else byteFetch "b" a.source (a.n+64) m buf i field

theorem shape_fetch_sound (a : EntryInput) (c : Config) (source : VSource a c)
    (tables : TablesReady a c) :
    FetchSound shapeProgram a c.frame c.state.mem c.state.initialized (shapeFetch a c.state.mem) := by
  obtain ⟨cb,_,_,classFetch,classPinned⟩ := pool_fetch_sound a c classPool class_member source.1 tables
  obtain ⟨lb,_,_,letterFetch,letterPinned⟩ := pool_fetch_sound a c letterPool letter_member source.1 tables
  have classRead : FetchSound shapeProgram a c.frame c.state.mem c.state.initialized
      (byteFetch "$shapeClassTable" cb.base 256 c.state.mem) := by
    simpa only [classPool,class_length] using classFetch
  have letterRead : FetchSound shapeProgram a c.frame c.state.mem c.state.initialized
      (byteFetch "$shapeLetterTable" lb.base 256 c.state.mem) := by
    simpa only [letterPool,letter_length] using letterFetch
  have classBytes : ∀ j, j < 256 → c.state.mem (cb.base + BitVec.ofNat 64 j) = classValue j := by
    intro j bound
    have pinned := classPinned j (by simpa only [classPool,class_length] using bound)
    rw [show classPool.bytes = IdentProof.classBytes from rfl,
      List.getElem!_of_getElem? (class_lookup j bound)] at pinned
    exact pinned
  have letterBytes : ∀ j, j < 256 → c.state.mem (lb.base + BitVec.ofNat 64 j) = letterValue j := by
    intro j bound
    have pinned := letterPinned j (by simpa only [letterPool,letter_length] using bound)
    rw [show letterPool.bytes = IdentProof.letterBytes from rfl,
      List.getElem!_of_getElem? (letter_lookup j bound)] at pinned
    exact pinned
  intro state buf idx field i value check memory initialized eval fetched
  unfold shapeFetch at fetched
  split at fetched
  next className =>
    subst buf
    split at fetched
    next good =>
      have physical : byteFetch "$shapeClassTable" cb.base 256 c.state.mem
          "$shapeClassTable" i field = .ok value := by
        simpa only [byteFetch,show "$shapeClassTable" = "$shapeClassTable" from rfl,
          good.1,good.2,decide_true,beq_self_eq_true,Bool.true_and,true_and,and_true,↓reduceIte,classBytes i good.2] using fetched
      exact classRead state _ idx field i value check memory initialized eval physical
    next bad => contradiction
  next notClass =>
    split at fetched
    next letterName =>
      subst buf
      split at fetched
      next good =>
        have physical : byteFetch "$shapeLetterTable" lb.base 256 c.state.mem
            "$shapeLetterTable" i field = .ok value := by
          simpa only [byteFetch,show "$shapeLetterTable" = "$shapeLetterTable" from rfl,
            good.1,good.2,decide_true,beq_self_eq_true,Bool.true_and,true_and,and_true,↓reduceIte,letterBytes i good.2] using fetched
        exact letterRead state _ idx field i value check memory initialized eval physical
      next bad => contradiction
    next notLetter =>
      exact v_source_fetch source state buf idx field i value check memory initialized eval fetched

#print axioms shape_fetch_sound
end S4Shape.IdentProof
