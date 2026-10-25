import Validator.Showcase.LexerLeaf.Simple.At
import Validator.Showcase.FragmentV1Rules.SummaryCalls
import Validator.Showcase.FragmentV1Rules.Distinct

/-!
[inferred] Total lookahead is consumed through C1's summary, including allocation,
argument forwarding, the pending return, and the caller destination write.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — internal call summaries.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config}

def atFrame (k : Nat) (buffers : List Buffer) : Frame :=
  ⟨"at", [⟨⟨"i@698",.int .w64 .unsigned .size,"i@698"⟩,k,k⟩,
    ⟨⟨"$ifResult0",.int .w8 .unsigned .machine,"$ifResult0"⟩,k+1,k+1⟩,
    ⟨⟨"$lhs1",.int .w64 .unsigned .size,"$lhs1"⟩,k+2,k+2⟩,
    ⟨⟨"$rhs2",.int .w64 .unsigned .size,"$rhs2"⟩,k+3,k+3⟩,
    ⟨⟨"$index3",.int .w64 .unsigned .size,"$index3"⟩,k+4,k+4⟩,
    ⟨⟨"$loadField4",.int .w8 .unsigned .machine,"$loadField4"⟩,k+5,k+5⟩],
    buffers,[.int .w8 .unsigned .machine]⟩

theorem at_binding (k : Nat) (buffers : List Buffer) :
    (atFrame k buffers).binding "i@698" =
      .ok ⟨⟨"i@698",.int .w64 .unsigned .size,"i@698"⟩,k,k⟩ := rfl

theorem at_allocate (s : State) : allocateFrame LaserFragment.fn_944 s =
    .ok (atFrame s.nextCell [],{s with nextCell := s.nextCell+6}) := by
  rfl

def atCallee (a : EntryInput) (c : Config) (dst : Name) (i : BitVec 64) : Config :=
  { state := ({c.state with nextCell := c.state.nextCell+6}).setCell c.state.nextCell (.bits .w64 i)
    frame := atFrame c.state.nextCell
      (⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ :: c.frame.buffers.filter (·.role == .constant))
    todo := []
    callers := ⟨c.frame,c.todo,[dst]⟩ :: c.callers }

theorem no_at_recursion (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    (c.frame.function == "at" || c.callers.any (·.frame.function == "at")) = false := by
  have hname : c.frame.function ≠ "at" := by intro he; rw [he] at rank; contradiction
  have hcallers : c.callers.any (·.frame.function == "at") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have hne : caller.frame.function ≠ "at" := by
      intro he; have := ranks caller hc; rw [he] at this; contradiction
    simp [hne]
  simp [hname,hcallers]

theorem at_prepare (source : Source a c)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (bound : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (arg dst : Name) (ba bd : Binding)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine) :
    prepareCall lexerS3 c [dst] "at" [.buffer "b",.value (.local arg)] =
      .ok {atCallee a c dst i with todo := [.stmt LaserFragment.fn_944.body]} := by
  have noRec := no_at_recursion rank ranks
  have hpools := source_pool_names source.2 source.1.2.1
  have collision : (c.frame.buffers.filter (·.role == .constant)).any
      (fun b => (b.name == "b")) = false := by
    apply List.any_eq_false.mpr
    intro b hb
    simp [hpools b hb]
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "b" := by
    rintro ⟨b,hb,hr,hn⟩
    exact hpools b (List.mem_filter.mpr ⟨hb,hr⟩) hn
  have hcell : ba.cell < c.state.nextCell := bound ba (binding_member harg)
  have hread' : c.state.cells ba.cell = some (.bits .w64 i) := by
    cases he : c.state.cells ba.cell with
    | none => simp [Frame.read,harg,he,Option.toExcept,Bind.bind,Except.bind] at hread
    | some v =>
      have hv : v = .bits .w64 i := by
        simpa [Frame.read,harg,he,Option.toExcept,Bind.bind,Except.bind] using hread
      simpa only [hv] using he
  have hargFind : c.frame.bindings.find? (·.decl.name == arg) = some ba := by
    cases he : c.frame.bindings.find? (·.decl.name == arg) <;> simp_all [Frame.binding,Option.toExcept]
  have hd : distinct [dst] = true := by simp [distinct,List.eraseDups_cons]
  have ht : (bd.decl.ty == .int .w8 .unsigned .machine) = true := by rw [htype]; rfl
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,
    show lexerS3.function "at" = .ok LaserFragment.fn_944 from rfl,
    show LaserFragment.fn_944.results = [.int .w8 .unsigned .machine] from rfl,
    Bind.bind,Except.bind,List.length_cons,List.length_nil,
    bne_self_eq_false,hd,Bool.not_true,Bool.or_false,List.mapM,List.mapM.loop,
    hdst,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,ht,Bool.and_self,
    at_allocate]
  simp [show LaserFragment.fn_944.params = [.buffer ⟨"b","u8",false⟩,.value "i@698"] from rfl,
    prepareArgs,prepareArg,reads,harg,source.2,Frame.write,at_binding,Frame.read,State.setCell,htype,ht,
    show (Ty.int .w8 .unsigned .machine == Ty.int .w8 .unsigned .machine) = true from rfl,
    Frame.binding,hargFind,atFrame,
    atCallee,FragmentV1.eval,hread',show ba.cell ≠ c.state.nextCell from by omega,
    collision,collisionProp,show (Width.w64 == Width.w64) = true from rfl,overlap,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,List.find?,Ty.accepts]

  intro b hb hr hn
  exact collisionProp ⟨b,hb,hr,hn.symm⟩

 theorem at_ready (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_944 (atCallee a c dst i) := by
  simp only [FrameReady,atCallee,atFrame,LaserFragment.fn_944,List.map_cons,List.map_nil]
  refine ⟨trivial,trivial,trivial,?_,?_,?_,?_,?_,?_,?_⟩
  · simp
  · intro b hb
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl
    all_goals
      refine ⟨by dsimp [State.setCell]; omega,by dsimp [State.setCell]; omega,?_⟩
      intro v hv
      simp (disch := omega) [State.setCell,fresh,Ty.accepts] at hv ⊢
      all_goals cases hv; rfl
  · intro b hb d hd
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hb hd
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl <;>
      rcases hd with rfl | rfl | rfl | rfl | rfl | rfl <;> simp <;> omega
  · intro n hn
    simp only [List.flatMap_cons,List.flatMap_nil,paramNames,List.nil_append,List.cons_append,
      List.mem_cons,List.mem_nil_iff,or_false] at hn
    subst n
    exact ⟨.bits .w64 i,by simp [Frame.read,Frame.binding,List.find?,atFrame,State.setCell,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]⟩
  · intro b hb hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hb
    rcases hb with rfl | rfl | rfl | rfl | rfl | rfl
    all_goals simp (disch := omega) [paramNames,State.setCell,fresh] at hn ⊢
  · intro cell hc
    simp only [State.setCell] at hc ⊢
    have hne : cell ≠ c.state.nextCell := by omega
    simp [hne,fresh cell (by omega)]
  · intro caller hc
    simp only [List.mem_cons] at hc
    rcases hc with rfl | hc
    · exact rank
    · exact ranks caller hc

#print axioms at_prepare
#print axioms at_ready
end Validator.Showcase.FragmentV1.Lexer.Scanners
