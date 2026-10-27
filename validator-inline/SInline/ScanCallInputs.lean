import SInline.RootScalarResources
import SInline.ScanCallFrame
import Validator.Showcase.LexerCore.StateBundleTransport
import Validator.Showcase.LexerCore.TemplateBuffers

-- @ref LLP 0002.003#118-s4-the-route — initialize V2's literal scan formals and forward the nine live borrowed cells and original buffers.
namespace SInline.ScanCallFrame
open S4Shape S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem scan_bundle (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) (start finish : Nat)
    (source : StateBundle c "s@5117" slots)
    (ready : FrameReady inlineScan (scanCallee a c slots bad start finish)) :
    StateBundle (scanCallee a c slots bad start finish) "s@1319" slots := by
  let d := scanCallee a c slots bad start finish
  let first : Binding := ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩
  have binding : d.frame.binding "s@1319.ntok" = .ok first := rfl
  have live := ready.live
  have names := root_member_names live.shape live.roots (Hoare.binding_member binding)
  have namesEq : (d.frame.bindings.filter (·.root == slots.root)).map (·.decl.name) =
      LexState.names "s@1319" := by
    rw [names]
    rfl
  have lookups : (LexState.names "s@1319").mapM d.frame.binding = .ok (stateBindings "s@1319" slots) := rfl
  refine ⟨root_bindings_ok d.frame _ _ (by decide) (by decide) lookups rfl namesEq,?_,
    source.2.2.1,?_,by have := source.2.2.2.2; change slots.root < c.state.nextCell+129; omega⟩
  · intro pair member
    simp only [LexState.names,stateBindings,List.zip_cons_cons,List.zip_nil_right,
      List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals rfl
  · intro cell member
    have bound := source.2.2.2.1 cell member
    change cell < c.state.nextCell+129
    omega

 theorem scan_holds (c : Config) (slots : StateSlots) (s : LexState) (start finish : Nat)
    (bundle : StateBundle c "s@5117" slots) (holds : slots.Holds c.state s) :
    slots.Holds (scanState c start finish) s := by
  have old (cell : Nat) (member : cell ∈ slots.cells) :
      (scanState c start finish).cells cell = c.state.cells cell := by
    have bound := bundle.2.2.2.1 cell member
    simp [scanState,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega]
  simpa only [StateSlots.Holds,
    old slots.ntok (by simp [StateSlots.cells]),old slots.nref (by simp [StateSlots.cells]),
    old slots.depth (by simp [StateSlots.cells]),old slots.line (by simp [StateSlots.cells]),
    old slots.base (by simp [StateSlots.cells]),old slots.seen (by simp [StateSlots.cells]),
    old slots.first (by simp [StateSlots.cells]),old slots.second (by simp [StateSlots.cells])] using holds

 theorem scan_entry_inputs (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding)
    (s : LexState) (start finish : Nat)
    (bundle : StateBundle c "s@5117" slots) (holds : slots.Holds c.state s)
    (ready : FrameReady inlineScan (scanCallee a c slots bad start finish))
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (badBound : bad.cell < c.state.nextCell)
    (badRead : c.frame.read c.state "bad_col@6782" = .ok (u32 1)) :
    Inputs (scanCallee a c slots bad start finish)
      (s.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) := by
  have stateInputs := (scan_bundle a c slots bad start finish bundle ready).inputs (scan_holds c slots s start finish bundle holds)
  have endBinding : (scanFrame a c slots bad).binding "end@1289" =
      .ok ⟨⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩,c.state.nextCell,c.state.nextCell⟩ := rfl
  have startBinding : (scanFrame a c slots bad).binding "start@1300" =
      .ok ⟨⟨"start@1300",.int .w64 .unsigned .size,"start@1300"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := rfl
  have badLookup : (scanFrame a c slots bad).binding "bad_col@1360" =
      .ok ⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,bad.cell,bad.root⟩ := rfl
  have held : c.state.cells bad.cell = some (u32 1) := by
    simp only [Frame.read,badBinding,Bind.bind,Except.bind] at badRead
    cases hv : c.state.cells bad.cell with
    | none => simp [hv,Option.toExcept] at badRead
    | some v => simpa [hv,Option.toExcept] using badRead
  intro nv member
  rcases List.mem_append.mp member with member | member
  · exact stateInputs nv member
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    all_goals simp [Frame.read,startBinding,endBinding,badLookup,scanCallee,scanState,State.setCell,
      show c.state.nextCell+1 ≠ c.state.nextCell from by omega,
      show bad.cell ≠ c.state.nextCell from by omega,show bad.cell ≠ c.state.nextCell+1 from by omega,
      held,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

variable {a : EntryInput} {c : Config} {slots : StateSlots} {bad : Binding}
  {s : LexState} {start finish available : Nat}

 theorem scan_context (source : Source a c) (tokens : Tokens a c) :
    Context a (scanCallee a c slots bad start finish) := by
  exact template_context (dst0 := "") (dst1 := "") (begin := 0) (finish := 0) (scratch := 0) source tokens

 theorem scan_source (source : Source a c) (tokens : Tokens a c) :
    Source a (scanCallee a c slots bad start finish) := by
  exact template_source (dst0 := "") (dst1 := "") (begin := 0) (finish := 0) (scratch := 0) source tokens

 theorem scan_tokens (source : Source a c) (tokens : Tokens a c) :
    Tokens a (scanCallee a c slots bad start finish) := by
  exact template_tokens (dst0 := "") (dst1 := "") (begin := 0) (finish := 0) (scratch := 0) source tokens

 theorem scan_pool (source : Source a c) (tokens : Tokens a c) (pool : Pool a c) :
    Pool a (scanCallee a c slots bad start finish) := by
  have context := scan_context (slots := slots) (bad := bad) (start := start) (finish := finish) source tokens
  rcases pool.2 with ⟨placement,member,name,binding⟩
  refine ⟨context,placement,member,name,?_⟩
  apply buffer_of_mem (b := ⟨"$threshold","$threshold",.constant,placement.base,309,"u8",false⟩)
    (nodup_of_distinct context.2.1)
  change _ ∈ _ :: _ :: c.frame.buffers.filter (·.role == .constant)
  apply List.mem_cons_of_mem
  apply List.mem_cons_of_mem
  exact List.mem_filter.mpr ⟨Hoare.buffer_member binding,rfl⟩

 theorem scan_ready_entry (ready : ScanReady a c s start finish available) :
    ScanReady a (scanCallee a c slots bad start finish) s start finish available := by
  rcases ready with ⟨source,tokens,pool,bounded,nref,base,ordered,limit,depth,line,
    seen,first,second,nonspace,noncomment,tokenPrefix,credit,room⟩
  exact ⟨scan_source source tokens,scan_tokens source tokens,scan_pool source tokens pool,
    bounded,nref,base,ordered,limit,depth,line,seen,first,second,nonspace,noncomment,tokenPrefix,credit,room⟩


#print axioms scan_entry_inputs
#print axioms scan_ready_entry
end SInline.ScanCallFrame
