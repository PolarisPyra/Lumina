=== FUN_14005d670 14005d670

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14005d670(longlong param_1,ulonglong param_2,longlong *param_3)

{
  int *piVar1;
  undefined4 *puVar2;
  undefined8 uVar3;
  undefined1 uVar4;
  char cVar5;
  int iVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  longlong *plVar9;
  wchar_t *pwVar10;
  longlong *plVar11;
  short *psVar12;
  undefined8 *puVar13;
  longlong lVar14;
  undefined8 *puVar15;
  ulonglong uVar16;
  undefined1 auStack_b8 [32];
  longlong *local_98;
  longlong *plStack_90;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined4 local_68;
  undefined8 local_60;
  undefined8 uStack_58;
  undefined8 local_50;
  undefined8 local_48;
  undefined4 local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  uVar16 = 0;
  uVar7 = 0;
  puVar15 = (undefined8 *)*param_3;
  puVar13 = puVar15;
  if (7 < (ulonglong)puVar15[3]) {
    puVar13 = (undefined8 *)*puVar15;
  }
  if (puVar15[2] == 5) {
    pwVar10 = L"TITLE";
    lVar14 = 5;
    do {
      if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a298)) != *pwVar10)
      goto LAB_14005d728;
      pwVar10 = pwVar10 + 1;
      lVar14 = lVar14 + -1;
    } while (lVar14 != 0);
    if (1 < (ulonglong)(param_3[1] - (longlong)puVar15 >> 5)) {
      plVar9 = puVar15 + 4;
      plVar11 = (longlong *)(*(longlong *)(param_1 + 0x30) + 0x10);
      if (plVar11 != plVar9) {
        if (7 < (ulonglong)puVar15[7]) {
          plVar9 = (longlong *)*plVar9;
        }
        FUN_14000cf80(plVar11,plVar9,puVar15[6]);
        return 1;
      }
    }
  }
  else {
LAB_14005d728:
    puVar13 = puVar15;
    if (7 < (ulonglong)puVar15[3]) {
      puVar13 = (undefined8 *)*puVar15;
    }
    if (puVar15[2] == 4) {
      psVar12 = &DAT_1403514d0;
      lVar14 = 4;
      do {
        if (*(short *)((longlong)psVar12 + (longlong)(puVar13 + -0x2806a29a)) != *psVar12)
        goto LAB_14005d79e;
        psVar12 = psVar12 + 1;
        lVar14 = lVar14 + -1;
      } while (lVar14 != 0);
      lVar14 = *param_3;
      if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
        puVar15 = (undefined8 *)(lVar14 + 0x20);
        puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x30);
        if (puVar13 != puVar15) {
          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
            puVar15 = (undefined8 *)*puVar15;
          }
          FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
          return 1;
        }
      }
    }
    else {
LAB_14005d79e:
      puVar13 = puVar15;
      if (7 < (ulonglong)puVar15[3]) {
        puVar13 = (undefined8 *)*puVar15;
      }
      if (puVar15[2] == 6) {
        pwVar10 = L"ARTIST";
        lVar14 = 6;
        do {
          if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a29c)) != *pwVar10)
          goto LAB_14005d81b;
          pwVar10 = pwVar10 + 1;
          lVar14 = lVar14 + -1;
        } while (lVar14 != 0);
        lVar14 = *param_3;
        if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
          puVar15 = (undefined8 *)(lVar14 + 0x20);
          puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x50);
          if (puVar13 != puVar15) {
            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
              puVar15 = (undefined8 *)*puVar15;
            }
            FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
            return 1;
          }
        }
      }
      else {
LAB_14005d81b:
        puVar13 = puVar15;
        if (7 < (ulonglong)puVar15[3]) {
          puVar13 = (undefined8 *)*puVar15;
        }
        if (puVar15[2] == 5) {
          pwVar10 = L"GENRE";
          lVar14 = 5;
          do {
            if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a29e)) != *pwVar10)
            goto LAB_14005d89b;
            pwVar10 = pwVar10 + 1;
            lVar14 = lVar14 + -1;
          } while (lVar14 != 0);
          lVar14 = *param_3;
          if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
            puVar15 = (undefined8 *)(lVar14 + 0x20);
            puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x70);
            if (puVar13 != puVar15) {
              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                puVar15 = (undefined8 *)*puVar15;
              }
              FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
              return 1;
            }
          }
        }
        else {
LAB_14005d89b:
          puVar13 = puVar15;
          if (7 < (ulonglong)puVar15[3]) {
            puVar13 = (undefined8 *)*puVar15;
          }
          if (puVar15[2] == 8) {
            pwVar10 = L"DESIGNER";
            lVar14 = 8;
            do {
              if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a2a0)) != *pwVar10)
              goto LAB_14005d91e;
              pwVar10 = pwVar10 + 1;
              lVar14 = lVar14 + -1;
            } while (lVar14 != 0);
            lVar14 = *param_3;
            if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
              puVar15 = (undefined8 *)(lVar14 + 0x20);
              puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x90);
              if (puVar13 != puVar15) {
                if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                  puVar15 = (undefined8 *)*puVar15;
                }
                FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                return 1;
              }
            }
          }
          else {
LAB_14005d91e:
            puVar13 = puVar15;
            if (7 < (ulonglong)puVar15[3]) {
              puVar13 = (undefined8 *)*puVar15;
            }
            if (puVar15[2] == 10) {
              pwVar10 = L"DIFFICULTY";
              lVar14 = 10;
              do {
                if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a2a3)) != *pwVar10)
                goto LAB_14005da04;
                pwVar10 = pwVar10 + 1;
                lVar14 = lVar14 + -1;
              } while (lVar14 != 0);
              if (1 < param_2) {
                puVar15 = (undefined8 *)(*param_3 + 0x20);
                if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                  puVar15 = (undefined8 *)*puVar15;
                }
                iVar6 = FUN_1402a8c84(puVar15);
                if (0 < iVar6) {
                  puVar15 = (undefined8 *)(*param_3 + 0x20);
                  if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                    puVar15 = (undefined8 *)*puVar15;
                  }
                  iVar6 = FUN_1402a8c84(puVar15);
                  if (4 < iVar6) {
                    *(undefined4 *)(*(longlong *)(param_1 + 0x30) + 0xb0) = 5;
                    return 1;
                  }
                }
                puVar15 = (undefined8 *)(*param_3 + 0x20);
                if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                  puVar15 = (undefined8 *)*puVar15;
                }
                iVar6 = FUN_1402a8c84(puVar15);
                if (0 < iVar6) {
                  puVar15 = (undefined8 *)(*param_3 + 0x20);
                  if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                    puVar15 = (undefined8 *)*puVar15;
                  }
                  uVar7 = FUN_1402a8c84(puVar15);
                }
                *(undefined4 *)(*(longlong *)(param_1 + 0x30) + 0xb0) = uVar7;
                return 1;
              }
            }
            else {
LAB_14005da04:
              puVar13 = puVar15;
              if (7 < (ulonglong)puVar15[3]) {
                puVar13 = (undefined8 *)*puVar15;
              }
              if (puVar15[2] == 9) {
                pwVar10 = L"PLAYLEVEL";
                lVar14 = 9;
                do {
                  if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a2a6)) !=
                      *pwVar10) goto LAB_14005da83;
                  pwVar10 = pwVar10 + 1;
                  lVar14 = lVar14 + -1;
                } while (lVar14 != 0);
                lVar14 = *param_3;
                if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                  puVar15 = (undefined8 *)(lVar14 + 0x20);
                  puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0xb8);
                  if (puVar13 != puVar15) {
                    if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                      puVar15 = (undefined8 *)*puVar15;
                    }
                    FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                    return 1;
                  }
                }
              }
              else {
LAB_14005da83:
                puVar13 = puVar15;
                if (7 < (ulonglong)puVar15[3]) {
                  puVar13 = (undefined8 *)*puVar15;
                }
                if (puVar15[2] == 0xb) {
                  pwVar10 = L"WEATTRIBUTE";
                  lVar14 = 0xb;
                  do {
                    if (*(wchar_t *)((longlong)pwVar10 + (longlong)(puVar13 + -0x2806a2a9)) !=
                        *pwVar10) goto LAB_14005db02;
                    pwVar10 = pwVar10 + 1;
                    lVar14 = lVar14 + -1;
                  } while (lVar14 != 0);
                  lVar14 = *param_3;
                  if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                    puVar15 = (undefined8 *)(lVar14 + 0x20);
                    puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0xd8);
                    if (puVar13 != puVar15) {
                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                        puVar15 = (undefined8 *)*puVar15;
                      }
                      FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                      return 1;
                    }
                  }
                }
                else {
LAB_14005db02:
                  puVar13 = puVar15;
                  if (7 < (ulonglong)puVar15[3]) {
                    puVar13 = (undefined8 *)*puVar15;
                  }
                  if (puVar15[2] == 10) {
                    pwVar10 = L"CHARTCONST";
                    lVar14 = 10;
                    do {
                      if (*(wchar_t *)((longlong)(puVar13 + -0x2806a2ac) + (longlong)pwVar10) !=
                          *pwVar10) goto LAB_14005db6a;
                      pwVar10 = pwVar10 + 1;
                      lVar14 = lVar14 + -1;
                    } while (lVar14 != 0);
                    if (1 < param_2) {
                      puVar15 = (undefined8 *)(*param_3 + 0x20);
                      if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                        puVar15 = (undefined8 *)*puVar15;
                      }
                      uVar3 = FUN_1402ad1bc(puVar15);
                      *(undefined8 *)(*(longlong *)(param_1 + 0x30) + 0xf8) = uVar3;
                      return 1;
                    }
                  }
                  else {
LAB_14005db6a:
                    puVar13 = puVar15;
                    if (7 < (ulonglong)puVar15[3]) {
                      puVar13 = (undefined8 *)*puVar15;
                    }
                    if (puVar15[2] == 6) {
                      pwVar10 = L"SONGID";
                      lVar14 = 6;
                      do {
                        if (*(wchar_t *)((longlong)(puVar13 + -0x2806a2af) + (longlong)pwVar10) !=
                            *pwVar10) goto LAB_14005dbee;
                        pwVar10 = pwVar10 + 1;
                        lVar14 = lVar14 + -1;
                      } while (lVar14 != 0);
                      lVar14 = *param_3;
                      if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                        puVar15 = (undefined8 *)(lVar14 + 0x20);
                        puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x100);
                        if (puVar13 != puVar15) {
                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                            puVar15 = (undefined8 *)*puVar15;
                          }
                          FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                          return 1;
                        }
                      }
                    }
                    else {
LAB_14005dbee:
                      puVar13 = puVar15;
                      if (7 < (ulonglong)puVar15[3]) {
                        puVar13 = (undefined8 *)*puVar15;
                      }
                      if (puVar15[2] == 3) {
                        psVar12 = &DAT_140351588;
                        lVar14 = 3;
                        do {
                          if (*(short *)((longlong)(puVar13 + -0x2806a2b1) + (longlong)psVar12) !=
                              *psVar12) goto LAB_14005dc6e;
                          psVar12 = psVar12 + 1;
                          lVar14 = lVar14 + -1;
                        } while (lVar14 != 0);
                        lVar14 = *param_3;
                        if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                          puVar15 = (undefined8 *)(lVar14 + 0x20);
                          puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x120);
                          if (puVar13 != puVar15) {
                            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                              puVar15 = (undefined8 *)*puVar15;
                            }
                            FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                            return 1;
                          }
                        }
                      }
                      else {
LAB_14005dc6e:
                        puVar13 = puVar15;
                        if (7 < (ulonglong)puVar15[3]) {
                          puVar13 = (undefined8 *)*puVar15;
                        }
                        if (puVar15[2] == 9) {
                          pwVar10 = L"BGMOFFSET";
                          lVar14 = 9;
                          do {
                            if (*(wchar_t *)((longlong)(puVar13 + -0x2806a2b2) + (longlong)pwVar10)
                                != *pwVar10) goto LAB_14005dcd7;
                            pwVar10 = pwVar10 + 1;
                            lVar14 = lVar14 + -1;
                          } while (lVar14 != 0);
                          if (1 < param_2) {
                            puVar15 = (undefined8 *)(*param_3 + 0x20);
                            if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                              puVar15 = (undefined8 *)*puVar15;
                            }
                            uVar3 = FUN_1402ad1bc(puVar15);
                            *(undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x140) = uVar3;
                            return 1;
                          }
                        }
                        else {
LAB_14005dcd7:
                          puVar13 = puVar15;
                          if (7 < (ulonglong)puVar15[3]) {
                            puVar13 = (undefined8 *)*puVar15;
                          }
                          if (puVar15[2] == 10) {
                            pwVar10 = L"BGMPREVIEW";
                            lVar14 = 10;
                            do {
                              if (*(wchar_t *)
                                   ((longlong)(puVar13 + -0x2806a2b5) + (longlong)pwVar10) !=
                                  *pwVar10) goto LAB_14005dd69;
                              pwVar10 = pwVar10 + 1;
                              lVar14 = lVar14 + -1;
                            } while (lVar14 != 0);
                            if (2 < param_2) {
                              puVar15 = (undefined8 *)(*param_3 + 0x20);
                              if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                puVar15 = (undefined8 *)*puVar15;
                              }
                              uVar3 = FUN_1402ad1bc(puVar15);
                              *(undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x148) = uVar3;
                              puVar15 = (undefined8 *)(*param_3 + 0x40);
                              if (7 < *(ulonglong *)(*param_3 + 0x58)) {
                                puVar15 = (undefined8 *)*puVar15;
                              }
                              uVar3 = FUN_1402ad1bc(puVar15);
                              *(undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x150) = uVar3;
                              return 1;
                            }
                          }
                          else {
LAB_14005dd69:
                            puVar13 = puVar15;
                            if (7 < (ulonglong)puVar15[3]) {
                              puVar13 = (undefined8 *)*puVar15;
                            }
                            if (puVar15[2] == 6) {
                              pwVar10 = L"JACKET";
                              lVar14 = 6;
                              do {
                                if (*(wchar_t *)
                                     ((longlong)(puVar13 + -0x2806a2b8) + (longlong)pwVar10) !=
                                    *pwVar10) goto LAB_14005ddee;
                                pwVar10 = pwVar10 + 1;
                                lVar14 = lVar14 + -1;
                              } while (lVar14 != 0);
                              lVar14 = *param_3;
                              if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                                puVar15 = (undefined8 *)(lVar14 + 0x20);
                                puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x158);
                                if (puVar13 != puVar15) {
                                  if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                    puVar15 = (undefined8 *)*puVar15;
                                  }
                                  FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                                  return 1;
                                }
                              }
                            }
                            else {
LAB_14005ddee:
                              puVar13 = puVar15;
                              if (7 < (ulonglong)puVar15[3]) {
                                puVar13 = (undefined8 *)*puVar15;
                              }
                              if (puVar15[2] == 2) {
                                psVar12 = &DAT_1403513c0;
                                lVar14 = 2;
                                do {
                                  if (*(short *)((longlong)(puVar13 + -0x2806a278) +
                                                (longlong)psVar12) != *psVar12) goto LAB_14005de6e;
                                  psVar12 = psVar12 + 1;
                                  lVar14 = lVar14 + -1;
                                } while (lVar14 != 0);
                                lVar14 = *param_3;
                                if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                                  puVar15 = (undefined8 *)(lVar14 + 0x20);
                                  puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x178);
                                  if (puVar13 != puVar15) {
                                    if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                      puVar15 = (undefined8 *)*puVar15;
                                    }
                                    FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                                    return 1;
                                  }
                                }
                              }
                              else {
LAB_14005de6e:
                                puVar13 = puVar15;
                                if (7 < (ulonglong)puVar15[3]) {
                                  puVar13 = (undefined8 *)*puVar15;
                                }
                                if (puVar15[2] == 7) {
                                  pwVar10 = L"BGSCENE";
                                  lVar14 = 7;
                                  do {
                                    if (*(wchar_t *)
                                         ((longlong)(puVar13 + -0x2806a2ba) + (longlong)pwVar10) !=
                                        *pwVar10) goto LAB_14005deee;
                                    pwVar10 = pwVar10 + 1;
                                    lVar14 = lVar14 + -1;
                                  } while (lVar14 != 0);
                                  lVar14 = *param_3;
                                  if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                                    puVar15 = (undefined8 *)(lVar14 + 0x20);
                                    puVar13 = (undefined8 *)(*(longlong *)(param_1 + 0x30) + 0x198);
                                    if (puVar13 != puVar15) {
                                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                        puVar15 = (undefined8 *)*puVar15;
                                      }
                                      FUN_14000cf80(puVar13,puVar15,*(undefined8 *)(lVar14 + 0x30));
                                      return 1;
                                    }
                                  }
                                }
                                else {
LAB_14005deee:
                                  puVar13 = puVar15;
                                  if (7 < (ulonglong)puVar15[3]) {
                                    puVar13 = (undefined8 *)*puVar15;
                                  }
                                  if (puVar15[2] == 6) {
                                    psVar12 = &DAT_1403515e0;
                                    lVar14 = 6;
                                    do {
                                      if (*(short *)((longlong)(puVar13 + -0x2806a2bc) +
                                                    (longlong)psVar12) != *psVar12)
                                      goto LAB_14005df4b;
                                      psVar12 = psVar12 + 1;
                                      lVar14 = lVar14 + -1;
                                    } while (lVar14 != 0);
                                    if (1 < param_2) {
                                      uVar4 = FUN_140003590(*param_3 + 0x20);
                                      *(undefined1 *)(*(longlong *)(param_1 + 0x30) + 0x1b8) = uVar4
                                      ;
                                      return 1;
                                    }
                                  }
                                  else {
LAB_14005df4b:
                                    puVar13 = puVar15;
                                    if (7 < (ulonglong)puVar15[3]) {
                                      puVar13 = (undefined8 *)*puVar15;
                                    }
                                    if (puVar15[2] == 8) {
                                      pwVar10 = L"FIELDCOL";
                                      lVar14 = 8;
                                      do {
                                        if (*(wchar_t *)
                                             ((longlong)(puVar13 + -0x2806a2be) + (longlong)pwVar10)
                                            != *pwVar10) goto LAB_14005dfce;
                                        pwVar10 = pwVar10 + 1;
                                        lVar14 = lVar14 + -1;
                                      } while (lVar14 != 0);
                                      lVar14 = *param_3;
                                      if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                                        puVar15 = (undefined8 *)(lVar14 + 0x20);
                                        puVar13 = (undefined8 *)
                                                  (*(longlong *)(param_1 + 0x30) + 0x1c0);
                                        if (puVar13 != puVar15) {
                                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                            puVar15 = (undefined8 *)*puVar15;
                                          }
                                          FUN_14000cf80(puVar13,puVar15,
                                                        *(undefined8 *)(lVar14 + 0x30));
                                          return 1;
                                        }
                                      }
                                    }
                                    else {
LAB_14005dfce:
                                      puVar13 = puVar15;
                                      if (7 < (ulonglong)puVar15[3]) {
                                        puVar13 = (undefined8 *)*puVar15;
                                      }
                                      if (puVar15[2] == 0xd) {
                                        pwVar10 = L"FIELDCOLINDEX";
                                        lVar14 = 0xd;
                                        do {
                                          if (*(wchar_t *)
                                               ((longlong)pwVar10 +
                                               (longlong)(puVar13 + -0x2806a2c1)) != *pwVar10)
                                          goto LAB_14005e035;
                                          pwVar10 = pwVar10 + 1;
                                          lVar14 = lVar14 + -1;
                                        } while (lVar14 != 0);
                                        if (1 < param_2) {
                                          puVar15 = (undefined8 *)(*param_3 + 0x20);
                                          if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                            puVar15 = (undefined8 *)*puVar15;
                                          }
                                          uVar7 = FUN_1402a8c84(puVar15);
                                          *(undefined4 *)(*(longlong *)(param_1 + 0x30) + 0x1e0) =
                                               uVar7;
                                          return 1;
                                        }
                                      }
                                      else {
LAB_14005e035:
                                        puVar13 = puVar15;
                                        if (7 < (ulonglong)puVar15[3]) {
                                          puVar13 = (undefined8 *)*puVar15;
                                        }
                                        if (puVar15[2] == 7) {
                                          psVar12 = &DAT_140351628;
                                          lVar14 = 7;
                                          do {
                                            if (*(short *)((longlong)psVar12 +
                                                          (longlong)(puVar13 + -0x2806a2c5)) !=
                                                *psVar12) goto LAB_14005e0b4;
                                            psVar12 = psVar12 + 1;
                                            lVar14 = lVar14 + -1;
                                          } while (lVar14 != 0);
                                          lVar14 = *param_3;
                                          if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                                            puVar15 = (undefined8 *)(lVar14 + 0x20);
                                            puVar13 = (undefined8 *)
                                                      (*(longlong *)(param_1 + 0x30) + 0x1e8);
                                            if (puVar13 != puVar15) {
                                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                puVar15 = (undefined8 *)*puVar15;
                                              }
                                              FUN_14000cf80(puVar13,puVar15,
                                                            *(undefined8 *)(lVar14 + 0x30));
                                              return 1;
                                            }
                                          }
                                        }
                                        else {
LAB_14005e0b4:
                                          puVar13 = puVar15;
                                          if (7 < (ulonglong)puVar15[3]) {
                                            puVar13 = (undefined8 *)*puVar15;
                                          }
                                          if (puVar15[2] == 10) {
                                            pwVar10 = L"FIELDSCENE";
                                            lVar14 = 10;
                                            do {
                                              if (*(wchar_t *)
                                                   ((longlong)pwVar10 +
                                                   (longlong)(puVar13 + -0x2806a2c7)) != *pwVar10)
                                              goto LAB_14005e133;
                                              pwVar10 = pwVar10 + 1;
                                              lVar14 = lVar14 + -1;
                                            } while (lVar14 != 0);
                                            lVar14 = *param_3;
                                            if (1 < (ulonglong)(param_3[1] - lVar14 >> 5)) {
                                              puVar15 = (undefined8 *)(lVar14 + 0x20);
                                              puVar13 = (undefined8 *)
                                                        (*(longlong *)(param_1 + 0x30) + 0x208);
                                              if (puVar13 != puVar15) {
                                                if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                  puVar15 = (undefined8 *)*puVar15;
                                                }
                                                FUN_14000cf80(puVar13,puVar15,
                                                              *(undefined8 *)(lVar14 + 0x30));
                                                return 1;
                                              }
                                            }
                                          }
                                          else {
LAB_14005e133:
                                            puVar13 = puVar15;
                                            if (7 < (ulonglong)puVar15[3]) {
                                              puVar13 = (undefined8 *)*puVar15;
                                            }
                                            if (puVar15[2] == 7) {
                                              pwVar10 = L"MAINTIL";
                                              lVar14 = 7;
                                              do {
                                                if (*(wchar_t *)
                                                     ((longlong)pwVar10 +
                                                     (longlong)(puVar13 + -0x2806a2ca)) != *pwVar10)
                                                goto LAB_14005e199;
                                                pwVar10 = pwVar10 + 1;
                                                lVar14 = lVar14 + -1;
                                              } while (lVar14 != 0);
                                              if (1 < param_2) {
                                                puVar15 = (undefined8 *)(*param_3 + 0x20);
                                                if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                                  puVar15 = (undefined8 *)*puVar15;
                                                }
                                                uVar7 = FUN_1402a8c84(puVar15);
                                                *(undefined4 *)
                                                 (*(longlong *)(param_1 + 0x30) + 0x228) = uVar7;
                                                return 1;
                                              }
                                            }
                                            else {
LAB_14005e199:
                                              puVar13 = puVar15;
                                              if (7 < (ulonglong)puVar15[3]) {
                                                puVar13 = (undefined8 *)*puVar15;
                                              }
                                              if (puVar15[2] == 7) {
                                                psVar12 = &DAT_140351660;
                                                lVar14 = 7;
                                                do {
                                                  if (*(short *)((longlong)psVar12 +
                                                                (longlong)(puVar13 + -0x2806a2cc))
                                                      != *psVar12) goto LAB_14005e207;
                                                  psVar12 = psVar12 + 1;
                                                  lVar14 = lVar14 + -1;
                                                } while (lVar14 != 0);
                                                if (1 < param_2) {
                                                  puVar15 = (undefined8 *)(*param_3 + 0x20);
                                                  if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                                    puVar15 = (undefined8 *)*puVar15;
                                                  }
                                                  uVar3 = FUN_1402ad1bc(puVar15);
                                                  *(undefined8 *)
                                                   (*(longlong *)(param_1 + 0x30) + 0x230) = uVar3;
                                                  return 1;
                                                }
                                              }
                                              else {
LAB_14005e207:
                                                puVar13 = puVar15;
                                                if (7 < (ulonglong)puVar15[3]) {
                                                  puVar13 = (undefined8 *)*puVar15;
                                                }
                                                if (puVar15[2] == 8) {
                                                  pwVar10 = L"TUTORIAL";
                                                  lVar14 = 8;
                                                  do {
                                                    if (*(wchar_t *)
                                                         ((longlong)pwVar10 +
                                                         (longlong)(puVar13 + -0x2806a2ce)) !=
                                                        *pwVar10) goto LAB_14005e26b;
                                                    pwVar10 = pwVar10 + 1;
                                                    lVar14 = lVar14 + -1;
                                                  } while (lVar14 != 0);
                                                  if (1 < param_2) {
                                                    uVar4 = FUN_140003590(*param_3 + 0x20);
                                                    *(undefined1 *)
                                                     (*(longlong *)(param_1 + 0x30) + 0x238) = uVar4
                                                    ;
                                                    return 1;
                                                  }
                                                }
                                                else {
LAB_14005e26b:
                                                  puVar13 = puVar15;
                                                  if (7 < (ulonglong)puVar15[3]) {
                                                    puVar13 = (undefined8 *)*puVar15;
                                                  }
                                                  if (puVar15[2] == 7) {
                                                    pwVar10 = L"SOFFSET";
                                                    lVar14 = 7;
                                                    do {
                                                      if (*(wchar_t *)
                                                           ((longlong)pwVar10 +
                                                           (longlong)(puVar13 + -0x2806a2d1)) !=
                                                          *pwVar10) goto LAB_14005e2cb;
                                                      pwVar10 = pwVar10 + 1;
                                                      lVar14 = lVar14 + -1;
                                                    } while (lVar14 != 0);
                                                    if (1 < param_2) {
                                                      uVar4 = FUN_140003590(*param_3 + 0x20);
                                                      *(undefined1 *)
                                                       (*(longlong *)(param_1 + 0x30) + 0x239) =
                                                           uVar4;
                                                      return 1;
                                                    }
                                                  }
                                                  else {
LAB_14005e2cb:
                                                    puVar13 = puVar15;
                                                    if (7 < (ulonglong)puVar15[3]) {
                                                      puVar13 = (undefined8 *)*puVar15;
                                                    }
                                                    if (puVar15[2] == 8) {
                                                      pwVar10 = L"USECLICK";
                                                      lVar14 = 8;
                                                      do {
                                                        if (*(wchar_t *)
                                                             ((longlong)pwVar10 +
                                                             (longlong)(puVar13 + -0x2806a2d3)) !=
                                                            *pwVar10) goto LAB_14005e32b;
                                                        pwVar10 = pwVar10 + 1;
                                                        lVar14 = lVar14 + -1;
                                                      } while (lVar14 != 0);
                                                      if (1 < param_2) {
                                                        uVar4 = FUN_140003590(*param_3 + 0x20);
                                                        *(undefined1 *)
                                                         (*(longlong *)(param_1 + 0x30) + 0x23a) =
                                                             uVar4;
                                                        return 1;
                                                      }
                                                    }
                                                    else {
LAB_14005e32b:
                                                      puVar13 = puVar15;
                                                      if (7 < (ulonglong)puVar15[3]) {
                                                        puVar13 = (undefined8 *)*puVar15;
                                                      }
                                                      if (puVar15[2] == 6) {
                                                        pwVar10 = L"EXLONG";
                                                        lVar14 = 6;
                                                        do {
                                                          if (*(wchar_t *)
                                                               ((longlong)(puVar13 + -0x2806a2d6) +
                                                               (longlong)pwVar10) != *pwVar10)
                                                          goto LAB_14005e38b;
                                                          pwVar10 = pwVar10 + 1;
                                                          lVar14 = lVar14 + -1;
                                                        } while (lVar14 != 0);
                                                        if (1 < param_2) {
                                                          uVar4 = FUN_140003590(*param_3 + 0x20);
                                                          *(undefined1 *)
                                                           (*(longlong *)(param_1 + 0x30) + 0x23b) =
                                                               uVar4;
                                                          return 1;
                                                        }
                                                      }
                                                      else {
LAB_14005e38b:
                                                        puVar13 = puVar15;
                                                        if (7 < (ulonglong)puVar15[3]) {
                                                          puVar13 = (undefined8 *)*puVar15;
                                                        }
                                                        if (puVar15[2] == 10) {
                                                          pwVar10 = L"BGMWAITEND";
                                                          lVar14 = 10;
                                                          do {
                                                            if (*(wchar_t *)
                                                                 ((longlong)(puVar13 + -0x2806a2d8)
                                                                 + (longlong)pwVar10) != *pwVar10)
                                                            goto LAB_14005e3eb;
                                                            pwVar10 = pwVar10 + 1;
                                                            lVar14 = lVar14 + -1;
                                                          } while (lVar14 != 0);
                                                          if (1 < param_2) {
                                                            uVar4 = FUN_140003590(*param_3 + 0x20);
                                                            *(undefined1 *)
                                                             (*(longlong *)(param_1 + 0x30) + 0x23c)
                                                                 = uVar4;
                                                            return 1;
                                                          }
                                                        }
                                                        else {
LAB_14005e3eb:
                                                          puVar13 = puVar15;
                                                          if (7 < (ulonglong)puVar15[3]) {
                                                            puVar13 = (undefined8 *)*puVar15;
                                                          }
                                                          if (puVar15[2] == 0xb) {
                                                            pwVar10 = L"AUTHOR_LIST";
                                                            lVar14 = 0xb;
                                                            do {
                                                              if (*(wchar_t *)
                                                                   ((longlong)
                                                                    (puVar13 + -0x2806a2db) +
                                                                   (longlong)pwVar10) != *pwVar10)
                                                              goto LAB_14005e46e;
                                                              pwVar10 = pwVar10 + 1;
                                                              lVar14 = lVar14 + -1;
                                                            } while (lVar14 != 0);
                                                            lVar14 = *param_3;
                                                            if (1 < (ulonglong)
                                                                    (param_3[1] - lVar14 >> 5)) {
                                                              puVar15 = (undefined8 *)
                                                                        (lVar14 + 0x20);
                                                              puVar13 = (undefined8 *)
                                                                        (*(longlong *)
                                                                          (param_1 + 0x30) + 0x240);
                                                              if (puVar13 != puVar15) {
                                                                if (7 < *(ulonglong *)
                                                                         (lVar14 + 0x38)) {
                                                                  puVar15 = (undefined8 *)*puVar15;
                                                                }
                                                                FUN_14000cf80(puVar13,puVar15,
                                                                              *(undefined8 *)
                                                                               (lVar14 + 0x30));
                                                                return 1;
                                                              }
                                                            }
                                                          }
                                                          else {
LAB_14005e46e:
                                                            puVar13 = puVar15;
                                                            if (7 < (ulonglong)puVar15[3]) {
                                                              puVar13 = (undefined8 *)*puVar15;
                                                            }
                                                            if (puVar15[2] == 0xc) {
                                                              pwVar10 = L"AUTHOR_SITES";
                                                              lVar14 = 0xc;
                                                              do {
                                                                if (*(wchar_t *)
                                                                     ((longlong)
                                                                      (puVar13 + -0x2806a2de) +
                                                                     (longlong)pwVar10) != *pwVar10)
                                                                goto LAB_14005e4ee;
                                                                pwVar10 = pwVar10 + 1;
                                                                lVar14 = lVar14 + -1;
                                                              } while (lVar14 != 0);
                                                              lVar14 = *param_3;
                                                              if (1 < (ulonglong)
                                                                      (param_3[1] - lVar14 >> 5)) {
                                                                puVar15 = (undefined8 *)
                                                                          (lVar14 + 0x20);
                                                                puVar13 = (undefined8 *)
                                                                          (*(longlong *)
                                                                            (param_1 + 0x30) + 0x260
                                                                          );
                                                                if (puVar13 != puVar15) {
                                                                  if (7 < *(ulonglong *)
                                                                           (lVar14 + 0x38)) {
                                                                    puVar15 = (undefined8 *)*puVar15
                                                                    ;
                                                                  }
                                                                  FUN_14000cf80(puVar13,puVar15,
                                                                                *(undefined8 *)
                                                                                 (lVar14 + 0x30));
                                                                  return 1;
                                                                }
                                                              }
                                                            }
                                                            else {
LAB_14005e4ee:
                                                              puVar13 = puVar15;
                                                              if (7 < (ulonglong)puVar15[3]) {
                                                                puVar13 = (undefined8 *)*puVar15;
                                                              }
                                                              if (puVar15[2] == 5) {
                                                                psVar12 = &DAT_140351710;
                                                                lVar14 = 5;
                                                                do {
                                                                  if (*(short *)((longlong)
                                                                                 (puVar13 +
                                                                                 -0x2806a2e2) +
                                                                                (longlong)psVar12)
                                                                      != *psVar12)
                                                                  goto LAB_14005e56e;
                                                                  psVar12 = psVar12 + 1;
                                                                  lVar14 = lVar14 + -1;
                                                                } while (lVar14 != 0);
                                                                lVar14 = *param_3;
                                                                if (1 < (ulonglong)
                                                                        (param_3[1] - lVar14 >> 5))
                                                                {
                                                                  puVar15 = (undefined8 *)
                                                                            (lVar14 + 0x20);
                                                                  puVar13 = (undefined8 *)
                                                                            (*(longlong *)
                                                                              (param_1 + 0x30) +
                                                                            0x280);
                                                                  if (puVar13 != puVar15) {
                                                                    if (7 < *(ulonglong *)
                                                                             (lVar14 + 0x38)) {
                                                                      puVar15 = (undefined8 *)
                                                                                *puVar15;
                                                                    }
                                                                    FUN_14000cf80(puVar13,puVar15,
                                                                                  *(undefined8 *)
                                                                                   (lVar14 + 0x30));
                                                                    return 1;
                                                                  }
                                                                }
                                                              }
                                                              else {
LAB_14005e56e:
                                                                puVar13 = puVar15;
                                                                if (7 < (ulonglong)puVar15[3]) {
                                                                  puVar13 = (undefined8 *)*puVar15;
                                                                }
                                                                if (puVar15[2] == 9) {
                                                                  pwVar10 = L"COPYRIGHT";
                                                                  lVar14 = 9;
                                                                  do {
                                                                    if (*(wchar_t *)
                                                                         ((longlong)
                                                                          (puVar13 + -0x2806a2e4) +
                                                                         (longlong)pwVar10) !=
                                                                        *pwVar10)
                                                                    goto LAB_14005e5ee;
                                                                    pwVar10 = pwVar10 + 1;
                                                                    lVar14 = lVar14 + -1;
                                                                  } while (lVar14 != 0);
                                                                  lVar14 = *param_3;
                                                                  if (1 < (ulonglong)
                                                                          (param_3[1] - lVar14 >> 5)
                                                                     ) {
                                                                    puVar15 = (undefined8 *)
                                                                              (lVar14 + 0x20);
                                                                    puVar13 = (undefined8 *)
                                                                              (*(longlong *)
                                                                                (param_1 + 0x30) +
                                                                              0x2a0);
                                                                    if (puVar13 != puVar15) {
                                                                      if (7 < *(ulonglong *)
                                                                               (lVar14 + 0x38)) {
                                                                        puVar15 = (undefined8 *)
                                                                                  *puVar15;
                                                                      }
                                                                      FUN_14000cf80(puVar13,puVar15,
                                                                                    *(undefined8 *)
                                                                                     (lVar14 + 0x30)
                                                                                   );
                                                                      return 1;
                                                                    }
                                                                  }
                                                                }
                                                                else {
LAB_14005e5ee:
                                                                  puVar13 = puVar15;
                                                                  if (7 < (ulonglong)puVar15[3]) {
                                                                    puVar13 = (undefined8 *)*puVar15
                                                                    ;
                                                                  }
                                                                  if (puVar15[2] == 5) {
                                                                    pwVar10 = L"EXVER";
                                                                    lVar14 = 5;
                                                                    do {
                                                                      if (*(wchar_t *)
                                                                           ((longlong)
                                                                            (puVar13 + -0x280692d7)
                                                                           + (longlong)pwVar10) !=
                                                                          *pwVar10)
                                                                      goto LAB_14005e652;
                                                                      pwVar10 = pwVar10 + 1;
                                                                      lVar14 = lVar14 + -1;
                                                                    } while (lVar14 != 0);
                                                                    if (1 < param_2) {
                                                                      puVar15 = (undefined8 *)
                                                                                (*param_3 + 0x20);
                                                                      if (7 < *(ulonglong *)
                                                                               (*param_3 + 0x38)) {
                                                                        puVar15 = (undefined8 *)
                                                                                  *puVar15;
                                                                      }
                                                                      uVar7 = FUN_1402a8c84(puVar15)
                                                                      ;
                                                                      *(undefined4 *)
                                                                       (*(longlong *)
                                                                         (param_1 + 0x30) + 4) =
                                                                           uVar7;
                                                                      return 1;
                                                                    }
                                                                  }
                                                                  else {
LAB_14005e652:
                                                                    puVar13 = puVar15;
                                                                    if (7 < (ulonglong)puVar15[3]) {
                                                                      puVar13 = (undefined8 *)
                                                                                *puVar15;
                                                                    }
                                                                    if (puVar15[2] == 7) {
                                                                      pwVar10 = L"LICENSE";
                                                                      lVar14 = 7;
                                                                      do {
                                                                        if (*(wchar_t *)
                                                                             ((longlong)
                                                                              (puVar13 + -0x2806a2e7
                                                                              ) + (longlong)pwVar10)
                                                                            != *pwVar10)
                                                                        goto LAB_14005e703;
                                                                        pwVar10 = pwVar10 + 1;
                                                                        lVar14 = lVar14 + -1;
                                                                      } while (lVar14 != 0);
                                                                      if (1 < param_2) {
                                                                        lVar14 = *param_3;
                                                                        puVar15 = (undefined8 *)
                                                                                  (lVar14 + 0x20);
                                                                        puVar13 = (undefined8 *)
                                                                                  (*(longlong *)
                                                                                    (param_1 + 0x30)
                                                                                  + 0x2c0);
                                                                        if (puVar13 != puVar15) {
                                                                          if (7 < *(ulonglong *)
                                                                                   (lVar14 + 0x38))
                                                                          {
                                                                            puVar15 = (undefined8 *)
                                                                                      *puVar15;
                                                                          }
                                                                          FUN_14000cf80(puVar13,
                                                  puVar15,*(undefined8 *)(lVar14 + 0x30));
                                                  }
                                                  }
                                                  if (2 < param_2) {
                                                    lVar14 = *param_3;
                                                    puVar15 = (undefined8 *)(lVar14 + 0x40);
                                                    puVar13 = (undefined8 *)
                                                              (*(longlong *)(param_1 + 0x30) + 0x2e0
                                                              );
                                                    if (puVar13 != puVar15) {
                                                      if (7 < *(ulonglong *)(lVar14 + 0x58)) {
                                                        puVar15 = (undefined8 *)*puVar15;
                                                      }
                                                      FUN_14000cf80(puVar13,puVar15,
                                                                    *(undefined8 *)(lVar14 + 0x50));
                                                      return 1;
                                                    }
                                                  }
                                                  }
                                                  else {
LAB_14005e703:
                                                    puVar13 = puVar15;
                                                    if (7 < (ulonglong)puVar15[3]) {
                                                      puVar13 = (undefined8 *)*puVar15;
                                                    }
                                                    if (puVar15[2] == 7) {
                                                      pwVar10 = L"COMMENT";
                                                      lVar14 = 7;
                                                      do {
                                                        if (*(wchar_t *)
                                                             ((longlong)(puVar13 + -0x2806a2e9) +
                                                             (longlong)pwVar10) != *pwVar10)
                                                        goto LAB_14005e78c;
                                                        pwVar10 = pwVar10 + 1;
                                                        lVar14 = lVar14 + -1;
                                                      } while (lVar14 != 0);
                                                      if (1 < param_2) {
                                                        puVar13 = (undefined8 *)
                                                                  FUN_140007a00(&local_98,
                                                                                *param_3 + 0x20,
                                                                                &DAT_1403484c8);
                                                        puVar15 = puVar13 + 2;
                                                        if (7 < (ulonglong)puVar13[3]) {
                                                          puVar13 = (undefined8 *)*puVar13;
                                                        }
                                                        FUN_140008910(*(longlong *)(param_1 + 0x30)
                                                                      + 0x300,puVar13,*puVar15);
                                                        FUN_140002a40(&local_98);
                                                        return 1;
                                                      }
                                                    }
                                                    else {
LAB_14005e78c:
                                                      puVar13 = puVar15;
                                                      if (7 < (ulonglong)puVar15[3]) {
                                                        puVar13 = (undefined8 *)*puVar15;
                                                      }
                                                      if (puVar15[2] == 7) {
                                                        pwVar10 = L"BMARKER";
                                                        lVar14 = 7;
                                                        do {
                                                          if (*(wchar_t *)
                                                               ((longlong)(puVar13 + -0x2806a2eb) +
                                                               (longlong)pwVar10) != *pwVar10)
                                                          goto LAB_14005e8ba;
                                                          pwVar10 = pwVar10 + 1;
                                                          lVar14 = lVar14 + -1;
                                                        } while (lVar14 != 0);
                                                        if (1 < param_2) {
                                                          plVar9 = (longlong *)FUN_1400f3188(0x38);
                                                          if (plVar9 == (undefined8 *)0x0) {
                                                            plVar9 = (undefined8 *)0x0;
                                                          }
                                                          else {
                                                            *plVar9 = 0;
                                                            plVar9[1] = 0;
                                                            *(undefined4 *)(plVar9 + 1) = 1;
                                                            *(undefined4 *)((longlong)plVar9 + 0xc)
                                                                 = 1;
                                                            *plVar9 = (longlong)
                                                                      std::
                                                  _Ref_count_obj2<ChuniChartEventMeasBreaker>::
                                                  vftable;
                                                  plVar9[2] = 0;
                                                  plVar9[3] = 0;
                                                  plVar9[4] = 0;
                                                  plVar9[5] = 0;
                                                  plVar9[6] = 0;
                                                  *(undefined4 *)(plVar9 + 3) = 0;
                                                  plVar9[4] = 0;
                                                  plVar9[5] = 0;
                                                  plVar9[2] = (longlong)
                                                              ChuniChartEventMeasBreaker::vftable;
                                                  *(undefined4 *)(plVar9 + 6) = 0;
                                                  }
                                                  puVar15 = (undefined8 *)(*param_3 + 0x20);
                                                  if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                                    puVar15 = (undefined8 *)*puVar15;
                                                  }
                                                  local_98 = plVar9 + 2;
                                                  plStack_90 = plVar9;
                                                  uVar7 = FUN_1402a8c84(puVar15);
                                                  *(undefined4 *)(plVar9 + 6) = uVar7;
                                                  lVar14 = *(longlong *)(param_1 + 0x30);
                                                  puVar15 = *(undefined8 **)(lVar14 + 0x3a8);
                                                  if (puVar15 == *(undefined8 **)(lVar14 + 0x3b0)) {
                                                    FUN_1400209b0(lVar14 + 0x3a0,puVar15,&local_98);
                                                    plVar9 = plStack_90;
                                                  }
                                                  else {
                                                    *puVar15 = 0;
                                                    puVar15[1] = 0;
                                                    if (plVar9 != (undefined8 *)0x0) {
                                                      LOCK();
                                                      *(int *)(plVar9 + 1) =
                                                           *(int *)(plVar9 + 1) + 1;
                                                      UNLOCK();
                                                    }
                                                    *puVar15 = plVar9 + 2;
                                                    puVar15[1] = plVar9;
                                                    *(longlong *)(lVar14 + 0x3a8) =
                                                         *(longlong *)(lVar14 + 0x3a8) + 0x10;
                                                  }
                                                  if (plVar9 != (undefined8 *)0x0) {
                                                    FUN_140004bd0(plVar9);
                                                    return 1;
                                                  }
                                                  }
                                                  }
                                                  else {
LAB_14005e8ba:
                                                    puVar13 = puVar15;
                                                    if (7 < (ulonglong)puVar15[3]) {
                                                      puVar13 = (undefined8 *)*puVar15;
                                                    }
                                                    if (puVar15[2] == 5) {
                                                      psVar12 = &DAT_140351768;
                                                      lVar14 = 5;
                                                      do {
                                                        if (*(short *)((longlong)
                                                                       (puVar13 + -0x2806a2ed) +
                                                                      (longlong)psVar12) != *psVar12
                                                           ) goto LAB_14005ea3a;
                                                        psVar12 = psVar12 + 1;
                                                        lVar14 = lVar14 + -1;
                                                      } while (lVar14 != 0);
                                                      if (4 < param_2) {
                                                        local_78 = 0;
                                                        uStack_70 = 0;
                                                        local_68 = 0;
                                                        uStack_58 = 0;
                                                        local_50 = 0;
                                                        local_48 = 7;
                                                        local_60 = 0;
                                                        local_40 = 0;
                                                        puVar15 = (undefined8 *)(*param_3 + 0x20);
                                                        if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                                          puVar15 = (undefined8 *)*puVar15;
                                                        }
                                                        cVar5 = FUN_140003f50(&local_78,puVar15);
                                                        if (cVar5 != '\0') {
                                                          do {
                                                            if (*(char *)((longlong)&local_78 +
                                                                         uVar16) != '\0') {
                                                              puVar15 = (undefined8 *)
                                                                        (*param_3 + 0x40);
                                                              if (7 < *(ulonglong *)
                                                                       (*param_3 + 0x58)) {
                                                                puVar15 = (undefined8 *)*puVar15;
                                                              }
                                                              local_68 = FUN_1402a8c84(puVar15);
                                                              lVar14 = *param_3;
                                                              puVar15 = (undefined8 *)
                                                                        (lVar14 + 0x60);
                                                              if (&local_60 != puVar15) {
                                                                if (7 < *(ulonglong *)
                                                                         (lVar14 + 0x78)) {
                                                                  puVar15 = (undefined8 *)*puVar15;
                                                                }
                                                                FUN_14000cf80(&local_60,puVar15,
                                                                              *(undefined8 *)
                                                                               (lVar14 + 0x70));
                                                              }
                                                              puVar15 = (undefined8 *)
                                                                        (*param_3 + 0x80);
                                                              if (7 < *(ulonglong *)
                                                                       (*param_3 + 0x98)) {
                                                                puVar15 = (undefined8 *)*puVar15;
                                                              }
                                                              uVar7 = local_68;
                                                              uVar8 = FUN_1400041f0(puVar15);
                                                              local_40 = CONCAT13(0xff,CONCAT12((
                                                  char)uVar8,
                                                  CONCAT11((char)((uint)uVar8 >> 8),
                                                           (char)((uint)uVar8 >> 0x10))));
                                                  lVar14 = *(longlong *)(param_1 + 0x30);
                                                  puVar2 = *(undefined4 **)(lVar14 + 0x3e0);
                                                  if (puVar2 == *(undefined4 **)(lVar14 + 1000)) {
                                                    FUN_140060310(lVar14 + 0x3d8,puVar2,&local_78);
                                                  }
                                                  else {
                                                    *puVar2 = (undefined4)local_78;
                                                    puVar2[1] = local_78._4_4_;
                                                    puVar2[2] = (undefined4)uStack_70;
                                                    puVar2[3] = uStack_70._4_4_;
                                                    puVar2[4] = uVar7;
                                                    FUN_1400034a0(puVar2 + 6,&local_60);
                                                    puVar2[0xe] = local_40;
                                                    *(longlong *)(lVar14 + 0x3e0) =
                                                         *(longlong *)(lVar14 + 0x3e0) + 0x40;
                                                  }
                                                  break;
                                                  }
                                                  uVar16 = uVar16 + 1;
                                                  } while (uVar16 < 0x10);
                                                  }
                                                  FUN_140002a40(&local_60);
                                                  return 1;
                                                  }
                                                  }
                                                  else {
LAB_14005ea3a:
                                                    plVar9 = puVar15 + 2;
                                                    if (7 < (ulonglong)puVar15[3]) {
                                                      puVar15 = (undefined8 *)*puVar15;
                                                    }
                                                    if (*plVar9 != 6) {
                                                      return 0;
                                                    }
                                                    psVar12 = &DAT_140351778;
                                                    lVar14 = 6;
                                                    do {
                                                      if (*(short *)((longlong)
                                                                     (puVar15 + -0x2806a2ef) +
                                                                    (longlong)psVar12) != *psVar12)
                                                      {
                                                        return 0;
                                                      }
                                                      psVar12 = psVar12 + 1;
                                                      lVar14 = lVar14 + -1;
                                                    } while (lVar14 != 0);
                                                    if (3 < param_2) {
                                                      plVar9 = (longlong *)FUN_1400f3188(0x58);
                                                      if (plVar9 == (longlong *)0x0) {
                                                        plVar9 = (longlong *)0x0;
                                                      }
                                                      else {
                                                        *plVar9 = 0;
                                                        plVar9[1] = 0;
                                                        *(undefined4 *)(plVar9 + 1) = 1;
                                                        *(undefined4 *)((longlong)plVar9 + 0xc) = 1;
                                                        *plVar9 = (longlong)
                                                                  std::
                                                  _Ref_count_obj2<ChuniChartEventReferenceImage>::
                                                  vftable;
                                                  plVar9[2] = 0;
                                                  plVar9[3] = 0;
                                                  plVar9[4] = 0;
                                                  plVar9[5] = 0;
                                                  plVar9[6] = 0;
                                                  plVar9[7] = 0;
                                                  plVar9[8] = 0;
                                                  plVar9[9] = 0;
                                                  *(undefined4 *)(plVar9 + 3) = 0;
                                                  plVar9[4] = 0;
                                                  plVar9[5] = 0;
                                                  plVar9[2] = (longlong)
                                                              ChuniChartEventReferenceImage::vftable
                                                  ;
                                                  *(undefined4 *)(plVar9 + 6) = 0;
                                                  *(undefined4 *)((longlong)plVar9 + 0x34) = 1;
                                                  plVar9[7] = 0;
                                                  plVar9[8] = 0;
                                                  plVar9[9] = 0;
                                                  plVar9[10] = 7;
                                                  *(undefined2 *)(plVar9 + 7) = 0;
                                                  }
                                                  puVar15 = (undefined8 *)(*param_3 + 0x20);
                                                  if (7 < *(ulonglong *)(*param_3 + 0x38)) {
                                                    puVar15 = (undefined8 *)*puVar15;
                                                  }
                                                  local_98 = plVar9 + 2;
                                                  plStack_90 = plVar9;
                                                  uVar7 = FUN_1402a8c84(puVar15);
                                                  *(undefined4 *)(plVar9 + 6) = uVar7;
                                                  puVar15 = (undefined8 *)(*param_3 + 0x40);
                                                  if (7 < *(ulonglong *)(*param_3 + 0x58)) {
                                                    puVar15 = (undefined8 *)*puVar15;
                                                  }
                                                  uVar7 = FUN_1402a8c84(puVar15);
                                                  *(undefined4 *)((longlong)plVar9 + 0x34) = uVar7;
                                                  lVar14 = *param_3;
                                                  plVar11 = (longlong *)(lVar14 + 0x60);
                                                  if (plVar9 + 7 != plVar11) {
                                                    if (7 < *(ulonglong *)(lVar14 + 0x78)) {
                                                      plVar11 = (longlong *)*plVar11;
                                                    }
                                                    FUN_14000cf80(plVar9 + 7,plVar11,
                                                                  *(undefined8 *)(lVar14 + 0x70));
                                                  }
                                                  lVar14 = *(longlong *)(param_1 + 0x30);
                                                  puVar15 = *(undefined8 **)(lVar14 + 0x3c0);
                                                  if (puVar15 == *(undefined8 **)(lVar14 + 0x3c8)) {
                                                    FUN_1400209b0(lVar14 + 0x3b8,puVar15,&local_98);
                                                    plVar9 = plStack_90;
                                                  }
                                                  else {
                                                    *puVar15 = 0;
                                                    puVar15[1] = 0;
                                                    if (plVar9 != (longlong *)0x0) {
                                                      LOCK();
                                                      *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
                                                      UNLOCK();
                                                    }
                                                    *puVar15 = plVar9 + 2;
                                                    puVar15[1] = plVar9;
                                                    *(longlong *)(lVar14 + 0x3c0) =
                                                         *(longlong *)(lVar14 + 0x3c0) + 0x10;
                                                  }
                                                  if (plVar9 != (longlong *)0x0) {
                                                    LOCK();
                                                    plVar11 = plVar9 + 1;
                                                    lVar14 = *plVar11;
                                                    *(int *)plVar11 = (int)*plVar11 + -1;
                                                    UNLOCK();
                                                    if ((int)lVar14 == 1) {
                                                      (**(code **)*plVar9)(plVar9);
                                                      LOCK();
                                                      piVar1 = (int *)((longlong)plVar9 + 0xc);
                                                      iVar6 = *piVar1;
                                                      *piVar1 = *piVar1 + -1;
                                                      UNLOCK();
                                                      if (iVar6 == 1) {
                                                        (**(code **)(*plVar9 + 8))(plVar9);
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


=== FUN_14005ec10 14005ec10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14005ec10(longlong param_1,ulonglong param_2,longlong *param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  ulonglong uVar4;
  undefined4 uVar5;
  longlong *plVar6;
  short *psVar7;
  undefined8 *puVar8;
  longlong lVar9;
  undefined8 *puVar10;
  undefined4 extraout_XMM0_Da;
  undefined4 extraout_XMM0_Da_00;
  undefined4 extraout_XMM0_Da_01;
  undefined4 extraout_XMM0_Db;
  undefined4 extraout_XMM0_Db_00;
  undefined4 extraout_XMM0_Db_01;
  undefined1 auStack_58 [32];
  longlong *local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  puVar8 = (undefined8 *)*param_3;
  uVar4 = puVar8[3];
  puVar10 = puVar8;
  if (7 < uVar4) {
    puVar10 = (undefined8 *)*puVar8;
  }
  if (puVar8[2] == 3) {
    psVar7 = &DAT_140351788;
    lVar9 = 3;
    do {
      if (*(short *)((longlong)(puVar10 + -0x2806a2f1) + (longlong)psVar7) != *psVar7)
      goto LAB_14005ed88;
      psVar7 = psVar7 + 1;
      lVar9 = lVar9 + -1;
    } while (lVar9 != 0);
    if (param_2 < 3) {
      return 1;
    }
    plVar6 = (longlong *)FUN_1400f3188(0x40);
    if (plVar6 == (longlong *)0x0) {
      plVar6 = (longlong *)0x0;
    }
    else {
      *plVar6 = 0;
      plVar6[1] = 0;
      *(undefined4 *)(plVar6 + 1) = 1;
      *(undefined4 *)((longlong)plVar6 + 0xc) = 1;
      *plVar6 = (longlong)std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
      plVar6[2] = 0;
      plVar6[3] = 0;
      plVar6[4] = 0;
      plVar6[5] = 0;
      plVar6[6] = 0;
      plVar6[7] = 0;
      *(undefined4 *)(plVar6 + 3) = 0;
      plVar6[4] = 0;
      plVar6[5] = 0;
      plVar6[2] = (longlong)ChuniChartEventBPMChange::vftable;
      *(undefined4 *)(plVar6 + 6) = 0;
      plVar6[7] = 0;
    }
    puVar8 = (undefined8 *)(*param_3 + 0x20);
    if (7 < *(ulonglong *)(*param_3 + 0x38)) {
      puVar8 = (undefined8 *)*puVar8;
    }
    local_38 = plVar6 + 2;
    plStack_30 = plVar6;
    uVar5 = FUN_1402a8c84(puVar8);
    *(undefined4 *)(plVar6 + 6) = uVar5;
    puVar8 = (undefined8 *)(*param_3 + 0x40);
    if (7 < *(ulonglong *)(*param_3 + 0x58)) {
      puVar8 = (undefined8 *)*puVar8;
    }
    FUN_1402ad1bc(puVar8);
    plVar6[7] = CONCAT44(extraout_XMM0_Db,extraout_XMM0_Da);
    lVar9 = *(longlong *)(param_1 + 0x30);
    puVar8 = *(undefined8 **)(lVar9 + 0x360);
    if (puVar8 == *(undefined8 **)(lVar9 + 0x368)) {
      FUN_1400207a0(lVar9 + 0x358,puVar8,&local_38);
      plVar6 = plStack_30;
    }
    else {
      *puVar8 = 0;
      puVar8[1] = 0;
      if (plVar6 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
        UNLOCK();
      }
      *puVar8 = plVar6 + 2;
      puVar8[1] = plVar6;
      *(longlong *)(lVar9 + 0x360) = *(longlong *)(lVar9 + 0x360) + 0x10;
    }
  }
  else {
LAB_14005ed88:
    puVar10 = puVar8;
    if (7 < uVar4) {
      puVar10 = (undefined8 *)*puVar8;
    }
    if (puVar8[2] == 4) {
      psVar7 = &DAT_140351790;
      lVar9 = 4;
      do {
        if (*(short *)((longlong)psVar7 + (longlong)(puVar10 + -0x2806a2f2)) != *psVar7)
        goto LAB_14005eee7;
        psVar7 = psVar7 + 1;
        lVar9 = lVar9 + -1;
      } while (lVar9 != 0);
      if (param_2 < 4) {
        return 1;
      }
      plVar6 = (longlong *)FUN_1400f3188(0x40);
      if (plVar6 == (longlong *)0x0) {
        plVar6 = (longlong *)0x0;
      }
      else {
        *plVar6 = 0;
        plVar6[1] = 0;
        *(undefined4 *)(plVar6 + 1) = 1;
        *(undefined4 *)((longlong)plVar6 + 0xc) = 1;
        *plVar6 = (longlong)std::_Ref_count_obj2<ChuniChartEventBeatChange>::vftable;
        plVar6[2] = 0;
        plVar6[3] = 0;
        plVar6[4] = 0;
        plVar6[5] = 0;
        plVar6[6] = 0;
        plVar6[7] = 0;
        *(undefined4 *)(plVar6 + 3) = 0;
        plVar6[4] = 0;
        plVar6[5] = 0;
        plVar6[2] = (longlong)ChuniChartEventBeatChange::vftable;
        plVar6[6] = 0;
        *(undefined4 *)(plVar6 + 7) = 1;
      }
      puVar8 = (undefined8 *)(*param_3 + 0x20);
      if (7 < *(ulonglong *)(*param_3 + 0x38)) {
        puVar8 = (undefined8 *)*puVar8;
      }
      local_38 = plVar6 + 2;
      plStack_30 = plVar6;
      uVar5 = FUN_1402a8c84(puVar8);
      *(undefined4 *)(plVar6 + 6) = uVar5;
      puVar8 = (undefined8 *)(*param_3 + 0x40);
      if (7 < *(ulonglong *)(*param_3 + 0x58)) {
        puVar8 = (undefined8 *)*puVar8;
      }
      uVar5 = FUN_1402a8c84(puVar8);
      *(undefined4 *)((longlong)plVar6 + 0x34) = uVar5;
      puVar8 = (undefined8 *)(*param_3 + 0x60);
      if (7 < *(ulonglong *)(*param_3 + 0x78)) {
        puVar8 = (undefined8 *)*puVar8;
      }
      uVar5 = FUN_1402a8c84(puVar8);
      *(undefined4 *)(plVar6 + 7) = uVar5;
      if (-1 < (int)plVar6[6]) {
        lVar9 = *(longlong *)(param_1 + 0x30);
        puVar8 = *(undefined8 **)(lVar9 + 0x378);
        if (puVar8 == *(undefined8 **)(lVar9 + 0x380)) {
          FUN_1400207a0(lVar9 + 0x370,puVar8,&local_38);
          plVar6 = plStack_30;
        }
        else {
          *puVar8 = 0;
          puVar8[1] = 0;
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
            UNLOCK();
          }
          *puVar8 = plVar6 + 2;
          puVar8[1] = plVar6;
          *(longlong *)(lVar9 + 0x378) = *(longlong *)(lVar9 + 0x378) + 0x10;
        }
      }
    }
    else {
LAB_14005eee7:
      puVar10 = puVar8;
      if (7 < uVar4) {
        puVar10 = (undefined8 *)*puVar8;
      }
      if (puVar8[2] == 3) {
        psVar7 = &DAT_1403517a0;
        lVar9 = 3;
        do {
          if (*(short *)((longlong)psVar7 + (longlong)(puVar10 + -0x2806a2f4)) != *psVar7)
          goto LAB_14005f041;
          psVar7 = psVar7 + 1;
          lVar9 = lVar9 + -1;
        } while (lVar9 != 0);
        if (param_2 < 4) {
          return 1;
        }
        plVar6 = (longlong *)FUN_1400f3188(0x40);
        if (plVar6 == (longlong *)0x0) {
          plVar6 = (longlong *)0x0;
        }
        else {
          *plVar6 = 0;
          plVar6[1] = 0;
          *(undefined4 *)(plVar6 + 1) = 1;
          *(undefined4 *)((longlong)plVar6 + 0xc) = 1;
          *plVar6 = (longlong)std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
          plVar6[2] = 0;
          plVar6[3] = 0;
          plVar6[4] = 0;
          plVar6[5] = 0;
          plVar6[6] = 0;
          plVar6[7] = 0;
          *(undefined4 *)(plVar6 + 3) = 0;
          plVar6[4] = 0;
          plVar6[5] = 0;
          plVar6[2] = (longlong)ChuniChartEventTimeline::vftable;
          plVar6[6] = 0;
          plVar6[7] = 0;
        }
        puVar8 = (undefined8 *)(*param_3 + 0x20);
        if (7 < *(ulonglong *)(*param_3 + 0x38)) {
          puVar8 = (undefined8 *)*puVar8;
        }
        local_38 = plVar6 + 2;
        plStack_30 = plVar6;
        uVar5 = FUN_1402a8c84(puVar8);
        *(undefined4 *)((longlong)plVar6 + 0x34) = uVar5;
        puVar8 = (undefined8 *)(*param_3 + 0x40);
        if (7 < *(ulonglong *)(*param_3 + 0x58)) {
          puVar8 = (undefined8 *)*puVar8;
        }
        uVar5 = FUN_1402a8c84(puVar8);
        *(undefined4 *)(plVar6 + 6) = uVar5;
        puVar8 = (undefined8 *)(*param_3 + 0x60);
        if (7 < *(ulonglong *)(*param_3 + 0x78)) {
          puVar8 = (undefined8 *)*puVar8;
        }
        FUN_1402ad1bc(puVar8);
        plVar6[7] = CONCAT44(extraout_XMM0_Db_00,extraout_XMM0_Da_00);
        lVar9 = *(longlong *)(param_1 + 0x30);
        puVar8 = *(undefined8 **)(lVar9 + 0x348);
        if (puVar8 == *(undefined8 **)(lVar9 + 0x350)) {
          FUN_1400207a0(lVar9 + 0x340,puVar8,&local_38);
          plVar6 = plStack_30;
        }
        else {
          *puVar8 = 0;
          puVar8[1] = 0;
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
            UNLOCK();
          }
          *puVar8 = plVar6 + 2;
          puVar8[1] = plVar6;
          *(longlong *)(lVar9 + 0x348) = *(longlong *)(lVar9 + 0x348) + 0x10;
        }
      }
      else {
LAB_14005f041:
        plVar6 = puVar8 + 2;
        if (7 < uVar4) {
          puVar8 = (undefined8 *)*puVar8;
        }
        if (*plVar6 != 6) {
          return 0;
        }
        psVar7 = &DAT_1403517a8;
        lVar9 = 6;
        do {
          if (*(short *)((longlong)psVar7 + (longlong)(puVar8 + -0x2806a2f5)) != *psVar7) {
            return 0;
          }
          psVar7 = psVar7 + 1;
          lVar9 = lVar9 + -1;
        } while (lVar9 != 0);
        if (param_2 < 3) {
          return 1;
        }
        plVar6 = (longlong *)FUN_1400f3188(0x40);
        if (plVar6 == (longlong *)0x0) {
          plVar6 = (longlong *)0x0;
        }
        else {
          *plVar6 = 0;
          plVar6[1] = 0;
          *(undefined4 *)(plVar6 + 1) = 1;
          *(undefined4 *)((longlong)plVar6 + 0xc) = 1;
          *plVar6 = (longlong)std::_Ref_count_obj2<ChuniChartEventNoteSpeedModifier>::vftable;
          plVar6[2] = 0;
          plVar6[3] = 0;
          plVar6[4] = 0;
          plVar6[5] = 0;
          plVar6[6] = 0;
          plVar6[7] = 0;
          *(undefined4 *)(plVar6 + 3) = 0;
          plVar6[4] = 0;
          plVar6[5] = 0;
          plVar6[2] = (longlong)ChuniChartEventNoteSpeedModifier::vftable;
          *(undefined4 *)(plVar6 + 6) = 0;
          plVar6[7] = 0;
        }
        puVar8 = (undefined8 *)(*param_3 + 0x20);
        if (7 < *(ulonglong *)(*param_3 + 0x38)) {
          puVar8 = (undefined8 *)*puVar8;
        }
        local_38 = plVar6 + 2;
        plStack_30 = plVar6;
        uVar5 = FUN_1402a8c84(puVar8);
        *(undefined4 *)(plVar6 + 6) = uVar5;
        puVar8 = (undefined8 *)(*param_3 + 0x40);
        if (7 < *(ulonglong *)(*param_3 + 0x58)) {
          puVar8 = (undefined8 *)*puVar8;
        }
        FUN_1402ad1bc(puVar8);
        plVar6[7] = CONCAT44(extraout_XMM0_Db_01,extraout_XMM0_Da_01);
        lVar9 = *(longlong *)(param_1 + 0x30);
        puVar8 = *(undefined8 **)(lVar9 + 0x390);
        if (puVar8 == *(undefined8 **)(lVar9 + 0x398)) {
          FUN_1400207a0(lVar9 + 0x388,puVar8,&local_38);
          plVar6 = plStack_30;
        }
        else {
          *puVar8 = 0;
          puVar8[1] = 0;
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
            UNLOCK();
          }
          *puVar8 = plVar6 + 2;
          puVar8[1] = plVar6;
          *(longlong *)(lVar9 + 0x390) = *(longlong *)(lVar9 + 0x390) + 0x10;
        }
      }
    }
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar6 + 1;
    lVar9 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar9 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar2 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return 1;
}


=== FUN_14005f1d0 14005f1d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

ulonglong FUN_14005f1d0(longlong param_1,ulonglong param_2,longlong *param_3,int param_4)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  double dVar4;
  undefined4 uVar5;
  ulonglong uVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong lVar9;
  short *psVar10;
  ulonglong uVar11;
  undefined8 *puVar12;
  short *psVar13;
  longlong *plVar14;
  longlong *plVar15;
  longlong lVar16;
  undefined8 *******pppppppuVar17;
  int iVar18;
  bool bVar19;
  undefined1 auStack_a8 [40];
  longlong local_80;
  longlong local_78;
  longlong *plStack_70;
  undefined8 *******local_68;
  undefined8 uStack_60;
  longlong local_58;
  ulonglong local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  iVar18 = 0;
  if (param_4 == 1) {
    bVar19 = param_2 < 9;
LAB_14005f21b:
    uVar6 = local_48;
    if (bVar19) goto LAB_14005f276;
  }
  else if (param_4 == 2) {
    bVar19 = param_2 < 10;
    goto LAB_14005f21b;
  }
  psVar13 = (short *)*param_3;
  if (*(ulonglong *)(psVar13 + 0xc) < 8) {
    psVar10 = psVar13;
  }
  else {
    psVar10 = *(short **)psVar13;
  }
  psVar13 = psVar10 + *(longlong *)(psVar13 + 8);
  for (; (psVar10 != psVar13 && (*psVar10 == 0x2e)); psVar10 = psVar10 + 1) {
    iVar18 = iVar18 + 1;
  }
  uVar11 = (ulonglong)iVar18;
  uVar6 = *(longlong *)(param_1 + 0x50) - *(longlong *)(param_1 + 0x48) >> 4;
  if (uVar6 < uVar11) {
LAB_14005f276:
    return uVar6 & 0xffffffffffffff00;
  }
  puVar12 = (undefined8 *)*param_3;
  local_68 = (undefined8 *******)0x0;
  uStack_60 = 0;
  local_58 = 0;
  local_50 = 0;
  local_80 = param_1;
  if ((ulonglong)puVar12[2] < uVar11) {
                    /* WARNING: Subroutine does not return */
    FUN_140008620();
  }
  lVar7 = puVar12[2] - uVar11;
  lVar16 = -1;
  if (lVar7 != -1) {
    lVar16 = lVar7;
  }
  if (7 < (ulonglong)puVar12[3]) {
    puVar12 = (undefined8 *)*puVar12;
  }
  FUN_140003b50(&local_68,(longlong)puVar12 + uVar11 * 2,lVar16);
  local_78 = 0;
  plStack_70 = (longlong *)0x0;
  FUN_14004cee0(&local_78);
  lVar16 = local_78;
  pppppppuVar17 = &local_68;
  if (7 < local_50) {
    pppppppuVar17 = local_68;
  }
  psVar13 = &DAT_140348cbc;
  if (local_58 == 1) {
    psVar10 = &DAT_140351398;
    lVar7 = 1;
    do {
      if (*(short *)((longlong)(pppppppuVar17 + -0x2806a273) + (longlong)psVar10) != *psVar10)
      goto LAB_14005f334;
      psVar10 = psVar10 + 1;
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    *(undefined4 *)(local_78 + 0x24) = 1;
  }
  else {
LAB_14005f334:
    pppppppuVar17 = &local_68;
    if (7 < local_50) {
      pppppppuVar17 = local_68;
    }
    if (local_58 == 1) {
      psVar10 = &DAT_14035139c;
      lVar7 = 1;
      do {
        if (*(short *)((longlong)pppppppuVar17 + -0x14035139c + (longlong)psVar10) != *psVar10)
        goto LAB_14005f384;
        psVar10 = psVar10 + 1;
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      *(undefined4 *)(local_78 + 0x24) = 2;
    }
    else {
LAB_14005f384:
      pppppppuVar17 = &local_68;
      if (7 < local_50) {
        pppppppuVar17 = local_68;
      }
      if (local_58 == 1) {
        psVar10 = &DAT_1403513a0;
        lVar7 = 1;
        do {
          if (*(short *)((longlong)(pppppppuVar17 + -0x2806a274) + (longlong)psVar10) != *psVar10)
          goto LAB_14005f3d4;
          psVar10 = psVar10 + 1;
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
        *(undefined4 *)(local_78 + 0x24) = 3;
      }
      else {
LAB_14005f3d4:
        pppppppuVar17 = &local_68;
        if (7 < local_50) {
          pppppppuVar17 = local_68;
        }
        if (local_58 == 1) {
          psVar10 = &DAT_1403513a4;
          lVar7 = 1;
          do {
            if (*(short *)((longlong)pppppppuVar17 + -0x1403513a4 + (longlong)psVar10) != *psVar10)
            goto LAB_14005f424;
            psVar10 = psVar10 + 1;
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
          *(undefined4 *)(local_78 + 0x24) = 4;
        }
        else {
LAB_14005f424:
          pppppppuVar17 = &local_68;
          if (7 < local_50) {
            pppppppuVar17 = local_68;
          }
          if (local_58 == 1) {
            psVar10 = &DAT_1403513a8;
            lVar7 = 1;
            do {
              if (*(short *)((longlong)(pppppppuVar17 + -0x2806a275) + (longlong)psVar10) !=
                  *psVar10) goto LAB_14005f474;
              psVar10 = psVar10 + 1;
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            *(undefined4 *)(local_78 + 0x24) = 5;
          }
          else {
LAB_14005f474:
            pppppppuVar17 = &local_68;
            if (7 < local_50) {
              pppppppuVar17 = local_68;
            }
            if (local_58 == 1) {
              psVar10 = &DAT_1403513ac;
              lVar7 = 1;
              do {
                if (*(short *)((longlong)pppppppuVar17 + -0x1403513ac + (longlong)psVar10) !=
                    *psVar10) goto LAB_14005f4c4;
                psVar10 = psVar10 + 1;
                lVar7 = lVar7 + -1;
              } while (lVar7 != 0);
              *(undefined4 *)(local_78 + 0x24) = 6;
            }
            else {
LAB_14005f4c4:
              pppppppuVar17 = &local_68;
              if (7 < local_50) {
                pppppppuVar17 = local_68;
              }
              if (local_58 == 1) {
                psVar10 = &DAT_1403513b0;
                lVar7 = 1;
                do {
                  if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar17 + -0x2806a276)) !=
                      *psVar10) goto LAB_14005f514;
                  psVar10 = psVar10 + 1;
                  lVar7 = lVar7 + -1;
                } while (lVar7 != 0);
                *(undefined4 *)(local_78 + 0x24) = 7;
              }
              else {
LAB_14005f514:
                pppppppuVar17 = &local_68;
                if (7 < local_50) {
                  pppppppuVar17 = local_68;
                }
                if (local_58 == 1) {
                  psVar10 = &DAT_1403513b4;
                  lVar7 = 1;
                  do {
                    if (*(short *)((longlong)psVar10 + (longlong)pppppppuVar17 + -0x1403513b4) !=
                        *psVar10) goto LAB_14005f564;
                    psVar10 = psVar10 + 1;
                    lVar7 = lVar7 + -1;
                  } while (lVar7 != 0);
                  *(undefined4 *)(local_78 + 0x24) = 8;
                }
                else {
LAB_14005f564:
                  pppppppuVar17 = &local_68;
                  if (7 < local_50) {
                    pppppppuVar17 = local_68;
                  }
                  if (local_58 == 1) {
                    psVar10 = &DAT_140351438;
                    lVar7 = 1;
                    do {
                      if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar17 + -0x2806a287)) !=
                          *psVar10) goto LAB_14005f5b4;
                      psVar10 = psVar10 + 1;
                      lVar7 = lVar7 + -1;
                    } while (lVar7 != 0);
                    *(undefined4 *)(local_78 + 0x24) = 9;
                  }
                  else {
LAB_14005f5b4:
                    pppppppuVar17 = &local_68;
                    if (7 < local_50) {
                      pppppppuVar17 = local_68;
                    }
                    if (local_58 == 1) {
                      psVar10 = &DAT_140348cbc;
                      lVar7 = 1;
                      do {
                        if (*(short *)((longlong)psVar10 + (longlong)pppppppuVar17 + -0x140348cbc)
                            != *psVar10) goto LAB_14005f5f5;
                        psVar10 = psVar10 + 1;
                        lVar7 = lVar7 + -1;
                      } while (lVar7 != 0);
                      *(undefined4 *)(local_78 + 0x24) = 10;
                    }
                    else {
LAB_14005f5f5:
                      pppppppuVar17 = &local_68;
                      if (7 < local_50) {
                        pppppppuVar17 = local_68;
                      }
                      if (local_58 != 1) {
LAB_14005ff97:
                        uVar6 = 0;
                        plVar14 = plStack_70;
                        goto LAB_14005ff9e;
                      }
                      psVar10 = &DAT_1403513b8;
                      lVar7 = 1;
                      do {
                        if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar17 + -0x2806a277))
                            != *psVar10) goto LAB_14005ff97;
                        psVar10 = psVar10 + 1;
                        lVar7 = lVar7 + -1;
                      } while (lVar7 != 0);
                      *(undefined4 *)(local_78 + 0x24) = 0xb;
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
  lVar7 = *param_3;
  puVar12 = (undefined8 *)(lVar7 + 0x20);
  if (7 < *(ulonglong *)(lVar7 + 0x38)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  if (*(longlong *)(lVar7 + 0x30) == 2) {
    psVar10 = &DAT_1403513c0;
    lVar7 = 2;
    do {
      if (*(short *)((longlong)psVar10 + (longlong)(puVar12 + -0x2806a278)) != *psVar10)
      goto LAB_14005f68f;
      psVar10 = psVar10 + 1;
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    *(undefined4 *)(local_78 + 0x28) = 1;
  }
  else {
LAB_14005f68f:
    lVar7 = *param_3;
    puVar12 = (undefined8 *)(lVar7 + 0x20);
    if (7 < *(ulonglong *)(lVar7 + 0x38)) {
      puVar12 = (undefined8 *)*puVar12;
    }
    if (*(longlong *)(lVar7 + 0x30) == 2) {
      psVar10 = &DAT_1403513c8;
      lVar7 = 2;
      do {
        if (*(short *)((longlong)psVar10 + (longlong)(puVar12 + -0x2806a279)) != *psVar10)
        goto LAB_14005f6d3;
        psVar10 = psVar10 + 1;
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      *(undefined4 *)(local_78 + 0x28) = 2;
    }
    else {
LAB_14005f6d3:
      lVar7 = *param_3;
      puVar12 = (undefined8 *)(lVar7 + 0x20);
      if (7 < *(ulonglong *)(lVar7 + 0x38)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      if (*(longlong *)(lVar7 + 0x30) == 2) {
        psVar10 = &DAT_1403513d0;
        lVar7 = 2;
        do {
          if (*(short *)((longlong)psVar10 + (longlong)(puVar12 + -0x2806a27a)) != *psVar10)
          goto LAB_14005f71f;
          psVar10 = psVar10 + 1;
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
        *(undefined4 *)(local_78 + 0x28) = 3;
      }
      else {
LAB_14005f71f:
        lVar7 = *param_3;
        puVar12 = (undefined8 *)(lVar7 + 0x20);
        if (7 < *(ulonglong *)(lVar7 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        if (*(longlong *)(lVar7 + 0x30) == 2) {
          psVar10 = &DAT_1403513d8;
          lVar7 = 2;
          do {
            if (*(short *)((longlong)psVar10 + (longlong)(puVar12 + -0x2806a27b)) != *psVar10)
            goto LAB_14005f763;
            psVar10 = psVar10 + 1;
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
          *(undefined4 *)(local_78 + 0x28) = 4;
        }
        else {
LAB_14005f763:
          lVar7 = *param_3;
          puVar12 = (undefined8 *)(lVar7 + 0x20);
          if (7 < *(ulonglong *)(lVar7 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          if (*(longlong *)(lVar7 + 0x30) == 2) {
            psVar10 = &DAT_1403513e0;
            lVar7 = 2;
            do {
              if (*(short *)((longlong)psVar10 + (longlong)(puVar12 + -0x2806a27c)) != *psVar10)
              goto LAB_14005f7ac;
              psVar10 = psVar10 + 1;
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            *(undefined4 *)(local_78 + 0x28) = 5;
          }
          else {
LAB_14005f7ac:
            lVar7 = *param_3;
            puVar12 = (undefined8 *)(lVar7 + 0x20);
            if (7 < *(ulonglong *)(lVar7 + 0x38)) {
              puVar12 = (undefined8 *)*puVar12;
            }
            if (*(longlong *)(lVar7 + 0x30) == 2) {
              psVar10 = &DAT_1403513e8;
              lVar7 = 2;
              do {
                if (*(short *)((longlong)psVar10 + (longlong)(puVar12 + -0x2806a27d)) != *psVar10)
                goto LAB_14005f7ed;
                psVar10 = psVar10 + 1;
                lVar7 = lVar7 + -1;
              } while (lVar7 != 0);
              *(undefined4 *)(local_78 + 0x28) = 6;
            }
            else {
LAB_14005f7ed:
              *(undefined4 *)(local_78 + 0x28) = 0;
            }
          }
        }
      }
    }
  }
  lVar7 = *param_3;
  puVar12 = (undefined8 *)(lVar7 + 0x40);
  if (7 < *(ulonglong *)(lVar7 + 0x58)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  if (*(longlong *)(lVar7 + 0x50) == 1) {
    psVar10 = &DAT_1403513f4;
    lVar7 = 1;
    do {
      if (*(short *)((longlong)psVar10 + (longlong)puVar12 + -0x1403513f4) != *psVar10)
      goto LAB_14005f836;
      psVar10 = psVar10 + 1;
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    *(undefined4 *)(local_78 + 0x2c) = 1;
  }
  else {
LAB_14005f836:
    lVar7 = *param_3;
    puVar12 = (undefined8 *)(lVar7 + 0x40);
    if (7 < *(ulonglong *)(lVar7 + 0x58)) {
      puVar12 = (undefined8 *)*puVar12;
    }
    if (*(longlong *)(lVar7 + 0x50) == 1) {
      psVar10 = &DAT_140348ce8;
      lVar7 = 1;
      do {
        if (*(short *)((longlong)(puVar12 + -0x2806919d) + (longlong)psVar10) != *psVar10)
        goto LAB_14005f87f;
        psVar10 = psVar10 + 1;
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      *(undefined4 *)(local_78 + 0x2c) = 2;
    }
    else {
LAB_14005f87f:
      lVar7 = *param_3;
      puVar12 = (undefined8 *)(lVar7 + 0x40);
      if (7 < *(ulonglong *)(lVar7 + 0x58)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      if (*(longlong *)(lVar7 + 0x50) == 1) {
        psVar10 = &DAT_140348d04;
        lVar7 = 1;
        do {
          if (*(short *)((longlong)puVar12 + -0x140348d04 + (longlong)psVar10) != *psVar10)
          goto LAB_14005f8c3;
          psVar10 = psVar10 + 1;
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
        *(undefined4 *)(local_78 + 0x2c) = 3;
      }
      else {
LAB_14005f8c3:
        lVar7 = *param_3;
        puVar12 = (undefined8 *)(lVar7 + 0x40);
        if (7 < *(ulonglong *)(lVar7 + 0x58)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        if (*(longlong *)(lVar7 + 0x50) == 1) {
          lVar7 = 1;
          do {
            if (*(short *)((longlong)psVar13 + (longlong)puVar12 + -0x140348cbc) != *psVar13)
            goto LAB_14005f900;
            psVar13 = psVar13 + 1;
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
          *(undefined4 *)(local_78 + 0x2c) = 4;
        }
        else {
LAB_14005f900:
          lVar7 = *param_3;
          puVar12 = (undefined8 *)(lVar7 + 0x40);
          if (7 < *(ulonglong *)(lVar7 + 0x58)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          if (*(longlong *)(lVar7 + 0x50) == 1) {
            psVar13 = &DAT_140348cd0;
            lVar7 = 1;
            do {
              if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806919a)) != *psVar13)
              goto LAB_14005f944;
              psVar13 = psVar13 + 1;
              lVar7 = lVar7 + -1;
            } while (lVar7 != 0);
            *(undefined4 *)(local_78 + 0x2c) = 5;
          }
          else {
LAB_14005f944:
            lVar7 = *param_3;
            puVar12 = (undefined8 *)(lVar7 + 0x40);
            if (7 < *(ulonglong *)(lVar7 + 0x58)) {
              puVar12 = (undefined8 *)*puVar12;
            }
            if (*(longlong *)(lVar7 + 0x50) == 1) {
              psVar13 = &DAT_140348cd4;
              lVar7 = 1;
              do {
                if (*(short *)((longlong)psVar13 + (longlong)puVar12 + -0x140348cd4) != *psVar13)
                goto LAB_14005f98f;
                psVar13 = psVar13 + 1;
                lVar7 = lVar7 + -1;
              } while (lVar7 != 0);
              *(undefined4 *)(local_78 + 0x2c) = 6;
            }
            else {
LAB_14005f98f:
              lVar7 = *param_3;
              puVar12 = (undefined8 *)(lVar7 + 0x40);
              if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                puVar12 = (undefined8 *)*puVar12;
              }
              if (*(longlong *)(lVar7 + 0x50) == 2) {
                psVar13 = &DAT_1403513f8;
                lVar7 = 2;
                do {
                  if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806a27f)) != *psVar13)
                  goto LAB_14005f9d3;
                  psVar13 = psVar13 + 1;
                  lVar7 = lVar7 + -1;
                } while (lVar7 != 0);
                *(undefined4 *)(local_78 + 0x2c) = 7;
              }
              else {
LAB_14005f9d3:
                lVar7 = *param_3;
                puVar12 = (undefined8 *)(lVar7 + 0x40);
                if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                  puVar12 = (undefined8 *)*puVar12;
                }
                if (*(longlong *)(lVar7 + 0x50) == 2) {
                  psVar13 = &DAT_140351400;
                  lVar7 = 2;
                  do {
                    if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806a280)) !=
                        *psVar13) goto LAB_14005fa1f;
                    psVar13 = psVar13 + 1;
                    lVar7 = lVar7 + -1;
                  } while (lVar7 != 0);
                  *(undefined4 *)(local_78 + 0x2c) = 8;
                }
                else {
LAB_14005fa1f:
                  lVar7 = *param_3;
                  puVar12 = (undefined8 *)(lVar7 + 0x40);
                  if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
                  if (*(longlong *)(lVar7 + 0x50) == 2) {
                    psVar13 = &DAT_140351408;
                    lVar7 = 2;
                    do {
                      if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806a281)) !=
                          *psVar13) goto LAB_14005fa63;
                      psVar13 = psVar13 + 1;
                      lVar7 = lVar7 + -1;
                    } while (lVar7 != 0);
                    *(undefined4 *)(local_78 + 0x2c) = 9;
                  }
                  else {
LAB_14005fa63:
                    lVar7 = *param_3;
                    puVar12 = (undefined8 *)(lVar7 + 0x40);
                    if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                      puVar12 = (undefined8 *)*puVar12;
                    }
                    if (*(longlong *)(lVar7 + 0x50) == 2) {
                      psVar13 = &DAT_140351410;
                      lVar7 = 2;
                      do {
                        if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806a282)) !=
                            *psVar13) goto LAB_14005faaf;
                        psVar13 = psVar13 + 1;
                        lVar7 = lVar7 + -1;
                      } while (lVar7 != 0);
                      *(undefined4 *)(local_78 + 0x2c) = 10;
                    }
                    else {
LAB_14005faaf:
                      lVar7 = *param_3;
                      puVar12 = (undefined8 *)(lVar7 + 0x40);
                      if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                        puVar12 = (undefined8 *)*puVar12;
                      }
                      if (*(longlong *)(lVar7 + 0x50) == 2) {
                        psVar13 = &DAT_140348cc0;
                        lVar7 = 2;
                        do {
                          if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x28069198)) !=
                              *psVar13) goto LAB_14005faf3;
                          psVar13 = psVar13 + 1;
                          lVar7 = lVar7 + -1;
                        } while (lVar7 != 0);
                        *(undefined4 *)(local_78 + 0x2c) = 0xb;
                      }
                      else {
LAB_14005faf3:
                        lVar7 = *param_3;
                        puVar12 = (undefined8 *)(lVar7 + 0x40);
                        if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                          puVar12 = (undefined8 *)*puVar12;
                        }
                        if (*(longlong *)(lVar7 + 0x50) == 2) {
                          psVar13 = &DAT_140348cc8;
                          lVar7 = 2;
                          do {
                            if (*(short *)((longlong)(puVar12 + -0x28069199) + (longlong)psVar13) !=
                                *psVar13) goto LAB_14005fb3f;
                            psVar13 = psVar13 + 1;
                            lVar7 = lVar7 + -1;
                          } while (lVar7 != 0);
                          *(undefined4 *)(local_78 + 0x2c) = 0xc;
                        }
                        else {
LAB_14005fb3f:
                          lVar7 = *param_3;
                          puVar12 = (undefined8 *)(lVar7 + 0x40);
                          if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                            puVar12 = (undefined8 *)*puVar12;
                          }
                          if (*(longlong *)(lVar7 + 0x50) == 2) {
                            psVar13 = &DAT_140348cd8;
                            lVar7 = 2;
                            do {
                              if (*(short *)((longlong)(puVar12 + -0x2806919b) + (longlong)psVar13)
                                  != *psVar13) goto LAB_14005fb80;
                              psVar13 = psVar13 + 1;
                              lVar7 = lVar7 + -1;
                            } while (lVar7 != 0);
                            *(undefined4 *)(local_78 + 0x2c) = 0xd;
                          }
                          else {
LAB_14005fb80:
                            lVar7 = *param_3;
                            puVar12 = (undefined8 *)(lVar7 + 0x40);
                            if (7 < *(ulonglong *)(lVar7 + 0x58)) {
                              puVar12 = (undefined8 *)*puVar12;
                            }
                            if (*(longlong *)(lVar7 + 0x50) == 2) {
                              psVar13 = &DAT_140348ce0;
                              lVar7 = 2;
                              do {
                                if (*(short *)((longlong)(puVar12 + -0x2806919c) + (longlong)psVar13
                                              ) != *psVar13) goto LAB_14005fbc1;
                                psVar13 = psVar13 + 1;
                                lVar7 = lVar7 + -1;
                              } while (lVar7 != 0);
                              *(undefined4 *)(local_78 + 0x2c) = 0xe;
                            }
                            else {
LAB_14005fbc1:
                              *(undefined4 *)(local_78 + 0x2c) = 0;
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
  lVar7 = *param_3;
  puVar12 = (undefined8 *)(lVar7 + 0x60);
  if (7 < *(ulonglong *)(lVar7 + 0x78)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  if (*(longlong *)(lVar7 + 0x70) == 2) {
    psVar13 = &DAT_140351418;
    lVar7 = 2;
    do {
      if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806a283)) != *psVar13)
      goto LAB_14005fc0f;
      psVar13 = psVar13 + 1;
      lVar7 = lVar7 + -1;
    } while (lVar7 != 0);
    *(undefined4 *)(local_78 + 0x30) = 1;
  }
  else {
LAB_14005fc0f:
    lVar7 = *param_3;
    puVar12 = (undefined8 *)(lVar7 + 0x60);
    if (7 < *(ulonglong *)(lVar7 + 0x78)) {
      puVar12 = (undefined8 *)*puVar12;
    }
    if (*(longlong *)(lVar7 + 0x70) == 2) {
      psVar13 = &DAT_140351420;
      lVar7 = 2;
      do {
        if (*(short *)((longlong)psVar13 + (longlong)(puVar12 + -0x2806a284)) != *psVar13)
        goto LAB_14005fc53;
        psVar13 = psVar13 + 1;
        lVar7 = lVar7 + -1;
      } while (lVar7 != 0);
      *(undefined4 *)(local_78 + 0x30) = 2;
    }
    else {
LAB_14005fc53:
      lVar7 = *param_3;
      puVar12 = (undefined8 *)(lVar7 + 0x60);
      if (7 < *(ulonglong *)(lVar7 + 0x78)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      if (*(longlong *)(lVar7 + 0x70) == 2) {
        psVar13 = &DAT_140351428;
        lVar7 = 2;
        do {
          if (*(short *)((longlong)(puVar12 + -0x2806a285) + (longlong)psVar13) != *psVar13)
          goto LAB_14005fc9c;
          psVar13 = psVar13 + 1;
          lVar7 = lVar7 + -1;
        } while (lVar7 != 0);
        *(undefined4 *)(local_78 + 0x30) = 4;
      }
      else {
LAB_14005fc9c:
        lVar7 = *param_3;
        puVar12 = (undefined8 *)(lVar7 + 0x60);
        if (7 < *(ulonglong *)(lVar7 + 0x78)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        if (*(longlong *)(lVar7 + 0x70) == 2) {
          psVar13 = &DAT_140351430;
          lVar7 = 2;
          do {
            if (*(short *)((longlong)(puVar12 + -0x2806a286) + (longlong)psVar13) != *psVar13)
            goto LAB_14005fcdd;
            psVar13 = psVar13 + 1;
            lVar7 = lVar7 + -1;
          } while (lVar7 != 0);
          *(undefined4 *)(local_78 + 0x30) = 5;
        }
        else {
LAB_14005fcdd:
          *(undefined4 *)(local_78 + 0x30) = 0;
        }
      }
    }
  }
  puVar12 = (undefined8 *)(*param_3 + 0x80);
  if (7 < *(ulonglong *)(*param_3 + 0x98)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  uVar5 = FUN_1402a8c84(puVar12);
  *(undefined4 *)(lVar16 + 0x4c) = uVar5;
  puVar12 = (undefined8 *)(*param_3 + 0xa0);
  if (7 < *(ulonglong *)(*param_3 + 0xb8)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  uVar5 = FUN_1402a8c84(puVar12);
  *(undefined4 *)(lVar16 + 0x38) = uVar5;
  puVar12 = (undefined8 *)(*param_3 + 0xc0);
  if (7 < *(ulonglong *)(*param_3 + 0xd8)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  uVar5 = FUN_1402a8c84(puVar12);
  *(undefined4 *)(lVar16 + 0x3c) = uVar5;
  puVar12 = (undefined8 *)(*param_3 + 0xe0);
  if (7 < *(ulonglong *)(*param_3 + 0xf8)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  dVar4 = (double)FUN_1402ad1bc(puVar12);
  *(int *)(lVar16 + 0x40) = (int)(dVar4 * DAT_1403986d0);
  puVar12 = (undefined8 *)(*param_3 + 0x100);
  if (7 < *(ulonglong *)(*param_3 + 0x118)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  uVar5 = FUN_1402a8c84(puVar12);
  *(undefined4 *)(lVar16 + 0x50) = uVar5;
  lVar7 = *param_3;
  if ((ulonglong)(param_3[1] - lVar7 >> 5) < 0xb) {
    uVar5 = 0;
  }
  else {
    puVar12 = (undefined8 *)(lVar7 + 0x140);
    if (7 < *(ulonglong *)(lVar7 + 0x158)) {
      puVar12 = (undefined8 *)*puVar12;
    }
    uVar5 = FUN_1402a8c84(puVar12);
  }
  *(undefined4 *)(lVar16 + 0x44) = uVar5;
  if ((*(int *)(lVar16 + 0x24) == 8) && (*(int *)(lVar16 + 0x40) != 0x50)) {
    *(undefined4 *)(lVar16 + 0x24) = 9;
  }
  if (1 < param_4) {
    puVar12 = (undefined8 *)(*param_3 + 0x120);
    if (7 < *(ulonglong *)(*param_3 + 0x138)) {
      puVar12 = (undefined8 *)*puVar12;
    }
    uVar5 = FUN_1402a8c84(puVar12);
    *(undefined4 *)(lVar16 + 0x34) = uVar5;
  }
  if (iVar18 == 0) {
    lVar7 = *(longlong *)(param_1 + 0x30);
    *(undefined8 *)(lVar16 + 0x70) = 0;
    plVar14 = *(longlong **)(lVar16 + 0x78);
    *(undefined8 *)(lVar16 + 0x78) = 0;
    if (plVar14 != (longlong *)0x0) {
      LOCK();
      piVar1 = (int *)((longlong)plVar14 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar14 + 8))();
      }
    }
    plVar14 = *(longlong **)(lVar7 + 0x330);
    if (plVar14 == *(longlong **)(lVar7 + 0x338)) {
      FUN_1400207a0(lVar7 + 0x328,plVar14,&local_78);
      goto LAB_14005fe7b;
    }
    *plVar14 = 0;
    plVar14[1] = 0;
    if (plStack_70 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
      UNLOCK();
    }
    *plVar14 = lVar16;
    plVar14[1] = (longlong)plStack_70;
    *(longlong *)(lVar7 + 0x330) = *(longlong *)(lVar7 + 0x330) + 0x10;
  }
  else {
    FUN_140047610(*(undefined8 *)(*(longlong *)(param_1 + 0x48) + -0x10 + (longlong)iVar18 * 0x10),
                  &local_78);
LAB_14005fe7b:
    lVar16 = local_78;
  }
  plVar14 = plStack_70;
  plVar8 = *(longlong **)(param_1 + 0x50);
  if (((ulonglong)(longlong)(iVar18 + 1) <
       (ulonglong)((longlong)plVar8 - *(longlong *)(param_1 + 0x48) >> 4)) &&
     ((longlong *)(*(longlong *)(param_1 + 0x48) + ((longlong)iVar18 + 1) * 0x10) != plVar8)) {
    plVar8 = (longlong *)FUN_14004d050(plVar8,plVar8);
    plVar3 = *(longlong **)(param_1 + 0x50);
    param_1 = local_80;
    for (plVar15 = plVar8; local_80 = param_1, plVar15 != plVar3; plVar15 = plVar15 + 2) {
      FUN_1400206a0(plVar15);
      param_1 = local_80;
    }
    *(longlong **)(param_1 + 0x50) = plVar8;
  }
  lVar7 = *(longlong *)(param_1 + 0x48);
  if ((longlong)plVar8 - lVar7 >> 4 == (longlong)(iVar18 + 1)) {
    lVar9 = (longlong)iVar18;
    if (plVar14 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
      UNLOCK();
    }
    *(longlong *)(lVar7 + lVar9 * 0x10) = lVar16;
    plVar8 = *(longlong **)(lVar7 + 8 + lVar9 * 0x10);
    *(longlong **)(lVar7 + 8 + lVar9 * 0x10) = plVar14;
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar3 = plVar8 + 1;
      lVar16 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar16 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar18 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar18 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
          uVar6 = 1;
          goto LAB_14005ff9e;
        }
      }
    }
  }
  else {
    if (plVar8 != *(longlong **)(param_1 + 0x58)) {
      *plVar8 = 0;
      plVar8[1] = 0;
      if (plVar14 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar14 + 1) = (int)plVar14[1] + 1;
        UNLOCK();
      }
      *plVar8 = lVar16;
      plVar8[1] = (longlong)plVar14;
      *(longlong *)(param_1 + 0x50) = *(longlong *)(param_1 + 0x50) + 0x10;
      uVar6 = 1;
      goto LAB_14005ff9e;
    }
    FUN_1400207a0(param_1 + 0x48,plVar8,&local_78);
    plVar14 = plStack_70;
  }
  uVar6 = 1;
LAB_14005ff9e:
  if (plVar14 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar14 + 1;
    lVar16 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar16 == 1) {
      (**(code **)*plVar14)(plVar14);
      LOCK();
      piVar1 = (int *)((longlong)plVar14 + 0xc);
      iVar18 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar18 == 1) {
        (**(code **)(*plVar14 + 8))(plVar14);
      }
    }
  }
  FUN_140002a40(&local_68);
  return uVar6;
}


