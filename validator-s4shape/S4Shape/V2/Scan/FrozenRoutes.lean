import S4Shape.V2.Scan.Rows
import S4Shape.V2.Scan.Frozen

/-!
[observed] Every frozen outer-body branch is already proved in S3. These
wrappers expose its actual path and checkpoint to a target-only simulation;
the target rows need not re-prove lexical/resource contracts for the source.
-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — reuse frozen scan routing and helper composition.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- Full frozen result information available to a V2 body transport. -/
def FrozenResult (o : Origin) (b : BodyPoint o) (f : Config) : Prop :=
  Returned f ∨ ∃ current next,
    ScanInvariant o.af f o.initial current o.start o.finish next o.available ∧
    ScanHeaderFlags o.initial current o.start next ∧ Inputs f [("end@1289",u64 o.finish)] ∧
    f.todo = ScanSplit.headTasks (some [o.finish-b.cursor]) (frozenTail o) ∧
    b.cursor < next ∧ Effect LaserFragment.fn_934 b.frozen f
      (scanWrites o.af o.initial o.start o.finish) scanMutable

private theorem path_of_frozen {a : EntryInput} {initial : LexState} {first limit : Nat} {c t : Config}
    (h : ScanSplit.Path a initial first limit c t) : Path lexerS3 a c t :=
  ⟨h.count,h.steps,h.safe,h.immutable,h.effect.1,h.effect.2.1⟩

private theorem frozen_seed (o : Origin) (b : BodyPoint o) :
    ScanSplit.Seed o.af b.frozen o.initial o.start o.finish := by
  have seed : ScanSplit.Seed o.af o.frozen o.initial o.start o.finish := by
    rcases o.ready with ⟨_,_,_,_,_,base,nonempty,_,depth,_,_,_,_,nonspace,noncomment,_⟩
    exact ⟨⟨depth,base⟩,nonempty,nonspace,noncomment⟩
  exact ScanSplit.seed_preserved seed o.ready.1 b.sync.finish_bound b.sync.frozenImmutable

theorem frozen_whitespace (o : Origin) (b : BodyPoint o)
    (white : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = true) :
    ∃ f, Path lexerS3 o.af b.frozen f ∧ FrozenResult o b f := by
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (frozenTail o)}
  obtain ⟨f,read,frame,inv,endRead,todo,decrease⟩ := Scan.whitespace_back_edge o.af c o.initial b.current
    o.start o.finish b.cursor o.available (frozenTail o) b.sync.frozenLive.shape b.sync.frozenLive.distinct
    b.sync.frozenInv b.sync.endRead b.inside white rfl
  change ReadPath lexerS3 o.af Scan.scanReadonly
    {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} f at read
  rw [Split.restore_todo b.frozenTodo] at read
  obtain ⟨n,steps,safe,immutable,frame,callers,readEffect⟩ := read
  have localEffect : ReadEffect (LaserFragment.fn_934.params.flatMap paramNames)
      b.frozen.frame b.frozen.state f.state := by simpa only [Scan.scan_readonly] using readEffect
  have effect : Effect LaserFragment.fn_934 b.frozen f (fun _ => False) :=
    effect_of_read b.sync.frozenLive frame callers localEffect
  refine ⟨f,⟨n,steps,safe,immutable,frame,callers⟩,Or.inr ⟨b.current,b.cursor+1,inv,?_,endRead,todo,
    by omega,(effect.weaken (fun _ h => False.elim h)).allow_mutable (by simp)⟩⟩
  exact scan_header_flags_whitespace o.af b.frozen o.initial b.current o.start b.cursor
    b.sync.flags (frozen_seed o b).2.2.1 white

theorem frozen_comment (o : Origin) (b : BodyPoint o)
    (comment : Comment (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1))) :
    ∃ f, Path lexerS3 o.af b.frozen f ∧ FrozenResult o b f := by
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (frozenTail o)}
  have slash : c.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47 :=
    BitVec.eq_of_toNat_eq comment.2.1
  have nextSlash : c.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) = 47 :=
    BitVec.eq_of_toNat_eq comment.2.2
  have live := Split.live_todo b.sync.frozenLive c.todo
  obtain ⟨f,n,steps,safe,immutable,_,_,effect,_,todo⟩ := Scan.Comment.body_exit o.af (helper_summaries o.af)
    c o.initial b.current o.start o.finish b.cursor o.available (frozenTail o) live b.sync.frozenInv
    b.sync.endRead b.inside slash nextSlash rfl
  change Steps lexerS3 n {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} f at steps
  change AccessSafe lexerS3 o.af n {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} at safe
  rw [Split.restore_todo b.frozenTodo] at steps safe
  exact ⟨f,⟨n,steps,safe,immutable,effect.1,effect.2.1⟩,
    Or.inl ⟨[.lit (u32 0)],o.frozen.todo,[u32 0],todo,rfl⟩⟩

/-- Exact S3 routing is used at its original prepared-body boundary. -/
theorem frozen_routing (o : Origin) (b : BodyPoint o)
    (nonwhite : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = false)
    (noncomment : ¬(byteAt o.af b.frozen.state.mem b.cursor = 47 ∧
      byteAt o.af b.frozen.state.mem (b.cursor+1) = 47)) :
    ∃ f, Path lexerS3 o.af b.frozen f ∧ FrozenResult o b f := by
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (frozenTail o)}
  have ready : ScanSplit.BodyReady o.af o.initial b.current o.start o.finish b.cursor o.available (frozenTail o) c :=
    ⟨Split.live_todo b.sync.frozenLive _,b.sync.frozenInv,b.sync.flags,(frozen_seed o b).1,
      b.sync.endRead,b.inside,nonwhite,noncomment,rfl⟩
  have helpers := helper_summaries o.af
  have commit := ScanSplit.classification_emit_step o.af helpers
  have result : ScanSplit.BodyResult o.af o.initial o.start o.finish b.cursor o.available (frozenTail o) c := by
    by_cases digit : digitByte (byteAt o.af c.state.mem b.cursor) = true
    · exact ScanSplit.decimal_step o.af helpers commit c o.initial b.current o.start o.finish b.cursor
        o.available (frozenTail o) ready digit
    · by_cases quote : ScanSplit.QuotedColor (byteAt o.af c.state.mem b.cursor)
      · exact ScanSplit.quoted_color_step o.af helpers commit c o.initial b.current o.start o.finish b.cursor
          o.available (frozenTail o) ready quote
      · exact ScanSplit.identifier_punctuation_step o.af helpers commit c o.initial b.current o.start o.finish b.cursor
          o.available (frozenTail o) ready ⟨Bool.eq_false_iff.mpr digit,
            fun h => quote (Or.inl h),fun h => quote (Or.inr (Or.inl h)),fun h => quote (Or.inr (Or.inr h))⟩
  obtain ⟨f,path,result⟩ := result
  change ScanSplit.Path o.af o.initial o.start o.finish
    {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} f at path
  rw [Split.restore_todo b.frozenTodo] at path
  refine ⟨f,path_of_frozen path,?_⟩
  rcases result with failure | advanced
  · obtain ⟨current,cursor,code,es,tail,_,_,_,_,todo,values⟩ := failure
    exact Or.inl ⟨es,tail,[u32 code],todo,values⟩
  · obtain ⟨current,next,inv,flags,endRead,todo,larger⟩ := advanced
    exact Or.inr ⟨current,next,inv,flags,endRead,todo,larger,path.effect⟩

theorem frozen_body_progress (o : Origin) (b : BodyPoint o) :
    ∃ f, Path lexerS3 o.af b.frozen f ∧ FrozenResult o b f := by
  by_cases white : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = true
  · exact frozen_whitespace o b white
  · by_cases comment : byteAt o.af b.frozen.state.mem b.cursor = 47 ∧
        byteAt o.af b.frozen.state.mem (b.cursor+1) = 47
    · exact frozen_comment o b ⟨Bool.eq_false_iff.mpr white,comment⟩
    · exact frozen_routing o b (Bool.eq_false_iff.mpr white) comment

#print axioms frozen_body_progress
end S4Shape.V2.ScanProgress
