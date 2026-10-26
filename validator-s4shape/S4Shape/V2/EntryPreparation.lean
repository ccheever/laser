import S4Shape.V2.EntryAllocation
import S4Shape.V2.EntryShape
import S4Shape.V2.Boundary
import Validator.Showcase.LexerCore.RootInit.EntryFacts

-- @ref LLP 0002.003#118-s4-the-route — prepare either root from the same two scalar values and caller descriptors; private cells remain fresh.
namespace S4Shape.V2.EntryProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Lower.FragmentV1.Simulation.Boundary
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure RootPrepared (fn : Function) (a : EntryInput) (m : Mem) (c : Config) : Prop where
  ready : FrameReady fn c
  bindings : ∀ b ∈ c.frame.bindings, c.frame.binding b.decl.name = .ok b
  buffers : c.frame.buffers = entryBuffers lexerS3 a
  memory : c.state.mem = m
  initialized : c.state.initialized = entryInitialized lexerS3 a
  callers : c.callers = []
  inputs : Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]

theorem prepared_start (p : Program) (fn : Function) (name : Name)
    (lookup : p.function name = .ok fn)
    (params : fn.params = LaserFragment.fn_935.params)
    (unique : distinct (fn.locals.map (·.name)) = true)
    (localsValid : fn.locals.all (·.ty.valid) = true)
    (resultsValid : fn.results.all Ty.valid = true)
    (local0 : fn.locals.find? (·.name == "n@4773") = some LaserFragment.fn_935.locals[0])
    (local1 : fn.locals.find? (·.name == "tok_cap@4807") = some LaserFragment.fn_935.locals[1])
    (a : EntryInput) (m : Mem) :
    ∃ c, start p name [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]
      (entryBuffers lexerS3 a) m (entryInitialized lexerS3 a) = .ok c ∧ RootPrepared fn a m c := by
  let initial : State := {mem := m, initialized := entryInitialized lexerS3 a}
  let frame : Frame := ⟨fn.name,allocatedBindings 0 fn.locals,entryBuffers lexerS3 a,fn.results⟩
  have allocated := allocate_frame_eq fn initial unique localsValid resultsValid
  have projections := allocateFrame_shape fn initial _ _ allocated
  have declarations : frame.bindings.map (·.decl) = fn.locals := projections.2.1
  have cells : frame.bindings.map (·.cell) = List.range fn.locals.length := by
    simpa only [initial,List.range_eq_range'] using projections.2.2.2.2.1
  have distinctCells : Hoare.CellDistinct frame := by
    unfold Hoare.CellDistinct
    rw [cells]
    exact List.nodup_range
  have rootFacts := allocated_roots fn.locals
  have bounds : ∀ b ∈ frame.bindings, b.cell < fn.locals.length ∧ b.root < fn.locals.length := by
    intro b member
    have hc : b.cell ∈ List.range fn.locals.length := by
      rw [← cells]
      exact List.mem_map.mpr ⟨b,member,rfl⟩
    exact ⟨List.mem_range.mp hc,rootFacts.1 b member⟩
  obtain ⟨b0,lookup0,decl0⟩ := Hoare.binding_of_decl declarations local0
  obtain ⟨b1,lookup1,decl1⟩ := Hoare.binding_of_decl declarations local1
  have typed0 : b0.decl.ty.accepts (u64 a.n) = true := by rw [decl0]; rfl
  have typed1 : b1.decl.ty.accepts (u64 a.tokenCapacity) = true := by rw [decl1]; rfl
  let state := (({ initial with nextCell := fn.locals.length }).setCell b0.cell (u64 a.n)).setCell b1.cell (u64 a.tokenCapacity)
  let c : Config := ⟨state,frame,[.stmt fn.body],[]⟩
  have ready : FrameReady fn c := ready_two fn frame a m b0 b1 rfl rfl declarations
    distinctCells bounds rootFacts.2 (by rw [params]; rfl) lookup0 lookup1 typed0 typed1
  have read0 : frame.read state "n@4773" = .ok (u64 a.n) := by
    rw [Hoare.read_setCell_other distinctCells lookup1 (by decide)]
    exact Hoare.read_setCell_same lookup0
  have read1 : frame.read state "tok_cap@4807" = .ok (u64 a.tokenCapacity) := Hoare.read_setCell_same lookup1
  have buffersDistinct : distinct ((entryBuffers lexerS3 a).map (·.name)) = true :=
    Hoare.nodup_distinct (entryStart_distinct_buffers lexerS3 a m _ (Validator.S3.entry_start a m))
  refine ⟨c,?_,ready,?_,rfl,rfl,rfl,rfl,?_⟩
  · unfold start
    rw [lookup]
    have inputsDistinct : distinct (([("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] :
        List (Name × Value)).map Prod.fst) = true := rfl
    simp only [inputsDistinct,buffersDistinct,Bool.not_true,Bool.false_or,Bool.false_eq_true,↓reduceIte,Bind.bind,Except.bind]
    rw [allocated]
    simp only [show initial.nextCell = 0 from rfl,Nat.zero_add,Bind.bind,Except.bind]
    change (do
      let s ← ([("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] : List (Name × Value)).foldlM
        (fun s (n,v) => frame.write s n v) {initial with nextCell := fn.locals.length}
      for param in fn.params do
        match param with
        | .value n => discard (frame.read s n)
        | .inout ns => for n in ns do discard (frame.read s n)
        | .buffer spec =>
          let b ← frame.buffer spec.name
          if b.layout != spec.layout || b.writable != spec.writable then throw "entry buffer mode/layout"
      pure ({state := s,frame,todo := [.stmt fn.body]} : Config)) = .ok c
    have writes : frame.write {initial with nextCell := fn.locals.length} "n@4773" (u64 a.n) =
        .ok (({initial with nextCell := fn.locals.length}).setCell b0.cell (u64 a.n)) := by
      simp [Frame.write,lookup0,typed0,Bind.bind,Except.bind,Pure.pure,Except.pure]
    have writes1 : frame.write (({initial with nextCell := fn.locals.length}).setCell b0.cell (u64 a.n))
        "tok_cap@4807" (u64 a.tokenCapacity) = .ok state := by
      simp [Frame.write,lookup1,typed1,Bind.bind,Except.bind,Pure.pure,Except.pure,state]
    simp only [List.foldlM,writes,writes1,Bind.bind,Except.bind,Pure.pure,Except.pure]
    have actualParams : fn.params = [.buffer ⟨"b","u8",false⟩,.value "n@4773",
        .buffer ⟨"toks","Token",true⟩,.value "tok_cap@4807",
        .buffer ⟨"refs","Refusal",true⟩,.buffer ⟨"levels","Level",true⟩,
        .buffer ⟨"saved","Level",true⟩] := params.trans rfl
    rw [actualParams]
    have bn : frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ := rfl
    have bt : frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩ := rfl
    have br : frame.buffer "refs" = .ok ⟨"refs","refs",.refusals,a.refusals,20,"Refusal",true⟩ := rfl
    have bl : frame.buffer "levels" = .ok ⟨"levels","levels",.levels,a.scratch,5793,"Level",true⟩ := rfl
    have bs : frame.buffer "saved" = .ok ⟨"saved","saved",.saved,savedBase a,5793,"Level",true⟩ := rfl
    simp only [List.forIn_cons,List.forIn_nil,bn,bt,br,bl,bs,read0,read1,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  · apply binding_exact
    have names : frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
      rw [← declarations,List.map_map]
      rfl
    rw [names]
    exact Hoare.distinct_nodup unique
  · intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact read0
    · have eq : nv = ("tok_cap@4807",u64 a.tokenCapacity) := by simpa using member
      subst nv
      exact read1

theorem root_params : shapeRoot.params = LaserFragment.fn_935.params := by
  simp only [shapeRoot,S4Shape.shapeRoot,scan_params]

theorem root_results : shapeRoot.results = LaserFragment.fn_935.results := by
  simp only [shapeRoot,S4Shape.shapeRoot,scan_results]

theorem root_locals_sublist : shapeRoot.locals.Sublist LaserFragment.fn_935.locals :=
  (scan_locals_sublist _).trans (scan_locals_sublist _)

theorem root_local (name : Name) (member : Param.value name ∈ LaserFragment.fn_935.params) :
    shapeRoot.locals.find? (·.name == name) = LaserFragment.fn_935.locals.find? (·.name == name) := by
  change (Rewrite.scanLocals (Rewrite.scanLocals LaserFragment.fn_935)).locals.find? _ = _
  rw [scan_lookup_value _ _ (by simpa only [scan_params] using member),scan_lookup_value _ _ member]

theorem root_local_checks : distinct (shapeRoot.locals.map (·.name)) = true ∧
    shapeRoot.locals.all (·.ty.valid) = true ∧ shapeRoot.results.all Ty.valid = true := by
  refine ⟨Hoare.nodup_distinct ?_,List.all_eq_true.mpr ?_,?_⟩
  · exact (root_locals_sublist.map (·.name)).nodup (Hoare.distinct_nodup (by decide))
  · intro decl member
    exact List.all_eq_true.mp (by decide : LaserFragment.fn_935.locals.all (·.ty.valid) = true)
      decl (root_locals_sublist.subset member)
  · rw [root_results]
    decide

#print axioms prepared_start
#print axioms root_local_checks
end S4Shape.V2.EntryProof
