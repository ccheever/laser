import SShape.Split.Control.PureReplay
import SShape.Split.Control.Deferred

/-! [inferred] Whole-CFG replay produces an actual located source segment
and a real target boundary. The non-emitting source suffix is consumed by
the common trace induction, including every internal conditional branch.
-- @ref LLP 0002.003#34-producers — compose closed macro semantics with actual source states.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem macro_projection (r : PureReplay) (source : FragmentV1Machine.State) (tail : List Nat)
    (bounds : ∀ offset ∈ tail, 0 < offset ∧ offset < r.sCode.size)
    (followed : follows Certificate.source source.entry.input.imageBase ((0::tail).map (r.start+·)) source) :
    project (((0::tail).map (r.start+·)).map Certificate.source) source = r.tCode.toList := by
  have positive : 0 < r.sCode.size := by have := r.span; have := r.bounds.1; omega
  have allBounds : ∀ index ∈ (0::tail).map (r.start+·), index < 4419 := by
    intro index member
    obtain ⟨offset,inside,rfl⟩ := List.mem_map.mp member
    have small : offset < r.sCode.size := by
      rcases List.mem_cons.mp inside with rfl | remaining
      · exact positive
      · exact (bounds offset remaining).2
    have := r.span
    have := r.bounds.2
    omega
  rw [project_of_follows _ source followed allBounds]
  have silent : ∀ offsets : List Nat, (∀ offset ∈ offsets, 0 < offset ∧ offset < r.sCode.size) →
      (offsets.map (r.start+·)).flatMap emitted = [] := by
    intro offsets
    induction offsets with
    | nil => intro _; rfl
    | cons offset rest ih =>
      intro small
      have current := small offset (List.mem_cons_self ..)
      have emission := region_emission r.start r.sCode.size r.tCode.toList r.emission offset current.2
      have nonzero : offset ≠ 0 := by omega
      simp only [nonzero,↓reduceIte] at emission
      rw [List.map_cons,List.flatMap_cons,emission,List.nil_append]
      exact ih (fun j member => small j (List.mem_cons_of_mem offset member))
  have first := region_emission r.start r.sCode.size r.tCode.toList r.emission 0 positive
  simp only [Nat.add_zero,↓reduceIte] at first
  rw [List.map_cons,List.flatMap_cons,Nat.add_zero,first,silent tail bounds,List.append_nil]

 theorem defer_segment (run : Run) (index : Nat) (source target : FragmentV1Machine.State) (pending : List Instr)
    (indexAt : sourceIndex source = index)
    (located : Word.Located STune.tunedImage (Certificate.source index::pending) source)
    (projected : project (Certificate.source index::pending) source = emitted index)
    (targetLocated : Word.Located shapedImage (emitted index) target)
    (endpoint : Boundary run (Word.execute pending (Word.exec (Certificate.source index) source))
      (Word.execute (emitted index) target)) :
    Word.Located shapedImage (emitted index) target ∧
      Deferred (Boundary run) (Word.exec (Certificate.source index) source) (Word.execute (emitted index) target) := by
  rw [project,indexAt] at projected
  have sizes := congrArg List.length projected
  simp only [List.length_append] at sizes
  have zero : (project pending (Word.exec (Certificate.source index) source)).length = 0 := by omega
  exact ⟨targetLocated,pending,located.2,List.eq_nil_of_length_eq_zero zero,endpoint⟩

 theorem pure_step (r : PureReplay) (run : Run) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run r.start source target) :
    Word.Located shapedImage (emitted r.start) target ∧
      Deferred (Boundary run) (Word.exec (Certificate.source r.start) source) (Word.execute (emitted r.start) target) := by
  obtain ⟨tail,shape,offsetBounds⟩ := r.pathShape (source.machine.x r.src)
  let indices := r.path (source.machine.x r.src)
  let code := indices.map (codeAt r.sCode)
  have indicesShape : indices = 0::tail := shape
  have positive : 0 < r.sCode.size := by have := r.span; have := r.bounds.1; omega
  have allBounds : ∀ offset ∈ indices, offset < r.sCode.size := by
    intro offset member
    rw [indicesShape] at member
    rcases List.mem_cons.mp member with rfl | remaining
    · exact positive
    · exact (offsetBounds offset remaining).2
  have codeEq : code = (indices.map (r.start+·)).map Certificate.source :=
    local_source_code r.sCode r.start r.sCode.size r.sPin indices allBounds
  have firstEq : codeAt r.sCode 0 = Certificate.source r.start := by
    simpa only [Nat.add_zero] using array_lookup r.sCode r.start r.sCode.size Certificate.source r.sPin 0 positive
  have codeHead : code = Certificate.source r.start::tail.map (codeAt r.sCode) := by
    change indices.map (codeAt r.sCode) = _
    rw [indicesShape,List.map_cons,firstEq]
  have sourceBase : source.entry.input.imageBase = run.a.imageBase := by rw [heap.sourceEntry]; rfl
  have targetAt := normal.targetPC
  rw [r.startCoordinate] at targetAt
  have targetBase : target.entry.input.imageBase = run.a.imageBase := by rw [heap.targetEntry,run.entry.canonical]; rfl
  have following := r.sourceFollow source.machine (run.a.imageBase+BitVec.ofNat 64 (4*r.start)) normal.sourcePC
  have sourceFollows := follows_of_local r.sCode r.start Certificate.source run.a.imageBase indices source
    (fun offset member => array_lookup r.sCode r.start r.sCode.size Certificate.source r.sPin offset (allBounds offset member)) following.1
  have sourceLocated : Word.Located STune.tunedImage code source := by
    rw [codeEq]
    apply located_of_follows _ source
    · simpa only [sourceBase] using sourceFollows
    · intro index member
      obtain ⟨offset,inside,rfl⟩ := List.mem_map.mp member
      have small := allBounds offset inside
      have := r.span
      have := r.bounds.2
      omega
  have targetLocated : Word.Located shapedImage r.tCode.toList target := by
    apply linear_target_located r.tCode (point r.start) r.tCode.size r.tPin r.targetBound r.linear target
    rw [targetBase]
    exact targetAt
  have projection : project code source = r.tCode.toList := by
    rw [codeEq,indicesShape]
    apply macro_projection r source tail offsetBounds
    rw [indicesShape] at sourceFollows
    simpa only [sourceBase] using sourceFollows
  have sourceFrames := path_frames r.sWrites r.sCode r.sFrame indices allBounds
  have targetFrames := region_frames r.tWrites r.tCode r.tFrame
  have leftLink := execute_frame_register r.sWrites code sourceFrames source (30 : Fin 31) r.sourceLink
  have rightLink := execute_frame_register r.tWrites r.tCode.toList targetFrames target (30 : Fin 31) r.targetLink
  have nextHeap : Heap run (Word.execute code source) (Word.execute r.tCode.toList target) := by
    apply no_stores_heap run source target heap code r.tCode.toList sourceLocated targetLocated
      (fun instruction member => frame_nonStoring _ _ (sourceFrames instruction member))
      (fun instruction member => frame_nonStoring _ _ (targetFrames instruction member))
    rw [leftLink,rightLink]
    exact heap.link
  have data : Agree (live r.stop) (Word.execute code source).machine (Word.execute r.tCode.toList target).machine := by
    constructor
    · intro q member
      by_cases same : q = r.dst
      · subst q
        rw [execute_machine,execute_machine]
        change (calculate code source.machine).x r.dst = (calculate r.tCode.toList target.machine).x r.dst
        rw [r.sourceValue,r.targetValue,normal.data.1 r.src r.inputLive]
      · have different : q.val ≠ r.dst.val := by intro equal; exact same (Fin.ext equal)
        have checked := List.all_eq_true.mp r.carryCheck q.val member
        simp only [different,↓reduceIte,Bool.and_eq_true,Bool.not_eq_true',List.contains_eq_mem,
          decide_eq_true_eq,decide_eq_false_iff_not] at checked
        rw [execute_frame_register r.sWrites code sourceFrames source q checked.1.2,
          execute_frame_register r.tWrites r.tCode.toList targetFrames target q checked.2]
        exact normal.data.1 q checked.1.1
    · intro member
      exact False.elim (r.flagsDead member)
  have sourcePC : (Word.execute code source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*r.stop) := by
    rw [execute_machine]
    change (calculate code source.machine).pc = _
    rw [following.2,←r.span]
    exact Recipe.advance_add run.a.imageBase r.start r.sCode.size
  have targetPC : (Word.execute r.tCode.toList target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*point r.stop) := by
    rw [Word.execute_machine,Recipe.linear_pc _ target.machine r.linear,Array.length_toList,targetAt,r.targetStop]
    exact Recipe.advance_add run.a.imageBase (point r.start) r.tCode.size
  have endpoint : Boundary run (Word.execute code source) (Word.execute r.tCode.toList target) :=
    ⟨nextHeap,Or.inl ⟨r.stop,r.bounds.2,r.boundary,sourcePC,by rw [r.stopCoordinate]; exact targetPC,data⟩⟩
  have emission : emitted r.start = r.tCode.toList := by
    simpa only [Nat.add_zero,↓reduceIte] using region_emission r.start r.sCode.size r.tCode.toList r.emission 0 positive
  have indexAt := sourceIndex_of_pc source r.start normal.bound (by rw [sourceBase]; exact normal.sourcePC)
  apply defer_segment run r.start source target (tail.map (codeAt r.sCode)) indexAt
  · rw [←codeHead]
    exact sourceLocated
  · rw [←codeHead,projection,emission]
  · rw [emission]
    exact targetLocated
  · rw [emission]
    rw [codeHead] at endpoint
    exact endpoint

end SShape.Split.Control
