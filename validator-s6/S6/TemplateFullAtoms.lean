import S6.TemplateFullStores

/-!
[observed] S3's existing atom proofs, strengthened to retain FullFrames. Each
proof concerns an action kind, not a template branch or a particular call site.
-- @ref LLP 0002.003.001#8-the-s6-pilot — one exact effect relation across the scanner's branches.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config} {env env' : Env} {model : Depths}
variable {start limit scratch slots committed frames cursor : Nat}

def FullTemplateRelation (a : EntryInput) (before : Config) (scratch slots : Nat)
    (f : Frame) (s : State) (model : Depths) : Prop :=
  TemplateRelation a before scratch slots f s model ∧ FullFrames a before.state scratch slots s model

theorem full_template_relation_local (effect : LocalEffect f templateProtected s t)
    (rel : FullTemplateRelation a before scratch slots f s model) :
    FullTemplateRelation a before scratch slots f t model :=
  ⟨template_relation_local effect rel.1,full_frames_transport rel.2 effect.2.1 effect.2.2.1⟩

theorem template_source_step_full (source : Source a before) (tokens : Tokens a before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : FullTemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i) (bound : i < a.n+64)
    (put : templatePut env dst (u8 (byteAt a before.state.mem i)) = .ok env') (check : Check) :
    ∃ t, Checked lexerS3 a (.load dst "b" index "value" check) c .normal [] t ∧ t.frame = c.frame ∧
      FullTemplateRelation a before scratch slots t.frame t.state model ∧ Agrees t.frame t.state env' := by
  rcases rel with ⟨rel,full⟩
  obtain ⟨decl,declared,unprotected,typed,rfl⟩ := template_put_ok put
  have sourceC := template_relation_source source rel
  have tokensC := template_relation_tokens tokens rel
  have fetch := source_fetch_snapshot sourceC (template_relation_source_same source rel)
  have actual : (Validator.Showcase.FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  have fetched : byteFetch "b" a.source (a.n+64) before.state.mem "b" i "value" = .ok (u8 (byteAt a before.state.mem i)) := by
    simp [byteFetch,bound,u8,byteAt,BitVec.ofNat_toNat]
  obtain ⟨b,fld,addr,address,value,allowed⟩ := fetch c.state "b" index "value" i _ check rfl rfl actual fetched
  obtain ⟨t,path,hframe,effect,hagree⟩ := symbolic_load lexerS3 a c shape distinct agree declared typed unprotected address value allowed
  exact ⟨t,path,hframe,⟨template_relation_of_read rel hframe effect,
    full_frames_transport full effect.1.2.1 effect.1.2.2.1⟩,hagree⟩

theorem template_depth_step_full (tokens : Tokens a before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (tail : TemplateTail a committed scratch slots)
    (rel : FullTemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i)
    (source : Source a before) (lo : scratch ≤ i) (_hi : i < scratch+slots)
    (known : model (i-scratch) = some depth)
    (put : templatePut env dst (.bits .w32 depth) = .ok env') (check : Check) :
    ∃ t, Checked lexerS3 a (.load dst "toks" index "start" check) c .normal [] t ∧ t.frame = c.frame ∧
      FullTemplateRelation a before scratch slots t.frame t.state model ∧ Agrees t.frame t.state env' := by
  rcases rel with ⟨rel,full⟩
  obtain ⟨decl,declared,unprotected,typed,rfl⟩ := template_put_ok put
  have tokensC := template_relation_tokens tokens rel
  have sourceC := template_relation_source source rel
  obtain ⟨_,initialized,depthRead⟩ := template_relation_frames rel (i-scratch) depth known
  have he : scratch+(i-scratch) = i := by omega
  rw [he] at initialized depthRead
  have actual : (Validator.Showcase.FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  obtain ⟨address,allowed⟩ := token_start_read tokensC (by have hc := tail.2.1; omega) initialized actual check.site
  have value : (tokenField "start" 0).ty.read c.state.mem (tokenAddress a i 0) = .bits .w32 depth := by
    rw [token_start_value,depthRead]
  obtain ⟨t,path,hframe,effect,hagree⟩ := symbolic_load lexerS3 a c shape distinct agree declared typed unprotected address value allowed
  exact ⟨t,path,hframe,⟨template_relation_of_read rel hframe effect,
    full_frames_transport full effect.1.2.1 effect.1.2.2.1⟩,hagree⟩

theorem template_at_step_full (source : Source a before) (live : Live before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : FullTemplateRelation a before scratch slots c.frame c.state model) (scope : c.callers = before.callers)
    (agree : Agrees c.frame c.state env) (arg dst : Name) (site : Site)
    (argRead : templateRead64 env arg = .ok i)
    (declared : LaserFragment.fn_947.locals.find? (·.name == dst) = some decl)
    (type : decl.ty = .int .w8 .unsigned .machine)
    (put : templatePut env dst (u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)) = .ok env') :
    ∃ t, Checked lexerS3 a (TemplateAction.at arg dst site).stmt c .normal [] t ∧ t.frame = c.frame ∧
      FullTemplateRelation a before scratch slots t.frame t.state model ∧ Agrees t.frame t.state env' := by
  rcases rel with ⟨rel,full⟩
  obtain ⟨_,_,unprotected,_,rfl⟩ := template_put_ok put
  have sourceC := template_relation_source source rel
  have liveC := template_relation_live live scope rel
  have hr := agree _ _ (read64_ok argRead)
  obtain ⟨ba,hba⟩ := read_binding hr
  obtain ⟨bd,hbd,hbdDecl⟩ := binding_of_decl shape declared
  obtain ⟨t,path,hframe,effect,hread,hother⟩ := call_at sourceC distinct liveC.rank liveC.ranks liveC.bounds liveC.fresh
    arg dst ba bd site hba hr hbd ((congrArg Local.ty hbdDecl).trans type) unprotected
  have hm : t.state.mem = c.state.mem := effect.memory
  have hi : t.state.initialized = c.state.initialized := effect.initialized
  have hframes : FramesAgree a scratch slots t model := by
    simpa only [FramesAgree,Initialized,hm,hi] using template_relation_frames rel
  refine ⟨t,path,hframe,⟨template_relation_of_step rel hframe (AllocEffect.of_read effect) hframes,
    full_frames_transport full hm hi⟩,?_⟩
  have resultRead : t.frame.read t.state dst = .ok (u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)) := by
    rw [hframe]
    have same := template_relation_source_same source rel
    by_cases bound : i.toNat < a.n+64
    · simpa only [ite_eq_left bound,byteAt,same i.toNat bound] using hread
    · simpa only [ite_eq_right bound] using hread
  intro name value hget
  by_cases same : name = dst
  · subst name
    have hv : value = u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0) := by
      simpa [Symbolic.read,List.find?,Option.toExcept] using hget.symm
    subst value
    exact resultRead
  · have hg : Symbolic.read env name = .ok value := by
      simpa [Symbolic.read,List.find?,Option.toExcept,show (dst == name) = false from beq_eq_false_iff_ne.mpr (Ne.symm same)] using hget
    rw [hframe,hother name same]
    exact agree name value hg

theorem template_quote_step_full (source : Source a before) (live : Live before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : FullTemplateRelation a before scratch slots c.frame c.state model) (scope : c.callers = before.callers)
    (input : Inputs c (quoteEnv start limit scratch frames cursor))
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    ∃ t, Checked lexerS3 a templateQuoteLoopCode c .normal [] t ∧ t.frame = c.frame ∧
      FullTemplateRelation a before scratch slots t.frame t.state model ∧
      Agrees t.frame t.state (quoteEnv start limit scratch frames (quoteEnd a before.state.mem limit cursor)) := by
  rcases rel with ⟨rel,full⟩
  have facts : QuoteFrame a before.state.mem start limit scratch frames c cursor :=
    ⟨template_relation_source source rel,shape,distinct,template_relation_live live scope rel,input,
      template_relation_source_same source rel⟩
  obtain ⟨t,path,hframe,effect,result,_⟩ := quote_loop c facts hc hl
  have weaker : ReadEffect templateProtected c.frame c.state t.state := effect.protect (by
    intro name hn
    simp only [templateProtected,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl|rfl|rfl <;> simp [quoteProtected])
  exact ⟨t,path,hframe,⟨template_relation_of_read rel hframe weaker,
    full_frames_transport full weaker.1.2.1 weaker.1.2.2.1⟩,agrees_of_inputs result.inputs⟩

theorem template_frame_step_full (tokens : Tokens a before) (live : Live before)
    (tail : TemplateTail a committed scratch slots) (prefixTokens : TokenPrefix a before committed)
    (rel : FullTemplateRelation a before scratch slots c.frame c.state model) (scope : c.callers = before.callers)
    (agree : Agrees c.frame c.state env)
    (hlo : scratch ≤ i.toNat) (hhi : i.toNat < scratch+slots)
    (arg1 arg2 : Name) (site : Site)
    (argIndex : templateRead64 env arg1 = .ok i) (argDepth : templateRead32 env arg2 = .ok depth) :
    ∃ t, Checked lexerS3 a (TemplateAction.frame arg1 arg2 site).stmt c .normal [] t ∧
      t.frame = c.frame ∧ FullTemplateRelation a before scratch slots t.frame t.state (setDepth model (i.toNat-scratch) depth) ∧
      Agrees t.frame t.state env := by
  rcases rel with ⟨rel,full⟩
  have tokensC := template_relation_tokens tokens rel
  have liveC := template_relation_live live scope rel
  have prefixC : TokenPrefix a c committed := tokenPrefix_tail_preserved tokens prefixTokens tail rel.2.1.bytes
  have hi := agree _ _ (read64_ok argIndex)
  have hd := agree _ _ (read32_ok argDepth)
  obtain ⟨ba,hba⟩ := read_binding hi
  obtain ⟨bd,hbd⟩ := read_binding hd
  have hi' : c.frame.read c.state arg1 = .ok (u64 i.toNat) := by simpa only [u64,BitVec.ofNat_toNat,BitVec.setWidth_eq] using hi
  obtain ⟨t,path,hframe,effect,initialized,read,_⟩ := call_frame (readonly := templateProtected ++ env.map Prod.fst)
    tokensC liveC tail hlo hhi prefixC arg1 arg2 ba bd site hba hi' hbd hd
  have localEffect : AllocEffect lexerS3 a templateProtected (TokenRange a scratch slots) c.frame c.state t.state :=
    (effect.protect (fun name hn => List.mem_append_left _ hn)).weaken (tokenRange_subset hlo hhi)
  have frames : FramesAgree a scratch slots t (setDepth model (i.toNat-scratch) depth) := by
    have he : scratch+(i.toNat-scratch) = i.toNat := by omega
    apply framesAgree_update c t (template_relation_frames rel) (by omega) (token_nowrap tokensC) tail.2.1
    · simpa only [he] using effect.bytes
    · simpa only [Initialized,he] using initialized
    · simpa only [he] using congrArg (fun token => token.start) read
  have full' : FullFrames a before.state scratch slots t.state (setDepth model (i.toNat-scratch) depth) := by
    have he : scratch+(i.toNat-scratch) = i.toNat := by omega
    apply full_frames_update full (token_nowrap tokensC) tail.2.1 (by omega)
    · simpa only [he] using effect.bytes
    · simpa only [Initialized,he] using initialized
    · simpa only [he] using read
  refine ⟨t,path,hframe,⟨template_relation_of_step rel hframe localEffect frames,full'⟩,?_⟩
  apply agrees_of_protected_reads agree hframe
  intro name hn
  exact effect.params name (List.mem_append_right _ hn)

theorem template_store_step_full (tokens : Tokens a before) (source : Source a before)
    (tail : TemplateTail a committed scratch slots)
    (rel : FullTemplateRelation a before scratch slots c.frame c.state model) (agree : Agrees c.frame c.state env)
    (evaluated : (Symbolic.eval env (templateLengths a) index >>= Value.asNat) = .ok i)
    (value : Symbolic.eval env (templateLengths a) valueExpr = .ok (.bits .w32 depth))
    (lo : scratch ≤ i) (hi : i < scratch+slots) (known : model (i-scratch) = some oldDepth) (check : Check) :
    ∃ t, Checked lexerS3 a (.store "toks" index "start" valueExpr check) c .normal [] t ∧ t.frame = c.frame ∧
      FullTemplateRelation a before scratch slots t.frame t.state (setDepth model (i-scratch) depth) ∧
      Agrees t.frame t.state env := by
  rcases rel with ⟨rel,full⟩
  have tokensC := template_relation_tokens tokens rel
  have sourceC := template_relation_source source rel
  have actual : (Validator.Showcase.FragmentV1.eval c.frame c.state index >>= Value.asNat) = .ok i :=
    (eval_sound agree (template_lengths sourceC tokensC) index).bind (fun _ => .refl _) i evaluated
  have actualValue := eval_sound agree (template_lengths sourceC tokensC) valueExpr _ value
  have hcap : i < a.tokenCapacity := by have hc := tail.2.1; omega
  have lookup : tokenLookup a "toks" i "start" = .ok (tokenBuffer a,tokenField "start" 0,tokenAddress a i 0) := by
    simp [tokenLookup,hcap,tokenLayout,tokenField,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have sound := token_lookup_sound tokensC
  have immutable := sound.immutable c.state "toks" i "start" _ _ _ (.bits .w32 depth) lookup (by rfl)
  let state := storedState c.state (tokenBuffer a) (tokenField "start" 0) (tokenAddress a i 0) (.bits .w32 depth) check.site
  let t := {c with state := state}
  have path : Checked lexerS3 a (.store "toks" index "start" valueExpr check) c .normal [] t :=
    checked_store lexerS3 a c (sound.address c.state _ _ _ _ _ _ _ actual lookup) actualValue (by rfl)
      (sound.allowed c.state _ _ _ _ _ _ check.site lookup) immutable
  have byte : ByteEffect (TokenRange a i 1) c.state t.state := depth_store_byte a c.state i depth check.site (token_nowrap tokensC) hcap
  have effect : AllocEffect lexerS3 a templateProtected (TokenRange a scratch slots) c.frame c.state t.state := by
    refine ⟨Nat.le_refl _,(fun _ _ _ => rfl),(fun _ _ => rfl),(fun _ fresh _ hx => fresh _ hx),
      byte.weaken (tokenRange_subset lo hi),immutable⟩
  have frames : FramesAgree a scratch slots t (setDepth model (i-scratch) depth) := by
    have he : scratch+(i-scratch) = i := by omega
    have old := (template_relation_frames rel (i-scratch) oldDepth known).2.1
    rw [he] at old
    apply framesAgree_update c t (template_relation_frames rel) (by omega) (token_nowrap tokensC) tail.2.1
    · simpa only [he] using byte
    · intro off hoff
      rw [he]
      exact byte.2.1 _ (old off hoff)
    · simpa only [he] using depth_store_read a c.state i depth check.site
  have full' : FullFrames a before.state scratch slots t.state (setDepth model (i-scratch) depth) := by
    have he : scratch+(i-scratch) = i := by omega
    have prior := full.2.1 (i-scratch) oldDepth known
    have oldRead : readToken c.state.mem a.tokens i = ⟨oldDepth,0,0,0⟩ := by
      simpa only [he] using prior.2.2
    have nextRead : readToken t.state.mem a.tokens i = ⟨depth,0,0,0⟩ := by
      exact (depth_store_read_full a c.state i depth check.site (token_nowrap tokensC) hcap).trans
        (by rw [oldRead])
    apply full_frames_update full (token_nowrap tokensC) tail.2.1 (by omega)
    · simpa only [he] using byte
    · intro off hoff
      have initialized := byte.2.1 _ (prior.2.1 off hoff)
      simpa only [Initialized,he] using initialized
    · simpa only [he] using nextRead
  refine ⟨t,path,rfl,⟨template_relation_of_step rel rfl effect frames,full'⟩,?_⟩
  exact agree

end S6.Pilot
