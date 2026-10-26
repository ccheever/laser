import S4Shape.V2.Prep.AtEntry
import S4Shape.V2.IdentCode
import Validator.Showcase.LexerLeaf.Scanners.IdentInvoke

-- @ref LLP 0002.003#118-s4-the-route — prepare the actual five-local identifier entry while retaining the frozen helper's admission.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {p : Program} {start limit : Nat} {dst : Name}

def rangeIdentFrame (k : Nat) (buffers : List Buffer) : Frame :=
  ⟨"ident_end",[
    ⟨⟨"start@811",.int .w64 .unsigned .size,"start@811"⟩,k,k⟩,
    ⟨⟨"limit@824",.int .w64 .unsigned .size,"limit@824"⟩,k+1,k+1⟩,
    ⟨⟨"i@857",.int .w64 .unsigned .size,"i@857"⟩,k+2,k+2⟩,
    ⟨⟨"$shapeByte",.int .w8 .unsigned,"$shapeByte"⟩,k+3,k+3⟩,
    ⟨⟨"$shapeNext",.int .w8 .unsigned,"$shapeNext"⟩,k+4,k+4⟩],buffers,[.int .w64 .unsigned .size]⟩

def rangeIdentCallee (a : EntryInput) (c : Config) (dst : Name) (start limit : Nat) : Config :=
  ⟨(({c.state with nextCell := c.state.nextCell+5}).setCell c.state.nextCell (u64 start)).setCell
    (c.state.nextCell+1) (u64 limit),
    rangeIdentFrame c.state.nextCell
      (⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ :: c.frame.buffers.filter (·.role == .constant)),
    [],⟨c.frame,c.todo,[dst]⟩ :: c.callers⟩

theorem rangeIdent_allocate (s : State) : allocateFrame V2.shapeIdent s =
    .ok (rangeIdentFrame s.nextCell [],{s with nextCell := s.nextCell+5}) := rfl

theorem rangeIdent_inputs (a : EntryInput) (c : Config) (dst : Name) (start limit : Nat) :
    Inputs (rangeIdentCallee a c dst start limit) [("start@811",u64 start),("limit@824",u64 limit)] := by
  intro pair member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  all_goals simp (disch := omega) [rangeIdentCallee,rangeIdentFrame,Frame.read,Frame.binding,List.find?,State.setCell,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem rangeIdent_ready (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (rank : 1 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function) :
    FrameReady V2.shapeIdent (rangeIdentCallee a c dst start limit) := by
  refine ⟨rfl,rfl,rfl,?_,?_,?_,?_,?_,?_,?_⟩
  · simp (disch := omega) [rangeIdentCallee,rangeIdentFrame]
  · intro b member
    change b ∈ (rangeIdentFrame c.state.nextCell _).bindings at member
    simp only [rangeIdentFrame,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    all_goals
      refine ⟨by dsimp [rangeIdentCallee,State.setCell]; omega,
        by dsimp [rangeIdentCallee,State.setCell]; omega,?_⟩
      intro v held
      simp (disch := omega) [rangeIdentCallee,State.setCell,fresh,Ty.accepts,u64] at held ⊢
      all_goals cases held; rfl
  · intro b member e other
    change b ∈ (rangeIdentFrame c.state.nextCell _).bindings at member
    change e ∈ (rangeIdentFrame c.state.nextCell _).bindings at other
    simp only [rangeIdentFrame,List.mem_cons,List.not_mem_nil,or_false] at member other
    rcases member with rfl | rfl | rfl | rfl | rfl <;>
      rcases other with rfl | rfl | rfl | rfl | rfl <;> simp <;> omega
  · intro name member
    change name ∈ ["start@811","limit@824"] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact ⟨u64 start,rangeIdent_inputs a c dst start limit ("start@811",u64 start) (by simp)⟩
    · have same := List.mem_singleton.mp member
      subst name
      exact ⟨u64 limit,rangeIdent_inputs a c dst start limit ("limit@824",u64 limit) (by simp)⟩
  · intro b member outside
    change b.decl.name ∉ ["start@811","limit@824"] at outside
    change b ∈ (rangeIdentFrame c.state.nextCell _).bindings at member
    simp only [rangeIdentFrame,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    all_goals simp (disch := omega) [rangeIdentCallee,State.setCell,fresh] at outside ⊢
  · intro cell lower
    change c.state.nextCell+5 ≤ cell at lower
    simp [rangeIdentCallee,State.setCell,fresh cell (by omega),
      show cell ≠ c.state.nextCell from by omega,show cell ≠ c.state.nextCell+1 from by omega]
  · intro saved member
    change saved ∈ ⟨c.frame,c.todo,[dst]⟩ :: c.callers at member
    rcases List.mem_cons.mp member with rfl | member
    · exact rank
    · exact ranks saved member

theorem rangeIdent_prepare (lookup : p.function "ident_end" = .ok V2.shapeIdent)
    (buffer : c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (rank : 1 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (arg1 arg2 dst : Name) (ba1 ba2 bd : Binding)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 start))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (u64 limit))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w64 .unsigned .size) :
    prepareCall p c [dst] "ident_end" [.buffer "b",.value (.local arg1),.value (.local arg2)] =
      .ok {rangeIdentCallee a c dst start limit with todo := [.stmt V2.shapeIdent.body]} := by
  have noName : c.frame.function ≠ "ident_end" := by intro he; rw [he] at rank; contradiction
  have noCallers : c.callers.any (·.frame.function == "ident_end") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have hn : caller.frame.function ≠ "ident_end" := by
      intro he; have := ranks caller hc; rw [he] at this; contradiction
    simp [hn]
  have noRec : (c.frame.function == "ident_end" || c.callers.any (·.frame.function == "ident_end")) = false := by simp [noName,noCallers]
  have hpools := source_pool_names buffer names
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "b" := by
    rintro ⟨b,hb,hr,hn⟩
    exact hpools b (List.mem_filter.mpr ⟨hb,hr⟩) hn
  have hc1 : ba1.cell < c.state.nextCell := bounds ba1 (binding_member harg1)
  have hc2 : ba2.cell < c.state.nextCell := bounds ba2 (binding_member harg2)
  have hr1 : c.state.cells ba1.cell = some (u64 start) := by
    cases he : c.state.cells ba1.cell <;> simp_all [Frame.read,harg1,Option.toExcept,Bind.bind,Except.bind]
  have hr2 : c.state.cells ba2.cell = some (u64 limit) := by
    cases he : c.state.cells ba2.cell <;> simp_all [Frame.read,harg2,Option.toExcept,Bind.bind,Except.bind]
  have hf1 : c.frame.bindings.find? (·.decl.name == arg1) = some ba1 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg1) <;> simp_all [Frame.binding,Option.toExcept]
  have hf2 : c.frame.bindings.find? (·.decl.name == arg2) = some ba2 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg2) <;> simp_all [Frame.binding,Option.toExcept]
  have hd : distinct [dst] = true := by simp [distinct,List.eraseDups_cons]
  have ht : (bd.decl.ty == .int .w64 .unsigned .size) = true := by rw [htype]; rfl
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,
    lookup,
    show V2.shapeIdent.results = [.int .w64 .unsigned .size] from rfl,
    Bind.bind,Except.bind,List.length_cons,List.length_nil,bne_self_eq_false,hd,Bool.not_true,Bool.or_false,
    List.mapM,List.mapM.loop,hdst,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,ht,Bool.and_self,rangeIdent_allocate]
  simp (disch := omega) [show V2.shapeIdent.params = [.buffer ⟨"b","u8",false⟩,.value "start@811",.value "limit@824"] from rfl,
    prepareArgs,prepareArg,Showcase.FragmentV1.reads,harg1,harg2,buffer,Frame.write,Frame.binding,Frame.read,State.setCell,htype,ht,
    show (Ty.int .w64 .unsigned .size == Ty.int .w64 .unsigned .size) = true from rfl,
    hf1,hf2,rangeIdentFrame,rangeIdentCallee,Showcase.FragmentV1.eval,hr1,hr2,collisionProp,
    show ba2.cell ≠ c.state.nextCell from by omega,
    show (Width.w64 == Width.w64) = true from rfl,overlap,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,List.find?,Ty.accepts,u64]
  intro b hb hr hn
  exact collisionProp ⟨b,hb,hr,hn.symm⟩

#print axioms rangeIdent_ready
#print axioms rangeIdent_prepare
end S4Shape.Callee
