import S4Shape.V2.ScanMemory.RouteReplay

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's whitespace/comment executions and ask only for the actual literal target prefixes.
namespace S4Shape.V2.ScanMemory.RouteReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint Path Returned Sync Header)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

/-- Exact shape of the target whitespace prefix exported by the progress lane.
It has no paired source-execution or whole scan-memory premise. -/
def TargetWhitespace : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o),
    ScanProgress.White (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) →
    ∃ v, Path shapeProgram o.av b.variant v ∧ v.frame = b.variant.frame ∧
      ReadEffect (LaserFragment.fn_934.params.flatMap paramNames) b.variant.frame b.variant.state v.state ∧
      Inputs v [("i@1393",u64 (b.cursor+1))] ∧
      v.todo = ScanProgress.headTasks (some [o.finish-b.cursor]) (ScanProgress.variantTail o)

def TargetComment : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o),
    ScanProgress.Comment (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) →
    ∃ v, Path shapeProgram o.av b.variant v ∧ Returned v ∧
      Effect shapeScan b.variant v (fun _ => False)

theorem whitespace_of_target (target : TargetWhitespace) : Route ScanProgress.White := by
  intro o b white
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)}
  obtain ⟨f,readF,frameF,inv,endF,todoF,decrease⟩ := Scan.whitespace_back_edge o.af c o.initial b.current
    o.start o.finish b.cursor o.available (ScanProgress.frozenTail o)
    b.sync.frozenLive.shape b.sync.frozenLive.distinct b.sync.frozenInv b.sync.endRead b.inside white rfl
  obtain ⟨v,pathV,frameV,readV,cursorV,todoV⟩ := target o b white
  change ReadPath lexerS3 o.af Scan.scanReadonly
    {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} f at readF
  rw [Split.restore_todo b.frozenTodo] at readF
  obtain ⟨n,stepsF,safeF,immutableF,_,callersF,effF⟩ := readF
  have roF : ReadEffect (LaserFragment.fn_934.params.flatMap paramNames)
      b.frozen.frame b.frozen.state f.state := by simpa only [Scan.scan_readonly] using effF
  have roV : ReadEffect (shapeScan.params.flatMap paramNames)
      b.variant.frame b.variant.state v.state := by simpa only [ScanProgress.params_eq] using readV
  have effectF : Effect LaserFragment.fn_934 b.frozen f (fun _ => False) :=
    effect_of_read b.sync.frozenLive frameF callersF roF
  have effectV : Effect shapeScan b.variant v (fun _ => False) :=
    effect_of_read b.sync.variantLive frameV pathV.callers roV
  have nonspace : spaceByte (byteAt o.af b.frozen.state.mem o.start) = false := by
    have seed : ScanSplit.Seed o.af o.frozen o.initial o.start o.finish := by
      rcases o.ready with ⟨_,_,_,_,_,base,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
      exact ⟨⟨depth,base⟩,nonempty,nonspace,noncomment⟩
    exact (ScanSplit.seed_preserved seed o.ready.1 b.sync.finish_bound b.sync.frozenImmutable).2.2.1
  have flags := scan_header_flags_whitespace o.af b.frozen o.initial b.current o.start b.cursor
    b.sync.flags nonspace white
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      f.frame.read f.state name = v.frame.read v.state name := by
    intro name member
    rw [frameF,frameV]
    exact (roF.1.2.2.2.2.2 name member).trans
      ((b.sync.formals name member).trans (readV.1.2.2.2.2.2 name member).symm)
  have memory : PublicEqual (Public o.af) f v := by
    intro addr member
    obtain ⟨mem,init⟩ := b.sync.memory addr member
    exact ⟨(congrFun roF.1.2.1 addr).trans (mem.trans (congrFun readV.1.2.1 addr).symm),
      (congrFun roF.1.2.2.1 addr).trans (init.trans (congrFun readV.1.2.2.1 addr).symm)⟩
  have memV : v.state.mem = b.variant.state.mem := readV.1.2.1
  have initV : v.state.initialized = b.variant.state.initialized := readV.1.2.2.1
  have sync : Sync o f v b.current (b.cursor+1) :=
    ⟨Split.live_after b.sync.frozenLive effectF,Split.live_after b.sync.variantLive effectV,
      inv,flags,endF,frameF.trans b.sync.frozenFrame,frameV.trans b.sync.variantFrame,
      callersF.trans b.sync.frozenCallers,pathV.callers.trans b.sync.variantCallers,
      formals,cursorV,memory,
      b.sync.frozenEffect.trans ((effectF.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      b.sync.variantEffect.trans ((effectV.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      immutable_trans b.sync.frozenImmutable immutableF,
      immutable_trans b.sync.variantImmutable pathV.immutable,
      by rw [memV]; exact b.sync.contract,
      by simpa only [PoolsReady,frameV,memV,initV] using b.sync.pools⟩
  let h : Header o := ⟨f,v,b.current,b.cursor+1,some [o.finish-b.cursor],sync,todoF,todoV,
    Or.inr ⟨o.finish-b.cursor,rfl,decrease⟩⟩
  exact Or.inr ⟨h,⟨n,stepsF,safeF,immutableF,frameF,callersF⟩,pathV,by dsimp [h]; omega⟩

theorem comment_of_target (target : TargetComment) : Route ScanProgress.Comment := by
  intro o b comment
  obtain ⟨v,pathV,returnedV,effectV⟩ := target o b comment
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)}
  have slash : c.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47 := BitVec.eq_of_toNat_eq comment.2.1
  have look : c.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) = 47 := BitVec.eq_of_toNat_eq comment.2.2
  obtain ⟨f,n,steps,safe,immutable,_,_,effectF,_,todo⟩ := Scan.Comment.body_exit o.af (helper_summaries o.af)
    c o.initial b.current o.start o.finish b.cursor o.available (ScanProgress.frozenTail o)
    (Split.live_todo b.sync.frozenLive _) b.sync.frozenInv b.sync.endRead b.inside slash look rfl
  change Steps lexerS3 n {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} f at steps
  change AccessSafe lexerS3 o.af n {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (ScanProgress.frozenTail o)} at safe
  rw [Split.restore_todo b.frozenTodo] at steps safe
  exact Or.inl ⟨f,v,⟨n,steps,safe,immutable,effectF.1,effectF.2.1⟩,pathV,
    finish_of_read_effects b.sync ⟨[.lit (u32 0)],o.frozen.todo,[u32 0],todo,rfl⟩ returnedV effectF effectV⟩

structure LiteralRows : Prop where
  whitespace : TargetWhitespace
  comment : TargetComment
  identifier : EmitRefines → IdentRefines → Route ScanProgress.Identifier
  decimal : EmitRefines → Route ScanProgress.Decimal
  quoted : EmitRefines → Route ScanProgress.Quoted

theorem LiteralRows.routes (rows : LiteralRows) : Rows where
  whitespace := whitespace_of_target rows.whitespace
  comment := comment_of_target rows.comment
  identifier := rows.identifier
  decimal := rows.decimal
  quoted := rows.quoted

theorem memory_of_literal_routes (rows : LiteralRows) (emit : EmitRefines) (ident : IdentRefines) :
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable :=
  memory_of_routes rows.routes emit ident

#print axioms whitespace_of_target
#print axioms comment_of_target
#print axioms memory_of_literal_routes
end S4Shape.V2.ScanMemory.RouteReplay
