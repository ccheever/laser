import SShape.Split.Values.ProjectionAsm

-- @ref LLP 0002.003#34-producers — quote individual instructions and check each against its actual source image site.
namespace SShape.Split.Values.SourceCode
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
syntax (name := oneSourceInstruction) "one_source_instruction%" num : term
open Meta Elab Term in
@[term_elab oneSourceInstruction] unsafe def elabOneSourceInstruction : TermElab := fun stx _ => do
  let index := (⟨stx[1]⟩ : TSyntax `num).getNat
  let value ← evalExpr Instr (mkConst ``Instr) (mkApp (mkConst ``Certificate.source) (mkNatLit index))
  return toExpr value

def code_3362 : Instr := one_source_instruction% 3362
theorem code_3362_eq : code_3362 = Certificate.source 3362 := by decide +kernel
def code_3363 : Instr := one_source_instruction% 3363
theorem code_3363_eq : code_3363 = Certificate.source 3363 := by decide +kernel
def code_3364 : Instr := one_source_instruction% 3364
theorem code_3364_eq : code_3364 = Certificate.source 3364 := by decide +kernel
def code_3365 : Instr := one_source_instruction% 3365
theorem code_3365_eq : code_3365 = Certificate.source 3365 := by decide +kernel
def code_3366 : Instr := one_source_instruction% 3366
theorem code_3366_eq : code_3366 = Certificate.source 3366 := by decide +kernel
def code_3367 : Instr := one_source_instruction% 3367
theorem code_3367_eq : code_3367 = Certificate.source 3367 := by decide +kernel
def code_3368 : Instr := one_source_instruction% 3368
theorem code_3368_eq : code_3368 = Certificate.source 3368 := by decide +kernel
def code_3369 : Instr := one_source_instruction% 3369
theorem code_3369_eq : code_3369 = Certificate.source 3369 := by decide +kernel
def code_3370 : Instr := one_source_instruction% 3370
theorem code_3370_eq : code_3370 = Certificate.source 3370 := by decide +kernel
def code_3371 : Instr := one_source_instruction% 3371
theorem code_3371_eq : code_3371 = Certificate.source 3371 := by decide +kernel
def code_3372 : Instr := one_source_instruction% 3372
theorem code_3372_eq : code_3372 = Certificate.source 3372 := by decide +kernel
def code_3373 : Instr := one_source_instruction% 3373
theorem code_3373_eq : code_3373 = Certificate.source 3373 := by decide +kernel
def code_3374 : Instr := one_source_instruction% 3374
theorem code_3374_eq : code_3374 = Certificate.source 3374 := by decide +kernel
def code_3375 : Instr := one_source_instruction% 3375
theorem code_3375_eq : code_3375 = Certificate.source 3375 := by decide +kernel
def code_3390 : Instr := one_source_instruction% 3390
theorem code_3390_eq : code_3390 = Certificate.source 3390 := by decide +kernel
def code_3391 : Instr := one_source_instruction% 3391
theorem code_3391_eq : code_3391 = Certificate.source 3391 := by decide +kernel
def code_3392 : Instr := one_source_instruction% 3392
theorem code_3392_eq : code_3392 = Certificate.source 3392 := by decide +kernel
def code_3393 : Instr := one_source_instruction% 3393
theorem code_3393_eq : code_3393 = Certificate.source 3393 := by decide +kernel
def code_3394 : Instr := one_source_instruction% 3394
theorem code_3394_eq : code_3394 = Certificate.source 3394 := by decide +kernel
def code_3395 : Instr := one_source_instruction% 3395
theorem code_3395_eq : code_3395 = Certificate.source 3395 := by decide +kernel
def code_3396 : Instr := one_source_instruction% 3396
theorem code_3396_eq : code_3396 = Certificate.source 3396 := by decide +kernel
def code_3397 : Instr := one_source_instruction% 3397
theorem code_3397_eq : code_3397 = Certificate.source 3397 := by decide +kernel
def code_3398 : Instr := one_source_instruction% 3398
theorem code_3398_eq : code_3398 = Certificate.source 3398 := by decide +kernel
def code_3399 : Instr := one_source_instruction% 3399
theorem code_3399_eq : code_3399 = Certificate.source 3399 := by decide +kernel
def code_3400 : Instr := one_source_instruction% 3400
theorem code_3400_eq : code_3400 = Certificate.source 3400 := by decide +kernel
def code_3401 : Instr := one_source_instruction% 3401
theorem code_3401_eq : code_3401 = Certificate.source 3401 := by decide +kernel
def code_3402 : Instr := one_source_instruction% 3402
theorem code_3402_eq : code_3402 = Certificate.source 3402 := by decide +kernel
def code_3403 : Instr := one_source_instruction% 3403
theorem code_3403_eq : code_3403 = Certificate.source 3403 := by decide +kernel
def code_3404 : Instr := one_source_instruction% 3404
theorem code_3404_eq : code_3404 = Certificate.source 3404 := by decide +kernel
def code_3405 : Instr := one_source_instruction% 3405
theorem code_3405_eq : code_3405 = Certificate.source 3405 := by decide +kernel
def code_3406 : Instr := one_source_instruction% 3406
theorem code_3406_eq : code_3406 = Certificate.source 3406 := by decide +kernel
def code_3407 : Instr := one_source_instruction% 3407
theorem code_3407_eq : code_3407 = Certificate.source 3407 := by decide +kernel
def code_3408 : Instr := one_source_instruction% 3408
theorem code_3408_eq : code_3408 = Certificate.source 3408 := by decide +kernel
def code_3409 : Instr := one_source_instruction% 3409
theorem code_3409_eq : code_3409 = Certificate.source 3409 := by decide +kernel
def code_3410 : Instr := one_source_instruction% 3410
theorem code_3410_eq : code_3410 = Certificate.source 3410 := by decide +kernel
def code_3411 : Instr := one_source_instruction% 3411
theorem code_3411_eq : code_3411 = Certificate.source 3411 := by decide +kernel
def code_3412 : Instr := one_source_instruction% 3412
theorem code_3412_eq : code_3412 = Certificate.source 3412 := by decide +kernel
def code_1844 : Instr := one_source_instruction% 1844
theorem code_1844_eq : code_1844 = Certificate.source 1844 := by decide +kernel
def code_1845 : Instr := one_source_instruction% 1845
theorem code_1845_eq : code_1845 = Certificate.source 1845 := by decide +kernel
def code_1846 : Instr := one_source_instruction% 1846
theorem code_1846_eq : code_1846 = Certificate.source 1846 := by decide +kernel
def code_1847 : Instr := one_source_instruction% 1847
theorem code_1847_eq : code_1847 = Certificate.source 1847 := by decide +kernel
def code_1848 : Instr := one_source_instruction% 1848
theorem code_1848_eq : code_1848 = Certificate.source 1848 := by decide +kernel
def code_1849 : Instr := one_source_instruction% 1849
theorem code_1849_eq : code_1849 = Certificate.source 1849 := by decide +kernel
def code_1850 : Instr := one_source_instruction% 1850
theorem code_1850_eq : code_1850 = Certificate.source 1850 := by decide +kernel
def code_1851 : Instr := one_source_instruction% 1851
theorem code_1851_eq : code_1851 = Certificate.source 1851 := by decide +kernel
def code_1852 : Instr := one_source_instruction% 1852
theorem code_1852_eq : code_1852 = Certificate.source 1852 := by decide +kernel
def code_1853 : Instr := one_source_instruction% 1853
theorem code_1853_eq : code_1853 = Certificate.source 1853 := by decide +kernel
def code_1854 : Instr := one_source_instruction% 1854
theorem code_1854_eq : code_1854 = Certificate.source 1854 := by decide +kernel
def code_1855 : Instr := one_source_instruction% 1855
theorem code_1855_eq : code_1855 = Certificate.source 1855 := by decide +kernel
def code_1856 : Instr := one_source_instruction% 1856
theorem code_1856_eq : code_1856 = Certificate.source 1856 := by decide +kernel
def code_1857 : Instr := one_source_instruction% 1857
theorem code_1857_eq : code_1857 = Certificate.source 1857 := by decide +kernel
def code_1858 : Instr := one_source_instruction% 1858
theorem code_1858_eq : code_1858 = Certificate.source 1858 := by decide +kernel
def code_1859 : Instr := one_source_instruction% 1859
theorem code_1859_eq : code_1859 = Certificate.source 1859 := by decide +kernel
def code_1860 : Instr := one_source_instruction% 1860
theorem code_1860_eq : code_1860 = Certificate.source 1860 := by decide +kernel
def code_1861 : Instr := one_source_instruction% 1861
theorem code_1861_eq : code_1861 = Certificate.source 1861 := by decide +kernel
def code_1862 : Instr := one_source_instruction% 1862
theorem code_1862_eq : code_1862 = Certificate.source 1862 := by decide +kernel
def code_1863 : Instr := one_source_instruction% 1863
theorem code_1863_eq : code_1863 = Certificate.source 1863 := by decide +kernel
def code_1864 : Instr := one_source_instruction% 1864
theorem code_1864_eq : code_1864 = Certificate.source 1864 := by decide +kernel
def code_1865 : Instr := one_source_instruction% 1865
theorem code_1865_eq : code_1865 = Certificate.source 1865 := by decide +kernel
def code_1866 : Instr := one_source_instruction% 1866
theorem code_1866_eq : code_1866 = Certificate.source 1866 := by decide +kernel
def code_3934 : Instr := one_source_instruction% 3934
theorem code_3934_eq : code_3934 = Certificate.source 3934 := by decide +kernel
def code_3935 : Instr := one_source_instruction% 3935
theorem code_3935_eq : code_3935 = Certificate.source 3935 := by decide +kernel
def code_3936 : Instr := one_source_instruction% 3936
theorem code_3936_eq : code_3936 = Certificate.source 3936 := by decide +kernel
def code_3937 : Instr := one_source_instruction% 3937
theorem code_3937_eq : code_3937 = Certificate.source 3937 := by decide +kernel
def code_3938 : Instr := one_source_instruction% 3938
theorem code_3938_eq : code_3938 = Certificate.source 3938 := by decide +kernel
def code_3939 : Instr := one_source_instruction% 3939
theorem code_3939_eq : code_3939 = Certificate.source 3939 := by decide +kernel
def code_3940 : Instr := one_source_instruction% 3940
theorem code_3940_eq : code_3940 = Certificate.source 3940 := by decide +kernel
def code_3941 : Instr := one_source_instruction% 3941
theorem code_3941_eq : code_3941 = Certificate.source 3941 := by decide +kernel
def code_3942 : Instr := one_source_instruction% 3942
theorem code_3942_eq : code_3942 = Certificate.source 3942 := by decide +kernel
def code_3943 : Instr := one_source_instruction% 3943
theorem code_3943_eq : code_3943 = Certificate.source 3943 := by decide +kernel
def code_3944 : Instr := one_source_instruction% 3944
theorem code_3944_eq : code_3944 = Certificate.source 3944 := by decide +kernel
def code_3945 : Instr := one_source_instruction% 3945
theorem code_3945_eq : code_3945 = Certificate.source 3945 := by decide +kernel
def code_3946 : Instr := one_source_instruction% 3946
theorem code_3946_eq : code_3946 = Certificate.source 3946 := by decide +kernel
def code_3947 : Instr := one_source_instruction% 3947
theorem code_3947_eq : code_3947 = Certificate.source 3947 := by decide +kernel
def code_3948 : Instr := one_source_instruction% 3948
theorem code_3948_eq : code_3948 = Certificate.source 3948 := by decide +kernel
def code_3949 : Instr := one_source_instruction% 3949
theorem code_3949_eq : code_3949 = Certificate.source 3949 := by decide +kernel
def code_3950 : Instr := one_source_instruction% 3950
theorem code_3950_eq : code_3950 = Certificate.source 3950 := by decide +kernel
def code_3951 : Instr := one_source_instruction% 3951
theorem code_3951_eq : code_3951 = Certificate.source 3951 := by decide +kernel
def code_3952 : Instr := one_source_instruction% 3952
theorem code_3952_eq : code_3952 = Certificate.source 3952 := by decide +kernel
def code_3953 : Instr := one_source_instruction% 3953
theorem code_3953_eq : code_3953 = Certificate.source 3953 := by decide +kernel
def code_3954 : Instr := one_source_instruction% 3954
theorem code_3954_eq : code_3954 = Certificate.source 3954 := by decide +kernel
def code_3955 : Instr := one_source_instruction% 3955
theorem code_3955_eq : code_3955 = Certificate.source 3955 := by decide +kernel
def code_3956 : Instr := one_source_instruction% 3956
theorem code_3956_eq : code_3956 = Certificate.source 3956 := by decide +kernel
def code_3957 : Instr := one_source_instruction% 3957
theorem code_3957_eq : code_3957 = Certificate.source 3957 := by decide +kernel
def code_3958 : Instr := one_source_instruction% 3958
theorem code_3958_eq : code_3958 = Certificate.source 3958 := by decide +kernel
def code_3959 : Instr := one_source_instruction% 3959
theorem code_3959_eq : code_3959 = Certificate.source 3959 := by decide +kernel
def code_3960 : Instr := one_source_instruction% 3960
theorem code_3960_eq : code_3960 = Certificate.source 3960 := by decide +kernel
def code_3961 : Instr := one_source_instruction% 3961
theorem code_3961_eq : code_3961 = Certificate.source 3961 := by decide +kernel
def code_3962 : Instr := one_source_instruction% 3962
theorem code_3962_eq : code_3962 = Certificate.source 3962 := by decide +kernel
def code_3963 : Instr := one_source_instruction% 3963
theorem code_3963_eq : code_3963 = Certificate.source 3963 := by decide +kernel
def code_3964 : Instr := one_source_instruction% 3964
theorem code_3964_eq : code_3964 = Certificate.source 3964 := by decide +kernel
def code_3965 : Instr := one_source_instruction% 3965
theorem code_3965_eq : code_3965 = Certificate.source 3965 := by decide +kernel
def code_3966 : Instr := one_source_instruction% 3966
theorem code_3966_eq : code_3966 = Certificate.source 3966 := by decide +kernel
end SShape.Split.Values.SourceCode
