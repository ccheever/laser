import Validator.Showcase.LexerCore.ScanSplit.Contracts
import Validator.Showcase.LexerCore.CommentExit

/-!+[inferred] Complete outer induction, parameterized by independent route proofs.
All loop checks, whitespace/comment exits, early returns and accumulated effects
are composed here, outside the deferred routing files.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — well-founded composition of exact source transitions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare Hoare.CoreRules Scan
variable {a : EntryInput} {c t : Config} {initial : LexState} {start finish : Nat}
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem zero32 : u32 0 = .bits .w32 0 := by decide

def Seed (a : EntryInput) (c : Config) (initial : LexState) (start finish : Nat) : Prop :=
  (initial.depth ≤ start ∧ initial.base ≤ start) ∧ start < finish ∧
  spaceByte (byteAt a c.state.mem start) = false ∧
  ¬(byteAt a c.state.mem start = 47 ∧ byteAt a c.state.mem (start+1) = 47)

theorem source_byte_eq (src : Source a c)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (i : Nat) (bound : i < a.n+64) : byteAt a t.state.mem i = byteAt a c.state.mem i := by
  exact congrArg BitVec.toNat (immutable_offset immutable (sourceRegion_member a) rfl
    (source_nowrap src) bound)

theorem seed_preserved (seed : Seed a c initial start finish) (src : Source a c)
    (finishBound : finish ≤ a.n)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) :
    Seed a t initial start finish := by
  have first := source_byte_eq src immutable start (by obtain ⟨_,h,_,_⟩ := seed; omega)
  have second := source_byte_eq src immutable (start+1) (by obtain ⟨_,h,_,_⟩ := seed; omega)
  simpa only [Seed,first,second] using seed

structure Head where
  c : Config
  current : LexState
  cursor : Nat
  previous : Option (List Nat)

def Inv (a : EntryInput) (before : Config) (initial : LexState)
    (start finish available : Nat) (tail : List Task) (h : Head) : Prop :=
  LiveFrame LaserFragment.fn_934 h.c ∧
  ScanInvariant a h.c initial h.current start finish h.cursor available ∧
  ScanHeaderFlags initial h.current start h.cursor ∧
  Inputs h.c [("end@1289",u64 finish)] ∧
  h.c.todo = headTasks h.previous (.stmt (.ret [.lit (u32 0)]) :: tail) ∧
  (h.previous = none ∨ ∃ old, h.previous = some [old] ∧ finish-h.cursor < old) ∧
  Effect LaserFragment.fn_934 before h.c (scanWrites a initial start finish) scanMutable ∧
  Seed a h.c initial start finish

def Done (a : EntryInput) (before : Config) (initial : LexState)
    (start finish available : Nat) (t : Config) : Prop :=
  ∃ vs es rest, ScanReturned a before initial start finish available vs t ∧
    t.todo = .stmt (.ret es) :: rest ∧ evalList t.frame t.state es = .ok vs

theorem loop_assembled (a : EntryInput) (helpers : HelperSummaries a)
    (ident : RoutingCorrect a IdentifierPunctuation)
    (decimal : RoutingCorrect a (fun byte => digitByte byte = true))
    (quoted : RoutingCorrect a QuotedColor)
    (before : Config) (initial : LexState) (start finish available : Nat) (tail : List Task) :
    ∀ h, Inv a before initial start finish available tail h →
      ∃ t, Path a initial start finish h.c t ∧ Done a before initial start finish available t := by
  suffices ∀ rank h, finish-h.cursor = rank → Inv a before initial start finish available tail h →
      ∃ t, Path a initial start finish h.c t ∧ Done a before initial start finish available t by
    intro h inv; exact this _ h rfl inv
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq inv
    rcases inv with ⟨live,scan,flags,endRead,todo,decrease,effect,seed⟩
    let rest := .stmt (.ret [.lit (u32 0)]) :: tail
    obtain ⟨p,admitted,pInv,pEnd,pTodo⟩ := loop_admission a { h.c with todo := rest }
      initial h.current start finish h.cursor available h.previous live.shape live.distinct scan endRead decrease
    have admitted' : ReadPath lexerS3 a scanReadonly h.c p := by
      change ReadPath lexerS3 a scanReadonly { h.c with todo := headTasks h.previous rest } p at admitted
      rw [Split.restore_todo todo] at admitted
      exact admitted
    have headPath : Path a initial start finish h.c p :=
      Split.Path.of_read live (by simpa only [scan_readonly] using admitted')
    have pLive := Split.live_after live headPath.effect
    have pEffect := effect.trans headPath.effect
    have pSeed := seed_preserved seed scan.1 scan.2.2.2.2.2.2.1 headPath.immutable
    by_cases inside : h.cursor < finish
    · have pTodo' : p.todo = .stmt body :: marker finish h.cursor rest := by
        simpa only [inside,↓reduceIte,marker] using pTodo
      let c := { p with todo := marker finish h.cursor rest }
      have cLive : LiveFrame LaserFragment.fn_934 c := Split.live_todo pLive _
      have pRestore := Split.restore_todo pTodo'
      have recurse : ∀ t, Path a initial start finish p t →
          Advanced a initial start finish h.cursor available rest t →
          ∃ u, Path a initial start finish h.c u ∧ Done a before initial start finish available u := by
        intro t step advanced
        rcases advanced with ⟨current,next,tInv,tFlags,tEnd,tTodo,advance⟩
        have nextBound : next ≤ finish := tInv.2.2.2.2.2.1
        have smaller : finish-next < rank := by omega
        let nextHead : Head := ⟨t,current,next,some [finish-h.cursor]⟩
        have nextInv : Inv a before initial start finish available tail nextHead :=
          ⟨Split.live_after pLive step.effect,tInv,tFlags,tEnd,tTodo,
            Or.inr ⟨finish-h.cursor,rfl,by change finish-next < finish-h.cursor; omega⟩,pEffect.trans step.effect,
            seed_preserved pSeed pInv.1 pInv.2.2.2.2.2.2.1 step.immutable⟩
        obtain ⟨u,path,done⟩ := ih (finish-next) smaller nextHead rfl nextInv
        exact ⟨u,headPath.trans (step.trans path),done⟩
      by_cases space : spaceByte (byteAt a p.state.mem h.cursor) = true
      · obtain ⟨t,path,frame,tInv,tEnd,tTodo,smaller⟩ := whitespace_back_edge a c initial h.current
          start finish h.cursor available rest cLive.shape cLive.distinct pInv pEnd inside space rfl
        have path' : ReadPath lexerS3 a scanReadonly p t := by
          change ReadPath lexerS3 a scanReadonly { p with todo := .stmt body :: marker finish h.cursor rest } t at path
          rwa [pRestore] at path
        have step : Path a initial start finish p t :=
          Split.Path.of_read pLive (by simpa only [scan_readonly] using path')
        apply recurse t step
        exact ⟨h.current,h.cursor+1,tInv,
          scan_header_flags_whitespace a p initial h.current start h.cursor flags pSeed.2.2.1 space,
          tEnd,tTodo,by omega⟩
      · by_cases comment : byteAt a p.state.mem h.cursor = 47 ∧ byteAt a p.state.mem (h.cursor+1) = 47
        · have slash : c.state.mem (a.source+BitVec.ofNat 64 h.cursor) = 47 := by
            apply BitVec.eq_of_toNat_eq; exact comment.1
          have nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (h.cursor+1)) = 47 := by
            apply BitVec.eq_of_toNat_eq; exact comment.2
          obtain ⟨t,n,path,safe,immutable,tLive,tInv,tEffect,tEnd,tTodo⟩ :=
            Comment.body_exit a helpers c initial h.current start finish h.cursor available rest
              cLive pInv pEnd inside slash nextSlash rfl
          have step : Path a initial start finish p t := by
            refine ⟨n,?_,?_,immutable,?_⟩
            · change Steps lexerS3 n { p with todo := .stmt body :: marker finish h.cursor rest } t at path
              rwa [pRestore] at path
            · change AccessSafe lexerS3 a n { p with todo := .stmt body :: marker finish h.cursor rest } at safe
              rwa [pRestore] at safe
            · exact (tEffect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
          have tSeed := seed_preserved pSeed pInv.1 pInv.2.2.2.2.2.2.1 immutable
          have same0 := source_byte_eq pInv.1 immutable h.cursor (by have := pInv.2.2.2.2.2.2.1; omega)
          have same1 := source_byte_eq pInv.1 immutable (h.cursor+1) (by have := pInv.2.2.2.2.2.2.1; omega)
          have seen := scan_success_has_token a t initial h.current start finish h.cursor flags
            tSeed.2.1 tSeed.2.2.2 (Or.inr (by simpa only [same0,same1] using comment))
          refine ⟨t,headPath.trans step,[u32 0],[.lit (u32 0)],tail,?_,tTodo,rfl⟩
          exact scan_returned_of_invariant a before t initial h.current start finish h.cursor available 0
            tInv flags.1 (Or.inl rfl) (fun _ => seen) (pEffect.trans step.effect)
        · have ready : BodyReady a initial h.current start finish h.cursor available rest c :=
            ⟨cLive,pInv,flags,pSeed.1,pEnd,inside,Bool.eq_false_iff.mpr space,comment,rfl⟩
          have result : BodyResult a initial start finish h.cursor available rest c := by
            by_cases digit : digitByte (byteAt a c.state.mem h.cursor) = true
            · exact decimal c initial h.current start finish h.cursor available rest ready digit
            · by_cases quote : QuotedColor (byteAt a c.state.mem h.cursor)
              · exact quoted c initial h.current start finish h.cursor available rest ready quote
              · apply ident c initial h.current start finish h.cursor available rest ready
                exact ⟨Bool.eq_false_iff.mpr digit,fun h => quote (Or.inl h),
                  fun h => quote (Or.inr (Or.inl h)),fun h => quote (Or.inr (Or.inr h))⟩
          obtain ⟨t,path,result⟩ := result
          have step : Path a initial start finish p t := by
            change Path a initial start finish { p with todo := .stmt body :: marker finish h.cursor rest } t at path
            rwa [pRestore] at path
          rcases result with failed | advanced
          · rcases failed with ⟨current,cursor,code,es,remaining,tInv,tFlags,lower,upper,pending,values⟩
            refine ⟨t,headPath.trans step,[u32 code],es,remaining,?_,pending,values⟩
            apply scan_returned_of_invariant a before t initial current start finish cursor available code
              tInv tFlags (Or.inr ⟨lower,upper⟩) _ (pEffect.trans step.effect)
            intro zero; omega
          · exact recurse t step advanced
    · have finished : h.cursor = finish := by have := scan.2.2.2.2.2.1; omega
      have pTodo' : p.todo = rest := by simpa only [inside,↓reduceIte] using pTodo
      have seen := scan_success_has_token a p initial h.current start finish h.cursor flags
        pSeed.2.1 pSeed.2.2.2 (Or.inl finished)
      refine ⟨p,headPath,[u32 0],[.lit (u32 0)],tail,?_,pTodo',rfl⟩
      exact scan_returned_of_invariant a before p initial h.current start finish h.cursor available 0
        pInv flags.1 (Or.inl rfl) (fun _ => seen) pEffect

theorem scan_line_of_routes (a : EntryInput) (helpers : HelperSummaries a)
    (ident : RoutingCorrect a IdentifierPunctuation)
    (decimal : RoutingCorrect a (fun byte => digitByte byte = true))
    (quoted : RoutingCorrect a QuotedColor) : scan_line_contract a := by
  intro before initial start finish available fn lookup
  have fnEq : fn = LaserFragment.fn_934 := by
    have frozen : lexerS3.function "scan_line" = .ok LaserFragment.fn_934 := by rfl
    rw [frozen] at lookup
    exact Except.ok.inj lookup.symm
  subst fn
  apply Checked.triple
  intro c pre
  rcases pre with ⟨function,entryReady,ready,inputs⟩
  rcases entryReady with ⟨same,frameReady⟩
  subst c
  let ret : Stmt := .ret [.lit (u32 0)]
  let rest : Stmt := .seq outer ret
  let entry := { before with todo := .stmt rest :: before.todo }
  obtain ⟨t,init,frame,localEffect,tInv⟩ := initialization_checked a entry initial start finish available
    frameReady ready inputs
  have callers : t.callers = before.callers := by cases init.segment <;> assumption
  have initEffect : Effect LaserFragment.fn_934 before t (scanWrites a initial start finish) scanMutable :=
    ((effect_of_local frameReady.live frame callers localEffect).weaken
      (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have tLive := Split.live_after frameReady.live initEffect
  have tEnd : Inputs t [("end@1289",u64 finish)] := by
    intro nv member
    have eq : nv = ("end@1289",u64 finish) := List.mem_singleton.mp member
    subst nv
    exact (initEffect.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames])
      (by simp [scanMutable])).trans (inputs ("end@1289",u64 finish) (by simp))
  let head := { t with todo := headTasks none (.stmt ret :: before.todo) }
  have enter : step lexerS3 { t with todo := .stmt rest :: before.todo } =
      .next { t with todo := .stmt outer :: .stmt ret :: before.todo } := rfl
  have source := ready.1
  have seed : Seed a before initial start finish := by
    rcases ready with ⟨_,_,_,_,_,baseBound,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
    exact ⟨⟨depth,baseBound⟩,nonempty,nonspace,noncomment⟩
  have headSeed : Seed a head initial start finish :=
    seed_preserved seed source tInv.2.2.2.2.2.2.1 init.immutable
  let h : Head := ⟨head,initial,start,none⟩
  have headInv : Inv a before initial start finish available before.todo h :=
    ⟨Split.live_todo tLive _,tInv,scan_header_flags_initial ready,tEnd,rfl,Or.inl rfl,initEffect,headSeed⟩
  obtain ⟨u,path,vs,es,remaining,returned,pending,values⟩ :=
    loop_assembled a helpers ident decimal quoted before initial start finish available before.todo h headInv
  have bodyPath : Steps lexerS3 (1+(init.count+(1+(1+path.count))))
      { before with todo := .stmt LaserFragment.fn_934.body :: before.todo } u := by
    have initTodo : t.todo = .stmt rest :: before.todo := by cases init.segment <;> assumption
    have initPath := init.segment.path
    have enter' : step lexerS3 t = .next { t with todo := .stmt outer :: .stmt ret :: before.todo } := by
      rwa [Split.restore_todo initTodo] at enter
    have seqStep := step_seq lexerS3 before initialization rest
    have loopStep : step lexerS3 { t with todo := .stmt outer :: .stmt ret :: before.todo } =
        .next head := rfl
    have chain := (Steps.single seqStep).trans (initPath.trans
      ((Steps.single enter').trans ((Steps.single loopStep).trans path.steps)))
    simpa only [body_shape,Nat.add_assoc,rest,outer,ret,zero32] using chain
  have bodySafe : AccessSafe lexerS3 a (1+(init.count+(1+(1+path.count))))
      { before with todo := .stmt LaserFragment.fn_934.body :: before.todo } := by
    have initTodo : t.todo = .stmt rest :: before.todo := by cases init.segment <;> assumption
    have enter' : step lexerS3 t = .next { t with todo := .stmt outer :: .stmt ret :: before.todo } := by
      rwa [Split.restore_todo initTodo] at enter
    have loopStep : step lexerS3 { t with todo := .stmt outer :: .stmt ret :: before.todo } =
        .next head := rfl
    have enterSafe : AccessSafe lexerS3 a 1 t := by
      rw [AccessSafe,enter']; exact ⟨Or.inl rfl,trivial⟩
    have loopSafe : AccessSafe lexerS3 a 1
        { t with todo := .stmt outer :: .stmt ret :: before.todo } := by
      rw [AccessSafe,loopStep]; exact ⟨Or.inl rfl,trivial⟩
    have restSafe := access_safe_append (.single enter') enterSafe
      (access_safe_append (.single loopStep) loopSafe path.safe)
    have allSafe := access_safe_append init.segment.path init.safe restSafe
    change AccessSafe lexerS3 a (1+(init.count+(1+(1+path.count))))
      { before with todo := .stmt LaserFragment.fn_934.body :: before.todo }
    rw [Nat.add_comm 1 (init.count+(1+(1+path.count))),body_shape,AccessSafe,step_seq]
    exact ⟨Or.inl rfl,allSafe⟩
  refine ⟨.returned,vs,u,⟨_,.returned bodyPath pending (path.effect.2.1.trans callers) values,
    bodySafe,immutable_trans init.immutable path.immutable⟩,returned⟩

end Validator.Showcase.FragmentV1.Lexer.ScanSplit
