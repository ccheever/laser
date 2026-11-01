import Layout.Dscan.SliceG.MapLookup

/-! [inferred] Balanced finite hint; MapLookup proves correctness even if
this hint is incomplete, because every miss falls back to the original rule.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

def blockHintWord (word : Nat) : Nat :=
  (if word < 2617 then (if word < 1460 then (if word < 1043 then (if word < 534 then (if word < 191 then (if
  word < 89 then (if word < 76 then (if word < 40 then (if word < 34 then 0 else (if word < 36 then 1 else 2))
  else (if word < 68 then (if word < 41 then 3 else 4) else (if word < 71 then 5 else 6))) else (if word < 82
  then (if word < 77 then 7 else (if word < 78 then 8 else 9)) else (if word < 86 then (if word < 84 then 10
  else 11) else (if word < 88 then 12 else 13)))) else (if word < 146 then (if word < 135 then (if word < 114
  then 14 else (if word < 131 then 15 else 16)) else (if word < 142 then (if word < 141 then 17 else 18) else
  (if word < 144 then 19 else 20))) else (if word < 156 then (if word < 151 then (if word < 147 then 21 else 22)
  else (if word < 153 then 23 else 24)) else (if word < 161 then (if word < 160 then 25 else 26) else (if word <
  167 then 27 else 28))))) else (if word < 281 then (if word < 228 then (if word < 214 then (if word < 212 then
  29 else (if word < 213 then 30 else 31)) else (if word < 217 then (if word < 216 then 32 else 33) else (if
  word < 225 then 34 else 35))) else (if word < 270 then (if word < 230 then 36 else (if word < 254 then 37 else
  38)) else (if word < 277 then (if word < 271 then 39 else 40) else (if word < 280 then 41 else 42)))) else (if
  word < 442 then (if word < 407 then (if word < 355 then 43 else (if word < 362 then 44 else 45)) else (if word
  < 412 then (if word < 408 then 46 else 47) else (if word < 415 then 48 else 49))) else (if word < 458 then (if
  word < 449 then (if word < 448 then 50 else 51) else (if word < 451 then 52 else 53)) else (if word < 526 then
  (if word < 481 then 54 else 55) else (if word < 527 then 56 else 57)))))) else (if word < 794 then (if word <
  650 then (if word < 572 then (if word < 556 then (if word < 536 then 58 else (if word < 543 then 59 else 60))
  else (if word < 568 then (if word < 560 then 61 else 62) else (if word < 570 then 63 else 64))) else (if word
  < 592 then (if word < 573 then 65 else (if word < 590 then 66 else 67)) else (if word < 602 then (if word <
  595 then 68 else 69) else (if word < 647 then 70 else 71)))) else (if word < 677 then (if word < 666 then (if
  word < 652 then 72 else (if word < 655 then 73 else 74)) else (if word < 675 then (if word < 673 then 75 else
  76) else (if word < 676 then 77 else 78))) else (if word < 758 then (if word < 738 then (if word < 683 then 79
  else 80) else (if word < 756 then 81 else 82)) else (if word < 764 then (if word < 761 then 83 else 84) else
  (if word < 791 then 85 else 86))))) else (if word < 870 then (if word < 838 then (if word < 831 then (if word
  < 796 then 87 else (if word < 797 then 88 else 89)) else (if word < 834 then (if word < 833 then 90 else 91)
  else (if word < 835 then 92 else 93))) else (if word < 846 then (if word < 841 then (if word < 840 then 94
  else 95) else (if word < 843 then 96 else 97)) else (if word < 858 then (if word < 857 then 98 else 99) else
  (if word < 861 then 100 else 101)))) else (if word < 936 then (if word < 918 then (if word < 915 then 102 else
  (if word < 916 then 103 else 104)) else (if word < 927 then (if word < 921 then 105 else 106) else (if word <
  929 then 107 else 108))) else (if word < 1036 then (if word < 984 then (if word < 981 then 109 else 110) else
  (if word < 991 then 111 else 112)) else (if word < 1040 then (if word < 1037 then 113 else 114) else (if word
  < 1042 then 115 else 116))))))) else (if word < 1244 then (if word < 1163 then (if word < 1114 then (if word <
  1089 then (if word < 1066 then (if word < 1048 then 117 else (if word < 1063 then 118 else 119)) else (if word
  < 1084 then (if word < 1071 then 120 else 121) else (if word < 1085 then 122 else 123))) else (if word < 1095
  then (if word < 1093 then 124 else (if word < 1094 then 125 else 126)) else (if word < 1099 then (if word <
  1098 then 127 else 128) else (if word < 1106 then 129 else 130)))) else (if word < 1128 then (if word < 1120
  then (if word < 1115 then 131 else (if word < 1119 then 132 else 133)) else (if word < 1124 then (if word <
  1123 then 134 else 135) else (if word < 1125 then 136 else 137))) else (if word < 1155 then (if word < 1136
  then (if word < 1129 then 138 else 139) else (if word < 1150 then 140 else 141)) else (if word < 1161 then (if
  word < 1156 then 142 else 143) else (if word < 1162 then 144 else 145))))) else (if word < 1203 then (if word
  < 1186 then (if word < 1174 then (if word < 1168 then 146 else (if word < 1173 then 147 else 148)) else (if
  word < 1184 then (if word < 1179 then 149 else 150) else (if word < 1185 then 151 else 152))) else (if word <
  1196 then (if word < 1191 then (if word < 1190 then 153 else 154) else (if word < 1192 then 155 else 156))
  else (if word < 1198 then (if word < 1197 then 157 else 158) else (if word < 1202 then 159 else 160)))) else
  (if word < 1222 then (if word < 1210 then (if word < 1204 then 161 else (if word < 1205 then 162 else 163))
  else (if word < 1216 then (if word < 1215 then 164 else 165) else (if word < 1221 then 166 else 167))) else
  (if word < 1234 then (if word < 1228 then (if word < 1223 then 168 else 169) else (if word < 1233 then 170
  else 171)) else (if word < 1240 then (if word < 1239 then 172 else 173) else (if word < 1243 then 174 else
  175)))))) else (if word < 1334 then (if word < 1280 then (if word < 1259 then (if word < 1247 then (if word <
  1245 then 176 else (if word < 1246 then 177 else 178)) else (if word < 1252 then (if word < 1250 then 179 else
  180) else (if word < 1258 then 181 else 182))) else (if word < 1267 then (if word < 1262 then 183 else (if
  word < 1265 then 184 else 185)) else (if word < 1276 then (if word < 1273 then 186 else 187) else (if word <
  1277 then 188 else 189)))) else (if word < 1309 then (if word < 1292 then (if word < 1282 then 190 else (if
  word < 1288 then 191 else 192)) else (if word < 1296 then (if word < 1295 then 193 else 194) else (if word <
  1303 then 195 else 196))) else (if word < 1321 then (if word < 1313 then (if word < 1310 then 197 else 198)
  else (if word < 1315 then 199 else 200)) else (if word < 1328 then (if word < 1325 then 201 else 202) else (if
  word < 1330 then 203 else 204))))) else (if word < 1381 then (if word < 1363 then (if word < 1352 then (if
  word < 1338 then 205 else (if word < 1348 then 206 else 207)) else (if word < 1355 then (if word < 1354 then
  208 else 209) else (if word < 1359 then 210 else 211))) else (if word < 1374 then (if word < 1365 then (if
  word < 1364 then 212 else 213) else (if word < 1371 then 214 else 215)) else (if word < 1377 then (if word <
  1375 then 216 else 217) else (if word < 1378 then 218 else 219)))) else (if word < 1420 then (if word < 1400
  then (if word < 1390 then 220 else (if word < 1399 then 221 else 222)) else (if word < 1410 then (if word <
  1409 then 223 else 224) else (if word < 1419 then 225 else 226))) else (if word < 1440 then (if word < 1430
  then (if word < 1429 then 227 else 228) else (if word < 1439 then 229 else 230)) else (if word < 1450 then (if
  word < 1449 then 231 else 232) else (if word < 1459 then 233 else 234)))))))) else (if word < 2008 then (if
  word < 1770 then (if word < 1597 then (if word < 1526 then (if word < 1495 then (if word < 1479 then (if word
  < 1469 then 235 else (if word < 1470 then 236 else 237)) else (if word < 1481 then (if word < 1480 then 238
  else 239) else (if word < 1486 then 240 else 241))) else (if word < 1506 then (if word < 1496 then 242 else
  (if word < 1505 then 243 else 244)) else (if word < 1516 then (if word < 1515 then 245 else 246) else (if word
  < 1525 then 247 else 248)))) else (if word < 1561 then (if word < 1541 then (if word < 1527 then 249 else (if
  word < 1532 then 250 else 251)) else (if word < 1551 then (if word < 1542 then 252 else 253) else (if word <
  1552 then 254 else 255))) else (if word < 1581 then (if word < 1571 then (if word < 1562 then 256 else 257)
  else (if word < 1572 then 258 else 259)) else (if word < 1583 then (if word < 1582 then 260 else 261) else (if
  word < 1588 then 262 else 263))))) else (if word < 1663 then (if word < 1628 then (if word < 1608 then (if
  word < 1598 then 264 else (if word < 1607 then 265 else 266)) else (if word < 1618 then (if word < 1617 then
  267 else 268) else (if word < 1627 then 269 else 270))) else (if word < 1639 then (if word < 1637 then 271
  else (if word < 1638 then 272 else 273)) else (if word < 1653 then (if word < 1644 then 274 else 275) else (if
  word < 1654 then 276 else 277)))) else (if word < 1690 then (if word < 1670 then (if word < 1664 then 278 else
  (if word < 1665 then 279 else 280)) else (if word < 1680 then (if word < 1679 then 281 else 282) else (if word
  < 1689 then 283 else 284))) else (if word < 1712 then (if word < 1700 then (if word < 1699 then 285 else 286)
  else (if word < 1709 then 287 else 288)) else (if word < 1725 then (if word < 1714 then 289 else 290) else (if
  word < 1769 then 291 else 292)))))) else (if word < 1882 then (if word < 1818 then (if word < 1801 then (if
  word < 1784 then (if word < 1772 then 293 else (if word < 1779 then 294 else 295)) else (if word < 1788 then
  (if word < 1787 then 296 else 297) else (if word < 1795 then 298 else 299))) else (if word < 1806 then (if
  word < 1802 then 300 else (if word < 1805 then 301 else 302)) else (if word < 1815 then (if word < 1811 then
  303 else 304) else (if word < 1816 then 305 else 306)))) else (if word < 1842 then (if word < 1826 then (if
  word < 1819 then 307 else (if word < 1823 then 308 else 309)) else (if word < 1832 then (if word < 1828 then
  310 else 311) else (if word < 1834 then 312 else 313))) else (if word < 1875 then (if word < 1869 then (if
  word < 1867 then 314 else 315) else (if word < 1874 then 316 else 317)) else (if word < 1879 then (if word <
  1878 then 318 else 319) else (if word < 1881 then 320 else 321))))) else (if word < 1944 then (if word < 1894
  then (if word < 1885 then (if word < 1883 then 322 else (if word < 1884 then 323 else 324)) else (if word <
  1889 then (if word < 1886 then 325 else 326) else (if word < 1892 then 327 else 328))) else (if word < 1926
  then (if word < 1916 then (if word < 1907 then 329 else 330) else (if word < 1918 then 331 else 332)) else (if
  word < 1935 then (if word < 1927 then 333 else 334) else (if word < 1936 then 335 else 336)))) else (if word <
  1972 then (if word < 1954 then (if word < 1945 then 337 else (if word < 1953 then 338 else 339)) else (if word
  < 1963 then (if word < 1962 then 340 else 341) else (if word < 1971 then 342 else 343))) else (if word < 1990
  then (if word < 1981 then (if word < 1980 then 344 else 345) else (if word < 1983 then 346 else 347)) else (if
  word < 1999 then (if word < 1998 then 348 else 349) else (if word < 2007 then 350 else 351))))))) else (if
  word < 2332 then (if word < 2133 then (if word < 2071 then (if word < 2043 then (if word < 2025 then (if word
  < 2016 then 352 else (if word < 2017 then 353 else 354)) else (if word < 2034 then (if word < 2026 then 355
  else 356) else (if word < 2035 then 357 else 358))) else (if word < 2053 then (if word < 2044 then 359 else
  (if word < 2052 then 360 else 361)) else (if word < 2062 then (if word < 2055 then 362 else 363) else (if word
  < 2070 then 364 else 365)))) else (if word < 2106 then (if word < 2088 then (if word < 2079 then 366 else (if
  word < 2080 then 367 else 368)) else (if word < 2097 then (if word < 2089 then 369 else 370) else (if word <
  2098 then 371 else 372))) else (if word < 2124 then (if word < 2115 then (if word < 2107 then 373 else 374)
  else (if word < 2116 then 375 else 376)) else (if word < 2127 then (if word < 2125 then 377 else 378) else (if
  word < 2132 then 379 else 380))))) else (if word < 2256 then (if word < 2192 then (if word < 2184 then (if
  word < 2160 then 381 else (if word < 2181 then 382 else 383)) else (if word < 2186 then (if word < 2185 then
  384 else 385) else (if word < 2189 then 386 else 387))) else (if word < 2199 then (if word < 2195 then (if
  word < 2194 then 388 else 389) else (if word < 2198 then 390 else 391)) else (if word < 2245 then (if word <
  2228 then 392 else 393) else (if word < 2250 then 394 else 395)))) else (if word < 2278 then (if word < 2261
  then (if word < 2257 then 396 else (if word < 2259 then 397 else 398)) else (if word < 2265 then (if word <
  2262 then 399 else 400) else (if word < 2271 then 401 else 402))) else (if word < 2324 then (if word < 2305
  then (if word < 2279 then 403 else 404) else (if word < 2323 then 405 else 406)) else (if word < 2327 then (if
  word < 2326 then 407 else 408) else (if word < 2330 then 409 else 410)))))) else (if word < 2473 then (if word
  < 2396 then (if word < 2373 then (if word < 2345 then (if word < 2337 then 411 else (if word < 2340 then 412
  else 413)) else (if word < 2360 then (if word < 2347 then 414 else 415) else (if word < 2365 then 416 else
  417))) else (if word < 2383 then (if word < 2374 then 418 else (if word < 2382 then 419 else 420)) else (if
  word < 2392 then (if word < 2390 then 421 else 422) else (if word < 2393 then 423 else 424)))) else (if word <
  2413 then (if word < 2405 then (if word < 2399 then 425 else (if word < 2402 then 426 else 427)) else (if word
  < 2409 then (if word < 2406 then 428 else 429) else (if word < 2410 then 430 else 431))) else (if word < 2463
  then (if word < 2453 then (if word < 2432 then 432 else 433) else (if word < 2459 then 434 else 435)) else (if
  word < 2466 then (if word < 2465 then 436 else 437) else (if word < 2469 then 438 else 439))))) else (if word
  < 2532 then (if word < 2499 then (if word < 2482 then (if word < 2476 then 440 else (if word < 2477 then 441
  else 442)) else (if word < 2494 then (if word < 2493 then 443 else 444) else (if word < 2498 then 445 else
  446))) else (if word < 2523 then (if word < 2506 then (if word < 2502 then 447 else 448) else (if word < 2512
  then 449 else 450)) else (if word < 2527 then (if word < 2526 then 451 else 452) else (if word < 2531 then 453
  else 454)))) else (if word < 2561 then (if word < 2549 then (if word < 2542 then 455 else (if word < 2548 then
  456 else 457)) else (if word < 2557 then (if word < 2553 then 458 else 459) else (if word < 2558 then 460 else
  461))) else (if word < 2605 then (if word < 2601 then (if word < 2580 then 462 else 463) else (if word < 2604
  then 464 else 465)) else (if word < 2609 then (if word < 2608 then 466 else 467) else (if word < 2615 then 468
  else 469))))))))) else (if word < 3658 then (if word < 3166 then (if word < 3009 then (if word < 2872 then (if
  word < 2734 then (if word < 2704 then (if word < 2676 then (if word < 2644 then 470 else (if word < 2646 then
  471 else 472)) else (if word < 2694 then (if word < 2689 then 473 else 474) else (if word < 2701 then 475 else
  476))) else (if word < 2721 then (if word < 2705 then 477 else (if word < 2718 then 478 else 479)) else (if
  word < 2732 then (if word < 2726 then 480 else 481) else (if word < 2733 then 482 else 483)))) else (if word <
  2831 then (if word < 2783 then (if word < 2737 then 484 else (if word < 2763 then 485 else 486)) else (if word
  < 2813 then (if word < 2784 then 487 else 488) else (if word < 2830 then 489 else 490))) else (if word < 2853
  then (if word < 2847 then (if word < 2834 then 491 else 492) else (if word < 2850 then 493 else 494)) else (if
  word < 2868 then (if word < 2856 then 495 else 496) else (if word < 2869 then 497 else 498))))) else (if word
  < 2955 then (if word < 2935 then (if word < 2919 then (if word < 2901 then 499 else (if word < 2916 then 500
  else 501)) else (if word < 2926 then (if word < 2921 then 502 else 503) else (if word < 2934 then 504 else
  505))) else (if word < 2943 then (if word < 2940 then 506 else (if word < 2942 then 507 else 508)) else (if
  word < 2950 then (if word < 2945 then 509 else 510) else (if word < 2954 then 511 else 512)))) else (if word <
  2980 then (if word < 2963 then (if word < 2956 then 513 else (if word < 2959 then 514 else 515)) else (if word
  < 2972 then (if word < 2965 then 516 else 517) else (if word < 2977 then 518 else 519))) else (if word < 2995
  then (if word < 2988 then (if word < 2981 then 520 else 521) else (if word < 2994 then 522 else 523)) else (if
  word < 2999 then (if word < 2998 then 524 else 525) else (if word < 3004 then 526 else 527)))))) else (if word
  < 3092 then (if word < 3049 then (if word < 3027 then (if word < 3015 then (if word < 3010 then 528 else (if
  word < 3013 then 529 else 530)) else (if word < 3023 then (if word < 3020 then 531 else 532) else (if word <
  3026 then 533 else 534))) else (if word < 3035 then (if word < 3031 then 535 else (if word < 3034 then 536
  else 537)) else (if word < 3043 then (if word < 3040 then 538 else 539) else (if word < 3044 then 540 else
  541)))) else (if word < 3070 then (if word < 3054 then (if word < 3052 then 542 else (if word < 3053 then 543
  else 544)) else (if word < 3066 then (if word < 3061 then 545 else 546) else (if word < 3067 then 547 else
  548))) else (if word < 3080 then (if word < 3075 then (if word < 3071 then 549 else 550) else (if word < 3079
  then 551 else 552)) else (if word < 3084 then (if word < 3083 then 553 else 554) else (if word < 3088 then 555
  else 556))))) else (if word < 3128 then (if word < 3108 then (if word < 3097 then (if word < 3093 then 557
  else (if word < 3096 then 558 else 559)) else (if word < 3103 then (if word < 3101 then 560 else 561) else (if
  word < 3106 then 562 else 563))) else (if word < 3118 then (if word < 3113 then (if word < 3111 then 564 else
  565) else (if word < 3116 then 566 else 567)) else (if word < 3123 then (if word < 3121 then 568 else 569)
  else (if word < 3126 then 570 else 571)))) else (if word < 3146 then (if word < 3136 then (if word < 3131 then
  572 else (if word < 3133 then 573 else 574)) else (if word < 3141 then (if word < 3138 then 575 else 576) else
  (if word < 3143 then 577 else 578))) else (if word < 3156 then (if word < 3151 then (if word < 3148 then 579
  else 580) else (if word < 3153 then 581 else 582)) else (if word < 3161 then (if word < 3158 then 583 else
  584) else (if word < 3163 then 585 else 586))))))) else (if word < 3442 then (if word < 3285 then (if word <
  3200 then (if word < 3183 then (if word < 3173 then (if word < 3168 then 587 else (if word < 3171 then 588
  else 589)) else (if word < 3178 then (if word < 3176 then 590 else 591) else (if word < 3181 then 592 else
  593))) else (if word < 3191 then (if word < 3186 then 594 else (if word < 3188 then 595 else 596)) else (if
  word < 3195 then (if word < 3193 then 597 else 598) else (if word < 3198 then 599 else 600)))) else (if word <
  3218 then (if word < 3212 then (if word < 3204 then 601 else (if word < 3207 then 602 else 603)) else (if word
  < 3214 then (if word < 3213 then 604 else 605) else (if word < 3217 then 606 else 607))) else (if word < 3271
  then (if word < 3248 then (if word < 3223 then 608 else 609) else (if word < 3270 then 610 else 611)) else (if
  word < 3273 then (if word < 3272 then 612 else 613) else (if word < 3283 then 614 else 615))))) else (if word
  < 3370 then (if word < 3341 then (if word < 3293 then (if word < 3286 then 616 else (if word < 3287 then 617
  else 618)) else (if word < 3322 then (if word < 3297 then 619 else 620) else (if word < 3340 then 621 else
  622))) else (if word < 3356 then (if word < 3353 then (if word < 3351 then 623 else 624) else (if word < 3354
  then 625 else 626)) else (if word < 3360 then (if word < 3358 then 627 else 628) else (if word < 3362 then 629
  else 630)))) else (if word < 3432 then (if word < 3402 then (if word < 3395 then 631 else (if word < 3397 then
  632 else 633)) else (if word < 3407 then (if word < 3403 then 634 else 635) else (if word < 3431 then 636 else
  637))) else (if word < 3438 then (if word < 3436 then (if word < 3433 then 638 else 639) else (if word < 3437
  then 640 else 641)) else (if word < 3440 then (if word < 3439 then 642 else 643) else (if word < 3441 then 644
  else 645)))))) else (if word < 3529 then (if word < 3481 then (if word < 3456 then (if word < 3447 then (if
  word < 3443 then 646 else (if word < 3446 then 647 else 648)) else (if word < 3453 then (if word < 3450 then
  649 else 650) else (if word < 3455 then 651 else 652))) else (if word < 3469 then (if word < 3460 then 653
  else (if word < 3466 then 654 else 655)) else (if word < 3472 then (if word < 3471 then 656 else 657) else (if
  word < 3475 then 658 else 659)))) else (if word < 3503 then (if word < 3496 then (if word < 3486 then 660 else
  (if word < 3488 then 661 else 662)) else (if word < 3500 then (if word < 3499 then 663 else 664) else (if word
  < 3501 then 665 else 666))) else (if word < 3518 then (if word < 3513 then (if word < 3507 then 667 else 668)
  else (if word < 3516 then 669 else 670)) else (if word < 3522 then (if word < 3519 then 671 else 672) else (if
  word < 3523 then 673 else 674))))) else (if word < 3583 then (if word < 3556 then (if word < 3542 then (if
  word < 3536 then 675 else (if word < 3537 then 676 else 677)) else (if word < 3545 then (if word < 3544 then
  678 else 679) else (if word < 3550 then 680 else 681))) else (if word < 3564 then (if word < 3561 then (if
  word < 3557 then 682 else 683) else (if word < 3563 then 684 else 685)) else (if word < 3572 then (if word <
  3567 then 686 else 687) else (if word < 3579 then 688 else 689)))) else (if word < 3606 then (if word < 3588
  then (if word < 3585 then 690 else (if word < 3586 then 691 else 692)) else (if word < 3600 then (if word <
  3593 then 693 else 694) else (if word < 3604 then 695 else 696))) else (if word < 3612 then (if word < 3610
  then (if word < 3607 then 697 else 698) else (if word < 3611 then 699 else 700)) else (if word < 3639 then (if
  word < 3614 then 701 else 702) else (if word < 3657 then 703 else 704)))))))) else (if word < 4058 then (if
  word < 3838 then (if word < 3718 then (if word < 3689 then (if word < 3671 then (if word < 3664 then (if word
  < 3661 then 705 else (if word < 3662 then 706 else 707)) else (if word < 3669 then (if word < 3666 then 708
  else 709) else (if word < 3670 then 710 else 711))) else (if word < 3680 then (if word < 3677 then 712 else
  (if word < 3678 then 713 else 714)) else (if word < 3683 then (if word < 3681 then 715 else 716) else (if word
  < 3686 then 717 else 718)))) else (if word < 3706 then (if word < 3700 then (if word < 3690 then 719 else (if
  word < 3698 then 720 else 721)) else (if word < 3703 then (if word < 3701 then 722 else 723) else (if word <
  3704 then 724 else 725))) else (if word < 3712 then (if word < 3709 then (if word < 3707 then 726 else 727)
  else (if word < 3710 then 728 else 729)) else (if word < 3716 then (if word < 3713 then 730 else 731) else (if
  word < 3717 then 732 else 733))))) else (if word < 3796 then (if word < 3762 then (if word < 3725 then (if
  word < 3719 then 734 else (if word < 3722 then 735 else 736)) else (if word < 3728 then (if word < 3726 then
  737 else 738) else (if word < 3730 then 739 else 740))) else (if word < 3785 then (if word < 3781 then 741
  else (if word < 3784 then 742 else 743)) else (if word < 3790 then (if word < 3788 then 744 else 745) else (if
  word < 3792 then 746 else 747)))) else (if word < 3816 then (if word < 3807 then (if word < 3802 then 748 else
  (if word < 3805 then 749 else 750)) else (if word < 3812 then (if word < 3808 then 751 else 752) else (if word
  < 3815 then 753 else 754))) else (if word < 3826 then (if word < 3819 then (if word < 3818 then 755 else 756)
  else (if word < 3823 then 757 else 758)) else (if word < 3829 then (if word < 3828 then 759 else 760) else (if
  word < 3832 then 761 else 762)))))) else (if word < 3993 then (if word < 3958 then (if word < 3849 then (if
  word < 3843 then (if word < 3839 then 763 else (if word < 3841 then 764 else 765)) else (if word < 3846 then
  (if word < 3844 then 766 else 767) else (if word < 3848 then 768 else 769))) else (if word < 3877 then (if
  word < 3851 then 770 else (if word < 3853 then 771 else 772)) else (if word < 3912 then (if word < 3910 then
  773 else 774) else (if word < 3936 then 775 else 776)))) else (if word < 3976 then (if word < 3965 then (if
  word < 3961 then 777 else (if word < 3964 then 778 else 779)) else (if word < 3970 then (if word < 3967 then
  780 else 781) else (if word < 3975 then 782 else 783))) else (if word < 3985 then (if word < 3981 then (if
  word < 3979 then 784 else 785) else (if word < 3983 then 786 else 787)) else (if word < 3989 then (if word <
  3987 then 788 else 789) else (if word < 3991 then 790 else 791))))) else (if word < 4021 then (if word < 4006
  then (if word < 3999 then (if word < 3995 then 792 else (if word < 3997 then 793 else 794)) else (if word <
  4002 then (if word < 4000 then 795 else 796) else (if word < 4004 then 797 else 798))) else (if word < 4013
  then (if word < 4009 then (if word < 4007 then 799 else 800) else (if word < 4011 then 801 else 802)) else (if
  word < 4016 then (if word < 4014 then 803 else 804) else (if word < 4018 then 805 else 806)))) else (if word <
  4038 then (if word < 4028 then (if word < 4023 then 807 else (if word < 4026 then 808 else 809)) else (if word
  < 4033 then (if word < 4031 then 810 else 811) else (if word < 4036 then 812 else 813))) else (if word < 4048
  then (if word < 4043 then (if word < 4041 then 814 else 815) else (if word < 4046 then 816 else 817)) else (if
  word < 4053 then (if word < 4051 then 818 else 819) else (if word < 4056 then 820 else 821))))))) else (if
  word < 4194 then (if word < 4125 then (if word < 4093 then (if word < 4076 then (if word < 4066 then (if word
  < 4061 then 822 else (if word < 4063 then 823 else 824)) else (if word < 4071 then (if word < 4068 then 825
  else 826) else (if word < 4073 then 827 else 828))) else (if word < 4083 then (if word < 4078 then 829 else
  (if word < 4081 then 830 else 831)) else (if word < 4088 then (if word < 4086 then 832 else 833) else (if word
  < 4091 then 834 else 835)))) else (if word < 4111 then (if word < 4101 then (if word < 4096 then 836 else (if
  word < 4098 then 837 else 838)) else (if word < 4106 then (if word < 4103 then 839 else 840) else (if word <
  4108 then 841 else 842))) else (if word < 4118 then (if word < 4115 then (if word < 4114 then 843 else 844)
  else (if word < 4116 then 845 else 846)) else (if word < 4121 then (if word < 4120 then 847 else 848) else (if
  word < 4123 then 849 else 850))))) else (if word < 4157 then (if word < 4137 then (if word < 4130 then (if
  word < 4127 then 851 else (if word < 4128 then 852 else 853)) else (if word < 4134 then (if word < 4132 then
  854 else 855) else (if word < 4135 then 856 else 857))) else (if word < 4147 then (if word < 4142 then (if
  word < 4139 then 858 else 859) else (if word < 4144 then 860 else 861)) else (if word < 4152 then (if word <
  4149 then 862 else 863) else (if word < 4154 then 864 else 865)))) else (if word < 4174 then (if word < 4164
  then (if word < 4159 then 866 else (if word < 4162 then 867 else 868)) else (if word < 4169 then (if word <
  4167 then 869 else 870) else (if word < 4172 then 871 else 872))) else (if word < 4184 then (if word < 4179
  then (if word < 4177 then 873 else 874) else (if word < 4182 then 875 else 876)) else (if word < 4189 then (if
  word < 4187 then 877 else 878) else (if word < 4192 then 879 else 880)))))) else (if word < 4262 then (if word
  < 4229 then (if word < 4212 then (if word < 4202 then (if word < 4197 then 881 else (if word < 4199 then 882
  else 883)) else (if word < 4207 then (if word < 4204 then 884 else 885) else (if word < 4209 then 886 else
  887))) else (if word < 4219 then (if word < 4214 then 888 else (if word < 4217 then 889 else 890)) else (if
  word < 4224 then (if word < 4222 then 891 else 892) else (if word < 4227 then 893 else 894)))) else (if word <
  4246 then (if word < 4236 then (if word < 4232 then 895 else (if word < 4235 then 896 else 897)) else (if word
  < 4243 then (if word < 4240 then 898 else 899) else (if word < 4244 then 900 else 901))) else (if word < 4254
  then (if word < 4249 then (if word < 4248 then 902 else 903) else (if word < 4253 then 904 else 905)) else (if
  word < 4256 then (if word < 4255 then 906 else 907) else (if word < 4257 then 908 else 909))))) else (if word
  < 4354 then (if word < 4276 then (if word < 4268 then (if word < 4265 then 910 else (if word < 4267 then 911
  else 912)) else (if word < 4271 then (if word < 4270 then 913 else 914) else (if word < 4275 then 915 else
  916))) else (if word < 4292 then (if word < 4285 then (if word < 4281 then 917 else 918) else (if word < 4288
  then 919 else 920)) else (if word < 4310 then (if word < 4295 then 921 else 922) else (if word < 4353 then 923
  else 924)))) else (if word < 4376 then (if word < 4360 then (if word < 4357 then 925 else (if word < 4359 then
  926 else 927)) else (if word < 4368 then (if word < 4362 then 928 else 929) else (if word < 4370 then 930 else
  931))) else (if word < 4408 then (if word < 4394 then (if word < 4392 then 932 else 933) else (if word < 4398
  then 934 else 935)) else (if word < 4412 then (if word < 4411 then 936 else 937) else (if word < 4417 then 938
  else 939))))))))))

def blockHint (byte : Nat) : Nat := blockHintWord (byte/4)

end Layout.Dscan.SliceG
