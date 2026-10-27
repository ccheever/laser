import S6.Helpers.TemplateQuotedBranch

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact template replay retains actual source permissions.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1
open Hoare Hoare.Symbolic
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
variable {loans : List String} [ClearLoans loans]
set_option maxHeartbeats 6000000
set_option linter.unusedSimpArgs false

def templateIRMode (continues : Bool) : Hoare.Symbolic.Flow := if continues then .continueLoop else .normal
def templateSourceMode (continues : Bool) : Surface.Flow := if continues then .continueLoop else .normal

inductive TemplateBodyWitness {loans : List String} [ClearLoans loans] (a : EntryInput) (snapshot : Mem) (initial : State)
    (start limit scratch slots frames cursor : Nat) (model : Depths) (ctx : Surface.Context) : Prop where
  | next (next count : Nat) (newModel : Depths) (continues : Bool) (env : Env)
      (run : templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
        .ok ((env,newModel),templateIRMode continues))
      (known : TemplateKnown env start limit scratch count next)
      (inv : TemplateModel start limit next count newModel) (advanced : cursor < next)
      (source : SourceNext (loans := loans) a initial start limit scratch slots count next newModel templateBody ctx (templateSourceMode continues)) :
      TemplateBodyWitness (loans := loans) a snapshot initial start limit scratch slots frames cursor model ctx
  | returned (result : Option (BitVec 64)) (env : Env) (newModel : Depths)
      (run : templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
        .ok ((env,newModel),.returned (optionSizeValues result)))
      (bounded : TemplateReturn start limit (optionSizeValues result))
      (source : SourceReturn (loans := loans) a initial scratch slots newModel templateBody ctx result) :
      TemplateBodyWitness (loans := loans) a snapshot initial start limit scratch slots frames cursor model ctx

variable {a : EntryInput} {ir : Config} {ctx : Surface.Context} {start limit scratch slots frames cursor committed : Nat}
variable {model : Depths} {initial : State} {snapshot : Mem}

theorem template_body_joint (source : Source a ir) (tokens : Tokens a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor)
    (same : SourceSame a snapshot ir.state.mem) (tail : TemplateTail a committed scratch slots)
    (bounds : TemplatePathBounds a start limit scratch slots frames cursor)
    (inv : TemplateModel start limit cursor frames model)
    (full : FullFrames a initial scratch slots ir.state model) :
    TemplateBodyWitness (loans := loans) a snapshot initial start limit scratch slots frames cursor model ctx := by
  rcases bounds with ⟨hn,hs,hc,hl,hframes,hconsumed,hcap,hcap53,hslots⟩
  have bounds : TemplatePathBounds a start limit scratch slots frames cursor :=
    ⟨hn,hs,hc,hl,hframes,hconsumed,hcap,hcap53,hslots⟩
  have small : frames ≤ slots := by omega
  have push : frames < slots := by omega
  have nowrap := token_nowrap tokens
  have align : a.tokens.toNat % 4 = 0 := (tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2
  have fullCtx : FullFrames a initial scratch slots ctx.heap model := full_frames_transport full h.memory h.initialized
  have bindings := TemplateBindings.of_header h
  by_cases escape : byteAt a snapshot cursor = 92
  · obtain ⟨env,run,known⟩ := template_escape a snapshot start limit scratch slots frames cursor model hn hc hl escape
    apply TemplateBodyWitness.next (cursor+2) frames model true env run known
      (inv.advance (by omega) (by omega)) (by omega)
    refine ⟨escapeSourceContext ctx cursor,?_,(bindings.set_aux "c" (Val.nat .u8 92) (by decide)).set_cursor _,fullCtx⟩
    apply template_escape_source (loans := loans) source h hc hl
    unfold byteAt at escape ⊢
    rw [← same cursor (by omega)]
    exact escape
  obtain ⟨depth,known⟩ := inv.2.2.2.2.2.1 (frames-1) (by omega)
  have depthBound := inv.2.2.2.2.2.2.1 (frames-1) depth known
  have knownNat : model (frames-1) = some (BitVec.ofNat 32 depth.toNat) := by
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using known
  let bc := templateBranchContext ctx (byteAt a snapshot cursor) depth.toNat
  have bb : TemplateBindings a bc start limit scratch frames cursor := template_branch_bindings bindings _ _
  have bh : TemplateSourceHeader a ir bc start limit scratch frames cursor := bb.header h.memory h.initialized
  have bf : FullFrames a initial scratch slots bc.heap model := fullCtx
  have cr : bc.read "c" = .ok (Val.nat .u8 (byteAt a snapshot cursor)) :=
    (read_set_other _ _ _ _ (by decide : "c" ≠ "depth")).trans (read_set_scalar _ _ _ _)
  have dr : bc.read "depth" = .ok (Val.nat .u32 depth.toNat) := read_set_scalar _ _ _ _
  have byteSmall : byteAt a snapshot cursor < 256 := (snapshot _).isLt
  have enter (flow : Surface.Flow) (final : Surface.Context)
      (run : TemplateReplay (loans := loans) layouts templateProgram
        ((if depth.toNat == 0 then templateZero else templateNonzero) ++ [.addAssign (.local "i") (.num .size 1)]) bc flow final) :
      TemplateReplay (loans := loans) layouts templateProgram templateBody ctx flow final :=
    template_body_enter (loans := loans) source tokens h same tail full knownNat depth.isLt hframes small hc hl escape run
  have enterNext {count next : Nat} {newModel : Depths} {flow : Surface.Flow}
      (run : SourceNext (loans := loans) a initial start limit scratch slots count next newModel
        ((if depth.toNat == 0 then templateZero else templateNonzero) ++ [.addAssign (.local "i") (.num .size 1)]) bc flow) :
      SourceNext (loans := loans) a initial start limit scratch slots count next newModel templateBody ctx flow := by
    obtain ⟨final,exec,bindings,full⟩ := run
    exact ⟨final,enter _ _ exec,bindings,full⟩
  have enterReturn {result : Option (BitVec 64)} {newModel : Depths}
      (run : SourceReturn (loans := loans) a initial scratch slots newModel
        ((if depth.toNat == 0 then templateZero else templateNonzero) ++ [.addAssign (.local "i") (.num .size 1)]) bc result) :
      SourceReturn (loans := loans) a initial scratch slots newModel templateBody ctx result := by
    obtain ⟨final,exec,full⟩ := run
    exact ⟨final,enter _ _ exec,full⟩
  by_cases zero : depth = 0
  · subst depth
    have z : (0 : BitVec 32).toNat = 0 := rfl
    simp only [z,beq_self_eq_true,↓reduceIte] at enterNext enterReturn
    by_cases tick : byteAt a snapshot cursor = 96
    · have read : bc.read "c" = .ok (Val.nat .u8 96) := cr.trans (by rw [tick])
      by_cases many : 1 < frames
      · obtain ⟨env,run,post⟩ := template_path_pop a snapshot start limit scratch slots frames cursor model bounds known tick many
        exact .next (cursor+1) (frames-1) model false env run post (inv.pop many (by omega) (by omega)) (by omega)
          (enterNext (template_zero_pop_source (loans := loans) bb bf read many (by omega) (by omega)))
      · have one : frames = 1 := by omega
        obtain ⟨env,run⟩ := template_path_close a snapshot start limit scratch slots frames cursor model bounds known tick one
        apply TemplateBodyWitness.returned (some (BitVec.ofNat 64 (cursor+1))) env model run
          (Or.inr ⟨cursor+1,rfl,by omega,by omega⟩)
        apply enterReturn
        rw [one] at bb
        exact template_zero_close_source (loans := loans) bb bf read (by omega)
    · have dollarTest := pure_template_dollar (loans := loans) source bh same hc hl cr byteSmall
      by_cases dollar : byteAt a snapshot cursor = 36
      · by_cases look : byteAt a snapshot (cursor+1) = 123
        · obtain ⟨env,run,post⟩ := template_path_dollarpush a snapshot start limit scratch slots frames cursor model bounds known dollar look
          apply TemplateBodyWitness.next (cursor+2) (frames+1) (setDepth model frames 1) false env run post
            (inv.push hc (by omega) (by omega) (by simp; omega)) (by omega)
          apply enterNext
          exact template_zero_push_source (loans := loans) bb bf (cr.trans (by rw [dollar]))
            (dollarTest.trans (by rw [dollar,look]; rfl)) push hcap hcap53 nowrap align (by omega)
        · obtain ⟨env,run,post⟩ := template_path_dollarplain a snapshot start limit scratch slots frames cursor model bounds known dollar look
          apply TemplateBodyWitness.next (cursor+1) frames model false env run post (inv.advance (by omega) (by omega)) (by omega)
          exact enterNext (template_zero_plain_source (loans := loans) bb bf cr byteSmall tick
            (dollarTest.trans (by rw [dollar,beq_eq_false_iff_ne.mpr look]; rfl)) (by omega))
      · obtain ⟨env,run,post⟩ := template_path_zeroplain a snapshot start limit scratch slots frames cursor model bounds known escape tick dollar
        apply TemplateBodyWitness.next (cursor+1) frames model false env run post (inv.advance (by omega) (by omega)) (by omega)
        exact enterNext (template_zero_plain_source (loans := loans) bb bf cr byteSmall tick
          (dollarTest.trans (by rw [beq_eq_false_iff_ne.mpr dollar]; rfl)) (by omega))
  · have positive : 1 < frames := inv.top_positive known zero
    have hd : 1 ≤ depth.toNat := by
      have ne : depth.toNat ≠ 0 := by intro h; exact zero (BitVec.eq_of_toNat_eq h)
      omega
    have dn : depth.toNat ≠ 0 := by omega
    have bne : (depth.toNat == 0) = false := beq_eq_false_iff_ne.mpr dn
    simp only [bne,↓reduceIte] at enterNext enterReturn
    by_cases brace : byteAt a snapshot cursor = 123
    · obtain ⟨env,run,post⟩ := template_path_braceup a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat brace hd depthBound
      apply TemplateBodyWitness.next (cursor+1) frames (setDepth model (frames-1) (BitVec.ofNat 32 (depth.toNat+1))) false env run post
        (inv.store positive (by omega) (by omega) (by simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show depth.toNat+1 < 2^32 by omega)]; omega)) (by omega)
      exact enterNext (template_depth_up_source (loans := loans) bb bf (cr.trans (by rw [brace])) dr knownNat hframes small
        hcap hcap53 nowrap align (by omega) (by omega))
    · by_cases close : byteAt a snapshot cursor = 125
      · by_cases one : depth.toNat = 1
        · have knownOne : model (frames-1) = some 1 := by rw [one] at knownNat; exact knownNat
          obtain ⟨env,run,post⟩ := template_path_bracepop a snapshot start limit scratch slots frames cursor model bounds knownOne close
          apply TemplateBodyWitness.next (cursor+1) (frames-1) model false env run post (inv.pop positive (by omega) (by omega)) (by omega)
          exact enterNext (template_depth_pop_source (loans := loans) bb bf (cr.trans (by rw [close])) (dr.trans (by rw [one])) hframes (by omega) (by omega))
        · obtain ⟨env,run,post⟩ := template_path_bracedown a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat close (by omega) depthBound
          apply TemplateBodyWitness.next (cursor+1) frames (setDepth model (frames-1) (BitVec.ofNat 32 (depth.toNat-1))) false env run post
            (inv.store positive (by omega) (by omega) (by simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show depth.toNat-1 < 2^32 by omega)]; omega)) (by omega)
          exact enterNext (template_depth_down_source (loans := loans) bb bf (cr.trans (by rw [close])) dr knownNat hframes small
            hcap hcap53 nowrap align (by omega) depth.isLt (by omega))
      · by_cases tick : byteAt a snapshot cursor = 96
        · obtain ⟨env,run,post⟩ := template_path_tickpush a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat tick hd depthBound
          apply TemplateBodyWitness.next (cursor+1) (frames+1) (setDepth model frames 0) false env run post
            (inv.push hc (by omega) (by omega) (by simp)) (by omega)
          exact enterNext (template_depth_push_source (loans := loans) bb bf (cr.trans (by rw [tick])) push hcap hcap53 nowrap align (by omega))
        · by_cases quote : byteAt a snapshot cursor = 34
          · by_cases more : quoteEnd a snapshot limit (cursor+1) < limit
            · have qb := quote_end_bounds a snapshot limit (cursor+1) (by omega)
              obtain ⟨env,run,post⟩ := template_path_quotenext a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat quote hd depthBound more
              apply TemplateBodyWitness.next (quoteEnd a snapshot limit (cursor+1)+1) frames model false env run post
                (inv.advance (by omega) (by omega)) (by omega)
              exact enterNext (template_quote_next_source (loans := loans) source bh same bf (cr.trans (by rw [quote])) hc hl more)
            · obtain ⟨env,run⟩ := template_path_quotenone a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat quote hd depthBound (by omega)
              apply TemplateBodyWitness.returned none env model run (Or.inl rfl)
              exact enterReturn (template_quote_none_source (loans := loans) source bh same bf (cr.trans (by rw [quote])) hc hl (by omega))
          · obtain ⟨env,run,post⟩ := template_path_depthplain a snapshot start limit scratch slots frames cursor model depth.toNat bounds knownNat escape brace close tick quote hd depthBound
            apply TemplateBodyWitness.next (cursor+1) frames model false env run post (inv.advance (by omega) (by omega)) (by omega)
            exact enterNext (template_depth_plain_source (loans := loans) bb bf cr byteSmall brace close tick quote (by omega))

#print axioms template_body_joint
end S6.Pilot.ScopeTemplate
