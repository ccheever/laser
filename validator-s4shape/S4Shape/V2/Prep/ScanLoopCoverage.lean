import S4Shape.V2.Prep.ScanCoverage

-- @ref LLP 0002.003#118-s4-the-route — prove outer scan coverage once by replaying S3's decreasing loop, over independently covered lexical routes.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
variable {accept : Config → Prop}

 def RoutingCovered (accept : Config → Prop) (a : EntryInput) (select : Nat → Prop)
    (initial : LexState) (start finish available : Nat) : Prop :=
  ∀ c current cursor rest,
    BodyReady a initial current start finish cursor available rest c →
    select (byteAt a c.state.mem cursor) →
    ∃ t, Path accept a initial start finish {c with todo := .stmt body :: c.todo} t ∧
      (Failure a initial start finish available t ∨ Advanced a initial start finish cursor available rest t)

 def CommentCovered (accept : Config → Prop) (a : EntryInput) (initial : LexState) (start finish available : Nat) : Prop :=
  ∀ c current cursor rest,
    LiveFrame LaserFragment.fn_934 c → ScanInvariant a c initial current start finish cursor available →
    Inputs c [("end@1289",u64 finish)] → cursor < finish →
    c.state.mem (a.source+BitVec.ofNat 64 cursor) = 47 →
    c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47 →
    c.todo = marker finish cursor rest →
    ∃ t n, Steps lexerS3 n {c with todo := .stmt body :: c.todo} t ∧
      AccessSafe lexerS3 a n {c with todo := .stmt body :: c.todo} ∧
      ImmutablePreserved lexerS3 a c.state.mem t.state.mem ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("end@1289",u64 finish)] ∧ t.todo = rest ∧
      Covers accept n {c with todo := .stmt body :: c.todo}

theorem loop_covered (a : EntryInput) (ordinary : ∀ point, ¬ Relevant point → accept point)
    (before : Config) (initial : LexState) (start finish available : Nat)
    (comments : CommentCovered accept a initial start finish available)
    (ident : RoutingCovered accept a IdentifierPunctuation initial start finish available)
    (decimal : RoutingCovered accept a (fun byte => digitByte byte = true) initial start finish available)
    (quoted : RoutingCovered accept a QuotedColor initial start finish available)
    (tail : List Task) :
    ∀ h, Inv a before initial start finish available tail h →
      ∃ t, Path accept a initial start finish h.c t ∧ Done a before initial start finish available t := by
  suffices ∀ rank h, finish-h.cursor = rank → Inv a before initial start finish available tail h →
      ∃ t, Path accept a initial start finish h.c t ∧ Done a before initial start finish available t by
    intro h inv; exact this _ h rfl inv
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq inv
    rcases inv with ⟨live,scan,flags,endRead,todo,decrease,effect,seed⟩
    let rest := .stmt (.ret [.lit (u32 0)]) :: tail
    obtain ⟨p,admitted,pInv,pEnd,pTodo⟩ := loop_admission a { h.c with todo := rest }
      initial h.current start finish h.cursor available h.previous live.shape live.distinct scan endRead decrease
    have admitted' : CoreRules.ReadPath lexerS3 a scanReadonly h.c p := by
      change CoreRules.ReadPath lexerS3 a scanReadonly { h.c with todo := headTasks h.previous rest } p at admitted
      rw [Split.restore_todo todo] at admitted
      exact admitted
    have headPath : Path accept a initial start finish h.c p :=
      Path.of_read ordinary live (by simpa only [scan_readonly] using admitted')
    have pLive := Split.live_after live headPath.effect
    have pEffect := effect.trans headPath.effect
    have pSeed := seed_preserved seed scan.1 scan.2.2.2.2.2.2.1 headPath.immutable
    by_cases inside : h.cursor < finish
    · have pTodo' : p.todo = .stmt body :: marker finish h.cursor rest := by
        simpa only [inside,↓reduceIte,marker] using pTodo
      let c := { p with todo := marker finish h.cursor rest }
      have cLive : LiveFrame LaserFragment.fn_934 c := Split.live_todo pLive _
      have pRestore := Split.restore_todo pTodo'
      have recurse : ∀ t, Path accept a initial start finish p t →
          Advanced a initial start finish h.cursor available rest t →
          ∃ u, Path accept a initial start finish h.c u ∧ Done a before initial start finish available u := by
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
        have path' : CoreRules.ReadPath lexerS3 a scanReadonly p t := by
          change CoreRules.ReadPath lexerS3 a scanReadonly { p with todo := .stmt body :: marker finish h.cursor rest } t at path
          rwa [pRestore] at path
        have step : Path accept a initial start finish p t :=
          Path.of_read ordinary pLive (by simpa only [scan_readonly] using path')
        apply recurse t step
        exact ⟨h.current,h.cursor+1,tInv,
          scan_header_flags_whitespace a p initial h.current start h.cursor flags pSeed.2.2.1 space,
          tEnd,tTodo,by omega⟩
      · by_cases comment : byteAt a p.state.mem h.cursor = 47 ∧ byteAt a p.state.mem (h.cursor+1) = 47
        · have slash : c.state.mem (a.source+BitVec.ofNat 64 h.cursor) = 47 := by
            apply BitVec.eq_of_toNat_eq; exact comment.1
          have nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (h.cursor+1)) = 47 := by
            apply BitVec.eq_of_toNat_eq; exact comment.2
          obtain ⟨t,n,path,safe,immutable,tLive,tInv,tEffect,tEnd,tTodo,covered⟩ :=
            comments c h.current h.cursor rest
              cLive pInv pEnd inside slash nextSlash rfl
          have step : Path accept a initial start finish p t := by
            refine ⟨n,?_,?_,immutable,?_,?_⟩
            · change Steps lexerS3 n { p with todo := .stmt body :: marker finish h.cursor rest } t at path
              rwa [pRestore] at path
            · change AccessSafe lexerS3 a n { p with todo := .stmt body :: marker finish h.cursor rest } at safe
              rwa [pRestore] at safe
            · exact (tEffect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
            · change Covers accept n {p with todo := .stmt body :: marker finish h.cursor rest} at covered
              rwa [pRestore] at covered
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
          have result : (∃ t, Path accept a initial start finish {c with todo := .stmt body :: c.todo} t ∧
              (Failure a initial start finish available t ∨ Advanced a initial start finish h.cursor available rest t)) := by
            by_cases digit : digitByte (byteAt a c.state.mem h.cursor) = true
            · exact decimal c h.current h.cursor rest ready digit
            · by_cases quote : QuotedColor (byteAt a c.state.mem h.cursor)
              · exact quoted c h.current h.cursor rest ready quote
              · apply ident c h.current h.cursor rest ready
                exact ⟨Bool.eq_false_iff.mpr digit,fun h => quote (Or.inl h),
                  fun h => quote (Or.inr (Or.inl h)),fun h => quote (Or.inr (Or.inr h))⟩
          obtain ⟨t,path,result⟩ := result
          have step : Path accept a initial start finish p t := by
            change Path accept a initial start finish { p with todo := .stmt body :: marker finish h.cursor rest } t at path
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


#print axioms loop_covered
end S4Shape.Callee.ScanCoverage
