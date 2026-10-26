import S4Shape.Callee.Source
import S4Shape.Cells
import S4Shape.IdentAt

-- @ref LLP 0002.003#118-s4-the-route — close the unchanged at helper at arbitrary q, using the existing generic read interpreter soundness.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
open S4Shape.IdentProof
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false

def AtPre (a : EntryInput) (c : Config) : Prop :=
  ∃ i : BitVec 64, Entry LaserFragment.fn_944 c c ∧ Source a c ∧
    Inputs c [("i@698",.bits .w64 i)]

def AtRefines (q : Program) : Prop :=
  FunctionRefines q LaserFragment.fn_944 LaserFragment.fn_944 AtPre (fun _ _ _ => False) []

theorem at_summary (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) (a : EntryInput) (before : Config)
    (i : BitVec 64) :
    FunctionSummary q a "at"
      (fun c => Entry LaserFragment.fn_944 before c ∧ SourceView q a c ∧
        Inputs c [("i@698",.bits .w64 i)])
      (returns fun vs t =>
        vs = [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)] ∧
        Effect LaserFragment.fn_944 before t (fun _ => False)) := by
  apply read_summary_for q a LaserFragment.fn_944 before (SourceView q a)
    [("i@698",.bits .w64 i)]
    [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)]
    (sourceLengths a) (byteFetch "b" a.source (a.n+64) before.state.mem)
  · exact lookup
  · exact sourceView_lengths interface
  · exact sourceView_fetch interface
  · intro source
    have hlen := sourceView_length interface source
    by_cases hi : i.toNat < a.n+64
    · have hi' : (i.toNat : Int) < (a.n : Int)+64 := by omega
      simp [hi,hi',LaserFragment.fn_944,BitVec.toNat_eq,execWith,readAtom,Symbolic.eval,
        Symbolic.evalList,Symbolic.read,paramNames,evalBinary,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
        Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,u64,byteAt,byteFetch,sourceLengths,
        integer,instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq,
        Nat.mod_eq_of_lt hlen,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    · have hi' : ¬ (i.toNat : Int) < (a.n : Int)+64 := by omega
      simp [hi,hi',LaserFragment.fn_944,BitVec.toNat_eq,execWith,readAtom,Symbolic.eval,
        Symbolic.evalList,Symbolic.read,paramNames,evalBinary,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
        Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,u64,byteAt,byteFetch,sourceLengths,
        integer,instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq,
        Nat.mod_eq_of_lt hlen,BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem at_refines (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) : AtRefines q := by
  intro af av c d pre entries same contract pools
  obtain ⟨i,entry,source,inputs⟩ := pre
  have sourceV := sourceView_of_entry source entries (by decide) same contract
  have inputsV : Inputs d [("i@698",.bits .w64 i)] := by
    intro pair member
    have sameRead := entries.formals "i@698" (by decide)
    simp only [List.mem_singleton] at member
    subst pair
    exact sameRead.symm.trans (inputs ("i@698",.bits .w64 i) (by simp))
  obtain ⟨exitF,vs,t,n,segmentF,postF,safeF,immutableF⟩ :=
    Simple.at af c i LaserFragment.fn_944 (by rfl) c ⟨entries.frozenReady.1,entry,source,inputs⟩
  cases exitF <;> simp only [Posts.at,returns] at postF
  case returned =>
    obtain ⟨rfl,effectF⟩ := postF
    obtain ⟨exitV,vsV,u,k,segmentV,postV,safeV,immutableV⟩ :=
      at_summary interface lookup av d i LaserFragment.fn_944 lookup d
        ⟨entries.variantReady.1,⟨rfl,entries.variantReady⟩,sourceV,inputsV⟩
    cases exitV <;> simp only [Posts.at,returns] at postV
    case returned =>
      obtain ⟨rfl,effectV⟩ := postV
      have valueEq : u8 (if i.toNat < af.n+64 then byteAt af c.state.mem i.toNat else 0) =
          u8 (if i.toNat < av.n+64 then byteAt av d.state.mem i.toNat else 0) := by
        by_cases bound : i.toNat < af.n+64
        · have memory := (entries.memory _ (source_public source i.toNat bound)).1
          simp only [← same.2.2.2.2.1,bound,ite_true,byteAt,← same.1,memory]
        · simp only [← same.2.2.2.2.1,bound,ite_false]
      have formals : ∀ name ∈ LaserFragment.fn_944.params.flatMap paramNames,
          t.frame.read t.state name = u.frame.read u.state name := by
        intro name member
        exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
          ((entries.formals name member).trans
            (effectV.2.2.2.2.2.2.2.1 name member (by simp)).symm)
      have bytes : PublicEqual (Public af) t u := by
        intro addr visible
        obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
        obtain ⟨memV,initV⟩ := effectV.2.2.2.2.1 addr (by simp)
        obtain ⟨memory,initialized⟩ := entries.memory addr visible
        exact ⟨memF.trans (memory.trans memV.symm),initF.trans (initialized.trans initV.symm)⟩
      refine ⟨_,t,u,n,k,segmentF,?_,safeF,safeV,immutableF,immutableV,bytes,formals,
        caller_cells_equal entries effectF effectV formals,effectF,effectV⟩
      rw [valueEq]
      exact segmentV

#print axioms at_refines
end S4Shape.Callee
