=== FLDSCENE @ FUN_14007dba0 14007dba0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

undefined8 FUN_14007dba0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  ushort *puVar3;
  ushort uVar4;
  byte bVar5;
  undefined4 uVar6;
  int iVar7;
  undefined8 uVar8;
  ushort *puVar9;
  undefined1 uVar10;
  short *psVar11;
  longlong *plVar12;
  wchar_t *pwVar13;
  undefined8 *puVar14;
  undefined8 *puVar15;
  ulonglong uVar16;
  undefined8 *******pppppppuVar17;
  longlong lVar18;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined4 extraout_XMM0_Da_01;
  undefined4 extraout_XMM0_Db;
  undefined4 extraout_XMM0_Db_00;
  undefined4 extraout_XMM0_Db_01;
  undefined1 auStack_1b8 [32];
  longlong *local_198;
  undefined8 *******local_190;
  undefined8 uStack_188;
  longlong local_180;
  ulonglong local_178;
  undefined8 *******local_170;
  undefined8 uStack_168;
  longlong local_160;
  ulonglong local_158;
  undefined8 *******local_150;
  undefined8 uStack_148;
  longlong local_140;
  ulonglong local_138;
  undefined8 *******local_130;
  undefined8 uStack_128;
  longlong local_120;
  ulonglong local_118;
  undefined8 *******local_110;
  undefined8 uStack_108;
  longlong local_100;
  ulonglong local_f8;
  undefined8 *******local_f0;
  undefined8 uStack_e8;
  longlong local_e0;
  ulonglong local_d8;
  undefined8 *******local_d0;
  undefined8 uStack_c8;
  longlong local_c0;
  ulonglong local_b8;
  undefined8 local_b0;
  undefined8 uStack_a8;
  undefined8 local_a0;
  undefined8 local_98;
  undefined1 local_90 [32];
  ushort *local_70;
  longlong *plStack_68;
  undefined8 local_60;
  undefined8 uStack_58;
  undefined8 local_50;
  undefined8 uStack_48;
  undefined4 local_40;
  undefined4 uStack_3c;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined8 local_30;
  ulonglong local_28;
  
  plVar12 = local_198;
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_1b8;
  uVar6 = 0;
  local_198 = (longlong *)((ulonglong)local_198 & 0xffffffff00000000);
  plVar1 = local_198;
  puVar14 = (undefined8 *)*param_2;
  uVar16 = param_2[1] - (longlong)puVar14 >> 5;
  puVar15 = puVar14;
  if (7 < (ulonglong)puVar14[3]) {
    puVar15 = (undefined8 *)*puVar14;
  }
  if (puVar14[2] == 3) {
    psVar11 = &DAT_14038ac90;
    lVar18 = 3;
    do {
      if (*(short *)((longlong)psVar11 + (longlong)(puVar15 + -0x28071592)) != *psVar11)
      goto LAB_14007dc6d;
      psVar11 = psVar11 + 1;
      lVar18 = lVar18 + -1;
    } while (lVar18 != 0);
    if ((1 < uVar16) && (*(int *)(param_1 + 0xa0) == 0)) {
      plVar12 = puVar14 + 4;
      if (7 < (ulonglong)puVar14[7]) {
        plVar12 = (longlong *)*plVar12;
      }
      uVar6 = FUN_1402a8c84(plVar12);
      *(undefined4 *)(param_1 + 0xa0) = uVar6;
    }
    if (7 < *(uint *)(param_1 + 0xa0)) {
      *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 8) = 1;
      return 1;
    }
  }
  else {
LAB_14007dc6d:
    puVar15 = puVar14;
    if (7 < (ulonglong)puVar14[3]) {
      puVar15 = (undefined8 *)*puVar14;
    }
    if (puVar14[2] == 5) {
      pwVar13 = L"EXVER";
      lVar18 = 5;
      do {
        if (*(wchar_t *)((longlong)pwVar13 + (longlong)(puVar15 + -0x280692d7)) != *pwVar13)
        goto LAB_14007dcd2;
        pwVar13 = pwVar13 + 1;
        lVar18 = lVar18 + -1;
      } while (lVar18 != 0);
      if (1 < uVar16) {
        puVar14 = (undefined8 *)(*param_2 + 0x20);
        if (7 < *(ulonglong *)(*param_2 + 0x38)) {
          puVar14 = (undefined8 *)*puVar14;
        }
        uVar6 = FUN_1402a8c84(puVar14);
        *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 4) = uVar6;
        return 1;
      }
    }
    else {
LAB_14007dcd2:
      puVar15 = puVar14;
      if (7 < (ulonglong)puVar14[3]) {
        puVar15 = (undefined8 *)*puVar14;
      }
      if (puVar14[2] == 5) {
        pwVar13 = L"TITLE";
        lVar18 = 5;
        do {
          if (*(wchar_t *)((longlong)pwVar13 + (longlong)(puVar15 + -0x2806a298)) != *pwVar13)
          goto LAB_14007dd4e;
          pwVar13 = pwVar13 + 1;
          lVar18 = lVar18 + -1;
        } while (lVar18 != 0);
        lVar18 = *param_2;
        if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
          puVar14 = (undefined8 *)(lVar18 + 0x20);
          puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x10);
          if (puVar15 != puVar14) {
            if (7 < *(ulonglong *)(lVar18 + 0x38)) {
              puVar14 = (undefined8 *)*puVar14;
            }
            FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
            return 1;
          }
        }
      }
      else {
LAB_14007dd4e:
        puVar15 = puVar14;
        if (7 < (ulonglong)puVar14[3]) {
          puVar15 = (undefined8 *)*puVar14;
        }
        if (puVar14[2] == 4) {
          psVar11 = &DAT_1403514d0;
          lVar18 = 4;
          do {
            if (*(short *)((longlong)psVar11 + (longlong)(puVar15 + -0x2806a29a)) != *psVar11)
            goto LAB_14007ddcb;
            psVar11 = psVar11 + 1;
            lVar18 = lVar18 + -1;
          } while (lVar18 != 0);
          lVar18 = *param_2;
          if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
            puVar14 = (undefined8 *)(lVar18 + 0x20);
            puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x30);
            if (puVar15 != puVar14) {
              if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                puVar14 = (undefined8 *)*puVar14;
              }
              FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
              return 1;
            }
          }
        }
        else {
LAB_14007ddcb:
          puVar15 = puVar14;
          if (7 < (ulonglong)puVar14[3]) {
            puVar15 = (undefined8 *)*puVar14;
          }
          if (puVar14[2] == 6) {
            pwVar13 = L"ARTIST";
            lVar18 = 6;
            do {
              if (*(wchar_t *)((longlong)pwVar13 + (longlong)(puVar15 + -0x2806a29c)) != *pwVar13)
              goto LAB_14007de4b;
              pwVar13 = pwVar13 + 1;
              lVar18 = lVar18 + -1;
            } while (lVar18 != 0);
            lVar18 = *param_2;
            if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
              puVar14 = (undefined8 *)(lVar18 + 0x20);
              puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x50);
              if (puVar15 != puVar14) {
                if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                  puVar14 = (undefined8 *)*puVar14;
                }
                FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                return 1;
              }
            }
          }
          else {
LAB_14007de4b:
            puVar15 = puVar14;
            if (7 < (ulonglong)puVar14[3]) {
              puVar15 = (undefined8 *)*puVar14;
            }
            if (puVar14[2] == 5) {
              pwVar13 = L"GENRE";
              lVar18 = 5;
              do {
                if (*(wchar_t *)((longlong)pwVar13 + (longlong)(puVar15 + -0x2806a29e)) != *pwVar13)
                goto LAB_14007decb;
                pwVar13 = pwVar13 + 1;
                lVar18 = lVar18 + -1;
              } while (lVar18 != 0);
              lVar18 = *param_2;
              if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                puVar14 = (undefined8 *)(lVar18 + 0x20);
                puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x70);
                if (puVar15 != puVar14) {
                  if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                    puVar14 = (undefined8 *)*puVar14;
                  }
                  FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                  return 1;
                }
              }
            }
            else {
LAB_14007decb:
              puVar15 = puVar14;
              if (7 < (ulonglong)puVar14[3]) {
                puVar15 = (undefined8 *)*puVar14;
              }
              if (puVar14[2] == 6) {
                pwVar13 = L"DESIGN";
                lVar18 = 6;
                do {
                  if (*(wchar_t *)((longlong)pwVar13 + (longlong)(puVar15 + -0x28071593)) !=
                      *pwVar13) goto LAB_14007df4e;
                  pwVar13 = pwVar13 + 1;
                  lVar18 = lVar18 + -1;
                } while (lVar18 != 0);
                lVar18 = *param_2;
                if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                  puVar14 = (undefined8 *)(lVar18 + 0x20);
                  puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x90);
                  if (puVar15 != puVar14) {
                    if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                      puVar14 = (undefined8 *)*puVar14;
                    }
                    FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                    return 1;
                  }
                }
              }
              else {
LAB_14007df4e:
                puVar15 = puVar14;
                if (7 < (ulonglong)puVar14[3]) {
                  puVar15 = (undefined8 *)*puVar14;
                }
                if (puVar14[2] == 4) {
                  psVar11 = &DAT_14038aca8;
                  lVar18 = 4;
                  do {
                    if (*(short *)((longlong)(puVar15 + -0x28071595) + (longlong)psVar11) !=
                        *psVar11) goto LAB_14007e030;
                    psVar11 = psVar11 + 1;
                    lVar18 = lVar18 + -1;
                  } while (lVar18 != 0);
                  if (1 < uVar16) {
                    puVar14 = (undefined8 *)(*param_2 + 0x20);
                    if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                      puVar14 = (undefined8 *)*puVar14;
                    }
                    iVar7 = FUN_1402a8c84(puVar14);
                    if (0 < iVar7) {
                      puVar14 = (undefined8 *)(*param_2 + 0x20);
                      if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                        puVar14 = (undefined8 *)*puVar14;
                      }
                      iVar7 = FUN_1402a8c84(puVar14);
                      if (4 < iVar7) {
                        *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0xb0) = 5;
                        return 1;
                      }
                    }
                    puVar14 = (undefined8 *)(*param_2 + 0x20);
                    if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                      puVar14 = (undefined8 *)*puVar14;
                    }
                    iVar7 = FUN_1402a8c84(puVar14);
                    if (0 < iVar7) {
                      puVar14 = (undefined8 *)(*param_2 + 0x20);
                      if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                        puVar14 = (undefined8 *)*puVar14;
                      }
                      uVar6 = FUN_1402a8c84(puVar14);
                    }
                    *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0xb0) = uVar6;
                    return 1;
                  }
                }
                else {
LAB_14007e030:
                  puVar15 = puVar14;
                  if (7 < (ulonglong)puVar14[3]) {
                    puVar15 = (undefined8 *)*puVar14;
                  }
                  if (puVar14[2] == 6) {
                    pwVar13 = L"WEATTR";
                    lVar18 = 6;
                    do {
                      if (*(wchar_t *)((longlong)(puVar15 + -0x28071597) + (longlong)pwVar13) !=
                          *pwVar13) goto LAB_14007e0af;
                      pwVar13 = pwVar13 + 1;
                      lVar18 = lVar18 + -1;
                    } while (lVar18 != 0);
                    lVar18 = *param_2;
                    if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                      puVar14 = (undefined8 *)(lVar18 + 0x20);
                      puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0xd8);
                      if (puVar15 != puVar14) {
                        if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                          puVar14 = (undefined8 *)*puVar14;
                        }
                        FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                        return 1;
                      }
                    }
                  }
                  else {
LAB_14007e0af:
                    puVar15 = puVar14;
                    if (7 < (ulonglong)puVar14[3]) {
                      puVar15 = (undefined8 *)*puVar14;
                    }
                    if (puVar14[2] == 5) {
                      pwVar13 = L"LEVEL";
                      lVar18 = 5;
                      do {
                        if (*(wchar_t *)((longlong)(puVar15 + -0x28071599) + (longlong)pwVar13) !=
                            *pwVar13) goto LAB_14007e12e;
                        pwVar13 = pwVar13 + 1;
                        lVar18 = lVar18 + -1;
                      } while (lVar18 != 0);
                      lVar18 = *param_2;
                      if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                        puVar14 = (undefined8 *)(lVar18 + 0x20);
                        puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0xb8);
                        if (puVar15 != puVar14) {
                          if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                            puVar14 = (undefined8 *)*puVar14;
                          }
                          FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                          return 1;
                        }
                      }
                    }
                    else {
LAB_14007e12e:
                      puVar15 = puVar14;
                      if (7 < (ulonglong)puVar14[3]) {
                        puVar15 = (undefined8 *)*puVar14;
                      }
                      if (puVar14[2] == 5) {
                        pwVar13 = L"CONST";
                        lVar18 = 5;
                        do {
                          if (*(wchar_t *)((longlong)(puVar15 + -0x2807159b) + (longlong)pwVar13) !=
                              *pwVar13) goto LAB_14007e197;
                          pwVar13 = pwVar13 + 1;
                          lVar18 = lVar18 + -1;
                        } while (lVar18 != 0);
                        if (1 < uVar16) {
                          puVar14 = (undefined8 *)(*param_2 + 0x20);
                          if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                            puVar14 = (undefined8 *)*puVar14;
                          }
                          uVar8 = FUN_1402ad1bc(puVar14);
                          *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0xf8) = uVar8;
                          return 1;
                        }
                      }
                      else {
LAB_14007e197:
                        puVar15 = puVar14;
                        if (7 < (ulonglong)puVar14[3]) {
                          puVar15 = (undefined8 *)*puVar14;
                        }
                        if (puVar14[2] == 6) {
                          pwVar13 = L"SONGID";
                          lVar18 = 6;
                          do {
                            if (*(wchar_t *)((longlong)(puVar15 + -0x2806a2af) + (longlong)pwVar13)
                                != *pwVar13) goto LAB_14007e21e;
                            pwVar13 = pwVar13 + 1;
                            lVar18 = lVar18 + -1;
                          } while (lVar18 != 0);
                          lVar18 = *param_2;
                          if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                            puVar14 = (undefined8 *)(lVar18 + 0x20);
                            puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x100);
                            if (puVar15 != puVar14) {
                              if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                puVar14 = (undefined8 *)*puVar14;
                              }
                              FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                              return 1;
                            }
                          }
                        }
                        else {
LAB_14007e21e:
                          puVar15 = puVar14;
                          if (7 < (ulonglong)puVar14[3]) {
                            puVar15 = (undefined8 *)*puVar14;
                          }
                          if (puVar14[2] == 3) {
                            psVar11 = &DAT_140351588;
                            lVar18 = 3;
                            do {
                              if (*(short *)((longlong)(puVar15 + -0x2806a2b1) + (longlong)psVar11)
                                  != *psVar11) goto LAB_14007e29e;
                              psVar11 = psVar11 + 1;
                              lVar18 = lVar18 + -1;
                            } while (lVar18 != 0);
                            lVar18 = *param_2;
                            if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                              puVar14 = (undefined8 *)(lVar18 + 0x20);
                              puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x120);
                              if (puVar15 != puVar14) {
                                if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                  puVar14 = (undefined8 *)*puVar14;
                                }
                                FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                                return 1;
                              }
                            }
                          }
                          else {
LAB_14007e29e:
                            puVar15 = puVar14;
                            if (7 < (ulonglong)puVar14[3]) {
                              puVar15 = (undefined8 *)*puVar14;
                            }
                            if (puVar14[2] == 6) {
                              psVar11 = &DAT_14038ace8;
                              lVar18 = 6;
                              do {
                                if (*(short *)((longlong)(puVar15 + -0x2807159d) + (longlong)psVar11
                                              ) != *psVar11) goto LAB_14007e307;
                                psVar11 = psVar11 + 1;
                                lVar18 = lVar18 + -1;
                              } while (lVar18 != 0);
                              if (1 < uVar16) {
                                puVar14 = (undefined8 *)(*param_2 + 0x20);
                                if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                  puVar14 = (undefined8 *)*puVar14;
                                }
                                uVar8 = FUN_1402ad1bc(puVar14);
                                *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x140) = uVar8;
                                return 1;
                              }
                            }
                            else {
LAB_14007e307:
                              puVar15 = puVar14;
                              if (7 < (ulonglong)puVar14[3]) {
                                puVar15 = (undefined8 *)*puVar14;
                              }
                              if (puVar14[2] == 6) {
                                psVar11 = &DAT_14038acf8;
                                lVar18 = 6;
                                do {
                                  if (*(short *)((longlong)(puVar15 + -0x2807159f) +
                                                (longlong)psVar11) != *psVar11) goto LAB_14007e399;
                                  psVar11 = psVar11 + 1;
                                  lVar18 = lVar18 + -1;
                                } while (lVar18 != 0);
                                if (2 < uVar16) {
                                  puVar14 = (undefined8 *)(*param_2 + 0x20);
                                  if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                    puVar14 = (undefined8 *)*puVar14;
                                  }
                                  uVar8 = FUN_1402ad1bc(puVar14);
                                  *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x148) = uVar8;
                                  puVar14 = (undefined8 *)(*param_2 + 0x40);
                                  if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                    puVar14 = (undefined8 *)*puVar14;
                                  }
                                  uVar8 = FUN_1402ad1bc(puVar14);
                                  *(undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x150) = uVar8;
                                  return 1;
                                }
                              }
                              else {
LAB_14007e399:
                                puVar15 = puVar14;
                                if (7 < (ulonglong)puVar14[3]) {
                                  puVar15 = (undefined8 *)*puVar14;
                                }
                                if (puVar14[2] == 6) {
                                  pwVar13 = L"JACKET";
                                  lVar18 = 6;
                                  do {
                                    if (*(wchar_t *)
                                         ((longlong)(puVar15 + -0x2806a2b8) + (longlong)pwVar13) !=
                                        *pwVar13) goto LAB_14007e41e;
                                    pwVar13 = pwVar13 + 1;
                                    lVar18 = lVar18 + -1;
                                  } while (lVar18 != 0);
                                  lVar18 = *param_2;
                                  if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                                    puVar14 = (undefined8 *)(lVar18 + 0x20);
                                    puVar15 = (undefined8 *)(*(longlong *)(param_1 + 0x28) + 0x158);
                                    if (puVar15 != puVar14) {
                                      if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                        puVar14 = (undefined8 *)*puVar14;
                                      }
                                      FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30));
                                      return 1;
                                    }
                                  }
                                }
                                else {
LAB_14007e41e:
                                  puVar15 = puVar14;
                                  if (7 < (ulonglong)puVar14[3]) {
                                    puVar15 = (undefined8 *)*puVar14;
                                  }
                                  if (puVar14[2] == 5) {
                                    psVar11 = &DAT_14038ad08;
                                    lVar18 = 5;
                                    do {
                                      if (*(short *)((longlong)psVar11 +
                                                    (longlong)(puVar15 + -0x280715a1)) != *psVar11)
                                      goto LAB_14007e49e;
                                      psVar11 = psVar11 + 1;
                                      lVar18 = lVar18 + -1;
                                    } while (lVar18 != 0);
                                    lVar18 = *param_2;
                                    if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                                      puVar14 = (undefined8 *)(lVar18 + 0x20);
                                      puVar15 = (undefined8 *)
                                                (*(longlong *)(param_1 + 0x28) + 0x178);
                                      if (puVar15 != puVar14) {
                                        if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                          puVar14 = (undefined8 *)*puVar14;
                                        }
                                        FUN_14000cf80(puVar15,puVar14,*(undefined8 *)(lVar18 + 0x30)
                                                     );
                                        return 1;
                                      }
                                    }
                                  }
                                  else {
LAB_14007e49e:
                                    puVar15 = puVar14;
                                    if (7 < (ulonglong)puVar14[3]) {
                                      puVar15 = (undefined8 *)*puVar14;
                                    }
                                    if (puVar14[2] == 7) {
                                      pwVar13 = L"BGSCENE";
                                      lVar18 = 7;
                                      do {
                                        if (*(wchar_t *)
                                             ((longlong)pwVar13 + (longlong)(puVar15 + -0x2806a2ba))
                                            != *pwVar13) goto LAB_14007e51e;
                                        pwVar13 = pwVar13 + 1;
                                        lVar18 = lVar18 + -1;
                                      } while (lVar18 != 0);
                                      lVar18 = *param_2;
                                      if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                                        puVar14 = (undefined8 *)(lVar18 + 0x20);
                                        puVar15 = (undefined8 *)
                                                  (*(longlong *)(param_1 + 0x28) + 0x198);
                                        if (puVar15 != puVar14) {
                                          if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                            puVar14 = (undefined8 *)*puVar14;
                                          }
                                          FUN_14000cf80(puVar15,puVar14,
                                                        *(undefined8 *)(lVar18 + 0x30));
                                          return 1;
                                        }
                                      }
                                    }
                                    else {
LAB_14007e51e:
                                      puVar15 = puVar14;
                                      if (7 < (ulonglong)puVar14[3]) {
                                        puVar15 = (undefined8 *)*puVar14;
                                      }
                                      local_198._4_4_ = SUB84(plVar12,4);
                                      if (puVar14[2] == 6) {
                                        psVar11 = &DAT_14038ad18;
                                        lVar18 = 6;
                                        do {
                                          if (*(short *)((longlong)psVar11 +
                                                        (longlong)(puVar15 + -0x280715a3)) !=
                                              *psVar11) goto LAB_14007e658;
                                          psVar11 = psVar11 + 1;
                                          lVar18 = lVar18 + -1;
                                        } while (lVar18 != 0);
                                        if (2 < uVar16) {
                                          lVar18 = *param_2;
                                          puVar14 = (undefined8 *)(lVar18 + 0x20);
                                          if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                            puVar14 = (undefined8 *)*puVar14;
                                          }
                                          if (*(longlong *)(lVar18 + 0x30) != 7) {
                                            return 1;
                                          }
                                          pwVar13 = L"PASSIVE";
                                          lVar18 = 7;
                                          do {
                                            if (*(wchar_t *)
                                                 ((longlong)pwVar13 +
                                                 (longlong)(puVar14 + -0x2807154e)) != *pwVar13) {
                                              return 1;
                                            }
                                            pwVar13 = pwVar13 + 1;
                                            lVar18 = lVar18 + -1;
                                          } while (lVar18 != 0);
                                          lVar18 = *param_2;
                                          uStack_a8 = 0;
                                          local_a0 = 0;
                                          local_98 = 7;
                                          local_b0 = 0;
                                          local_198 = (longlong *)CONCAT44(local_198._4_4_,1);
                                          if (*(ulonglong *)(lVar18 + 0x58) < 8) {
                                            puVar9 = (ushort *)(lVar18 + 0x40);
                                          }
                                          else {
                                            puVar9 = *(ushort **)(lVar18 + 0x40);
                                          }
                                          puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50);
                                          for (; puVar9 != puVar3; puVar9 = puVar9 + 1) {
                                            uVar4 = *puVar9;
                                            iVar7 = uVar4 + 0x20;
                                            if (0x19 < (ushort)(uVar4 - 0x41)) {
                                              iVar7 = CONCAT22((short)((uint)iVar7 >> 0x10),uVar4);
                                            }
                                            FUN_1400027d0(&local_b0,iVar7);
                                          }
                                          bVar5 = FUN_140003590(&local_b0);
                                          *(byte *)(*(longlong *)(param_1 + 0x28) + 0x1b8) =
                                               bVar5 ^ 1;
                                          FUN_140002a40(&local_b0);
                                          return 1;
                                        }
                                      }
LAB_14007e658:
                                      puVar15 = puVar14;
                                      if (7 < (ulonglong)puVar14[3]) {
                                        puVar15 = (undefined8 *)*puVar14;
                                      }
                                      local_198 = plVar1;
                                      if (puVar14[2] == 6) {
                                        psVar11 = &DAT_14038ad28;
                                        lVar18 = 6;
                                        do {
                                          if (*(short *)((longlong)psVar11 +
                                                        (longlong)(puVar15 + -0x280715a5)) !=
                                              *psVar11) goto LAB_14007e6de;
                                          psVar11 = psVar11 + 1;
                                          lVar18 = lVar18 + -1;
                                        } while (lVar18 != 0);
                                        lVar18 = *param_2;
                                        if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                                          puVar14 = (undefined8 *)(lVar18 + 0x20);
                                          puVar15 = (undefined8 *)
                                                    (*(longlong *)(param_1 + 0x28) + 0x1e8);
                                          if (puVar15 != puVar14) {
                                            if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                              puVar14 = (undefined8 *)*puVar14;
                                            }
                                            FUN_14000cf80(puVar15,puVar14,
                                                          *(undefined8 *)(lVar18 + 0x30));
                                            return 1;
                                          }
                                        }
                                      }
                                      else {
LAB_14007e6de:
                                        puVar15 = puVar14;
                                        if (7 < (ulonglong)puVar14[3]) {
                                          puVar15 = (undefined8 *)*puVar14;
                                        }
                                        if (puVar14[2] == 6) {
                                          pwVar13 = L"FLDCOL";
                                          lVar18 = 6;
                                          do {
                                            if (*(wchar_t *)
                                                 ((longlong)pwVar13 +
                                                 (longlong)(puVar15 + -0x280715a7)) != *pwVar13)
                                            goto LAB_14007e785;
                                            pwVar13 = pwVar13 + 1;
                                            lVar18 = lVar18 + -1;
                                          } while (lVar18 != 0);
                                          if (1 < uVar16) {
                                            lVar18 = *param_2;
                                            puVar14 = (undefined8 *)(lVar18 + 0x20);
                                            if (6 < *(uint *)(param_1 + 0xa0)) {
                                              if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                puVar14 = (undefined8 *)*puVar14;
                                              }
                                              uVar6 = FUN_1402a8c84(puVar14);
                                              *(undefined4 *)(*(longlong *)(param_1 + 0x28) + 0x1e0)
                                                   = uVar6;
                                              return 1;
                                            }
                                            puVar15 = (undefined8 *)
                                                      (*(longlong *)(param_1 + 0x28) + 0x1c0);
                                            if (puVar15 != puVar14) {
                                              if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                puVar14 = (undefined8 *)*puVar14;
                                              }
                                              FUN_14000cf80(puVar15,puVar14,
                                                            *(undefined8 *)(lVar18 + 0x30));
                                              return 1;
                                            }
                                          }
                                        }
                                        else {
LAB_14007e785:
                                          puVar15 = puVar14;
                                          if (7 < (ulonglong)puVar14[3]) {
                                            puVar15 = (undefined8 *)*puVar14;
                                          }
                                          if (puVar14[2] == 8) {
                                            pwVar13 = L"FLDSCENE";
                                            lVar18 = 8;
                                            do {
                                              if (*(wchar_t *)
                                                   ((longlong)pwVar13 +
                                                   (longlong)(puVar15 + -0x280715a9)) != *pwVar13)
                                              goto LAB_14007e804;
                                              pwVar13 = pwVar13 + 1;
                                              lVar18 = lVar18 + -1;
                                            } while (lVar18 != 0);
                                            lVar18 = *param_2;
                                            if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                                              puVar14 = (undefined8 *)(lVar18 + 0x20);
                                              puVar15 = (undefined8 *)
                                                        (*(longlong *)(param_1 + 0x28) + 0x208);
                                              if (puVar15 != puVar14) {
                                                if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                  puVar14 = (undefined8 *)*puVar14;
                                                }
                                                FUN_14000cf80(puVar15,puVar14,
                                                              *(undefined8 *)(lVar18 + 0x30));
                                                return 1;
                                              }
                                            }
                                          }
                                          else {
LAB_14007e804:
                                            puVar15 = puVar14;
                                            if (7 < (ulonglong)puVar14[3]) {
                                              puVar15 = (undefined8 *)*puVar14;
                                            }
                                            if (puVar14[2] == 5) {
                                              pwVar13 = L"TICKS";
                                              lVar18 = 5;
                                              do {
                                                if (*(wchar_t *)
                                                     ((longlong)pwVar13 +
                                                     (longlong)(puVar15 + -0x280715ac)) != *pwVar13)
                                                goto LAB_14007e869;
                                                pwVar13 = pwVar13 + 1;
                                                lVar18 = lVar18 + -1;
                                              } while (lVar18 != 0);
                                              if (1 < uVar16) {
                                                puVar14 = (undefined8 *)(*param_2 + 0x20);
                                                if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                                  puVar14 = (undefined8 *)*puVar14;
                                                }
                                                iVar7 = FUN_1402a8c84(puVar14);
                                                **(int **)(param_1 + 0x28) = iVar7 << 2;
                                                return 1;
                                              }
                                            }
                                            else {
LAB_14007e869:
                                              puVar15 = puVar14;
                                              if (7 < (ulonglong)puVar14[3]) {
                                                puVar15 = (undefined8 *)*puVar14;
                                              }
                                              if (puVar14[2] == 7) {
                                                pwVar13 = L"MAINTIL";
                                                lVar18 = 7;
                                                do {
                                                  if (*(wchar_t *)
                                                       ((longlong)(puVar15 + -0x2806a2ca) +
                                                       (longlong)pwVar13) != *pwVar13)
                                                  goto LAB_14007e8d5;
                                                  pwVar13 = pwVar13 + 1;
                                                  lVar18 = lVar18 + -1;
                                                } while (lVar18 != 0);
                                                if (1 < uVar16) {
                                                  puVar14 = (undefined8 *)(*param_2 + 0x20);
                                                  if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  uVar6 = FUN_1402a8c84(puVar14);
                                                  *(undefined4 *)
                                                   (*(longlong *)(param_1 + 0x28) + 0x228) = uVar6;
                                                  return 1;
                                                }
                                              }
                                              else {
LAB_14007e8d5:
                                                puVar15 = puVar14;
                                                if (7 < (ulonglong)puVar14[3]) {
                                                  puVar15 = (undefined8 *)*puVar14;
                                                }
                                                if (puVar14[2] == 7) {
                                                  psVar11 = &DAT_140351660;
                                                  lVar18 = 7;
                                                  do {
                                                    if (*(short *)((longlong)(puVar15 + -0x2806a2cc)
                                                                  + (longlong)psVar11) != *psVar11)
                                                    goto LAB_14007e93d;
                                                    psVar11 = psVar11 + 1;
                                                    lVar18 = lVar18 + -1;
                                                  } while (lVar18 != 0);
                                                  if (1 < uVar16) {
                                                    puVar14 = (undefined8 *)(*param_2 + 0x20);
                                                    if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                                      puVar14 = (undefined8 *)*puVar14;
                                                    }
                                                    uVar8 = FUN_1402ad1bc(puVar14);
                                                    *(undefined8 *)
                                                     (*(longlong *)(param_1 + 0x28) + 0x230) = uVar8
                                                    ;
                                                    return 1;
                                                  }
                                                }
                                                else {
LAB_14007e93d:
                                                  puVar15 = puVar14;
                                                  if (7 < (ulonglong)puVar14[3]) {
                                                    puVar15 = (undefined8 *)*puVar14;
                                                  }
                                                  if (puVar14[2] == 3) {
                                                    psVar11 = &DAT_140351788;
                                                    lVar18 = 3;
                                                    do {
                                                      if (*(short *)((longlong)
                                                                     (puVar15 + -0x2806a2f1) +
                                                                    (longlong)psVar11) != *psVar11)
                                                      goto LAB_14007e9dc;
                                                      psVar11 = psVar11 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    if (2 < uVar16) {
                                                      local_60 = FUN_14008cd20(*param_2 + 0x20);
                                                      puVar14 = (undefined8 *)(*param_2 + 0x40);
                                                      if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                                        puVar14 = (undefined8 *)*puVar14;
                                                      }
                                                      FUN_1402ad1bc(puVar14);
                                                      uStack_58 = CONCAT44(extraout_XMM0_Db,
                                                                           extraout_XMM0_Da);
                                                      puVar14 = *(undefined8 **)(param_1 + 0x58);
                                                      if (puVar14 ==
                                                          *(undefined8 **)(param_1 + 0x60)) {
                                                        FUN_14003cb70(param_1 + 0x50,puVar14,
                                                                      &local_60);
                                                        return 1;
                                                      }
                                                      *puVar14 = local_60;
                                                      puVar14[1] = uStack_58;
                                                      *(longlong *)(param_1 + 0x58) =
                                                           *(longlong *)(param_1 + 0x58) + 0x10;
                                                      return 1;
                                                    }
                                                  }
                                                  else {
LAB_14007e9dc:
                                                    puVar15 = puVar14;
                                                    if (7 < (ulonglong)puVar14[3]) {
                                                      puVar15 = (undefined8 *)*puVar14;
                                                    }
                                                    if (puVar14[2] == 4) {
                                                      psVar11 = &DAT_140351790;
                                                      lVar18 = 4;
                                                      do {
                                                        if (*(short *)((longlong)
                                                                       (puVar15 + -0x2806a2f2) +
                                                                      (longlong)psVar11) != *psVar11
                                                           ) goto LAB_14007eb9b;
                                                        psVar11 = psVar11 + 1;
                                                        lVar18 = lVar18 + -1;
                                                      } while (lVar18 != 0);
                                                      if (3 < uVar16) {
                                                        local_70 = (ushort *)0x0;
                                                        plStack_68 = (longlong *)0x0;
                                                        local_198 = (longlong *)FUN_1400f3188(0x40);
                                                        if (local_198 == (longlong *)0x0) {
                                                          plStack_68 = (longlong *)0x0;
                                                        }
                                                        else {
                                                          *local_198 = 0;
                                                          local_198[1] = 0;
                                                          *(undefined4 *)(local_198 + 1) = 1;
                                                          *(undefined4 *)((longlong)local_198 + 0xc)
                                                               = 1;
                                                          *local_198 = (longlong)
                                                                       std::
                                                  _Ref_count_obj2<ChuniChartEventBeatChange>::
                                                  vftable;
                                                  local_198[2] = 0;
                                                  local_198[3] = 0;
                                                  local_198[4] = 0;
                                                  local_198[5] = 0;
                                                  local_198[6] = 0;
                                                  local_198[7] = 0;
                                                  *(undefined4 *)(local_198 + 3) = 0;
                                                  local_198[4] = 0;
                                                  local_198[5] = 0;
                                                  local_198[2] = (longlong)
                                                                 ChuniChartEventBeatChange::vftable;
                                                  local_198[6] = 0;
                                                  *(undefined4 *)(local_198 + 7) = 1;
                                                  plStack_68 = local_198;
                                                  }
                                                  local_70 = (ushort *)(plStack_68 + 2);
                                                  puVar14 = (undefined8 *)(*param_2 + 0x20);
                                                  if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  uVar6 = FUN_1402a8c84(puVar14);
                                                  *(undefined4 *)(local_70 + 0x10) = uVar6;
                                                  puVar14 = (undefined8 *)(*param_2 + 0x40);
                                                  if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  uVar6 = FUN_1402a8c84(puVar14);
                                                  *(undefined4 *)(local_70 + 0x12) = uVar6;
                                                  puVar14 = (undefined8 *)(*param_2 + 0x60);
                                                  if (7 < *(ulonglong *)(*param_2 + 0x78)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  uVar6 = FUN_1402a8c84(puVar14);
                                                  *(undefined4 *)(local_70 + 0x14) = uVar6;
                                                  if (-1 < *(int *)(local_70 + 0x10)) {
                                                    lVar18 = *(longlong *)(param_1 + 0x28);
                                                    puVar14 = *(undefined8 **)(lVar18 + 0x378);
                                                    if (puVar14 == *(undefined8 **)(lVar18 + 0x380))
                                                    {
                                                      FUN_1400207a0(lVar18 + 0x370,puVar14,&local_70
                                                                   );
                                                    }
                                                    else {
                                                      *puVar14 = 0;
                                                      puVar14[1] = 0;
                                                      if (plStack_68 != (longlong *)0x0) {
                                                        LOCK();
                                                        *(int *)(plStack_68 + 1) =
                                                             (int)plStack_68[1] + 1;
                                                        UNLOCK();
                                                      }
                                                      *puVar14 = local_70;
                                                      puVar14[1] = plStack_68;
                                                      *(longlong *)(lVar18 + 0x378) =
                                                           *(longlong *)(lVar18 + 0x378) + 0x10;
                                                    }
                                                  }
                                                  plVar12 = plStack_68;
                                                  if (plStack_68 != (longlong *)0x0) {
                                                    LOCK();
                                                    plVar1 = plStack_68 + 1;
                                                    lVar18 = *plVar1;
                                                    *(int *)plVar1 = (int)*plVar1 + -1;
                                                    UNLOCK();
                                                    if ((int)lVar18 == 1) {
                                                      (**(code **)*plStack_68)(plStack_68);
                                                      LOCK();
                                                      piVar2 = (int *)((longlong)plVar12 + 0xc);
                                                      iVar7 = *piVar2;
                                                      *piVar2 = *piVar2 + -1;
                                                      UNLOCK();
                                                      if (iVar7 == 1) {
                                                        (**(code **)(*plVar12 + 8))(plVar12);
                                                        return 1;
                                                      }
                                                    }
                                                  }
                                                  }
                                                  }
                                                  else {
LAB_14007eb9b:
                                                    puVar15 = puVar14;
                                                    if (7 < (ulonglong)puVar14[3]) {
                                                      puVar15 = (undefined8 *)*puVar14;
                                                    }
                                                    if (puVar14[2] == 3) {
                                                      psVar11 = &DAT_1403517a0;
                                                      lVar18 = 3;
                                                      do {
                                                        if (*(short *)((longlong)
                                                                       (puVar15 + -0x2806a2f4) +
                                                                      (longlong)psVar11) != *psVar11
                                                           ) goto LAB_14007ec73;
                                                        psVar11 = psVar11 + 1;
                                                        lVar18 = lVar18 + -1;
                                                      } while (lVar18 != 0);
                                                      if (3 < uVar16) {
                                                        puVar14 = (undefined8 *)(*param_2 + 0x20);
                                                        if (7 < *(ulonglong *)(*param_2 + 0x38)) {
                                                          puVar14 = (undefined8 *)*puVar14;
                                                        }
                                                        local_40 = FUN_1402a8c84(puVar14);
                                                        uVar8 = FUN_14008cd20(*param_2 + 0x40);
                                                        uStack_3c = (undefined4)uVar8;
                                                        uStack_38 = (undefined4)
                                                                    ((ulonglong)uVar8 >> 0x20);
                                                        puVar14 = (undefined8 *)(*param_2 + 0x60);
                                                        if (7 < *(ulonglong *)(*param_2 + 0x78)) {
                                                          puVar14 = (undefined8 *)*puVar14;
                                                        }
                                                        FUN_1402ad1bc(puVar14);
                                                        local_30 = CONCAT44(extraout_XMM0_Db_00,
                                                                            extraout_XMM0_Da_00);
                                                        puVar14 = *(undefined8 **)(param_1 + 0x88);
                                                        if (puVar14 ==
                                                            *(undefined8 **)(param_1 + 0x90)) {
                                                          FUN_140075850(param_1 + 0x80,puVar14,
                                                                        &local_40);
                                                          return 1;
                                                        }
                                                        *puVar14 = CONCAT44(uStack_3c,local_40);
                                                        puVar14[1] = CONCAT44(uStack_34,uStack_38);
                                                        puVar14[2] = local_30;
                                                        *(longlong *)(param_1 + 0x88) =
                                                             *(longlong *)(param_1 + 0x88) + 0x18;
                                                        return 1;
                                                      }
                                                    }
                                                    else {
LAB_14007ec73:
                                                      puVar15 = puVar14;
                                                      if (7 < (ulonglong)puVar14[3]) {
                                                        puVar15 = (undefined8 *)*puVar14;
                                                      }
                                                      if (puVar14[2] == 6) {
                                                        psVar11 = &DAT_1403517a8;
                                                        lVar18 = 6;
                                                        do {
                                                          if (*(short *)((longlong)
                                                                         (puVar15 + -0x2806a2f5) +
                                                                        (longlong)psVar11) !=
                                                              *psVar11) goto LAB_14007ed1a;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        if (2 < uVar16) {
                                                          local_50 = FUN_14008cd20(*param_2 + 0x20);
                                                          puVar14 = (undefined8 *)(*param_2 + 0x40);
                                                          if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                                            puVar14 = (undefined8 *)*puVar14;
                                                          }
                                                          FUN_1402ad1bc(puVar14);
                                                          uStack_48 = CONCAT44(extraout_XMM0_Db_01,
                                                                               extraout_XMM0_Da_01);
                                                          puVar14 = *(undefined8 **)(param_1 + 0x70)
                                                          ;
                                                          if (puVar14 ==
                                                              *(undefined8 **)(param_1 + 0x78)) {
                                                            FUN_14003cb70(param_1 + 0x68,puVar14,
                                                                          &local_50);
                                                            return 1;
                                                          }
                                                          *puVar14 = local_50;
                                                          puVar14[1] = uStack_48;
                                                          *(longlong *)(param_1 + 0x70) =
                                                               *(longlong *)(param_1 + 0x70) + 0x10;
                                                          return 1;
                                                        }
                                                      }
                                                      else {
LAB_14007ed1a:
                                                        puVar15 = puVar14;
                                                        if (7 < (ulonglong)puVar14[3]) {
                                                          puVar15 = (undefined8 *)*puVar14;
                                                        }
                                                        if (puVar14[2] == 6) {
                                                          pwVar13 = L"USETIL";
                                                          lVar18 = 6;
                                                          do {
                                                            if (*(wchar_t *)
                                                                 ((longlong)(puVar15 + -0x280715ae)
                                                                 + (longlong)pwVar13) != *pwVar13)
                                                            goto LAB_14007ed82;
                                                            pwVar13 = pwVar13 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          if (1 < uVar16) {
                                                            puVar14 = (undefined8 *)
                                                                      (*param_2 + 0x20);
                                                            if (7 < *(ulonglong *)(*param_2 + 0x38))
                                                            {
                                                              puVar14 = (undefined8 *)*puVar14;
                                                            }
                                                            uVar6 = FUN_1402a8c84(puVar14);
                                                            *(undefined4 *)(param_1 + 0x98) = uVar6;
                                                            return 1;
                                                          }
                                                        }
                                                        else {
LAB_14007ed82:
                                                          puVar15 = puVar14;
                                                          if (7 < (ulonglong)puVar14[3]) {
                                                            puVar15 = (undefined8 *)*puVar14;
                                                          }
                                                          if (puVar14[2] == 4) {
                                                            psVar11 = &DAT_14038ad80;
                                                            lVar18 = 4;
                                                            do {
                                                              if (*(short *)((longlong)
                                                                             (puVar15 + -0x280715b0)
                                                                            + (longlong)psVar11) !=
                                                                  *psVar11) goto LAB_14007ffe1;
                                                              psVar11 = psVar11 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            if (2 < uVar16) {
                                                              lVar18 = *param_2;
                                                              puVar14 = (undefined8 *)
                                                                        (lVar18 + 0x20);
                                                              if (7 < *(ulonglong *)(lVar18 + 0x38))
                                                              {
                                                                puVar14 = (undefined8 *)*puVar14;
                                                              }
                                                              if (*(longlong *)(lVar18 + 0x30) == 7)
                                                              {
                                                                puVar9 = &DAT_14038aac8;
                                                                lVar18 = 7;
                                                                do {
                                                                  if (*(ushort *)
                                                                       ((longlong)
                                                                        (puVar14 + -0x28071559) +
                                                                       (longlong)puVar9) != *puVar9)
                                                                  {
                                                                    iVar7 = 1;
                                                                    if (*(ushort *)
                                                                         ((longlong)
                                                                          (puVar14 + -0x28071559) +
                                                                         (longlong)puVar9) < *puVar9
                                                                       ) {
                                                                      iVar7 = -1;
                                                                    }
                                                                    goto LAB_14007ef2e;
                                                                  }
                                                                  puVar9 = puVar9 + 1;
                                                                  lVar18 = lVar18 + -1;
                                                                } while (lVar18 != 0);
                                                                iVar7 = 0;
LAB_14007ef2e:
                                                                lVar18 = *param_2;
                                                                if (iVar7 == 0) {
                                                                  puVar9 = (ushort *)(lVar18 + 0x40)
                                                                  ;
                                                                  uStack_188 = 0;
                                                                  local_180 = 0;
                                                                  local_178 = 7;
                                                                  local_190 = (undefined8 *******)
                                                                              0x0;
                                                                  local_198 = (longlong *)
                                                                              CONCAT44(local_198.
                                                                                       _4_4_,4);
                                                                  if (7 < *(ulonglong *)
                                                                           (lVar18 + 0x58)) {
                                                                    puVar9 = *(ushort **)puVar9;
                                                                  }
                                                                  puVar3 = puVar9 + *(longlong *)
                                                                                     (lVar18 + 0x50)
                                                                  ;
                                                                  for (; puVar9 != puVar3;
                                                                      puVar9 = puVar9 + 1) {
                                                                    uVar4 = *puVar9;
                                                                    iVar7 = uVar4 + 0x20;
                                                                    if (0x19 < (ushort)(uVar4 - 0x41
                                                                                       )) {
                                                                      iVar7 = CONCAT22((short)((uint
                                                  )iVar7 >> 0x10),uVar4);
                                                  }
                                                  FUN_1400027d0(&local_190,iVar7);
                                                  }
                                                  pppppppuVar17 = &local_190;
                                                  if (7 < local_178) {
                                                    pppppppuVar17 = local_190;
                                                  }
                                                  if (local_180 == 1) {
                                                    psVar11 = &DAT_140347924;
                                                    lVar18 = 1;
                                                    do {
                                                      if (*(short *)((longlong)psVar11 +
                                                                    (longlong)pppppppuVar17 +
                                                                    -0x140347924) != *psVar11)
                                                      goto LAB_14007f00b;
                                                      psVar11 = psVar11 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    uVar10 = 1;
                                                  }
                                                  else {
LAB_14007f00b:
                                                    pppppppuVar17 = &local_190;
                                                    if (7 < local_178) {
                                                      pppppppuVar17 = local_190;
                                                    }
                                                    if (local_180 == 4) {
                                                      psVar11 = &DAT_140347928;
                                                      lVar18 = 4;
                                                      do {
                                                        if (*(short *)((longlong)psVar11 +
                                                                      (longlong)
                                                                      (pppppppuVar17 + -0x28068f25))
                                                            != *psVar11) goto LAB_14007f04f;
                                                        psVar11 = psVar11 + 1;
                                                        lVar18 = lVar18 + -1;
                                                      } while (lVar18 != 0);
                                                      uVar10 = 1;
                                                    }
                                                    else {
LAB_14007f04f:
                                                      pppppppuVar17 = &local_190;
                                                      if (7 < local_178) {
                                                        pppppppuVar17 = local_190;
                                                      }
                                                      if (local_180 == 1) {
                                                        psVar11 = &DAT_140347934;
                                                        lVar18 = 1;
                                                        do {
                                                          if (*(short *)((longlong)psVar11 +
                                                                        (longlong)pppppppuVar17 +
                                                                        -0x140347934) != *psVar11)
                                                          goto LAB_14007f09b;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007f09b:
                                                        pppppppuVar17 = &local_190;
                                                        if (7 < local_178) {
                                                          pppppppuVar17 = local_190;
                                                        }
                                                        if (local_180 == 3) {
                                                          psVar11 = &DAT_140347938;
                                                          lVar18 = 3;
                                                          do {
                                                            if (*(short *)((longlong)psVar11 +
                                                                          (longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f27)) != *psVar11)
                                                            goto LAB_14007f0dc;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007f0dc:
                                                          pppppppuVar17 = &local_190;
                                                          if (7 < local_178) {
                                                            pppppppuVar17 = local_190;
                                                          }
                                                          if (local_180 == 6) {
                                                            pwVar13 = L"enable";
                                                            lVar18 = 6;
                                                            do {
                                                              if (*(wchar_t *)
                                                                   ((longlong)
                                                                    (pppppppuVar17 + -0x28068f28) +
                                                                   (longlong)pwVar13) != *pwVar13)
                                                              goto LAB_14007f119;
                                                              pwVar13 = pwVar13 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007f119:
                                                            pppppppuVar17 = &local_190;
                                                            if (7 < local_178) {
                                                              pppppppuVar17 = local_190;
                                                            }
                                                            if (local_180 == 7) {
                                                              pwVar13 = L"enabled";
                                                              lVar18 = 7;
                                                              do {
                                                                if (*(wchar_t *)
                                                                     ((longlong)
                                                                      (pppppppuVar17 + -0x28068f2a)
                                                                     + (longlong)pwVar13) !=
                                                                    *pwVar13) goto LAB_14007f158;
                                                                pwVar13 = pwVar13 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007f158:
                                                              uVar10 = 0;
                                                            }
                                                          }
                                                        }
                                                      }
                                                    }
                                                  }
                                                  *(undefined1 *)
                                                   (*(longlong *)(param_1 + 0x28) + 0x238) = uVar10;
                                                  FUN_140002a40(&local_190);
                                                  lVar18 = *(longlong *)(param_1 + 0x28);
                                                  if (*(char *)(lVar18 + 0x238) == '\0') {
                                                    return 1;
                                                  }
                                                  if (*(char *)(lVar18 + 0x23a) == '\0') {
                                                    return 1;
                                                  }
                                                  *(undefined1 *)(lVar18 + 0x23a) = 0;
                                                  return 1;
                                                  }
                                                  }
                                                  else {
                                                    lVar18 = *param_2;
                                                  }
                                                  puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                  if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  if (*(longlong *)(lVar18 + 0x30) == 7) {
                                                    pwVar13 = L"SOFFSET";
                                                    lVar18 = 7;
                                                    do {
                                                      if (*(wchar_t *)
                                                           ((longlong)(puVar14 + -0x2806a2d1) +
                                                           (longlong)pwVar13) != *pwVar13) {
                                                        iVar7 = 1;
                                                        if ((ushort)*(wchar_t *)
                                                                     ((longlong)
                                                                      (puVar14 + -0x2806a2d1) +
                                                                     (longlong)pwVar13) <
                                                            (ushort)*pwVar13) {
                                                          iVar7 = -1;
                                                        }
                                                        goto LAB_14007f1c2;
                                                      }
                                                      pwVar13 = pwVar13 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    iVar7 = 0;
LAB_14007f1c2:
                                                    lVar18 = *param_2;
                                                    if (iVar7 == 0) {
                                                      puVar9 = (ushort *)(lVar18 + 0x40);
                                                      uStack_168 = 0;
                                                      local_160 = 0;
                                                      local_158 = 7;
                                                      local_170 = (undefined8 *******)0x0;
                                                      local_198 = (longlong *)
                                                                  CONCAT44(local_198._4_4_,8);
                                                      if (7 < *(ulonglong *)(lVar18 + 0x58)) {
                                                        puVar9 = *(ushort **)puVar9;
                                                      }
                                                      puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50)
                                                      ;
                                                      for (; puVar9 != puVar3; puVar9 = puVar9 + 1)
                                                      {
                                                        uVar4 = *puVar9;
                                                        iVar7 = uVar4 + 0x20;
                                                        if (0x19 < (ushort)(uVar4 - 0x41)) {
                                                          iVar7 = CONCAT22((short)((uint)iVar7 >>
                                                                                  0x10),uVar4);
                                                        }
                                                        FUN_1400027d0(&local_170,iVar7);
                                                      }
                                                      pppppppuVar17 = &local_170;
                                                      if (7 < local_158) {
                                                        pppppppuVar17 = local_170;
                                                      }
                                                      if (local_160 == 1) {
                                                        psVar11 = &DAT_140347924;
                                                        lVar18 = 1;
                                                        do {
                                                          if (*(short *)((longlong)pppppppuVar17 +
                                                                         -0x140347924 +
                                                                        (longlong)psVar11) !=
                                                              *psVar11) goto LAB_14007f29b;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007f29b:
                                                        pppppppuVar17 = &local_170;
                                                        if (7 < local_158) {
                                                          pppppppuVar17 = local_170;
                                                        }
                                                        if (local_160 == 4) {
                                                          psVar11 = &DAT_140347928;
                                                          lVar18 = 4;
                                                          do {
                                                            if (*(short *)((longlong)
                                                                           (pppppppuVar17 +
                                                                           -0x28068f25) +
                                                                          (longlong)psVar11) !=
                                                                *psVar11) goto LAB_14007f2df;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007f2df:
                                                          pppppppuVar17 = &local_170;
                                                          if (7 < local_158) {
                                                            pppppppuVar17 = local_170;
                                                          }
                                                          if (local_160 == 1) {
                                                            psVar11 = &DAT_140347934;
                                                            lVar18 = 1;
                                                            do {
                                                              if (*(short *)((longlong)pppppppuVar17
                                                                             + -0x140347934 +
                                                                            (longlong)psVar11) !=
                                                                  *psVar11) goto LAB_14007f32b;
                                                              psVar11 = psVar11 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007f32b:
                                                            pppppppuVar17 = &local_170;
                                                            if (7 < local_158) {
                                                              pppppppuVar17 = local_170;
                                                            }
                                                            if (local_160 == 3) {
                                                              psVar11 = &DAT_140347938;
                                                              lVar18 = 3;
                                                              do {
                                                                if (*(short *)((longlong)
                                                                               (pppppppuVar17 +
                                                                               -0x28068f27) +
                                                                              (longlong)psVar11) !=
                                                                    *psVar11) goto LAB_14007f36c;
                                                                psVar11 = psVar11 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007f36c:
                                                              pppppppuVar17 = &local_170;
                                                              if (7 < local_158) {
                                                                pppppppuVar17 = local_170;
                                                              }
                                                              if (local_160 == 6) {
                                                                pwVar13 = L"enable";
                                                                lVar18 = 6;
                                                                do {
                                                                  if (*(wchar_t *)
                                                                       ((longlong)
                                                                        (pppppppuVar17 + -0x28068f28
                                                                        ) + (longlong)pwVar13) !=
                                                                      *pwVar13) goto LAB_14007f3a9;
                                                                  pwVar13 = pwVar13 + 1;
                                                                  lVar18 = lVar18 + -1;
                                                                } while (lVar18 != 0);
                                                                uVar10 = 1;
                                                              }
                                                              else {
LAB_14007f3a9:
                                                                pppppppuVar17 = &local_170;
                                                                if (7 < local_158) {
                                                                  pppppppuVar17 = local_170;
                                                                }
                                                                if (local_160 == 7) {
                                                                  pwVar13 = L"enabled";
                                                                  lVar18 = 7;
                                                                  do {
                                                                    if (*(wchar_t *)
                                                                         ((longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f2a) +
                                                                         (longlong)pwVar13) !=
                                                                        *pwVar13)
                                                                    goto LAB_14007f3e8;
                                                                    pwVar13 = pwVar13 + 1;
                                                                    lVar18 = lVar18 + -1;
                                                                  } while (lVar18 != 0);
                                                                  uVar10 = 1;
                                                                }
                                                                else {
LAB_14007f3e8:
                                                                  uVar10 = 0;
                                                                }
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                      *(undefined1 *)
                                                       (*(longlong *)(param_1 + 0x28) + 0x239) =
                                                           uVar10;
                                                      FUN_140002a40(&local_170);
                                                      return 1;
                                                    }
                                                  }
                                                  else {
                                                    lVar18 = *param_2;
                                                  }
                                                  puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                  if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  if (*(longlong *)(lVar18 + 0x30) == 5) {
                                                    pwVar13 = L"CLICK";
                                                    lVar18 = 5;
                                                    do {
                                                      if (*(wchar_t *)
                                                           ((longlong)(puVar14 + -0x2807155d) +
                                                           (longlong)pwVar13) != *pwVar13) {
                                                        iVar7 = 1;
                                                        if ((ushort)*(wchar_t *)
                                                                     ((longlong)
                                                                      (puVar14 + -0x2807155d) +
                                                                     (longlong)pwVar13) <
                                                            (ushort)*pwVar13) {
                                                          iVar7 = -1;
                                                        }
                                                        goto LAB_14007f42e;
                                                      }
                                                      pwVar13 = pwVar13 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    iVar7 = 0;
LAB_14007f42e:
                                                    lVar18 = *param_2;
                                                    if (iVar7 == 0) {
                                                      puVar9 = (ushort *)(lVar18 + 0x40);
                                                      uStack_148 = 0;
                                                      local_140 = 0;
                                                      local_138 = 7;
                                                      local_150 = (undefined8 *******)0x0;
                                                      local_198 = (longlong *)
                                                                  CONCAT44(local_198._4_4_,0x10);
                                                      if (7 < *(ulonglong *)(lVar18 + 0x58)) {
                                                        puVar9 = *(ushort **)puVar9;
                                                      }
                                                      puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50)
                                                      ;
                                                      for (; puVar9 != puVar3; puVar9 = puVar9 + 1)
                                                      {
                                                        uVar4 = *puVar9;
                                                        iVar7 = uVar4 + 0x20;
                                                        if (0x19 < (ushort)(uVar4 - 0x41)) {
                                                          iVar7 = CONCAT22((short)((uint)iVar7 >>
                                                                                  0x10),uVar4);
                                                        }
                                                        FUN_1400027d0(&local_150,iVar7);
                                                      }
                                                      pppppppuVar17 = &local_150;
                                                      if (7 < local_138) {
                                                        pppppppuVar17 = local_150;
                                                      }
                                                      if (local_140 == 1) {
                                                        psVar11 = &DAT_140347924;
                                                        lVar18 = 1;
                                                        do {
                                                          if (*(short *)((longlong)psVar11 +
                                                                        (longlong)pppppppuVar17 +
                                                                        -0x140347924) != *psVar11)
                                                          goto LAB_14007f50b;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007f50b:
                                                        pppppppuVar17 = &local_150;
                                                        if (7 < local_138) {
                                                          pppppppuVar17 = local_150;
                                                        }
                                                        if (local_140 == 4) {
                                                          psVar11 = &DAT_140347928;
                                                          lVar18 = 4;
                                                          do {
                                                            if (*(short *)((longlong)psVar11 +
                                                                          (longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f25)) != *psVar11)
                                                            goto LAB_14007f54f;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007f54f:
                                                          pppppppuVar17 = &local_150;
                                                          if (7 < local_138) {
                                                            pppppppuVar17 = local_150;
                                                          }
                                                          if (local_140 == 1) {
                                                            psVar11 = &DAT_140347934;
                                                            lVar18 = 1;
                                                            do {
                                                              if (*(short *)((longlong)psVar11 +
                                                                            (longlong)pppppppuVar17
                                                                            + -0x140347934) !=
                                                                  *psVar11) goto LAB_14007f59b;
                                                              psVar11 = psVar11 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007f59b:
                                                            pppppppuVar17 = &local_150;
                                                            if (7 < local_138) {
                                                              pppppppuVar17 = local_150;
                                                            }
                                                            if (local_140 == 3) {
                                                              psVar11 = &DAT_140347938;
                                                              lVar18 = 3;
                                                              do {
                                                                if (*(short *)((longlong)psVar11 +
                                                                              (longlong)
                                                                              (pppppppuVar17 +
                                                                              -0x28068f27)) !=
                                                                    *psVar11) goto LAB_14007f5dc;
                                                                psVar11 = psVar11 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007f5dc:
                                                              pppppppuVar17 = &local_150;
                                                              if (7 < local_138) {
                                                                pppppppuVar17 = local_150;
                                                              }
                                                              if (local_140 == 6) {
                                                                pwVar13 = L"enable";
                                                                lVar18 = 6;
                                                                do {
                                                                  if (*(wchar_t *)
                                                                       ((longlong)pwVar13 +
                                                                       (longlong)
                                                                       (pppppppuVar17 + -0x28068f28)
                                                                       ) != *pwVar13)
                                                                  goto LAB_14007f619;
                                                                  pwVar13 = pwVar13 + 1;
                                                                  lVar18 = lVar18 + -1;
                                                                } while (lVar18 != 0);
                                                                uVar10 = 1;
                                                              }
                                                              else {
LAB_14007f619:
                                                                pppppppuVar17 = &local_150;
                                                                if (7 < local_138) {
                                                                  pppppppuVar17 = local_150;
                                                                }
                                                                if (local_140 == 7) {
                                                                  pwVar13 = L"enabled";
                                                                  lVar18 = 7;
                                                                  do {
                                                                    if (*(wchar_t *)
                                                                         ((longlong)pwVar13 +
                                                                         (longlong)
                                                                         (pppppppuVar17 +
                                                                         -0x28068f2a)) != *pwVar13)
                                                                    goto LAB_14007f658;
                                                                    pwVar13 = pwVar13 + 1;
                                                                    lVar18 = lVar18 + -1;
                                                                  } while (lVar18 != 0);
                                                                  uVar10 = 1;
                                                                }
                                                                else {
LAB_14007f658:
                                                                  uVar10 = 0;
                                                                }
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                      *(undefined1 *)
                                                       (*(longlong *)(param_1 + 0x28) + 0x23a) =
                                                           uVar10;
                                                      FUN_140002a40(&local_150);
                                                      return 1;
                                                    }
                                                  }
                                                  else {
                                                    lVar18 = *param_2;
                                                  }
                                                  puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                  if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  if (*(longlong *)(lVar18 + 0x30) == 6) {
                                                    pwVar13 = L"EXLONG";
                                                    lVar18 = 6;
                                                    do {
                                                      if (*(wchar_t *)
                                                           ((longlong)pwVar13 +
                                                           (longlong)(puVar14 + -0x2806a2d6)) !=
                                                          *pwVar13) {
                                                        iVar7 = 1;
                                                        if ((ushort)*(wchar_t *)
                                                                     ((longlong)pwVar13 +
                                                                     (longlong)
                                                                     (puVar14 + -0x2806a2d6)) <
                                                            (ushort)*pwVar13) {
                                                          iVar7 = -1;
                                                        }
                                                        goto LAB_14007f69e;
                                                      }
                                                      pwVar13 = pwVar13 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    iVar7 = 0;
LAB_14007f69e:
                                                    lVar18 = *param_2;
                                                    if (iVar7 == 0) {
                                                      puVar9 = (ushort *)(lVar18 + 0x40);
                                                      uStack_128 = 0;
                                                      local_120 = 0;
                                                      local_118 = 7;
                                                      local_130 = (undefined8 *******)0x0;
                                                      local_198 = (longlong *)
                                                                  CONCAT44(local_198._4_4_,0x20);
                                                      if (7 < *(ulonglong *)(lVar18 + 0x58)) {
                                                        puVar9 = *(ushort **)puVar9;
                                                      }
                                                      puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50)
                                                      ;
                                                      for (; puVar9 != puVar3; puVar9 = puVar9 + 1)
                                                      {
                                                        uVar4 = *puVar9;
                                                        iVar7 = uVar4 + 0x20;
                                                        if (0x19 < (ushort)(uVar4 - 0x41)) {
                                                          iVar7 = CONCAT22((short)((uint)iVar7 >>
                                                                                  0x10),uVar4);
                                                        }
                                                        FUN_1400027d0(&local_130,iVar7);
                                                      }
                                                      pppppppuVar17 = &local_130;
                                                      if (7 < local_118) {
                                                        pppppppuVar17 = local_130;
                                                      }
                                                      if (local_120 == 1) {
                                                        psVar11 = &DAT_140347924;
                                                        lVar18 = 1;
                                                        do {
                                                          if (*(short *)((longlong)psVar11 +
                                                                        (longlong)pppppppuVar17 +
                                                                        -0x140347924) != *psVar11)
                                                          goto LAB_14007f76b;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007f76b:
                                                        pppppppuVar17 = &local_130;
                                                        if (7 < local_118) {
                                                          pppppppuVar17 = local_130;
                                                        }
                                                        if (local_120 == 4) {
                                                          psVar11 = &DAT_140347928;
                                                          lVar18 = 4;
                                                          do {
                                                            if (*(short *)((longlong)psVar11 +
                                                                          (longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f25)) != *psVar11)
                                                            goto LAB_14007f7ae;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007f7ae:
                                                          pppppppuVar17 = &local_130;
                                                          if (7 < local_118) {
                                                            pppppppuVar17 = local_130;
                                                          }
                                                          if (local_120 == 1) {
                                                            psVar11 = &DAT_140347934;
                                                            lVar18 = 1;
                                                            do {
                                                              if (*(short *)((longlong)psVar11 +
                                                                            (longlong)pppppppuVar17
                                                                            + -0x140347934) !=
                                                                  *psVar11) goto LAB_14007f7f1;
                                                              psVar11 = psVar11 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007f7f1:
                                                            pppppppuVar17 = &local_130;
                                                            if (7 < local_118) {
                                                              pppppppuVar17 = local_130;
                                                            }
                                                            if (local_120 == 3) {
                                                              psVar11 = &DAT_140347938;
                                                              lVar18 = 3;
                                                              do {
                                                                if (*(short *)((longlong)psVar11 +
                                                                              (longlong)
                                                                              (pppppppuVar17 +
                                                                              -0x28068f27)) !=
                                                                    *psVar11) goto LAB_14007f83b;
                                                                psVar11 = psVar11 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007f83b:
                                                              pppppppuVar17 = &local_130;
                                                              if (7 < local_118) {
                                                                pppppppuVar17 = local_130;
                                                              }
                                                              if (local_120 == 6) {
                                                                pwVar13 = L"enable";
                                                                lVar18 = 6;
                                                                do {
                                                                  if (*(wchar_t *)
                                                                       ((longlong)
                                                                        (pppppppuVar17 + -0x28068f28
                                                                        ) + (longlong)pwVar13) !=
                                                                      *pwVar13) goto LAB_14007f878;
                                                                  pwVar13 = pwVar13 + 1;
                                                                  lVar18 = lVar18 + -1;
                                                                } while (lVar18 != 0);
                                                                uVar10 = 1;
                                                              }
                                                              else {
LAB_14007f878:
                                                                pppppppuVar17 = &local_130;
                                                                if (7 < local_118) {
                                                                  pppppppuVar17 = local_130;
                                                                }
                                                                if (local_120 == 7) {
                                                                  pwVar13 = L"enabled";
                                                                  lVar18 = 7;
                                                                  do {
                                                                    if (*(wchar_t *)
                                                                         ((longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f2a) +
                                                                         (longlong)pwVar13) !=
                                                                        *pwVar13)
                                                                    goto LAB_14007f8b8;
                                                                    pwVar13 = pwVar13 + 1;
                                                                    lVar18 = lVar18 + -1;
                                                                  } while (lVar18 != 0);
                                                                  uVar10 = 1;
                                                                }
                                                                else {
LAB_14007f8b8:
                                                                  uVar10 = 0;
                                                                }
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                      *(undefined1 *)
                                                       (*(longlong *)(param_1 + 0x28) + 0x23b) =
                                                           uVar10;
                                                      FUN_140002a40(&local_130);
                                                      return 1;
                                                    }
                                                  }
                                                  else {
                                                    lVar18 = *param_2;
                                                  }
                                                  puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                  if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  if (*(longlong *)(lVar18 + 0x30) == 7) {
                                                    puVar9 = &DAT_14038aaf8;
                                                    lVar18 = 7;
                                                    do {
                                                      if (*(ushort *)
                                                           ((longlong)(puVar14 + -0x2807155f) +
                                                           (longlong)puVar9) != *puVar9) {
                                                        iVar7 = 1;
                                                        if (*(ushort *)
                                                             ((longlong)(puVar14 + -0x2807155f) +
                                                             (longlong)puVar9) < *puVar9) {
                                                          iVar7 = -1;
                                                        }
                                                        goto LAB_14007f8fd;
                                                      }
                                                      puVar9 = puVar9 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    iVar7 = 0;
LAB_14007f8fd:
                                                    lVar18 = *param_2;
                                                    if (iVar7 == 0) {
                                                      puVar9 = (ushort *)(lVar18 + 0x40);
                                                      uStack_108 = 0;
                                                      local_100 = 0;
                                                      local_f8 = 7;
                                                      local_110 = (undefined8 *******)0x0;
                                                      local_198 = (longlong *)
                                                                  CONCAT44(local_198._4_4_,0x40);
                                                      if (7 < *(ulonglong *)(lVar18 + 0x58)) {
                                                        puVar9 = *(ushort **)puVar9;
                                                      }
                                                      puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50)
                                                      ;
                                                      for (; puVar9 != puVar3; puVar9 = puVar9 + 1)
                                                      {
                                                        uVar4 = *puVar9;
                                                        iVar7 = uVar4 + 0x20;
                                                        if (0x19 < (ushort)(uVar4 - 0x41)) {
                                                          iVar7 = CONCAT22((short)((uint)iVar7 >>
                                                                                  0x10),uVar4);
                                                        }
                                                        FUN_1400027d0(&local_110,iVar7);
                                                      }
                                                      pppppppuVar17 = &local_110;
                                                      if (7 < local_f8) {
                                                        pppppppuVar17 = local_110;
                                                      }
                                                      if (local_100 == 1) {
                                                        psVar11 = &DAT_140347924;
                                                        lVar18 = 1;
                                                        do {
                                                          if (*(short *)((longlong)psVar11 +
                                                                        (longlong)pppppppuVar17 +
                                                                        -0x140347924) != *psVar11)
                                                          goto LAB_14007f9cb;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007f9cb:
                                                        pppppppuVar17 = &local_110;
                                                        if (7 < local_f8) {
                                                          pppppppuVar17 = local_110;
                                                        }
                                                        if (local_100 == 4) {
                                                          psVar11 = &DAT_140347928;
                                                          lVar18 = 4;
                                                          do {
                                                            if (*(short *)((longlong)psVar11 +
                                                                          (longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f25)) != *psVar11)
                                                            goto LAB_14007fa0e;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007fa0e:
                                                          pppppppuVar17 = &local_110;
                                                          if (7 < local_f8) {
                                                            pppppppuVar17 = local_110;
                                                          }
                                                          if (local_100 == 1) {
                                                            psVar11 = &DAT_140347934;
                                                            lVar18 = 1;
                                                            do {
                                                              if (*(short *)((longlong)psVar11 +
                                                                            (longlong)pppppppuVar17
                                                                            + -0x140347934) !=
                                                                  *psVar11) goto LAB_14007fa51;
                                                              psVar11 = psVar11 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007fa51:
                                                            pppppppuVar17 = &local_110;
                                                            if (7 < local_f8) {
                                                              pppppppuVar17 = local_110;
                                                            }
                                                            if (local_100 == 3) {
                                                              psVar11 = &DAT_140347938;
                                                              lVar18 = 3;
                                                              do {
                                                                if (*(short *)((longlong)psVar11 +
                                                                              (longlong)
                                                                              (pppppppuVar17 +
                                                                              -0x28068f27)) !=
                                                                    *psVar11) goto LAB_14007fa9b;
                                                                psVar11 = psVar11 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007fa9b:
                                                              pppppppuVar17 = &local_110;
                                                              if (7 < local_f8) {
                                                                pppppppuVar17 = local_110;
                                                              }
                                                              if (local_100 == 6) {
                                                                pwVar13 = L"enable";
                                                                lVar18 = 6;
                                                                do {
                                                                  if (*(wchar_t *)
                                                                       ((longlong)pwVar13 +
                                                                       (longlong)
                                                                       (pppppppuVar17 + -0x28068f28)
                                                                       ) != *pwVar13)
                                                                  goto LAB_14007fad8;
                                                                  pwVar13 = pwVar13 + 1;
                                                                  lVar18 = lVar18 + -1;
                                                                } while (lVar18 != 0);
                                                                uVar10 = 1;
                                                              }
                                                              else {
LAB_14007fad8:
                                                                pppppppuVar17 = &local_110;
                                                                if (7 < local_f8) {
                                                                  pppppppuVar17 = local_110;
                                                                }
                                                                if (local_100 == 7) {
                                                                  pwVar13 = L"enabled";
                                                                  lVar18 = 7;
                                                                  do {
                                                                    if (*(wchar_t *)
                                                                         ((longlong)pwVar13 +
                                                                         (longlong)
                                                                         (pppppppuVar17 +
                                                                         -0x28068f2a)) != *pwVar13)
                                                                    goto LAB_14007fb18;
                                                                    pwVar13 = pwVar13 + 1;
                                                                    lVar18 = lVar18 + -1;
                                                                  } while (lVar18 != 0);
                                                                  uVar10 = 1;
                                                                }
                                                                else {
LAB_14007fb18:
                                                                  uVar10 = 0;
                                                                }
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                      *(undefined1 *)
                                                       (*(longlong *)(param_1 + 0x28) + 0x23c) =
                                                           uVar10;
                                                      FUN_140002a40(&local_110);
                                                      return 1;
                                                    }
                                                  }
                                                  else {
                                                    lVar18 = *param_2;
                                                  }
                                                  puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                  if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                    puVar14 = (undefined8 *)*puVar14;
                                                  }
                                                  if (*(longlong *)(lVar18 + 0x30) != 0xb) {
LAB_14007fd64:
                                                    lVar18 = *param_2;
                                                    puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                    if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                      puVar14 = (undefined8 *)*puVar14;
                                                    }
                                                    if (*(longlong *)(lVar18 + 0x30) != 7) {
                                                      return 1;
                                                    }
                                                    pwVar13 = L"EXFIELD";
                                                    lVar18 = 7;
                                                    do {
                                                      if (*(wchar_t *)
                                                           ((longlong)pwVar13 +
                                                           (longlong)(puVar14 + -0x28071564)) !=
                                                          *pwVar13) {
                                                        return 1;
                                                      }
                                                      pwVar13 = pwVar13 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    if (*(uint *)(param_1 + 0xa0) < 9) {
                                                      return 1;
                                                    }
                                                    lVar18 = *param_2;
                                                    uStack_c8 = 0;
                                                    local_c0 = 0;
                                                    local_b8 = 7;
                                                    local_d0 = (undefined8 *******)0x0;
                                                    local_198 = (longlong *)
                                                                CONCAT44(local_198._4_4_,0x100);
                                                    if (*(ulonglong *)(lVar18 + 0x58) < 8) {
                                                      puVar9 = (ushort *)(lVar18 + 0x40);
                                                    }
                                                    else {
                                                      puVar9 = *(ushort **)(lVar18 + 0x40);
                                                    }
                                                    puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50);
                                                    for (; puVar9 != puVar3; puVar9 = puVar9 + 1) {
                                                      uVar4 = *puVar9;
                                                      iVar7 = uVar4 + 0x20;
                                                      if (0x19 < (ushort)(uVar4 - 0x41)) {
                                                        iVar7 = CONCAT22((short)((uint)iVar7 >> 0x10
                                                                                ),uVar4);
                                                      }
                                                      FUN_1400027d0(&local_d0,iVar7);
                                                    }
                                                    pppppppuVar17 = &local_d0;
                                                    if (7 < local_b8) {
                                                      pppppppuVar17 = local_d0;
                                                    }
                                                    if (local_c0 == 1) {
                                                      psVar11 = &DAT_140347924;
                                                      lVar18 = 1;
                                                      do {
                                                        if (*(short *)((longlong)psVar11 +
                                                                      (longlong)pppppppuVar17 +
                                                                      -0x140347924) != *psVar11)
                                                        goto LAB_14007fe7b;
                                                        psVar11 = psVar11 + 1;
                                                        lVar18 = lVar18 + -1;
                                                      } while (lVar18 != 0);
                                                      uVar10 = 1;
                                                    }
                                                    else {
LAB_14007fe7b:
                                                      pppppppuVar17 = &local_d0;
                                                      if (7 < local_b8) {
                                                        pppppppuVar17 = local_d0;
                                                      }
                                                      if (local_c0 == 4) {
                                                        psVar11 = &DAT_140347928;
                                                        lVar18 = 4;
                                                        do {
                                                          if (*(short *)((longlong)psVar11 +
                                                                        (longlong)
                                                                        (pppppppuVar17 + -0x28068f25
                                                                        )) != *psVar11)
                                                          goto LAB_14007febe;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007febe:
                                                        pppppppuVar17 = &local_d0;
                                                        if (7 < local_b8) {
                                                          pppppppuVar17 = local_d0;
                                                        }
                                                        if (local_c0 == 1) {
                                                          psVar11 = &DAT_140347934;
                                                          lVar18 = 1;
                                                          do {
                                                            if (*(short *)((longlong)psVar11 +
                                                                          (longlong)pppppppuVar17 +
                                                                          -0x140347934) != *psVar11)
                                                            goto LAB_14007ff01;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007ff01:
                                                          pppppppuVar17 = &local_d0;
                                                          if (7 < local_b8) {
                                                            pppppppuVar17 = local_d0;
                                                          }
                                                          if (local_c0 == 3) {
                                                            psVar11 = &DAT_140347938;
                                                            lVar18 = 3;
                                                            do {
                                                              if (*(short *)((longlong)
                                                                             (pppppppuVar17 +
                                                                             -0x28068f27) +
                                                                            (longlong)psVar11) !=
                                                                  *psVar11) goto LAB_14007ff4b;
                                                              psVar11 = psVar11 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007ff4b:
                                                            pppppppuVar17 = &local_d0;
                                                            if (7 < local_b8) {
                                                              pppppppuVar17 = local_d0;
                                                            }
                                                            if (local_c0 == 6) {
                                                              pwVar13 = L"enable";
                                                              lVar18 = 6;
                                                              do {
                                                                if (*(wchar_t *)
                                                                     ((longlong)
                                                                      (pppppppuVar17 + -0x28068f28)
                                                                     + (longlong)pwVar13) !=
                                                                    *pwVar13) goto LAB_14007ff88;
                                                                pwVar13 = pwVar13 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007ff88:
                                                              pppppppuVar17 = &local_d0;
                                                              if (7 < local_b8) {
                                                                pppppppuVar17 = local_d0;
                                                              }
                                                              if (local_c0 == 7) {
                                                                pwVar13 = L"enabled";
                                                                lVar18 = 7;
                                                                do {
                                                                  if (*(wchar_t *)
                                                                       ((longlong)
                                                                        (pppppppuVar17 + -0x28068f2a
                                                                        ) + (longlong)pwVar13) !=
                                                                      *pwVar13) goto LAB_14007ffc8;
                                                                  pwVar13 = pwVar13 + 1;
                                                                  lVar18 = lVar18 + -1;
                                                                } while (lVar18 != 0);
                                                                uVar10 = 1;
                                                              }
                                                              else {
LAB_14007ffc8:
                                                                uVar10 = 0;
                                                              }
                                                            }
                                                          }
                                                        }
                                                      }
                                                    }
                                                    *(undefined1 *)
                                                     (*(longlong *)(param_1 + 0x28) + 0xc) = uVar10;
                                                    FUN_140002a40(&local_d0);
                                                    return 1;
                                                  }
                                                  pwVar13 = L"HIPRECISION";
                                                  lVar18 = 0xb;
                                                  do {
                                                    if (*(wchar_t *)
                                                         ((longlong)pwVar13 +
                                                         (longlong)(puVar14 + -0x28071561)) !=
                                                        *pwVar13) goto LAB_14007fd64;
                                                    pwVar13 = pwVar13 + 1;
                                                    lVar18 = lVar18 + -1;
                                                  } while (lVar18 != 0);
                                                  if (*(uint *)(param_1 + 0xa0) < 8) {
                                                    return 1;
                                                  }
                                                  lVar18 = *param_2;
                                                  uStack_e8 = 0;
                                                  local_e0 = 0;
                                                  local_d8 = 7;
                                                  local_f0 = (undefined8 *******)0x0;
                                                  local_198 = (longlong *)
                                                              CONCAT44(local_198._4_4_,0x80);
                                                  if (*(ulonglong *)(lVar18 + 0x58) < 8) {
                                                    puVar9 = (ushort *)(lVar18 + 0x40);
                                                  }
                                                  else {
                                                    puVar9 = *(ushort **)(lVar18 + 0x40);
                                                  }
                                                  puVar3 = puVar9 + *(longlong *)(lVar18 + 0x50);
                                                  for (; puVar9 != puVar3; puVar9 = puVar9 + 1) {
                                                    uVar4 = *puVar9;
                                                    iVar7 = uVar4 + 0x20;
                                                    if (0x19 < (ushort)(uVar4 - 0x41)) {
                                                      iVar7 = CONCAT22((short)((uint)iVar7 >> 0x10),
                                                                       uVar4);
                                                    }
                                                    FUN_1400027d0(&local_f0,iVar7);
                                                  }
                                                  pppppppuVar17 = &local_f0;
                                                  if (7 < local_d8) {
                                                    pppppppuVar17 = local_f0;
                                                  }
                                                  if (local_e0 == 1) {
                                                    psVar11 = &DAT_140347924;
                                                    lVar18 = 1;
                                                    do {
                                                      if (*(short *)((longlong)psVar11 +
                                                                    (longlong)pppppppuVar17 +
                                                                    -0x140347924) != *psVar11)
                                                      goto LAB_14007fbcb;
                                                      psVar11 = psVar11 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    uVar10 = 1;
                                                  }
                                                  else {
LAB_14007fbcb:
                                                    pppppppuVar17 = &local_f0;
                                                    if (7 < local_d8) {
                                                      pppppppuVar17 = local_f0;
                                                    }
                                                    if (local_e0 == 4) {
                                                      psVar11 = &DAT_140347928;
                                                      lVar18 = 4;
                                                      do {
                                                        if (*(short *)((longlong)psVar11 +
                                                                      (longlong)
                                                                      (pppppppuVar17 + -0x28068f25))
                                                            != *psVar11) goto LAB_14007fc0e;
                                                        psVar11 = psVar11 + 1;
                                                        lVar18 = lVar18 + -1;
                                                      } while (lVar18 != 0);
                                                      uVar10 = 1;
                                                    }
                                                    else {
LAB_14007fc0e:
                                                      pppppppuVar17 = &local_f0;
                                                      if (7 < local_d8) {
                                                        pppppppuVar17 = local_f0;
                                                      }
                                                      if (local_e0 == 1) {
                                                        psVar11 = &DAT_140347934;
                                                        lVar18 = 1;
                                                        do {
                                                          if (*(short *)((longlong)psVar11 +
                                                                        (longlong)pppppppuVar17 +
                                                                        -0x140347934) != *psVar11)
                                                          goto LAB_14007fc51;
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        uVar10 = 1;
                                                      }
                                                      else {
LAB_14007fc51:
                                                        pppppppuVar17 = &local_f0;
                                                        if (7 < local_d8) {
                                                          pppppppuVar17 = local_f0;
                                                        }
                                                        if (local_e0 == 3) {
                                                          psVar11 = &DAT_140347938;
                                                          lVar18 = 3;
                                                          do {
                                                            if (*(short *)((longlong)psVar11 +
                                                                          (longlong)
                                                                          (pppppppuVar17 +
                                                                          -0x28068f27)) != *psVar11)
                                                            goto LAB_14007fc9b;
                                                            psVar11 = psVar11 + 1;
                                                            lVar18 = lVar18 + -1;
                                                          } while (lVar18 != 0);
                                                          uVar10 = 1;
                                                        }
                                                        else {
LAB_14007fc9b:
                                                          pppppppuVar17 = &local_f0;
                                                          if (7 < local_d8) {
                                                            pppppppuVar17 = local_f0;
                                                          }
                                                          if (local_e0 == 6) {
                                                            pwVar13 = L"enable";
                                                            lVar18 = 6;
                                                            do {
                                                              if (*(wchar_t *)
                                                                   ((longlong)pwVar13 +
                                                                   (longlong)
                                                                   (pppppppuVar17 + -0x28068f28)) !=
                                                                  *pwVar13) goto LAB_14007fcd8;
                                                              pwVar13 = pwVar13 + 1;
                                                              lVar18 = lVar18 + -1;
                                                            } while (lVar18 != 0);
                                                            uVar10 = 1;
                                                          }
                                                          else {
LAB_14007fcd8:
                                                            pppppppuVar17 = &local_f0;
                                                            if (7 < local_d8) {
                                                              pppppppuVar17 = local_f0;
                                                            }
                                                            if (local_e0 == 7) {
                                                              pwVar13 = L"enabled";
                                                              lVar18 = 7;
                                                              do {
                                                                if (*(wchar_t *)
                                                                     ((longlong)pwVar13 +
                                                                     (longlong)
                                                                     (pppppppuVar17 + -0x28068f2a))
                                                                    != *pwVar13) goto LAB_14007fd18;
                                                                pwVar13 = pwVar13 + 1;
                                                                lVar18 = lVar18 + -1;
                                                              } while (lVar18 != 0);
                                                              uVar10 = 1;
                                                            }
                                                            else {
LAB_14007fd18:
                                                              uVar10 = 0;
                                                            }
                                                          }
                                                        }
                                                      }
                                                    }
                                                  }
                                                  *(undefined1 *)(param_1 + 0xa4) = uVar10;
                                                  FUN_140002a40(&local_f0);
                                                  if (*(char *)(param_1 + 0xa4) == '\0') {
                                                    *(undefined8 *)(param_1 + 0xa8) = DAT_140398678;
                                                    return 1;
                                                  }
                                                  *(undefined8 *)(param_1 + 0xa8) = DAT_1403986d0;
                                                  return 1;
                                                  }
                                                  }
LAB_14007ffe1:
                                                  puVar15 = puVar14;
                                                  if (7 < (ulonglong)puVar14[3]) {
                                                    puVar15 = (undefined8 *)*puVar14;
                                                  }
                                                  if (puVar14[2] == 5) {
                                                    psVar11 = &DAT_140351710;
                                                    lVar18 = 5;
                                                    do {
                                                      if (*(short *)((longlong)
                                                                     (puVar15 + -0x2806a2e2) +
                                                                    (longlong)psVar11) != *psVar11)
                                                      goto LAB_140080060;
                                                      psVar11 = psVar11 + 1;
                                                      lVar18 = lVar18 + -1;
                                                    } while (lVar18 != 0);
                                                    lVar18 = *param_2;
                                                    if (1 < (ulonglong)(param_2[1] - lVar18 >> 5)) {
                                                      puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                      puVar15 = (undefined8 *)
                                                                (*(longlong *)(param_1 + 0x28) +
                                                                0x280);
                                                      if (puVar15 != puVar14) {
                                                        if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                          puVar14 = (undefined8 *)*puVar14;
                                                        }
                                                        FUN_14000cf80(puVar15,puVar14,
                                                                      *(undefined8 *)(lVar18 + 0x30)
                                                                     );
                                                        return 1;
                                                      }
                                                    }
                                                  }
                                                  else {
LAB_140080060:
                                                    puVar15 = puVar14;
                                                    if (7 < (ulonglong)puVar14[3]) {
                                                      puVar15 = (undefined8 *)*puVar14;
                                                    }
                                                    if (puVar14[2] == 9) {
                                                      pwVar13 = L"COPYRIGHT";
                                                      lVar18 = 9;
                                                      do {
                                                        if (*(wchar_t *)
                                                             ((longlong)(puVar15 + -0x2806a2e4) +
                                                             (longlong)pwVar13) != *pwVar13)
                                                        goto LAB_1400800df;
                                                        pwVar13 = pwVar13 + 1;
                                                        lVar18 = lVar18 + -1;
                                                      } while (lVar18 != 0);
                                                      lVar18 = *param_2;
                                                      if (1 < (ulonglong)(param_2[1] - lVar18 >> 5))
                                                      {
                                                        puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                        puVar15 = (undefined8 *)
                                                                  (*(longlong *)(param_1 + 0x28) +
                                                                  0x2a0);
                                                        if (puVar15 != puVar14) {
                                                          if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                            puVar14 = (undefined8 *)*puVar14;
                                                          }
                                                          FUN_14000cf80(puVar15,puVar14,
                                                                        *(undefined8 *)
                                                                         (lVar18 + 0x30));
                                                          return 1;
                                                        }
                                                      }
                                                    }
                                                    else {
LAB_1400800df:
                                                      puVar15 = puVar14;
                                                      if (7 < (ulonglong)puVar14[3]) {
                                                        puVar15 = (undefined8 *)*puVar14;
                                                      }
                                                      if (puVar14[2] == 7) {
                                                        pwVar13 = L"LICENSE";
                                                        lVar18 = 7;
                                                        do {
                                                          if (*(wchar_t *)
                                                               ((longlong)(puVar15 + -0x2806a2e7) +
                                                               (longlong)pwVar13) != *pwVar13)
                                                          goto LAB_140080187;
                                                          pwVar13 = pwVar13 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        if (1 < uVar16) {
                                                          lVar18 = *param_2;
                                                          puVar14 = (undefined8 *)(lVar18 + 0x20);
                                                          puVar15 = (undefined8 *)
                                                                    (*(longlong *)(param_1 + 0x28) +
                                                                    0x2c0);
                                                          if (puVar15 != puVar14) {
                                                            if (7 < *(ulonglong *)(lVar18 + 0x38)) {
                                                              puVar14 = (undefined8 *)*puVar14;
                                                            }
                                                            FUN_14000cf80(puVar15,puVar14,
                                                                          *(undefined8 *)
                                                                           (lVar18 + 0x30));
                                                          }
                                                        }
                                                        if (2 < uVar16) {
                                                          lVar18 = *param_2;
                                                          puVar14 = (undefined8 *)(lVar18 + 0x40);
                                                          puVar15 = (undefined8 *)
                                                                    (*(longlong *)(param_1 + 0x28) +
                                                                    0x2e0);
                                                          if (puVar15 != puVar14) {
                                                            if (7 < *(ulonglong *)(lVar18 + 0x58)) {
                                                              puVar14 = (undefined8 *)*puVar14;
                                                            }
                                                            FUN_14000cf80(puVar15,puVar14,
                                                                          *(undefined8 *)
                                                                           (lVar18 + 0x50));
                                                            return 1;
                                                          }
                                                        }
                                                      }
                                                      else {
LAB_140080187:
                                                        plVar12 = puVar14 + 2;
                                                        if (7 < (ulonglong)puVar14[3]) {
                                                          puVar14 = (undefined8 *)*puVar14;
                                                        }
                                                        if (*plVar12 != 3) {
                                                          return 0;
                                                        }
                                                        psVar11 = &DAT_14038ad90;
                                                        lVar18 = 3;
                                                        do {
                                                          if (*(short *)((longlong)
                                                                         (puVar14 + -0x280715b2) +
                                                                        (longlong)psVar11) !=
                                                              *psVar11) {
                                                            return 0;
                                                          }
                                                          psVar11 = psVar11 + 1;
                                                          lVar18 = lVar18 + -1;
                                                        } while (lVar18 != 0);
                                                        if (1 < uVar16) {
                                                          puVar15 = (undefined8 *)
                                                                    FUN_140007a00(local_90,*param_2 
                                                  + 0x20,&DAT_1403484c8);
                                                  puVar14 = puVar15 + 2;
                                                  if (7 < (ulonglong)puVar15[3]) {
                                                    puVar15 = (undefined8 *)*puVar15;
                                                  }
                                                  FUN_140008910(*(longlong *)(param_1 + 0x28) +
                                                                0x300,puVar15,*puVar14);
                                                  FUN_140002a40(local_90);
                                                  }
                                                  }
                                                  }
                                                  }
                                                  }
                                                  }
                                                  }
                                                  }
                                                  }
                                                }
                                              }
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
  return 1;
}


