import Validator.Showcase.LexerCore.RootIndentScan.LineContext

/-!
[inferred] Read, scratch-store and token-call transfers share the line context
but retain their distinct proved write footprints.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the saved snapshot across indentation stages.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
variable {c t : Config}

theorem stack_same_bytes (memory : t.state.mem = c.state.mem)
    (initialized : t.state.initialized = c.state.initialized)
    (stack : IndentStack a c addr count paid) : IndentStack a t addr count paid := by
  have levels : levelIndent t addr = levelIndent c addr := by funext i; simp only [levelIndent,memory]
  simpa only [IndentStack,levels,levelIndent,LevelPrefix,Initialized,memory,initialized] using stack

theorem stack_same_indents (stack : IndentStack a c addr count paid)
    (initialized : ∀ x, c.state.initialized x = true → t.state.initialized x = true)
    (values : ∀ i, i < count → levelIndent t addr i = levelIndent c addr i) :
    IndentStack a t addr count paid := by
  rcases stack with ⟨lower,upper,paidBound,prefix_,zero,strict,charged,triangle⟩
  refine ⟨lower,upper,paidBound,fun i hi j hj => initialized _ (prefix_ i hi j hj),?_,?_,?_,triangle⟩
  · rw [values 0 (by omega)]; exact zero
  · intro i j ij jc; rw [values i (by omega),values j jc]; exact strict i j ij jc
  · have eq : (List.range count).map (levelIndent t addr) = (List.range count).map (levelIndent c addr) := by
      apply List.map_congr_left; intro i hi; exact values i (List.mem_range.mp hi)
    rw [eq]; exact charged

theorem stack_paid (stack : IndentStack a c addr count paid) (ordered : paid ≤ pos) (bound : pos ≤ a.n) :
    IndentStack a c addr count pos := by
  rcases stack with ⟨lower,upper,_,prefix_,zero,strict,charged,triangle⟩
  exact ⟨lower,upper,bound,prefix_,zero,strict,by omega,by omega⟩

theorem read_stack_move (effect : ReadEffect readonly c.frame c.state t.state)
    (stack : IndentStack a c addr count paid) : IndentStack a t addr count paid := by
  have memory : t.state.mem = c.state.mem := effect.1.2.1
  have initialized : t.state.initialized = c.state.initialized := effect.1.2.2.1
  have levels : levelIndent t addr = levelIndent c addr := by funext i; simp only [levelIndent,memory]
  simpa only [IndentStack,levels,levelIndent,LevelPrefix,Initialized,memory,initialized] using stack

theorem LineContext.read_move (before : LineContext a c l s count savedDepth) (path : Path a c t)
    (effect : ReadEffect readonly c.frame c.state t.state) (bounded : after.Bounded a)
    (inputs : Inputs t (after.values "s@5117" ++ [("count@5214",u64 newCount)]))
    (ntok : after.ntok = s.ntok) (nref : after.nref = s.nref) (line : after.line = s.line)
    (base : after.base = s.base) (depth : after.depth = s.depth)
    (protectedNames : ∀ name ∈ carryNames, name ∈ readonly) :
    LineContext a t l after newCount savedDepth := by
  have tokens : TokenPrefix a t after.ntok := by
    rw [ntok]; exact tokenPrefix_of_same_bytes before.current.2.2.2.2.2.1 effect.1.2.1 effect.1.2.2.1
  have memory : t.state.mem = c.state.mem := effect.1.2.1
  have initialized : t.state.initialized = c.state.initialized := effect.1.2.2.1
  have refusals : RefusalPrefix a t after.nref := by
    simpa only [nref,RefusalPrefix,Initialized,memory,initialized] using before.current.2.2.2.2.2.2
  exact before.move path (current_effect before.current path.effect path.immutable bounded inputs tokens refusals)
    nref line base depth (fun addr _ => congrFun effect.1.2.1 addr)
    (carry_read_effect effect path.effect.1 protectedNames)

theorem current_state_count (current : Current a c s count) :
    Inputs c (s.values "s@5117" ++ [("count@5214",u64 count)]) := by
  intro nv member
  exact current.2.2.2.2.1 nv (by
    rcases List.mem_append.mp member with member|member
    · exact List.mem_append_left _ member
    · simp only [List.mem_singleton] at member
      subst nv; simp)

theorem LineContext.read_same (before : LineContext a c l s count savedDepth) (path : Path a c t)
    (effect : ReadEffect readonly c.frame c.state t.state)
    (protectedState : ∀ nv ∈ s.values "s@5117" ++ [("count@5214",u64 count)], nv.1 ∈ readonly)
    (protectedCarry : ∀ name ∈ carryNames, name ∈ readonly) : LineContext a t l s count savedDepth := by
  exact before.read_move path effect before.current.2.2.2.1
    (read_inputs effect path.effect.1 (current_state_count before.current) protectedState)
    rfl rfl rfl rfl rfl protectedCarry

theorem level_range_contains (inside : index < 5793) :
    ∀ addr, ByteRange a.scratch (16*index) 9 addr → (levelsRegion a).Contains addr := by
  intro addr member
  rcases member with ⟨lo,hi⟩
  change a.scratch.toNat ≤ addr.toNat ∧ addr.toNat < a.scratch.toNat+5793*16
  constructor <;> omega

theorem LineContext.level_move (before : LineContext a c l s count savedDepth) (path : Path a c t)
    (effect : Effect LaserFragment.fn_935 c t writes)
    (covered : ∀ addr, writes addr → (levelsRegion a).Contains addr)
    (inputs : Inputs t (s.values "s@5117" ++ [("count@5214",u64 newCount)]))
    (reads : ∀ name ∈ carryNames, t.frame.read t.state name = c.frame.read c.state name) :
    LineContext a t l s newCount savedDepth := by
  have memory (r : Region) (member : r ∈ entryRegions lexerS3 a) (other : BufferRole.levels ≠ r.role) :
      RegionMemory r c t := effect_region_memory before.current.1 effect (levelsRegion a) r
        (levels_region_member a) member rfl (by intro eq; cases eq) other covered
  have current := current_effect before.current effect path.immutable before.current.2.2.2.1 inputs
    (region_tokens before.current.1 (memory _ (token_region_member a) (by intro eq; cases eq))
      effect.2.2.2.2.2.1 before.current.2.2.2.2.2.1)
    (region_refusals before.current.1 (memory _ (refusal_region_member a) (by intro eq; cases eq))
      effect.2.2.2.2.2.1 before.current.2.2.2.2.2.2)
  exact before.move path current rfl rfl rfl rfl
    (memory _ (saved_region_member a) (by intro eq; cases eq)) reads

theorem LineContext.token_move (before : LineContext a c l s count savedDepth) (path : Path a c t)
    (current : Current a t {s with ntok := s.ntok+used} count)
    (effect : Effect LaserFragment.fn_935 c t (TokenRange a s.ntok used))
    (credit : s.ntok+used ≤ a.tokenCapacity)
    (reads : ∀ name ∈ carryNames, t.frame.read t.state name = c.frame.read c.state name) :
    LineContext a t l {s with ntok := s.ntok+used} count savedDepth := by
  exact before.move path current rfl rfl rfl rfl
    (fun addr inside => (token_effect_region a c t s.ntok used before.current.1 credit effect
      (savedRegion a) (saved_region_member a) (by intro eq; cases eq) addr inside).1) reads

#print axioms LineContext.level_move
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
