=== FUN_140080230 140080230

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_140080230(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  short *psVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  ulonglong uVar11;
  longlong lVar12;
  longlong lVar13;
  bool bVar14;
  undefined1 auStack_58 [32];
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar13 = *param_2;
  uVar11 = param_2[1] - lVar13 >> 5;
  if (uVar11 < 2) {
    return local_28 & 0xffffffffffffff00;
  }
  puVar10 = (undefined8 *)(lVar13 + 0x20);
  local_38 = 0;
  plStack_30 = (longlong *)0x0;
  FUN_14008d250(&local_38);
  uVar7 = FUN_14008cd20(*param_2);
  lVar5 = local_38;
  *(undefined8 *)(local_38 + 0x88) = uVar7;
  puVar9 = puVar10;
  if (7 < *(ulonglong *)(lVar13 + 0x38)) {
    puVar9 = (undefined8 *)*puVar10;
  }
  if (*(longlong *)(lVar13 + 0x30) == 2) {
    psVar8 = &DAT_14038ad98;
    lVar12 = 2;
    do {
      if (*(short *)((longlong)(puVar9 + -0x280715b3) + (longlong)psVar8) != *psVar8)
      goto LAB_1400802f9;
      psVar8 = psVar8 + 1;
      lVar12 = lVar12 + -1;
    } while (lVar12 != 0);
    if (3 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
      *(undefined4 *)(local_38 + 0x24) = 1;
      goto LAB_14008159a;
    }
  }
  else {
LAB_1400802f9:
    puVar9 = puVar10;
    if (7 < *(ulonglong *)(lVar13 + 0x38)) {
      puVar9 = (undefined8 *)*puVar10;
    }
    if (*(longlong *)(lVar13 + 0x30) == 2) {
      psVar8 = &DAT_14038ada0;
      lVar12 = 2;
      do {
        if (*(short *)((longlong)(puVar9 + -0x280715b4) + (longlong)psVar8) != *psVar8)
        goto LAB_1400805e3;
        psVar8 = psVar8 + 1;
        lVar12 = lVar12 + -1;
      } while (lVar12 != 0);
      if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
        *(undefined4 *)(local_38 + 0x24) = 2;
        lVar13 = *param_2;
        puVar9 = (undefined8 *)(lVar13 + 0x80);
        if (7 < *(ulonglong *)(lVar13 + 0x98)) {
          puVar9 = (undefined8 *)*puVar9;
        }
        if (*(longlong *)(lVar13 + 0x90) == 1) {
          psVar8 = &DAT_140348ce8;
          lVar13 = 1;
          do {
            if (*(short *)((longlong)(puVar9 + -0x2806919d) + (longlong)psVar8) != *psVar8)
            goto LAB_14008039f;
            psVar8 = psVar8 + 1;
            lVar13 = lVar13 + -1;
          } while (lVar13 != 0);
LAB_140080393:
          *(undefined4 *)(local_38 + 0x2c) = 2;
        }
        else {
LAB_14008039f:
          lVar13 = *param_2;
          puVar9 = (undefined8 *)(lVar13 + 0x80);
          if (7 < *(ulonglong *)(lVar13 + 0x98)) {
            puVar9 = (undefined8 *)*puVar9;
          }
          if (*(longlong *)(lVar13 + 0x90) == 1) {
            psVar8 = &DAT_140348d04;
            lVar13 = 1;
            do {
              if (*(short *)((longlong)psVar8 + (longlong)puVar9 + -0x140348d04) != *psVar8)
              goto LAB_1400803e3;
              psVar8 = psVar8 + 1;
              lVar13 = lVar13 + -1;
            } while (lVar13 != 0);
            *(undefined4 *)(local_38 + 0x2c) = 3;
          }
          else {
LAB_1400803e3:
            lVar13 = *param_2;
            puVar9 = (undefined8 *)(lVar13 + 0x80);
            if (7 < *(ulonglong *)(lVar13 + 0x98)) {
              puVar9 = (undefined8 *)*puVar9;
            }
            if (*(longlong *)(lVar13 + 0x90) == 1) {
              psVar8 = &DAT_140348cbc;
              lVar13 = 1;
              do {
                if (*(short *)((longlong)psVar8 + (longlong)puVar9 + -0x140348cbc) != *psVar8)
                goto LAB_14008042f;
                psVar8 = psVar8 + 1;
                lVar13 = lVar13 + -1;
              } while (lVar13 != 0);
              *(undefined4 *)(local_38 + 0x2c) = 4;
            }
            else {
LAB_14008042f:
              lVar13 = *param_2;
              puVar9 = (undefined8 *)(lVar13 + 0x80);
              if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                puVar9 = (undefined8 *)*puVar9;
              }
              if (*(longlong *)(lVar13 + 0x90) == 2) {
                psVar8 = &DAT_140348cc0;
                lVar13 = 2;
                do {
                  if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x28069198)) != *psVar8)
                  goto LAB_140080473;
                  psVar8 = psVar8 + 1;
                  lVar13 = lVar13 + -1;
                } while (lVar13 != 0);
                *(undefined4 *)(local_38 + 0x2c) = 0xb;
              }
              else {
LAB_140080473:
                lVar13 = *param_2;
                puVar9 = (undefined8 *)(lVar13 + 0x80);
                if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                  puVar9 = (undefined8 *)*puVar9;
                }
                if (*(longlong *)(lVar13 + 0x90) == 2) {
                  psVar8 = &DAT_140348cc8;
                  lVar13 = 2;
                  do {
                    if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x28069199)) != *psVar8)
                    goto LAB_1400804bf;
                    psVar8 = psVar8 + 1;
                    lVar13 = lVar13 + -1;
                  } while (lVar13 != 0);
                  *(undefined4 *)(local_38 + 0x2c) = 0xc;
                }
                else {
LAB_1400804bf:
                  lVar13 = *param_2;
                  puVar9 = (undefined8 *)(lVar13 + 0x80);
                  if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                    puVar9 = (undefined8 *)*puVar9;
                  }
                  if (*(longlong *)(lVar13 + 0x90) == 1) {
                    psVar8 = &DAT_140348cd0;
                    lVar13 = 1;
                    do {
                      if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x2806919a)) != *psVar8
                         ) goto LAB_140080503;
                      psVar8 = psVar8 + 1;
                      lVar13 = lVar13 + -1;
                    } while (lVar13 != 0);
                    *(undefined4 *)(local_38 + 0x2c) = 5;
                  }
                  else {
LAB_140080503:
                    lVar13 = *param_2;
                    puVar9 = (undefined8 *)(lVar13 + 0x80);
                    if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                      puVar9 = (undefined8 *)*puVar9;
                    }
                    if (*(longlong *)(lVar13 + 0x90) == 1) {
                      psVar8 = &DAT_140348cd4;
                      lVar13 = 1;
                      do {
                        if (*(short *)((longlong)psVar8 + (longlong)puVar9 + -0x140348cd4) !=
                            *psVar8) goto LAB_14008054f;
                        psVar8 = psVar8 + 1;
                        lVar13 = lVar13 + -1;
                      } while (lVar13 != 0);
                      *(undefined4 *)(local_38 + 0x2c) = 6;
                    }
                    else {
LAB_14008054f:
                      lVar13 = *param_2;
                      puVar9 = (undefined8 *)(lVar13 + 0x80);
                      if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                        puVar9 = (undefined8 *)*puVar9;
                      }
                      if (*(longlong *)(lVar13 + 0x90) == 2) {
                        psVar8 = &DAT_140348cd8;
                        lVar13 = 2;
                        do {
                          if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x2806919b)) !=
                              *psVar8) goto LAB_140080593;
                          psVar8 = psVar8 + 1;
                          lVar13 = lVar13 + -1;
                        } while (lVar13 != 0);
                        *(undefined4 *)(local_38 + 0x2c) = 0xd;
                      }
                      else {
LAB_140080593:
                        lVar13 = *param_2;
                        puVar9 = (undefined8 *)(lVar13 + 0x80);
                        if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                          puVar9 = (undefined8 *)*puVar9;
                        }
                        if (*(longlong *)(lVar13 + 0x90) != 2) goto LAB_140080393;
                        psVar8 = &DAT_140348ce0;
                        lVar13 = 2;
                        do {
                          if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x2806919c)) !=
                              *psVar8) goto LAB_140080393;
                          psVar8 = psVar8 + 1;
                          lVar13 = lVar13 + -1;
                        } while (lVar13 != 0);
                        *(undefined4 *)(local_38 + 0x2c) = 0xe;
                      }
                    }
                  }
                }
              }
            }
          }
        }
        goto LAB_14008159a;
      }
    }
    else {
LAB_1400805e3:
      puVar9 = puVar10;
      if (7 < *(ulonglong *)(lVar13 + 0x38)) {
        puVar9 = (undefined8 *)*puVar10;
      }
      if (*(longlong *)(lVar13 + 0x30) == 2) {
        psVar8 = &DAT_14038ada8;
        lVar12 = 2;
        do {
          if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715b5)) != *psVar8)
          goto LAB_140080723;
          psVar8 = psVar8 + 1;
          lVar12 = lVar12 + -1;
        } while (lVar12 != 0);
        if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
          *(undefined4 *)(local_38 + 0x24) = 3;
          lVar13 = *param_2;
          puVar9 = (undefined8 *)(lVar13 + 0x80);
          if (7 < *(ulonglong *)(lVar13 + 0x98)) {
            puVar9 = (undefined8 *)*puVar9;
          }
          if (*(longlong *)(lVar13 + 0x90) == 1) {
            psVar8 = &DAT_1403513f4;
            lVar13 = 1;
            do {
              if (*(short *)((longlong)psVar8 + (longlong)puVar9 + -0x1403513f4) != *psVar8)
              goto LAB_14008068f;
              psVar8 = psVar8 + 1;
              lVar13 = lVar13 + -1;
            } while (lVar13 != 0);
LAB_140080683:
            *(undefined4 *)(local_38 + 0x2c) = 1;
          }
          else {
LAB_14008068f:
            lVar13 = *param_2;
            puVar9 = (undefined8 *)(lVar13 + 0x80);
            if (7 < *(ulonglong *)(lVar13 + 0x98)) {
              puVar9 = (undefined8 *)*puVar9;
            }
            if (*(longlong *)(lVar13 + 0x90) == 1) {
              psVar8 = &DAT_140348cd0;
              lVar13 = 1;
              do {
                if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x2806919a)) != *psVar8)
                goto LAB_1400806d3;
                psVar8 = psVar8 + 1;
                lVar13 = lVar13 + -1;
              } while (lVar13 != 0);
              *(undefined4 *)(local_38 + 0x2c) = 5;
            }
            else {
LAB_1400806d3:
              lVar13 = *param_2;
              puVar9 = (undefined8 *)(lVar13 + 0x80);
              if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                puVar9 = (undefined8 *)*puVar9;
              }
              if (*(longlong *)(lVar13 + 0x90) != 1) goto LAB_140080683;
              psVar8 = &DAT_140348cd4;
              lVar13 = 1;
              do {
                if (*(short *)((longlong)psVar8 + (longlong)puVar9 + -0x140348cd4) != *psVar8)
                goto LAB_140080683;
                psVar8 = psVar8 + 1;
                lVar13 = lVar13 + -1;
              } while (lVar13 != 0);
              *(undefined4 *)(local_38 + 0x2c) = 6;
            }
          }
LAB_14008159a:
          iVar3 = *(int *)(lVar5 + 0x24);
          if (iVar3 != 0) {
            if (iVar3 == 5) {
              bVar14 = *(int *)(lVar5 + 0x28) == 5;
LAB_1400815e0:
              if (!bVar14) goto LAB_1400815e2;
            }
            else {
              if (iVar3 == 8) {
                if ((*(int *)(lVar5 + 0x28) == 2) || (*(int *)(lVar5 + 0x28) - 5U < 2))
                goto LAB_14008161c;
              }
              else if (iVar3 == 10) {
                bVar14 = *(int *)(lVar5 + 0x28) == 2;
                goto LAB_1400815e0;
              }
LAB_1400815e2:
              puVar9 = (undefined8 *)(*param_2 + 0x40);
              if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                puVar9 = (undefined8 *)*puVar9;
              }
              uVar6 = FUN_1402a8c84(puVar9);
              *(undefined4 *)(lVar5 + 0x38) = uVar6;
              puVar9 = (undefined8 *)(*param_2 + 0x60);
              if (7 < *(ulonglong *)(*param_2 + 0x78)) {
                puVar9 = (undefined8 *)*puVar9;
              }
              uVar6 = FUN_1402a8c84(puVar9);
              *(undefined4 *)(lVar5 + 0x3c) = uVar6;
            }
LAB_14008161c:
            iVar3 = *(int *)(lVar5 + 0x24);
            if (iVar3 == 6) {
              if (*(int *)(lVar5 + 0x28) != 5) goto LAB_140081670;
LAB_140081666:
              *(undefined4 *)(lVar5 + 0x94) = 10;
            }
            else {
              if ((iVar3 == 5) && (*(int *)(lVar5 + 0x28) == 5)) goto LAB_140081666;
              if ((iVar3 == 8) || (iVar3 == 9)) {
                if ((*(int *)(lVar5 + 0x28) == 5) || (*(int *)(lVar5 + 0x28) == 6))
                goto LAB_140081666;
              }
              else if ((iVar3 == 10) && (*(int *)(lVar5 + 0x28) == 5)) goto LAB_140081666;
            }
LAB_140081670:
            if (*(int *)(lVar5 + 0x24) == 7) {
              *(undefined4 *)(lVar5 + 0x94) = 5;
            }
            *(undefined4 *)(lVar5 + 0x50) = *(undefined4 *)(param_1 + 0x98);
            *(undefined4 *)(param_1 + 0x9c) = *(undefined4 *)(lVar5 + 0x24);
            plVar4 = *(longlong **)(param_1 + 0x40);
            if (plVar4 == *(longlong **)(param_1 + 0x48)) {
              FUN_1400209b0(param_1 + 0x38,plVar4,&local_38);
            }
            else {
              *plVar4 = 0;
              plVar4[1] = 0;
              if (plStack_30 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_30 + 1) = (int)plStack_30[1] + 1;
                UNLOCK();
              }
              *plVar4 = lVar5;
              plVar4[1] = (longlong)plStack_30;
              *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
            }
            uVar11 = 1;
            goto LAB_1400816dd;
          }
        }
      }
      else {
LAB_140080723:
        puVar9 = puVar10;
        if (7 < *(ulonglong *)(lVar13 + 0x38)) {
          puVar9 = (undefined8 *)*puVar10;
        }
        if (*(longlong *)(lVar13 + 0x30) == 2) {
          psVar8 = &DAT_14038adb0;
          lVar12 = 2;
          do {
            if (*(short *)((longlong)(puVar9 + -0x280715b6) + (longlong)psVar8) != *psVar8)
            goto LAB_140080779;
            psVar8 = psVar8 + 1;
            lVar12 = lVar12 + -1;
          } while (lVar12 != 0);
          if (3 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
            *(undefined4 *)(local_38 + 0x24) = 4;
            goto LAB_14008159a;
          }
        }
        else {
LAB_140080779:
          puVar9 = puVar10;
          if (7 < *(ulonglong *)(lVar13 + 0x38)) {
            puVar9 = (undefined8 *)*puVar10;
          }
          if (*(longlong *)(lVar13 + 0x30) == 2) {
            psVar8 = &DAT_14038adb8;
            lVar12 = 2;
            do {
              if (*(short *)((longlong)(puVar9 + -0x280715b7) + (longlong)psVar8) != *psVar8)
              goto LAB_1400807f8;
              psVar8 = psVar8 + 1;
              lVar12 = lVar12 + -1;
            } while (lVar12 != 0);
            if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
              *(undefined4 *)(local_38 + 0x24) = 6;
              *(undefined4 *)(local_38 + 0x28) = 1;
              puVar9 = (undefined8 *)(*param_2 + 0x80);
              if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                puVar9 = (undefined8 *)*puVar9;
              }
              uVar6 = FUN_1402a8c84(puVar9);
              *(undefined4 *)(lVar5 + 0x98) = uVar6;
              goto LAB_14008159a;
            }
          }
          else {
LAB_1400807f8:
            puVar9 = puVar10;
            if (7 < *(ulonglong *)(lVar13 + 0x38)) {
              puVar9 = (undefined8 *)*puVar10;
            }
            if (*(longlong *)(lVar13 + 0x30) == 2) {
              psVar8 = &DAT_14038adc0;
              lVar12 = 2;
              do {
                if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715b8)) != *psVar8)
                goto LAB_140080878;
                psVar8 = psVar8 + 1;
                lVar12 = lVar12 + -1;
              } while (lVar12 != 0);
              if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                *(undefined4 *)(local_38 + 0x24) = 6;
                *(undefined4 *)(local_38 + 0x28) = 2;
                puVar9 = (undefined8 *)(*param_2 + 0x80);
                if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                  puVar9 = (undefined8 *)*puVar9;
                }
                uVar6 = FUN_1402a8c84(puVar9);
                *(undefined4 *)(lVar5 + 0x98) = uVar6;
                goto LAB_14008159a;
              }
            }
            else {
LAB_140080878:
              puVar9 = puVar10;
              if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                puVar9 = (undefined8 *)*puVar10;
              }
              if (*(longlong *)(lVar13 + 0x30) == 2) {
                psVar8 = &DAT_14038adc8;
                lVar12 = 2;
                do {
                  if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715b9)) != *psVar8)
                  goto LAB_1400808f8;
                  psVar8 = psVar8 + 1;
                  lVar12 = lVar12 + -1;
                } while (lVar12 != 0);
                if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                  *(undefined4 *)(local_38 + 0x24) = 6;
                  *(undefined4 *)(local_38 + 0x28) = 5;
                  puVar9 = (undefined8 *)(*param_2 + 0x80);
                  if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                    puVar9 = (undefined8 *)*puVar9;
                  }
                  uVar6 = FUN_1402a8c84(puVar9);
                  *(undefined4 *)(lVar5 + 0x98) = uVar6;
                  goto LAB_14008159a;
                }
              }
              else {
LAB_1400808f8:
                puVar9 = puVar10;
                if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                  puVar9 = (undefined8 *)*puVar10;
                }
                if (*(longlong *)(lVar13 + 0x30) == 2) {
                  psVar8 = &DAT_14038add0;
                  lVar12 = 2;
                  do {
                    if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715ba)) != *psVar8)
                    goto LAB_140080978;
                    psVar8 = psVar8 + 1;
                    lVar12 = lVar12 + -1;
                  } while (lVar12 != 0);
                  if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                    *(undefined4 *)(local_38 + 0x24) = 6;
                    *(undefined4 *)(local_38 + 0x28) = 3;
                    puVar9 = (undefined8 *)(*param_2 + 0x80);
                    if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                      puVar9 = (undefined8 *)*puVar9;
                    }
                    uVar6 = FUN_1402a8c84(puVar9);
                    *(undefined4 *)(lVar5 + 0x98) = uVar6;
                    goto LAB_14008159a;
                  }
                }
                else {
LAB_140080978:
                  puVar9 = puVar10;
                  if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                    puVar9 = (undefined8 *)*puVar10;
                  }
                  if (*(longlong *)(lVar13 + 0x30) == 2) {
                    psVar8 = &DAT_14038add8;
                    lVar12 = 2;
                    do {
                      if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715bb)) != *psVar8
                         ) goto LAB_1400809f8;
                      psVar8 = psVar8 + 1;
                      lVar12 = lVar12 + -1;
                    } while (lVar12 != 0);
                    if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                      *(undefined4 *)(local_38 + 0x24) = 6;
                      *(undefined4 *)(local_38 + 0x28) = 4;
                      puVar9 = (undefined8 *)(*param_2 + 0x80);
                      if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                        puVar9 = (undefined8 *)*puVar9;
                      }
                      uVar6 = FUN_1402a8c84(puVar9);
                      *(undefined4 *)(lVar5 + 0x98) = uVar6;
                      goto LAB_14008159a;
                    }
                  }
                  else {
LAB_1400809f8:
                    puVar9 = puVar10;
                    if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                      puVar9 = (undefined8 *)*puVar10;
                    }
                    if (*(longlong *)(lVar13 + 0x30) == 2) {
                      psVar8 = &DAT_14038ade0;
                      lVar12 = 2;
                      do {
                        if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715bc)) !=
                            *psVar8) goto LAB_140080a78;
                        psVar8 = psVar8 + 1;
                        lVar12 = lVar12 + -1;
                      } while (lVar12 != 0);
                      if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                        *(undefined4 *)(local_38 + 0x24) = 5;
                        *(undefined4 *)(local_38 + 0x28) = 1;
                        puVar9 = (undefined8 *)(*param_2 + 0x80);
                        if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                          puVar9 = (undefined8 *)*puVar9;
                        }
                        uVar6 = FUN_1402a8c84(puVar9);
                        *(undefined4 *)(lVar5 + 0x98) = uVar6;
                        goto LAB_14008159a;
                      }
                    }
                    else {
LAB_140080a78:
                      puVar9 = puVar10;
                      if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                        puVar9 = (undefined8 *)*puVar10;
                      }
                      if (*(longlong *)(lVar13 + 0x30) == 2) {
                        psVar8 = &DAT_14038ade8;
                        lVar12 = 2;
                        do {
                          if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715bd)) !=
                              *psVar8) goto LAB_140080af8;
                          psVar8 = psVar8 + 1;
                          lVar12 = lVar12 + -1;
                        } while (lVar12 != 0);
                        if (2 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                          *(undefined4 *)(local_38 + 0x24) = 5;
                          *(undefined4 *)(local_38 + 0x28) = 5;
                          puVar9 = (undefined8 *)(*param_2 + 0x40);
                          if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                            puVar9 = (undefined8 *)*puVar9;
                          }
                          uVar6 = FUN_1402a8c84(puVar9);
                          *(undefined4 *)(lVar5 + 0x98) = uVar6;
                          goto LAB_14008159a;
                        }
                      }
                      else {
LAB_140080af8:
                        puVar9 = puVar10;
                        if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                          puVar9 = (undefined8 *)*puVar10;
                        }
                        if (*(longlong *)(lVar13 + 0x30) != 2) {
LAB_140080d83:
                          puVar9 = puVar10;
                          if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                            puVar9 = (undefined8 *)*puVar10;
                          }
                          if (*(longlong *)(lVar13 + 0x30) == 2) {
                            psVar8 = &DAT_14038adf8;
                            lVar12 = 2;
                            do {
                              if (*(short *)((longlong)(puVar9 + -0x280715bf) + (longlong)psVar8) !=
                                  *psVar8) goto LAB_140080e18;
                              psVar8 = psVar8 + 1;
                              lVar12 = lVar12 + -1;
                            } while (lVar12 != 0);
                            if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6) goto LAB_1400815a1;
                            *(undefined4 *)(local_38 + 0x24) = 8;
                            *(undefined4 *)(local_38 + 0x28) = 1;
                            puVar9 = (undefined8 *)(*param_2 + 0x80);
                            if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                              puVar9 = (undefined8 *)*puVar9;
                            }
                            uVar6 = FUN_1402a8c84(puVar9);
                            *(undefined4 *)(lVar5 + 0x40) = uVar6;
                            puVar9 = (undefined8 *)(*param_2 + 0xa0);
                            if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                              puVar9 = (undefined8 *)*puVar9;
                            }
                            uVar6 = FUN_1402a8c84(puVar9);
                            *(undefined4 *)(lVar5 + 0x98) = uVar6;
                          }
                          else {
LAB_140080e18:
                            puVar9 = puVar10;
                            if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                              puVar9 = (undefined8 *)*puVar10;
                            }
                            if (*(longlong *)(lVar13 + 0x30) == 2) {
                              psVar8 = &DAT_14038ae00;
                              lVar12 = 2;
                              do {
                                if (*(short *)((longlong)(puVar9 + -0x280715c0) + (longlong)psVar8)
                                    != *psVar8) goto LAB_140080e98;
                                psVar8 = psVar8 + 1;
                                lVar12 = lVar12 + -1;
                              } while (lVar12 != 0);
                              if ((ulonglong)(param_2[1] - *param_2 >> 5) < 3) goto LAB_1400815a1;
                              *(undefined4 *)(local_38 + 0x24) = 8;
                              *(undefined4 *)(local_38 + 0x28) = 2;
                              puVar9 = (undefined8 *)(*param_2 + 0x40);
                              if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                puVar9 = (undefined8 *)*puVar9;
                              }
                              uVar6 = FUN_1402a8c84(puVar9);
                              *(undefined4 *)(lVar5 + 0x98) = uVar6;
                            }
                            else {
LAB_140080e98:
                              puVar9 = puVar10;
                              if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                puVar9 = (undefined8 *)*puVar10;
                              }
                              if (*(longlong *)(lVar13 + 0x30) == 2) {
                                psVar8 = &DAT_14038ae08;
                                lVar12 = 2;
                                do {
                                  if (*(short *)((longlong)(puVar9 + -0x280715c1) + (longlong)psVar8
                                                ) != *psVar8) goto LAB_140080f18;
                                  psVar8 = psVar8 + 1;
                                  lVar12 = lVar12 + -1;
                                } while (lVar12 != 0);
                                if ((ulonglong)(param_2[1] - *param_2 >> 5) < 3) goto LAB_1400815a1;
                                *(undefined4 *)(local_38 + 0x24) = 8;
                                *(undefined4 *)(local_38 + 0x28) = 5;
                                puVar9 = (undefined8 *)(*param_2 + 0x40);
                                if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                  puVar9 = (undefined8 *)*puVar9;
                                }
                                uVar6 = FUN_1402a8c84(puVar9);
                                *(undefined4 *)(lVar5 + 0x98) = uVar6;
                              }
                              else {
LAB_140080f18:
                                puVar9 = puVar10;
                                if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                  puVar9 = (undefined8 *)*puVar10;
                                }
                                if (*(longlong *)(lVar13 + 0x30) == 2) {
                                  psVar8 = &DAT_14038ae10;
                                  lVar12 = 2;
                                  do {
                                    if (*(short *)((longlong)(puVar9 + -0x280715c2) +
                                                  (longlong)psVar8) != *psVar8) goto LAB_140080f98;
                                    psVar8 = psVar8 + 1;
                                    lVar12 = lVar12 + -1;
                                  } while (lVar12 != 0);
                                  if ((ulonglong)(param_2[1] - *param_2 >> 5) < 3)
                                  goto LAB_1400815a1;
                                  *(undefined4 *)(local_38 + 0x24) = 8;
                                  *(undefined4 *)(local_38 + 0x28) = 6;
                                  puVar9 = (undefined8 *)(*param_2 + 0x40);
                                  if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                    puVar9 = (undefined8 *)*puVar9;
                                  }
                                  uVar6 = FUN_1402a8c84(puVar9);
                                  *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                }
                                else {
LAB_140080f98:
                                  puVar9 = puVar10;
                                  if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                    puVar9 = (undefined8 *)*puVar10;
                                  }
                                  if (*(longlong *)(lVar13 + 0x30) == 2) {
                                    psVar8 = &DAT_14038ae18;
                                    lVar12 = 2;
                                    do {
                                      if (*(short *)((longlong)(puVar9 + -0x280715c3) +
                                                    (longlong)psVar8) != *psVar8)
                                      goto LAB_140081034;
                                      psVar8 = psVar8 + 1;
                                      lVar12 = lVar12 + -1;
                                    } while (lVar12 != 0);
                                    if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6)
                                    goto LAB_1400815a1;
                                    *(undefined4 *)(local_38 + 0x24) = 9;
                                    *(undefined4 *)(local_38 + 0x28) = 1;
                                    puVar9 = (undefined8 *)(*param_2 + 0x80);
                                    if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                      puVar9 = (undefined8 *)*puVar9;
                                    }
                                    uVar6 = FUN_1402a8c84(puVar9);
                                    *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                    puVar9 = (undefined8 *)(*param_2 + 0xa0);
                                    if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                                      puVar9 = (undefined8 *)*puVar9;
                                    }
                                    uVar6 = FUN_1402a8c84(puVar9);
                                    *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                  }
                                  else {
LAB_140081034:
                                    puVar9 = puVar10;
                                    if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                      puVar9 = (undefined8 *)*puVar10;
                                    }
                                    if (*(longlong *)(lVar13 + 0x30) == 2) {
                                      psVar8 = &DAT_14038ae20;
                                      lVar12 = 2;
                                      do {
                                        if (*(short *)((longlong)psVar8 +
                                                      (longlong)(puVar9 + -0x280715c4)) != *psVar8)
                                        goto LAB_1400810c9;
                                        psVar8 = psVar8 + 1;
                                        lVar12 = lVar12 + -1;
                                      } while (lVar12 != 0);
                                      if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6)
                                      goto LAB_1400815a1;
                                      *(undefined4 *)(local_38 + 0x24) = 9;
                                      *(undefined4 *)(local_38 + 0x28) = 2;
                                      puVar9 = (undefined8 *)(*param_2 + 0x80);
                                      if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                        puVar9 = (undefined8 *)*puVar9;
                                      }
                                      uVar6 = FUN_1402a8c84(puVar9);
                                      *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                      puVar9 = (undefined8 *)(*param_2 + 0xa0);
                                      if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                                        puVar9 = (undefined8 *)*puVar9;
                                      }
                                      uVar6 = FUN_1402a8c84(puVar9);
                                      *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                    }
                                    else {
LAB_1400810c9:
                                      puVar9 = puVar10;
                                      if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                        puVar9 = (undefined8 *)*puVar10;
                                      }
                                      if (*(longlong *)(lVar13 + 0x30) == 2) {
                                        psVar8 = &DAT_14038ae28;
                                        lVar12 = 2;
                                        do {
                                          if (*(short *)((longlong)psVar8 +
                                                        (longlong)(puVar9 + -0x280715c5)) != *psVar8
                                             ) goto LAB_140081164;
                                          psVar8 = psVar8 + 1;
                                          lVar12 = lVar12 + -1;
                                        } while (lVar12 != 0);
                                        if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6)
                                        goto LAB_1400815a1;
                                        *(undefined4 *)(local_38 + 0x24) = 9;
                                        *(undefined4 *)(local_38 + 0x28) = 3;
                                        puVar9 = (undefined8 *)(*param_2 + 0x80);
                                        if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                          puVar9 = (undefined8 *)*puVar9;
                                        }
                                        uVar6 = FUN_1402a8c84(puVar9);
                                        *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                        puVar9 = (undefined8 *)(*param_2 + 0xa0);
                                        if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                                          puVar9 = (undefined8 *)*puVar9;
                                        }
                                        uVar6 = FUN_1402a8c84(puVar9);
                                        *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                      }
                                      else {
LAB_140081164:
                                        puVar9 = puVar10;
                                        if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                          puVar9 = (undefined8 *)*puVar10;
                                        }
                                        if (*(longlong *)(lVar13 + 0x30) == 2) {
                                          psVar8 = &DAT_14038ae30;
                                          lVar12 = 2;
                                          do {
                                            if (*(short *)((longlong)psVar8 +
                                                          (longlong)(puVar9 + -0x280715c6)) !=
                                                *psVar8) goto LAB_1400811f9;
                                            psVar8 = psVar8 + 1;
                                            lVar12 = lVar12 + -1;
                                          } while (lVar12 != 0);
                                          if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6)
                                          goto LAB_1400815a1;
                                          *(undefined4 *)(local_38 + 0x24) = 9;
                                          *(undefined4 *)(local_38 + 0x28) = 5;
                                          puVar9 = (undefined8 *)(*param_2 + 0x80);
                                          if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                            puVar9 = (undefined8 *)*puVar9;
                                          }
                                          uVar6 = FUN_1402a8c84(puVar9);
                                          *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                          puVar9 = (undefined8 *)(*param_2 + 0xa0);
                                          if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                                            puVar9 = (undefined8 *)*puVar9;
                                          }
                                          uVar6 = FUN_1402a8c84(puVar9);
                                          *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                        }
                                        else {
LAB_1400811f9:
                                          puVar9 = puVar10;
                                          if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                            puVar9 = (undefined8 *)*puVar10;
                                          }
                                          if (*(longlong *)(lVar13 + 0x30) == 2) {
                                            psVar8 = &DAT_14038ae38;
                                            lVar12 = 2;
                                            do {
                                              if (*(short *)((longlong)psVar8 +
                                                            (longlong)(puVar9 + -0x280715c7)) !=
                                                  *psVar8) goto LAB_14008129c;
                                              psVar8 = psVar8 + 1;
                                              lVar12 = lVar12 + -1;
                                            } while (lVar12 != 0);
                                            if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6)
                                            goto LAB_1400815a1;
                                            *(undefined4 *)(local_38 + 0x24) = 9;
                                            *(undefined4 *)(local_38 + 0x28) = 6;
                                            puVar9 = (undefined8 *)(*param_2 + 0x80);
                                            if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                              puVar9 = (undefined8 *)*puVar9;
                                            }
                                            uVar6 = FUN_1402a8c84(puVar9);
                                            *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                            puVar9 = (undefined8 *)(*param_2 + 0xa0);
                                            if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                                              puVar9 = (undefined8 *)*puVar9;
                                            }
                                            uVar6 = FUN_1402a8c84(puVar9);
                                            *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                          }
                                          else {
LAB_14008129c:
                                            puVar9 = puVar10;
                                            if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                              puVar9 = (undefined8 *)*puVar10;
                                            }
                                            if (*(longlong *)(lVar13 + 0x30) == 2) {
                                              psVar8 = &DAT_14038ae40;
                                              lVar12 = 2;
                                              do {
                                                if (*(short *)((longlong)psVar8 +
                                                              (longlong)(puVar9 + -0x280715c8)) !=
                                                    *psVar8) goto LAB_14008138c;
                                                psVar8 = psVar8 + 1;
                                                lVar12 = lVar12 + -1;
                                              } while (lVar12 != 0);
                                              if ((ulonglong)(param_2[1] - *param_2 >> 5) < 7)
                                              goto LAB_1400815a1;
                                              *(undefined4 *)(local_38 + 0x24) = 10;
                                              *(undefined4 *)(local_38 + 0x28) = 1;
                                              puVar9 = (undefined8 *)(*param_2 + 0x80);
                                              if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                                puVar9 = (undefined8 *)*puVar9;
                                              }
                                              uVar6 = FUN_1402a8c84(puVar9);
                                              *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                              puVar9 = (undefined8 *)(*param_2 + 0xc0);
                                              if (7 < *(ulonglong *)(*param_2 + 0xd8)) {
                                                puVar9 = (undefined8 *)*puVar9;
                                              }
                                              uVar6 = FUN_1402a8c84(puVar9);
                                              *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                              lVar13 = *param_2;
                                              puVar9 = (undefined8 *)(lVar13 + 0xa0);
                                              if (7 < *(ulonglong *)(lVar13 + 0xb8)) {
                                                puVar9 = (undefined8 *)*puVar9;
                                              }
                                              if (*(longlong *)(lVar13 + 0xb0) == 3) {
                                                psVar8 = &DAT_14038ae48;
                                                lVar13 = 3;
                                                do {
                                                  if (*(short *)((longlong)psVar8 +
                                                                (longlong)(puVar9 + -0x280715c9)) !=
                                                      *psVar8) goto LAB_14008159a;
                                                  psVar8 = psVar8 + 1;
                                                  lVar13 = lVar13 + -1;
                                                } while (lVar13 != 0);
LAB_140081593:
                                                *(undefined4 *)(lVar5 + 0x30) = 2;
                                              }
                                            }
                                            else {
LAB_14008138c:
                                              puVar9 = puVar10;
                                              if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                                puVar9 = (undefined8 *)*puVar10;
                                              }
                                              if (*(longlong *)(lVar13 + 0x30) == 2) {
                                                psVar8 = &DAT_14038ae50;
                                                lVar12 = 2;
                                                do {
                                                  if (*(short *)((longlong)psVar8 +
                                                                (longlong)(puVar9 + -0x280715ca)) !=
                                                      *psVar8) goto LAB_140081409;
                                                  psVar8 = psVar8 + 1;
                                                  lVar12 = lVar12 + -1;
                                                } while (lVar12 != 0);
                                                if ((ulonglong)(param_2[1] - *param_2 >> 5) < 3)
                                                goto LAB_1400815a1;
                                                *(undefined4 *)(local_38 + 0x24) = 10;
                                                *(undefined4 *)(local_38 + 0x28) = 2;
                                                puVar9 = (undefined8 *)(*param_2 + 0x40);
                                                if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                                  puVar9 = (undefined8 *)*puVar9;
                                                }
                                                uVar6 = FUN_1402a8c84(puVar9);
                                                *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                              }
                                              else {
LAB_140081409:
                                                puVar9 = puVar10;
                                                if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                                  puVar9 = (undefined8 *)*puVar10;
                                                }
                                                if (*(longlong *)(lVar13 + 0x30) == 2) {
                                                  psVar8 = &DAT_1403513d8;
                                                  lVar12 = 2;
                                                  do {
                                                    if (*(short *)((longlong)(puVar9 + -0x2806a27b)
                                                                  + (longlong)psVar8) != *psVar8)
                                                    goto LAB_1400814ac;
                                                    psVar8 = psVar8 + 1;
                                                    lVar12 = lVar12 + -1;
                                                  } while (lVar12 != 0);
                                                  if ((ulonglong)(param_2[1] - *param_2 >> 5) < 6)
                                                  goto LAB_1400815a1;
                                                  *(undefined4 *)(local_38 + 0x24) = 10;
                                                  *(undefined4 *)(local_38 + 0x28) = 3;
                                                  puVar9 = (undefined8 *)(*param_2 + 0x80);
                                                  if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                                    puVar9 = (undefined8 *)*puVar9;
                                                  }
                                                  uVar6 = FUN_1402a8c84(puVar9);
                                                  *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                                  puVar9 = (undefined8 *)(*param_2 + 0xa0);
                                                  if (7 < *(ulonglong *)(*param_2 + 0xb8)) {
                                                    puVar9 = (undefined8 *)*puVar9;
                                                  }
                                                  uVar6 = FUN_1402a8c84(puVar9);
                                                  *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                                }
                                                else {
LAB_1400814ac:
                                                  if (7 < *(ulonglong *)(lVar13 + 0x38)) {
                                                    puVar10 = (undefined8 *)*puVar10;
                                                  }
                                                  if (*(longlong *)(lVar13 + 0x30) == 2) {
                                                    psVar8 = &DAT_14038ae58;
                                                    lVar13 = 2;
                                                    do {
                                                      if (*(short *)((longlong)
                                                                     (puVar10 + -0x280715cb) +
                                                                    (longlong)psVar8) != *psVar8)
                                                      goto LAB_14008159a;
                                                      psVar8 = psVar8 + 1;
                                                      lVar13 = lVar13 + -1;
                                                    } while (lVar13 != 0);
                                                    if ((ulonglong)(param_2[1] - *param_2 >> 5) < 7)
                                                    goto LAB_1400815a1;
                                                    *(undefined4 *)(local_38 + 0x24) = 10;
                                                    *(undefined4 *)(local_38 + 0x28) = 5;
                                                    puVar9 = (undefined8 *)(*param_2 + 0x80);
                                                    if (7 < *(ulonglong *)(*param_2 + 0x98)) {
                                                      puVar9 = (undefined8 *)*puVar9;
                                                    }
                                                    uVar6 = FUN_1402a8c84(puVar9);
                                                    *(undefined4 *)(lVar5 + 0x40) = uVar6;
                                                    puVar9 = (undefined8 *)(*param_2 + 0xc0);
                                                    if (7 < *(ulonglong *)(*param_2 + 0xd8)) {
                                                      puVar9 = (undefined8 *)*puVar9;
                                                    }
                                                    uVar6 = FUN_1402a8c84(puVar9);
                                                    *(undefined4 *)(lVar5 + 0x98) = uVar6;
                                                    lVar13 = *param_2;
                                                    puVar9 = (undefined8 *)(lVar13 + 0xa0);
                                                    if (7 < *(ulonglong *)(lVar13 + 0xb8)) {
                                                      puVar9 = (undefined8 *)*puVar9;
                                                    }
                                                    if (*(longlong *)(lVar13 + 0xb0) == 3) {
                                                      psVar8 = &DAT_14038ae48;
                                                      lVar13 = 3;
                                                      do {
                                                        if (*(short *)((longlong)
                                                                       (puVar9 + -0x280715c9) +
                                                                      (longlong)psVar8) != *psVar8)
                                                        goto LAB_14008159a;
                                                        psVar8 = psVar8 + 1;
                                                        lVar13 = lVar13 + -1;
                                                      } while (lVar13 != 0);
                                                      goto LAB_140081593;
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
                          goto LAB_14008159a;
                        }
                        psVar8 = &DAT_14038adf0;
                        lVar12 = 2;
                        do {
                          if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x280715be)) !=
                              *psVar8) goto LAB_140080d83;
                          psVar8 = psVar8 + 1;
                          lVar12 = lVar12 + -1;
                        } while (lVar12 != 0);
                        if (4 < (ulonglong)(param_2[1] - *param_2 >> 5)) {
                          *(undefined4 *)(local_38 + 0x24) = 7;
                          lVar13 = *param_2;
                          puVar9 = (undefined8 *)(lVar13 + 0x80);
                          if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                            puVar9 = (undefined8 *)*puVar9;
                          }
                          if (*(longlong *)(lVar13 + 0x90) == 1) {
                            psVar8 = &DAT_140348ce8;
                            lVar13 = 1;
                            do {
                              if (*(short *)((longlong)(puVar9 + -0x2806919d) + (longlong)psVar8) !=
                                  *psVar8) goto LAB_140080c16;
                              psVar8 = psVar8 + 1;
                              lVar13 = lVar13 + -1;
                            } while (lVar13 != 0);
LAB_140080b97:
                            *(undefined4 *)(local_38 + 0x2c) = 2;
                          }
                          else {
LAB_140080c16:
                            lVar13 = *param_2;
                            puVar9 = (undefined8 *)(lVar13 + 0x80);
                            if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                              puVar9 = (undefined8 *)*puVar9;
                            }
                            if (*(longlong *)(lVar13 + 0x90) == 1) {
                              psVar8 = &DAT_140348d04;
                              lVar13 = 1;
                              do {
                                if (*(short *)((longlong)puVar9 + -0x140348d04 + (longlong)psVar8)
                                    != *psVar8) goto LAB_140080c5f;
                                psVar8 = psVar8 + 1;
                                lVar13 = lVar13 + -1;
                              } while (lVar13 != 0);
                              *(undefined4 *)(local_38 + 0x2c) = 3;
                            }
                            else {
LAB_140080c5f:
                              lVar13 = *param_2;
                              puVar9 = (undefined8 *)(lVar13 + 0x80);
                              if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                                puVar9 = (undefined8 *)*puVar9;
                              }
                              if (*(longlong *)(lVar13 + 0x90) == 2) {
                                psVar8 = &DAT_1403513f8;
                                lVar13 = 2;
                                do {
                                  if (*(short *)((longlong)psVar8 + (longlong)(puVar9 + -0x2806a27f)
                                                ) != *psVar8) goto LAB_140080ca3;
                                  psVar8 = psVar8 + 1;
                                  lVar13 = lVar13 + -1;
                                } while (lVar13 != 0);
                                *(undefined4 *)(local_38 + 0x2c) = 7;
                              }
                              else {
LAB_140080ca3:
                                lVar13 = *param_2;
                                puVar9 = (undefined8 *)(lVar13 + 0x80);
                                if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                                  puVar9 = (undefined8 *)*puVar9;
                                }
                                if (*(longlong *)(lVar13 + 0x90) == 2) {
                                  psVar8 = &DAT_140351400;
                                  lVar13 = 2;
                                  do {
                                    if (*(short *)((longlong)psVar8 +
                                                  (longlong)(puVar9 + -0x2806a280)) != *psVar8)
                                    goto LAB_140080cef;
                                    psVar8 = psVar8 + 1;
                                    lVar13 = lVar13 + -1;
                                  } while (lVar13 != 0);
                                  *(undefined4 *)(local_38 + 0x2c) = 8;
                                }
                                else {
LAB_140080cef:
                                  lVar13 = *param_2;
                                  puVar9 = (undefined8 *)(lVar13 + 0x80);
                                  if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                                    puVar9 = (undefined8 *)*puVar9;
                                  }
                                  if (*(longlong *)(lVar13 + 0x90) == 2) {
                                    psVar8 = &DAT_140351408;
                                    lVar13 = 2;
                                    do {
                                      if (*(short *)((longlong)psVar8 +
                                                    (longlong)(puVar9 + -0x2806a281)) != *psVar8)
                                      goto LAB_140080d33;
                                      psVar8 = psVar8 + 1;
                                      lVar13 = lVar13 + -1;
                                    } while (lVar13 != 0);
                                    *(undefined4 *)(local_38 + 0x2c) = 9;
                                  }
                                  else {
LAB_140080d33:
                                    lVar13 = *param_2;
                                    puVar9 = (undefined8 *)(lVar13 + 0x80);
                                    if (7 < *(ulonglong *)(lVar13 + 0x98)) {
                                      puVar9 = (undefined8 *)*puVar9;
                                    }
                                    if (*(longlong *)(lVar13 + 0x90) != 2) goto LAB_140080b97;
                                    psVar8 = &DAT_140351410;
                                    lVar13 = 2;
                                    do {
                                      if (*(short *)((longlong)psVar8 +
                                                    (longlong)(puVar9 + -0x2806a282)) != *psVar8)
                                      goto LAB_140080b97;
                                      psVar8 = psVar8 + 1;
                                      lVar13 = lVar13 + -1;
                                    } while (lVar13 != 0);
                                    *(undefined4 *)(local_38 + 0x2c) = 10;
                                  }
                                }
                              }
                            }
                          }
                          iVar3 = *(int *)(param_1 + 0x9c);
                          *(int *)(local_38 + 0x90) = iVar3;
                          if ((iVar3 == 1) || (iVar3 - 2U < 5)) {
                            if (5 < uVar11) {
                              lVar13 = *param_2;
                              puVar9 = (undefined8 *)(lVar13 + 0xa0);
                              if (7 < *(ulonglong *)(lVar13 + 0xb8)) {
                                puVar9 = (undefined8 *)*puVar9;
                              }
                              if (*(longlong *)(lVar13 + 0xb0) == 2) {
                                psVar8 = &DAT_140351418;
                                lVar13 = 2;
                                do {
                                  if (*(short *)((longlong)(puVar9 + -0x2806a283) + (longlong)psVar8
                                                ) != *psVar8) goto LAB_140080c0a;
                                  psVar8 = psVar8 + 1;
                                  lVar13 = lVar13 + -1;
                                } while (lVar13 != 0);
                                *(undefined4 *)(local_38 + 0x30) = 1;
                              }
                            }
LAB_140080c0a:
                            *(undefined4 *)(local_38 + 0x40) = 8;
                            goto LAB_14008159a;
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
LAB_1400815a1:
  uVar11 = 0;
LAB_1400816dd:
  plVar4 = plStack_30;
  if (plStack_30 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_30 + 1;
    lVar13 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar13 == 1) {
      (**(code **)*plStack_30)(plStack_30);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  return uVar11;
}


=== FUN_140081740 140081740

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

longlong FUN_140081740(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  short sVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined4 uVar6;
  int iVar7;
  undefined8 uVar8;
  ulonglong uVar9;
  short *psVar10;
  undefined8 *******pppppppuVar11;
  undefined8 *puVar12;
  ulonglong uVar13;
  longlong lVar14;
  undefined1 auStack_6b8 [40];
  undefined8 *******local_690;
  undefined8 uStack_688;
  undefined8 local_680;
  ulonglong local_678;
  undefined8 *******local_670;
  undefined8 uStack_668;
  undefined8 local_660;
  ulonglong local_658;
  undefined8 *******local_650;
  undefined8 uStack_648;
  undefined8 local_640;
  ulonglong local_638;
  undefined8 *******local_630;
  undefined8 uStack_628;
  undefined8 local_620;
  ulonglong local_618;
  undefined8 *******local_610;
  undefined8 uStack_608;
  undefined8 local_600;
  ulonglong local_5f8;
  undefined8 *******local_5f0;
  undefined8 uStack_5e8;
  undefined8 local_5e0;
  ulonglong local_5d8;
  undefined8 *******local_5d0;
  undefined8 uStack_5c8;
  undefined8 local_5c0;
  ulonglong local_5b8;
  undefined8 *******local_5b0;
  undefined8 uStack_5a8;
  undefined8 local_5a0;
  ulonglong local_598;
  undefined8 *******local_590;
  undefined8 uStack_588;
  undefined8 local_580;
  ulonglong local_578;
  undefined8 *******local_570;
  undefined8 uStack_568;
  undefined8 local_560;
  ulonglong local_558;
  undefined8 *******local_550;
  undefined8 uStack_548;
  undefined8 local_540;
  ulonglong local_538;
  undefined8 *******local_530;
  undefined8 uStack_528;
  undefined8 local_520;
  ulonglong local_518;
  undefined8 *******local_510;
  undefined8 uStack_508;
  undefined8 local_500;
  ulonglong local_4f8;
  undefined8 *******local_4f0;
  undefined8 uStack_4e8;
  undefined8 local_4e0;
  ulonglong local_4d8;
  undefined8 *******local_4d0;
  undefined8 uStack_4c8;
  undefined8 local_4c0;
  ulonglong local_4b8;
  undefined8 *******local_4b0;
  undefined8 uStack_4a8;
  undefined8 local_4a0;
  ulonglong local_498;
  undefined8 *******local_490;
  undefined8 uStack_488;
  undefined8 local_480;
  ulonglong local_478;
  undefined8 *******local_470;
  undefined8 uStack_468;
  undefined8 local_460;
  ulonglong local_458;
  undefined8 *******local_450;
  undefined8 uStack_448;
  undefined8 local_440;
  ulonglong local_438;
  undefined8 *******local_430;
  undefined8 uStack_428;
  undefined8 local_420;
  ulonglong local_418;
  undefined8 *******local_410;
  undefined8 uStack_408;
  undefined8 local_400;
  ulonglong local_3f8;
  undefined8 *******local_3f0;
  undefined8 uStack_3e8;
  undefined8 local_3e0;
  ulonglong local_3d8;
  undefined8 *******local_3d0;
  undefined8 uStack_3c8;
  undefined8 local_3c0;
  ulonglong local_3b8;
  undefined8 *******local_3b0;
  undefined8 uStack_3a8;
  undefined8 local_3a0;
  ulonglong local_398;
  undefined8 *******local_390;
  undefined8 uStack_388;
  undefined8 local_380;
  ulonglong local_378;
  undefined8 *******local_370;
  undefined8 uStack_368;
  undefined8 local_360;
  ulonglong local_358;
  undefined8 *******local_350;
  undefined8 uStack_348;
  undefined8 local_340;
  ulonglong local_338;
  undefined8 *******local_330;
  undefined8 uStack_328;
  undefined8 local_320;
  ulonglong local_318;
  undefined8 *******local_310;
  undefined8 uStack_308;
  undefined8 local_300;
  ulonglong local_2f8;
  undefined8 *******local_2f0;
  undefined8 uStack_2e8;
  undefined8 local_2e0;
  ulonglong local_2d8;
  undefined8 *******local_2d0;
  undefined8 uStack_2c8;
  undefined8 local_2c0;
  ulonglong local_2b8;
  undefined8 *******local_2b0;
  undefined8 uStack_2a8;
  undefined8 local_2a0;
  ulonglong local_298;
  undefined8 *******local_290;
  undefined8 uStack_288;
  undefined8 local_280;
  ulonglong local_278;
  undefined8 *******local_270;
  undefined8 uStack_268;
  undefined8 local_260;
  ulonglong local_258;
  undefined8 *******local_250;
  undefined8 uStack_248;
  undefined8 local_240;
  ulonglong local_238;
  undefined8 *******local_230;
  undefined8 uStack_228;
  undefined8 local_220;
  ulonglong local_218;
  undefined8 *******local_210;
  undefined8 uStack_208;
  undefined8 local_200;
  ulonglong local_1f8;
  undefined8 *******local_1f0;
  undefined8 uStack_1e8;
  undefined8 local_1e0;
  ulonglong local_1d8;
  undefined8 *******local_1d0;
  undefined8 uStack_1c8;
  undefined8 local_1c0;
  ulonglong local_1b8;
  undefined8 *******local_1b0;
  undefined8 uStack_1a8;
  undefined8 local_1a0;
  ulonglong local_198;
  undefined8 *******local_190;
  undefined8 uStack_188;
  undefined8 local_180;
  ulonglong local_178;
  undefined8 *******local_170;
  undefined8 uStack_168;
  undefined8 local_160;
  ulonglong local_158;
  undefined8 *******local_150;
  undefined8 uStack_148;
  undefined8 local_140;
  ulonglong local_138;
  undefined1 local_130 [32];
  undefined1 local_110 [32];
  undefined1 local_f0 [32];
  undefined1 local_d0 [32];
  undefined1 local_b0 [32];
  undefined1 local_90 [32];
  longlong local_70;
  longlong *plStack_68;
  undefined8 *******local_60;
  undefined8 uStack_58;
  longlong local_50;
  ulonglong local_48;
  undefined8 *******local_40;
  undefined8 uStack_38;
  longlong local_30;
  ulonglong local_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_6b8;
  if ((ulonglong)(param_2[1] - *param_2 >> 5) < 2) {
    return (ulonglong)(uint7)(param_2[1] - *param_2 >> 0xd) << 8;
  }
  local_70 = 0;
  plStack_68 = (longlong *)0x0;
  FUN_14008d250(&local_70);
  uVar8 = FUN_14008cd20(*param_2);
  *(undefined8 *)(local_70 + 0x88) = uVar8;
  lVar14 = *param_2;
  puVar12 = (undefined8 *)(lVar14 + 0x20);
  local_60 = (undefined8 *******)0x0;
  uStack_58 = 0;
  local_50 = 0;
  local_48 = 0;
  uVar8 = 2;
  if (*(ulonglong *)(lVar14 + 0x30) < 2) {
    uVar8 = *(undefined8 *)(lVar14 + 0x30);
  }
  if (7 < *(ulonglong *)(lVar14 + 0x38)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  FUN_140003b50(&local_60,puVar12,uVar8);
  pppppppuVar11 = &local_60;
  if (7 < local_48) {
    pppppppuVar11 = local_60;
  }
  if (local_50 == 2) {
    psVar10 = &DAT_14038ad98;
    lVar14 = 2;
    do {
      if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b3)) != *psVar10)
      goto LAB_140081959;
      psVar10 = psVar10 + 1;
      lVar14 = lVar14 + -1;
    } while (lVar14 != 0);
    if (3 < *(ulonglong *)(*param_2 + 0x30)) {
      *(undefined4 *)(local_70 + 0x24) = 1;
      lVar14 = *param_2;
      puVar12 = (undefined8 *)(lVar14 + 0x20);
      local_630 = (undefined8 *******)0x0;
      uStack_628 = 0;
      local_620 = 0;
      local_618 = 0;
      if (*(ulonglong *)(lVar14 + 0x30) < 2) {
LAB_14008420c:
                    /* WARNING: Subroutine does not return */
        FUN_140008620();
      }
      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      FUN_140003b50(&local_630,(longlong)puVar12 + 4,*(ulonglong *)(lVar14 + 0x30) != 2);
      pppppppuVar11 = &local_630;
      if (7 < local_618) {
        pppppppuVar11 = local_630;
      }
      uVar6 = FUN_14006e9d0(pppppppuVar11);
      *(undefined4 *)(local_70 + 0x38) = uVar6;
      FUN_140002a40(&local_630);
      lVar14 = *param_2;
      puVar12 = (undefined8 *)(lVar14 + 0x20);
      local_610 = (undefined8 *******)0x0;
      uStack_608 = 0;
      local_600 = 0;
      local_5f8 = 0;
      if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      FUN_140003b50(&local_610,(longlong)puVar12 + 6,*(ulonglong *)(lVar14 + 0x30) != 3);
      pppppppuVar11 = &local_610;
      if (7 < local_5f8) {
        pppppppuVar11 = local_610;
      }
      uVar6 = FUN_14006e9d0(pppppppuVar11);
      *(undefined4 *)(local_70 + 0x3c) = uVar6;
      FUN_140002a40(&local_610);
      goto LAB_1400840aa;
    }
  }
  else {
LAB_140081959:
    pppppppuVar11 = &local_60;
    if (7 < local_48) {
      pppppppuVar11 = local_60;
    }
    if (local_50 == 2) {
      psVar10 = &DAT_14038ada0;
      lVar14 = 2;
      do {
        if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b4)) != *psVar10)
        goto LAB_140081b93;
        psVar10 = psVar10 + 1;
        lVar14 = lVar14 + -1;
      } while (lVar14 != 0);
      if (4 < *(ulonglong *)(*param_2 + 0x30)) {
        *(undefined4 *)(local_70 + 0x24) = 2;
        lVar14 = *param_2;
        puVar12 = (undefined8 *)(lVar14 + 0x20);
        local_5f0 = (undefined8 *******)0x0;
        uStack_5e8 = 0;
        local_5e0 = 0;
        local_5d8 = 0;
        if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        FUN_140003b50(&local_5f0,(longlong)puVar12 + 4,*(ulonglong *)(lVar14 + 0x30) != 2);
        pppppppuVar11 = &local_5f0;
        if (7 < local_5d8) {
          pppppppuVar11 = local_5f0;
        }
        uVar6 = FUN_14006e9d0(pppppppuVar11);
        *(undefined4 *)(local_70 + 0x38) = uVar6;
        FUN_140002a40(&local_5f0);
        lVar14 = *param_2;
        puVar12 = (undefined8 *)(lVar14 + 0x20);
        local_5d0 = (undefined8 *******)0x0;
        uStack_5c8 = 0;
        local_5c0 = 0;
        local_5b8 = 0;
        if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        FUN_140003b50(&local_5d0,(longlong)puVar12 + 6,*(ulonglong *)(lVar14 + 0x30) != 3);
        pppppppuVar11 = &local_5d0;
        if (7 < local_5b8) {
          pppppppuVar11 = local_5d0;
        }
        uVar6 = FUN_14006e9d0(pppppppuVar11);
        *(undefined4 *)(local_70 + 0x3c) = uVar6;
        FUN_140002a40(&local_5d0);
        lVar14 = *param_2;
        puVar12 = (undefined8 *)(lVar14 + 0x20);
        if (*(ulonglong *)(lVar14 + 0x30) < 5) goto LAB_14008420c;
        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        switch(*(undefined2 *)(puVar12 + 1)) {
        case 0x41:
          *(undefined4 *)(local_70 + 0x2c) = 0xb;
          break;
        default:
          *(undefined4 *)(local_70 + 0x2c) = 2;
          break;
        case 0x43:
          *(undefined4 *)(local_70 + 0x2c) = 4;
          break;
        case 0x44:
          *(undefined4 *)(local_70 + 0x2c) = 3;
          break;
        case 0x49:
          *(undefined4 *)(local_70 + 0x2c) = 0xd;
          break;
        case 0x4c:
LAB_140081b3b:
          *(undefined4 *)(local_70 + 0x2c) = 5;
          break;
        case 0x4f:
          *(undefined4 *)(local_70 + 0x2c) = 0xe;
          break;
        case 0x52:
          *(undefined4 *)(local_70 + 0x2c) = 6;
          break;
        case 0x57:
          *(undefined4 *)(local_70 + 0x2c) = 0xc;
        }
        goto LAB_1400840aa;
      }
    }
    else {
LAB_140081b93:
      pppppppuVar11 = &local_60;
      if (7 < local_48) {
        pppppppuVar11 = local_60;
      }
      if (local_50 == 2) {
        psVar10 = &DAT_14038ada8;
        lVar14 = 2;
        do {
          if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b5)) != *psVar10)
          goto LAB_140081d1c;
          psVar10 = psVar10 + 1;
          lVar14 = lVar14 + -1;
        } while (lVar14 != 0);
        if (4 < *(ulonglong *)(*param_2 + 0x30)) {
          *(undefined4 *)(local_70 + 0x24) = 3;
          lVar14 = *param_2;
          puVar12 = (undefined8 *)(lVar14 + 0x20);
          local_5b0 = (undefined8 *******)0x0;
          uStack_5a8 = 0;
          local_5a0 = 0;
          local_598 = 0;
          if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          FUN_140003b50(&local_5b0,(longlong)puVar12 + 4,*(ulonglong *)(lVar14 + 0x30) != 2);
          pppppppuVar11 = &local_5b0;
          if (7 < local_598) {
            pppppppuVar11 = local_5b0;
          }
          uVar6 = FUN_14006e9d0(pppppppuVar11);
          *(undefined4 *)(local_70 + 0x38) = uVar6;
          FUN_140002a40(&local_5b0);
          lVar14 = *param_2;
          puVar12 = (undefined8 *)(lVar14 + 0x20);
          local_590 = (undefined8 *******)0x0;
          uStack_588 = 0;
          local_580 = 0;
          local_578 = 0;
          if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          FUN_140003b50(&local_590,(longlong)puVar12 + 6,*(ulonglong *)(lVar14 + 0x30) != 3);
          pppppppuVar11 = &local_590;
          if (7 < local_578) {
            pppppppuVar11 = local_590;
          }
          uVar6 = FUN_14006e9d0(pppppppuVar11);
          *(undefined4 *)(local_70 + 0x3c) = uVar6;
          FUN_140002a40(&local_590);
          lVar14 = *param_2;
          puVar12 = (undefined8 *)(lVar14 + 0x20);
          if (*(ulonglong *)(lVar14 + 0x30) < 5) goto LAB_14008420c;
          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          if (*(short *)(puVar12 + 1) == 0x4c) goto LAB_140081b3b;
          uVar6 = 6;
          if (*(short *)(puVar12 + 1) != 0x52) {
            uVar6 = 1;
          }
          *(undefined4 *)(local_70 + 0x2c) = uVar6;
          goto LAB_1400840aa;
        }
      }
      else {
LAB_140081d1c:
        pppppppuVar11 = &local_60;
        if (7 < local_48) {
          pppppppuVar11 = local_60;
        }
        if (local_50 == 2) {
          psVar10 = &DAT_14038adb0;
          lVar14 = 2;
          do {
            if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b6)) != *psVar10)
            goto LAB_140081e72;
            psVar10 = psVar10 + 1;
            lVar14 = lVar14 + -1;
          } while (lVar14 != 0);
          if (3 < *(ulonglong *)(*param_2 + 0x30)) {
            *(undefined4 *)(local_70 + 0x24) = 4;
            lVar14 = *param_2;
            puVar12 = (undefined8 *)(lVar14 + 0x20);
            local_570 = (undefined8 *******)0x0;
            uStack_568 = 0;
            local_560 = 0;
            local_558 = 0;
            if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
              puVar12 = (undefined8 *)*puVar12;
            }
            FUN_140003b50(&local_570,(longlong)puVar12 + 4,*(ulonglong *)(lVar14 + 0x30) != 2);
            pppppppuVar11 = &local_570;
            if (7 < local_558) {
              pppppppuVar11 = local_570;
            }
            uVar6 = FUN_14006e9d0(pppppppuVar11);
            *(undefined4 *)(local_70 + 0x38) = uVar6;
            FUN_140002a40(&local_570);
            lVar14 = *param_2;
            puVar12 = (undefined8 *)(lVar14 + 0x20);
            local_550 = (undefined8 *******)0x0;
            uStack_548 = 0;
            local_540 = 0;
            local_538 = 0;
            if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
              puVar12 = (undefined8 *)*puVar12;
            }
            FUN_140003b50(&local_550,(longlong)puVar12 + 6,*(ulonglong *)(lVar14 + 0x30) != 3);
            pppppppuVar11 = &local_550;
            if (7 < local_538) {
              pppppppuVar11 = local_550;
            }
            uVar6 = FUN_14006e9d0(pppppppuVar11);
            *(undefined4 *)(local_70 + 0x3c) = uVar6;
            FUN_140002a40(&local_550);
            goto LAB_1400840aa;
          }
        }
        else {
LAB_140081e72:
          pppppppuVar11 = &local_60;
          if (7 < local_48) {
            pppppppuVar11 = local_60;
          }
          if (local_50 == 2) {
            psVar10 = &DAT_14038ade0;
            lVar14 = 2;
            do {
              if (*(short *)((longlong)(pppppppuVar11 + -0x280715bc) + (longlong)psVar10) !=
                  *psVar10) goto LAB_140082006;
              psVar10 = psVar10 + 1;
              lVar14 = lVar14 + -1;
            } while (lVar14 != 0);
            if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
               (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
              *(undefined4 *)(local_70 + 0x24) = 5;
              *(undefined4 *)(local_70 + 0x28) = 1;
              lVar14 = *param_2;
              puVar12 = (undefined8 *)(lVar14 + 0x20);
              local_530 = (undefined8 *******)0x0;
              uStack_528 = 0;
              local_520 = 0;
              local_518 = 0;
              if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                puVar12 = (undefined8 *)*puVar12;
              }
              FUN_140003b50(&local_530,(longlong)puVar12 + 4,*(ulonglong *)(lVar14 + 0x30) != 2);
              pppppppuVar11 = &local_530;
              if (7 < local_518) {
                pppppppuVar11 = local_530;
              }
              uVar6 = FUN_14006e9d0(pppppppuVar11);
              *(undefined4 *)(local_70 + 0x38) = uVar6;
              FUN_140002a40(&local_530);
              lVar14 = *param_2;
              puVar12 = (undefined8 *)(lVar14 + 0x20);
              local_510 = (undefined8 *******)0x0;
              uStack_508 = 0;
              local_500 = 0;
              local_4f8 = 0;
              if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                puVar12 = (undefined8 *)*puVar12;
              }
              FUN_140003b50(&local_510,(longlong)puVar12 + 6,*(ulonglong *)(lVar14 + 0x30) != 3);
              pppppppuVar11 = &local_510;
              if (7 < local_4f8) {
                pppppppuVar11 = local_510;
              }
              uVar6 = FUN_14006e9d0(pppppppuVar11);
              *(undefined4 *)(local_70 + 0x3c) = uVar6;
              pppppppuVar11 = &local_510;
              goto LAB_140083acc;
            }
          }
          else {
LAB_140082006:
            pppppppuVar11 = &local_60;
            if (7 < local_48) {
              pppppppuVar11 = local_60;
            }
            if (local_50 == 2) {
              psVar10 = &DAT_14038ade8;
              lVar14 = 2;
              do {
                if (*(short *)((longlong)(pppppppuVar11 + -0x280715bd) + (longlong)psVar10) !=
                    *psVar10) goto LAB_140082088;
                psVar10 = psVar10 + 1;
                lVar14 = lVar14 + -1;
              } while (lVar14 != 0);
              if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                 (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                *(undefined4 *)(local_70 + 0x24) = 5;
                *(undefined4 *)(local_70 + 0x28) = 5;
                goto LAB_140083ad1;
              }
            }
            else {
LAB_140082088:
              pppppppuVar11 = &local_60;
              if (7 < local_48) {
                pppppppuVar11 = local_60;
              }
              if (local_50 == 2) {
                psVar10 = &DAT_14038adb8;
                lVar14 = 2;
                do {
                  if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b7)) !=
                      *psVar10) goto LAB_140082226;
                  psVar10 = psVar10 + 1;
                  lVar14 = lVar14 + -1;
                } while (lVar14 != 0);
                if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                   (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                  *(undefined4 *)(local_70 + 0x24) = 6;
                  *(undefined4 *)(local_70 + 0x28) = 1;
                  lVar14 = *param_2;
                  puVar12 = (undefined8 *)(lVar14 + 0x20);
                  local_4f0 = (undefined8 *******)0x0;
                  uStack_4e8 = 0;
                  local_4e0 = 0;
                  local_4d8 = 0;
                  if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                  if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
                  FUN_140003b50(&local_4f0,(longlong)puVar12 + 4,*(ulonglong *)(lVar14 + 0x30) != 2)
                  ;
                  pppppppuVar11 = &local_4f0;
                  if (7 < local_4d8) {
                    pppppppuVar11 = local_4f0;
                  }
                  uVar6 = FUN_14006e9d0(pppppppuVar11);
                  *(undefined4 *)(local_70 + 0x38) = uVar6;
                  FUN_140002a40(&local_4f0);
                  lVar14 = *param_2;
                  puVar12 = (undefined8 *)(lVar14 + 0x20);
                  local_4d0 = (undefined8 *******)0x0;
                  uStack_4c8 = 0;
                  local_4c0 = 0;
                  local_4b8 = 0;
                  if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                  if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
                  FUN_140003b50(&local_4d0,(longlong)puVar12 + 6,*(ulonglong *)(lVar14 + 0x30) != 3)
                  ;
                  pppppppuVar11 = &local_4d0;
                  if (7 < local_4b8) {
                    pppppppuVar11 = local_4d0;
                  }
                  uVar6 = FUN_14006e9d0(pppppppuVar11);
                  *(undefined4 *)(local_70 + 0x3c) = uVar6;
                  pppppppuVar11 = &local_4d0;
LAB_140083acc:
                  FUN_140002a40(pppppppuVar11);
LAB_140083ad1:
                  puVar12 = (undefined8 *)(*param_2 + 0x40);
                  if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
                  uVar6 = FUN_1402a8c84(puVar12);
                  *(undefined4 *)(local_70 + 0x98) = uVar6;
                  goto LAB_1400840aa;
                }
              }
              else {
LAB_140082226:
                pppppppuVar11 = &local_60;
                if (7 < local_48) {
                  pppppppuVar11 = local_60;
                }
                if (local_50 == 2) {
                  psVar10 = &DAT_14038adc0;
                  lVar14 = 2;
                  do {
                    if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b8)) !=
                        *psVar10) goto LAB_1400823bb;
                    psVar10 = psVar10 + 1;
                    lVar14 = lVar14 + -1;
                  } while (lVar14 != 0);
                  if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                     (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                    *(undefined4 *)(local_70 + 0x24) = 6;
                    *(undefined4 *)(local_70 + 0x28) = 2;
                    lVar14 = *param_2;
                    puVar12 = (undefined8 *)(lVar14 + 0x20);
                    local_4b0 = (undefined8 *******)0x0;
                    uStack_4a8 = 0;
                    local_4a0 = 0;
                    local_498 = 0;
                    if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                    if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                      puVar12 = (undefined8 *)*puVar12;
                    }
                    FUN_140003b50(&local_4b0,(longlong)puVar12 + 4,
                                  *(ulonglong *)(lVar14 + 0x30) != 2);
                    pppppppuVar11 = &local_4b0;
                    if (7 < local_498) {
                      pppppppuVar11 = local_4b0;
                    }
                    uVar6 = FUN_14006e9d0(pppppppuVar11);
                    *(undefined4 *)(local_70 + 0x38) = uVar6;
                    FUN_140002a40(&local_4b0);
                    lVar14 = *param_2;
                    puVar12 = (undefined8 *)(lVar14 + 0x20);
                    local_490 = (undefined8 *******)0x0;
                    uStack_488 = 0;
                    local_480 = 0;
                    local_478 = 0;
                    if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                    if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                      puVar12 = (undefined8 *)*puVar12;
                    }
                    FUN_140003b50(&local_490,(longlong)puVar12 + 6,
                                  *(ulonglong *)(lVar14 + 0x30) != 3);
                    pppppppuVar11 = &local_490;
                    if (7 < local_478) {
                      pppppppuVar11 = local_490;
                    }
                    uVar6 = FUN_14006e9d0(pppppppuVar11);
                    *(undefined4 *)(local_70 + 0x3c) = uVar6;
                    pppppppuVar11 = &local_490;
                    goto LAB_140083acc;
                  }
                }
                else {
LAB_1400823bb:
                  pppppppuVar11 = &local_60;
                  if (7 < local_48) {
                    pppppppuVar11 = local_60;
                  }
                  if (local_50 == 2) {
                    psVar10 = &DAT_14038add0;
                    lVar14 = 2;
                    do {
                      if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715ba)) !=
                          *psVar10) goto LAB_14008255a;
                      psVar10 = psVar10 + 1;
                      lVar14 = lVar14 + -1;
                    } while (lVar14 != 0);
                    if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                       (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                      *(undefined4 *)(local_70 + 0x24) = 6;
                      *(undefined4 *)(local_70 + 0x28) = 3;
                      lVar14 = *param_2;
                      puVar12 = (undefined8 *)(lVar14 + 0x20);
                      local_470 = (undefined8 *******)0x0;
                      uStack_468 = 0;
                      local_460 = 0;
                      local_458 = 0;
                      if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                        puVar12 = (undefined8 *)*puVar12;
                      }
                      FUN_140003b50(&local_470,(longlong)puVar12 + 4,
                                    *(ulonglong *)(lVar14 + 0x30) != 2);
                      pppppppuVar11 = &local_470;
                      if (7 < local_458) {
                        pppppppuVar11 = local_470;
                      }
                      uVar6 = FUN_14006e9d0(pppppppuVar11);
                      *(undefined4 *)(local_70 + 0x38) = uVar6;
                      FUN_140002a40(&local_470);
                      lVar14 = *param_2;
                      puVar12 = (undefined8 *)(lVar14 + 0x20);
                      local_450 = (undefined8 *******)0x0;
                      uStack_448 = 0;
                      local_440 = 0;
                      local_438 = 0;
                      if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                        puVar12 = (undefined8 *)*puVar12;
                      }
                      FUN_140003b50(&local_450,(longlong)puVar12 + 6,
                                    *(ulonglong *)(lVar14 + 0x30) != 3);
                      pppppppuVar11 = &local_450;
                      if (7 < local_438) {
                        pppppppuVar11 = local_450;
                      }
                      uVar6 = FUN_14006e9d0(pppppppuVar11);
                      *(undefined4 *)(local_70 + 0x3c) = uVar6;
                      pppppppuVar11 = &local_450;
                      goto LAB_140083acc;
                    }
                  }
                  else {
LAB_14008255a:
                    pppppppuVar11 = &local_60;
                    if (7 < local_48) {
                      pppppppuVar11 = local_60;
                    }
                    if (local_50 == 2) {
                      psVar10 = &DAT_14038add8;
                      lVar14 = 2;
                      do {
                        if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715bb))
                            != *psVar10) goto LAB_1400826fa;
                        psVar10 = psVar10 + 1;
                        lVar14 = lVar14 + -1;
                      } while (lVar14 != 0);
                      if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                         (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                        *(undefined4 *)(local_70 + 0x24) = 6;
                        *(undefined4 *)(local_70 + 0x28) = 4;
                        lVar14 = *param_2;
                        puVar12 = (undefined8 *)(lVar14 + 0x20);
                        local_430 = (undefined8 *******)0x0;
                        uStack_428 = 0;
                        local_420 = 0;
                        local_418 = 0;
                        if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                          puVar12 = (undefined8 *)*puVar12;
                        }
                        FUN_140003b50(&local_430,(longlong)puVar12 + 4,
                                      *(ulonglong *)(lVar14 + 0x30) != 2);
                        pppppppuVar11 = &local_430;
                        if (7 < local_418) {
                          pppppppuVar11 = local_430;
                        }
                        uVar6 = FUN_14006e9d0(pppppppuVar11);
                        *(undefined4 *)(local_70 + 0x38) = uVar6;
                        FUN_140002a40(&local_430);
                        lVar14 = *param_2;
                        puVar12 = (undefined8 *)(lVar14 + 0x20);
                        local_410 = (undefined8 *******)0x0;
                        uStack_408 = 0;
                        local_400 = 0;
                        local_3f8 = 0;
                        if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                          puVar12 = (undefined8 *)*puVar12;
                        }
                        FUN_140003b50(&local_410,(longlong)puVar12 + 6,
                                      *(ulonglong *)(lVar14 + 0x30) != 3);
                        pppppppuVar11 = &local_410;
                        if (7 < local_3f8) {
                          pppppppuVar11 = local_410;
                        }
                        uVar6 = FUN_14006e9d0(pppppppuVar11);
                        *(undefined4 *)(local_70 + 0x3c) = uVar6;
                        pppppppuVar11 = &local_410;
                        goto LAB_140083acc;
                      }
                    }
                    else {
LAB_1400826fa:
                      pppppppuVar11 = &local_60;
                      if (7 < local_48) {
                        pppppppuVar11 = local_60;
                      }
                      if (local_50 == 2) {
                        psVar10 = &DAT_14038adc8;
                        lVar14 = 2;
                        do {
                          if (*(short *)((longlong)psVar10 + (longlong)(pppppppuVar11 + -0x280715b9)
                                        ) != *psVar10) goto LAB_14008289a;
                          psVar10 = psVar10 + 1;
                          lVar14 = lVar14 + -1;
                        } while (lVar14 != 0);
                        if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                           (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                          *(undefined4 *)(local_70 + 0x24) = 6;
                          *(undefined4 *)(local_70 + 0x28) = 5;
                          lVar14 = *param_2;
                          puVar12 = (undefined8 *)(lVar14 + 0x20);
                          local_3f0 = (undefined8 *******)0x0;
                          uStack_3e8 = 0;
                          local_3e0 = 0;
                          local_3d8 = 0;
                          if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                            puVar12 = (undefined8 *)*puVar12;
                          }
                          FUN_140003b50(&local_3f0,(longlong)puVar12 + 4,
                                        *(ulonglong *)(lVar14 + 0x30) != 2);
                          pppppppuVar11 = &local_3f0;
                          if (7 < local_3d8) {
                            pppppppuVar11 = local_3f0;
                          }
                          uVar6 = FUN_14006e9d0(pppppppuVar11);
                          *(undefined4 *)(local_70 + 0x38) = uVar6;
                          FUN_140002a40(&local_3f0);
                          lVar14 = *param_2;
                          puVar12 = (undefined8 *)(lVar14 + 0x20);
                          local_3d0 = (undefined8 *******)0x0;
                          uStack_3c8 = 0;
                          local_3c0 = 0;
                          local_3b8 = 0;
                          if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                            puVar12 = (undefined8 *)*puVar12;
                          }
                          FUN_140003b50(&local_3d0,(longlong)puVar12 + 6,
                                        *(ulonglong *)(lVar14 + 0x30) != 3);
                          pppppppuVar11 = &local_3d0;
                          if (7 < local_3b8) {
                            pppppppuVar11 = local_3d0;
                          }
                          uVar6 = FUN_14006e9d0(pppppppuVar11);
                          *(undefined4 *)(local_70 + 0x3c) = uVar6;
                          pppppppuVar11 = &local_3d0;
                          goto LAB_140083acc;
                        }
                      }
                      else {
LAB_14008289a:
                        pppppppuVar11 = &local_60;
                        if (7 < local_48) {
                          pppppppuVar11 = local_60;
                        }
                        if (local_50 == 2) {
                          psVar10 = &DAT_14038adf0;
                          lVar14 = 2;
                          do {
                            if (*(short *)((longlong)psVar10 +
                                          (longlong)(pppppppuVar11 + -0x280715be)) != *psVar10)
                            goto LAB_140082c90;
                            psVar10 = psVar10 + 1;
                            lVar14 = lVar14 + -1;
                          } while (lVar14 != 0);
                          if (6 < *(ulonglong *)(*param_2 + 0x30)) {
                            *(undefined4 *)(local_70 + 0x24) = 7;
                            lVar14 = *param_2;
                            puVar12 = (undefined8 *)(lVar14 + 0x20);
                            local_3b0 = (undefined8 *******)0x0;
                            uStack_3a8 = 0;
                            local_3a0 = 0;
                            local_398 = 0;
                            if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                              puVar12 = (undefined8 *)*puVar12;
                            }
                            FUN_140003b50(&local_3b0,(longlong)puVar12 + 4,
                                          *(ulonglong *)(lVar14 + 0x30) != 2);
                            pppppppuVar11 = &local_3b0;
                            if (7 < local_398) {
                              pppppppuVar11 = local_3b0;
                            }
                            uVar6 = FUN_14006e9d0(pppppppuVar11);
                            *(undefined4 *)(local_70 + 0x38) = uVar6;
                            FUN_140002a40(&local_3b0);
                            lVar14 = *param_2;
                            puVar12 = (undefined8 *)(lVar14 + 0x20);
                            local_390 = (undefined8 *******)0x0;
                            uStack_388 = 0;
                            local_380 = 0;
                            local_378 = 0;
                            if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                              puVar12 = (undefined8 *)*puVar12;
                            }
                            FUN_140003b50(&local_390,(longlong)puVar12 + 6,
                                          *(ulonglong *)(lVar14 + 0x30) != 3);
                            pppppppuVar11 = &local_390;
                            if (7 < local_378) {
                              pppppppuVar11 = local_390;
                            }
                            uVar6 = FUN_14006e9d0(pppppppuVar11);
                            *(undefined4 *)(local_70 + 0x3c) = uVar6;
                            FUN_140002a40(&local_390);
                            *(undefined4 *)(local_70 + 0x90) = *(undefined4 *)(param_1 + 0x9c);
                            if (*(int *)(local_70 + 0x90) - 1U < 6) {
                              lVar14 = *param_2;
                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                              local_40 = (undefined8 *******)0x0;
                              uStack_38 = 0;
                              local_30 = 0;
                              local_28 = 0;
                              if (*(ulonglong *)(lVar14 + 0x30) < 4) goto LAB_14008420c;
                              uVar9 = *(ulonglong *)(lVar14 + 0x30) - 4;
                              uVar13 = 2;
                              if (uVar9 < 2) {
                                uVar13 = uVar9;
                              }
                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_40,puVar12 + 1,uVar13);
                              pppppppuVar11 = &local_40;
                              if (7 < local_28) {
                                pppppppuVar11 = local_40;
                              }
                              if (local_30 == 2) {
                                psVar10 = &DAT_14038ac5c;
                                lVar14 = 2;
                                do {
                                  if (*(short *)((longlong)psVar10 +
                                                (longlong)pppppppuVar11 + -0x14038ac5c) != *psVar10)
                                  goto LAB_140082b07;
                                  psVar10 = psVar10 + 1;
                                  lVar14 = lVar14 + -1;
                                } while (lVar14 != 0);
                                *(undefined4 *)(local_70 + 0x2c) = 3;
                              }
                              else {
LAB_140082b07:
                                pppppppuVar11 = &local_40;
                                if (7 < local_28) {
                                  pppppppuVar11 = local_40;
                                }
                                if (local_30 == 2) {
                                  psVar10 = &DAT_1403513f8;
                                  lVar14 = 2;
                                  do {
                                    if (*(short *)((longlong)psVar10 +
                                                  (longlong)(pppppppuVar11 + -0x2806a27f)) !=
                                        *psVar10) goto LAB_140082b57;
                                    psVar10 = psVar10 + 1;
                                    lVar14 = lVar14 + -1;
                                  } while (lVar14 != 0);
                                  *(undefined4 *)(local_70 + 0x2c) = 7;
                                }
                                else {
LAB_140082b57:
                                  pppppppuVar11 = &local_40;
                                  if (7 < local_28) {
                                    pppppppuVar11 = local_40;
                                  }
                                  if (local_30 == 2) {
                                    psVar10 = &DAT_140351400;
                                    lVar14 = 2;
                                    do {
                                      if (*(short *)((longlong)psVar10 +
                                                    (longlong)(pppppppuVar11 + -0x2806a280)) !=
                                          *psVar10) goto LAB_140082ba7;
                                      psVar10 = psVar10 + 1;
                                      lVar14 = lVar14 + -1;
                                    } while (lVar14 != 0);
                                    *(undefined4 *)(local_70 + 0x2c) = 8;
                                  }
                                  else {
LAB_140082ba7:
                                    pppppppuVar11 = &local_40;
                                    if (7 < local_28) {
                                      pppppppuVar11 = local_40;
                                    }
                                    if (local_30 == 2) {
                                      psVar10 = &DAT_140351408;
                                      lVar14 = 2;
                                      do {
                                        if (*(short *)((longlong)(pppppppuVar11 + -0x2806a281) +
                                                      (longlong)psVar10) != *psVar10)
                                        goto LAB_140082bf4;
                                        psVar10 = psVar10 + 1;
                                        lVar14 = lVar14 + -1;
                                      } while (lVar14 != 0);
                                      *(undefined4 *)(local_70 + 0x2c) = 9;
                                    }
                                    else {
LAB_140082bf4:
                                      pppppppuVar11 = &local_40;
                                      if (7 < local_28) {
                                        pppppppuVar11 = local_40;
                                      }
                                      if (local_30 == 2) {
                                        psVar10 = &DAT_140351410;
                                        lVar14 = 2;
                                        do {
                                          if (*(short *)((longlong)(pppppppuVar11 + -0x2806a282) +
                                                        (longlong)psVar10) != *psVar10)
                                          goto LAB_140082c44;
                                          psVar10 = psVar10 + 1;
                                          lVar14 = lVar14 + -1;
                                        } while (lVar14 != 0);
                                        *(undefined4 *)(local_70 + 0x2c) = 10;
                                      }
                                      else {
LAB_140082c44:
                                        *(undefined4 *)(local_70 + 0x2c) = 2;
                                      }
                                    }
                                  }
                                }
                              }
                              lVar14 = *param_2;
                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                              if (*(ulonglong *)(lVar14 + 0x30) < 7) {
                    /* WARNING: Subroutine does not return */
                                FUN_140008620();
                              }
                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              if (*(short *)((longlong)puVar12 + 0xc) == 0x49) {
                                *(undefined4 *)(local_70 + 0x30) = 1;
                              }
                              FUN_140002a40(&local_40);
                              goto LAB_1400840aa;
                            }
                          }
                        }
                        else {
LAB_140082c90:
                          pppppppuVar11 = &local_60;
                          if (7 < local_48) {
                            pppppppuVar11 = local_60;
                          }
                          if (local_50 == 2) {
                            psVar10 = &DAT_14038adf8;
                            lVar14 = 2;
                            do {
                              if (*(short *)((longlong)(pppppppuVar11 + -0x280715bf) +
                                            (longlong)psVar10) != *psVar10) goto LAB_140082ead;
                              psVar10 = psVar10 + 1;
                              lVar14 = lVar14 + -1;
                            } while (lVar14 != 0);
                            if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                               (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                              *(undefined4 *)(local_70 + 0x24) = 8;
                              *(undefined4 *)(local_70 + 0x28) = 1;
                              lVar14 = *param_2;
                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                              local_370 = (undefined8 *******)0x0;
                              uStack_368 = 0;
                              local_360 = 0;
                              local_358 = 0;
                              if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_370,(longlong)puVar12 + 4,
                                            *(ulonglong *)(lVar14 + 0x30) != 2);
                              pppppppuVar11 = &local_370;
                              if (7 < local_358) {
                                pppppppuVar11 = local_370;
                              }
                              uVar6 = FUN_14006e9d0(pppppppuVar11);
                              *(undefined4 *)(local_70 + 0x38) = uVar6;
                              FUN_140002a40(&local_370);
                              lVar14 = *param_2;
                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                              local_350 = (undefined8 *******)0x0;
                              uStack_348 = 0;
                              local_340 = 0;
                              local_338 = 0;
                              if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_350,(longlong)puVar12 + 6,
                                            *(ulonglong *)(lVar14 + 0x30) != 3);
                              pppppppuVar11 = &local_350;
                              if (7 < local_338) {
                                pppppppuVar11 = local_350;
                              }
                              uVar6 = FUN_14006e9d0(pppppppuVar11);
                              *(undefined4 *)(local_70 + 0x3c) = uVar6;
                              FUN_140002a40(&local_350);
                              lVar14 = *param_2;
                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                              local_330 = (undefined8 *******)0x0;
                              uStack_328 = 0;
                              local_320 = 0;
                              local_318 = 0;
                              if (*(ulonglong *)(lVar14 + 0x30) < 4) goto LAB_14008420c;
                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_330,puVar12 + 1,
                                            *(ulonglong *)(lVar14 + 0x30) != 4);
                              pppppppuVar11 = &local_330;
                              if (7 < local_318) {
                                pppppppuVar11 = local_330;
                              }
                              uVar6 = FUN_14006e9d0(pppppppuVar11);
                              *(undefined4 *)(local_70 + 0x40) = uVar6;
                              pppppppuVar11 = &local_330;
                              goto LAB_140083acc;
                            }
                          }
                          else {
LAB_140082ead:
                            pppppppuVar11 = &local_60;
                            if (7 < local_48) {
                              pppppppuVar11 = local_60;
                            }
                            if (local_50 == 2) {
                              psVar10 = &DAT_14038ae00;
                              lVar14 = 2;
                              do {
                                if (*(short *)((longlong)(pppppppuVar11 + -0x280715c0) +
                                              (longlong)psVar10) != *psVar10) goto LAB_140082f2c;
                                psVar10 = psVar10 + 1;
                                lVar14 = lVar14 + -1;
                              } while (lVar14 != 0);
                              if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                 (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                *(undefined4 *)(local_70 + 0x24) = 8;
                                *(undefined4 *)(local_70 + 0x28) = 2;
                                goto LAB_140083ad1;
                              }
                            }
                            else {
LAB_140082f2c:
                              pppppppuVar11 = &local_60;
                              if (7 < local_48) {
                                pppppppuVar11 = local_60;
                              }
                              if (local_50 == 2) {
                                psVar10 = &DAT_14038ae08;
                                lVar14 = 2;
                                do {
                                  if (*(short *)((longlong)psVar10 +
                                                (longlong)(pppppppuVar11 + -0x280715c1)) != *psVar10
                                     ) goto LAB_140082fab;
                                  psVar10 = psVar10 + 1;
                                  lVar14 = lVar14 + -1;
                                } while (lVar14 != 0);
                                if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                   (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                  *(undefined4 *)(local_70 + 0x24) = 8;
                                  *(undefined4 *)(local_70 + 0x28) = 5;
                                  goto LAB_140083ad1;
                                }
                              }
                              else {
LAB_140082fab:
                                pppppppuVar11 = &local_60;
                                if (7 < local_48) {
                                  pppppppuVar11 = local_60;
                                }
                                if (local_50 == 2) {
                                  psVar10 = &DAT_14038ae10;
                                  lVar14 = 2;
                                  do {
                                    if (*(short *)((longlong)psVar10 +
                                                  (longlong)(pppppppuVar11 + -0x280715c2)) !=
                                        *psVar10) goto LAB_14008302a;
                                    psVar10 = psVar10 + 1;
                                    lVar14 = lVar14 + -1;
                                  } while (lVar14 != 0);
                                  if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                     (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                    *(undefined4 *)(local_70 + 0x24) = 8;
                                    *(undefined4 *)(local_70 + 0x28) = 6;
                                    goto LAB_140083ad1;
                                  }
                                }
                                else {
LAB_14008302a:
                                  pppppppuVar11 = &local_60;
                                  if (7 < local_48) {
                                    pppppppuVar11 = local_60;
                                  }
                                  if (local_50 == 2) {
                                    psVar10 = &DAT_14038ae18;
                                    lVar14 = 2;
                                    do {
                                      if (*(short *)((longlong)psVar10 +
                                                    (longlong)(pppppppuVar11 + -0x280715c3)) !=
                                          *psVar10) goto LAB_14008324d;
                                      psVar10 = psVar10 + 1;
                                      lVar14 = lVar14 + -1;
                                    } while (lVar14 != 0);
                                    if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                       (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                      *(undefined4 *)(local_70 + 0x24) = 9;
                                      *(undefined4 *)(local_70 + 0x28) = 1;
                                      lVar14 = *param_2;
                                      puVar12 = (undefined8 *)(lVar14 + 0x20);
                                      local_310 = (undefined8 *******)0x0;
                                      uStack_308 = 0;
                                      local_300 = 0;
                                      local_2f8 = 0;
                                      if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                        puVar12 = (undefined8 *)*puVar12;
                                      }
                                      FUN_140003b50(&local_310,(longlong)puVar12 + 4,
                                                    *(ulonglong *)(lVar14 + 0x30) != 2);
                                      pppppppuVar11 = &local_310;
                                      if (7 < local_2f8) {
                                        pppppppuVar11 = local_310;
                                      }
                                      uVar6 = FUN_14006e9d0(pppppppuVar11);
                                      *(undefined4 *)(local_70 + 0x38) = uVar6;
                                      FUN_140002a40(&local_310);
                                      lVar14 = *param_2;
                                      puVar12 = (undefined8 *)(lVar14 + 0x20);
                                      local_2f0 = (undefined8 *******)0x0;
                                      uStack_2e8 = 0;
                                      local_2e0 = 0;
                                      local_2d8 = 0;
                                      if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                        puVar12 = (undefined8 *)*puVar12;
                                      }
                                      FUN_140003b50(&local_2f0,(longlong)puVar12 + 6,
                                                    *(ulonglong *)(lVar14 + 0x30) != 3);
                                      pppppppuVar11 = &local_2f0;
                                      if (7 < local_2d8) {
                                        pppppppuVar11 = local_2f0;
                                      }
                                      uVar6 = FUN_14006e9d0(pppppppuVar11);
                                      *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                      FUN_140002a40(&local_2f0);
                                      lVar14 = *param_2;
                                      puVar12 = (undefined8 *)(lVar14 + 0x20);
                                      local_2d0 = (undefined8 *******)0x0;
                                      uStack_2c8 = 0;
                                      local_2c0 = 0;
                                      local_2b8 = 0;
                                      if (*(ulonglong *)(lVar14 + 0x30) < 4) goto LAB_14008420c;
                                      if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                        puVar12 = (undefined8 *)*puVar12;
                                      }
                                      FUN_140003b50(&local_2d0,puVar12 + 1,
                                                    *(ulonglong *)(lVar14 + 0x30) != 4);
                                      pppppppuVar11 = &local_2d0;
                                      if (7 < local_2b8) {
                                        pppppppuVar11 = local_2d0;
                                      }
                                      uVar6 = FUN_14006e9d0(pppppppuVar11);
                                      *(undefined4 *)(local_70 + 0x40) = uVar6;
                                      pppppppuVar11 = &local_2d0;
                                      goto LAB_140083acc;
                                    }
                                  }
                                  else {
LAB_14008324d:
                                    pppppppuVar11 = &local_60;
                                    if (7 < local_48) {
                                      pppppppuVar11 = local_60;
                                    }
                                    if (local_50 == 2) {
                                      psVar10 = &DAT_14038ae20;
                                      lVar14 = 2;
                                      do {
                                        if (*(short *)((longlong)(pppppppuVar11 + -0x280715c4) +
                                                      (longlong)psVar10) != *psVar10)
                                        goto LAB_140083471;
                                        psVar10 = psVar10 + 1;
                                        lVar14 = lVar14 + -1;
                                      } while (lVar14 != 0);
                                      if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                         (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                        *(undefined4 *)(local_70 + 0x24) = 9;
                                        *(undefined4 *)(local_70 + 0x28) = 2;
                                        lVar14 = *param_2;
                                        puVar12 = (undefined8 *)(lVar14 + 0x20);
                                        local_2b0 = (undefined8 *******)0x0;
                                        uStack_2a8 = 0;
                                        local_2a0 = 0;
                                        local_298 = 0;
                                        if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                                        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                          puVar12 = (undefined8 *)*puVar12;
                                        }
                                        FUN_140003b50(&local_2b0,(longlong)puVar12 + 4,
                                                      *(ulonglong *)(lVar14 + 0x30) != 2);
                                        pppppppuVar11 = &local_2b0;
                                        if (7 < local_298) {
                                          pppppppuVar11 = local_2b0;
                                        }
                                        uVar6 = FUN_14006e9d0(pppppppuVar11);
                                        *(undefined4 *)(local_70 + 0x38) = uVar6;
                                        FUN_140002a40(&local_2b0);
                                        lVar14 = *param_2;
                                        puVar12 = (undefined8 *)(lVar14 + 0x20);
                                        local_290 = (undefined8 *******)0x0;
                                        uStack_288 = 0;
                                        local_280 = 0;
                                        local_278 = 0;
                                        if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                                        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                          puVar12 = (undefined8 *)*puVar12;
                                        }
                                        FUN_140003b50(&local_290,(longlong)puVar12 + 6,
                                                      *(ulonglong *)(lVar14 + 0x30) != 3);
                                        pppppppuVar11 = &local_290;
                                        if (7 < local_278) {
                                          pppppppuVar11 = local_290;
                                        }
                                        uVar6 = FUN_14006e9d0(pppppppuVar11);
                                        *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                        FUN_140002a40(&local_290);
                                        lVar14 = *param_2;
                                        puVar12 = (undefined8 *)(lVar14 + 0x20);
                                        local_270 = (undefined8 *******)0x0;
                                        uStack_268 = 0;
                                        local_260 = 0;
                                        local_258 = 0;
                                        if (*(ulonglong *)(lVar14 + 0x30) < 4) goto LAB_14008420c;
                                        if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                          puVar12 = (undefined8 *)*puVar12;
                                        }
                                        FUN_140003b50(&local_270,puVar12 + 1,
                                                      *(ulonglong *)(lVar14 + 0x30) != 4);
                                        pppppppuVar11 = &local_270;
                                        if (7 < local_258) {
                                          pppppppuVar11 = local_270;
                                        }
                                        uVar6 = FUN_14006e9d0(pppppppuVar11);
                                        *(undefined4 *)(local_70 + 0x40) = uVar6;
                                        pppppppuVar11 = &local_270;
                                        goto LAB_140083acc;
                                      }
                                    }
                                    else {
LAB_140083471:
                                      pppppppuVar11 = &local_60;
                                      if (7 < local_48) {
                                        pppppppuVar11 = local_60;
                                      }
                                      if (local_50 == 2) {
                                        psVar10 = &DAT_14038ae28;
                                        lVar14 = 2;
                                        do {
                                          if (*(short *)((longlong)(pppppppuVar11 + -0x280715c5) +
                                                        (longlong)psVar10) != *psVar10)
                                          goto LAB_140083691;
                                          psVar10 = psVar10 + 1;
                                          lVar14 = lVar14 + -1;
                                        } while (lVar14 != 0);
                                        if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                           (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                          *(undefined4 *)(local_70 + 0x24) = 9;
                                          *(undefined4 *)(local_70 + 0x28) = 3;
                                          lVar14 = *param_2;
                                          puVar12 = (undefined8 *)(lVar14 + 0x20);
                                          local_250 = (undefined8 *******)0x0;
                                          uStack_248 = 0;
                                          local_240 = 0;
                                          local_238 = 0;
                                          if (*(ulonglong *)(lVar14 + 0x30) < 2) goto LAB_14008420c;
                                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                            puVar12 = (undefined8 *)*puVar12;
                                          }
                                          FUN_140003b50(&local_250,(longlong)puVar12 + 4,
                                                        *(ulonglong *)(lVar14 + 0x30) != 2);
                                          pppppppuVar11 = &local_250;
                                          if (7 < local_238) {
                                            pppppppuVar11 = local_250;
                                          }
                                          uVar6 = FUN_14006e9d0(pppppppuVar11);
                                          *(undefined4 *)(local_70 + 0x38) = uVar6;
                                          FUN_140002a40(&local_250);
                                          lVar14 = *param_2;
                                          puVar12 = (undefined8 *)(lVar14 + 0x20);
                                          local_230 = (undefined8 *******)0x0;
                                          uStack_228 = 0;
                                          local_220 = 0;
                                          local_218 = 0;
                                          if (*(ulonglong *)(lVar14 + 0x30) < 3) goto LAB_14008420c;
                                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                            puVar12 = (undefined8 *)*puVar12;
                                          }
                                          FUN_140003b50(&local_230,(longlong)puVar12 + 6,
                                                        *(ulonglong *)(lVar14 + 0x30) != 3);
                                          pppppppuVar11 = &local_230;
                                          if (7 < local_218) {
                                            pppppppuVar11 = local_230;
                                          }
                                          uVar6 = FUN_14006e9d0(pppppppuVar11);
                                          *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                          FUN_140002a40(&local_230);
                                          lVar14 = *param_2;
                                          puVar12 = (undefined8 *)(lVar14 + 0x20);
                                          local_210 = (undefined8 *******)0x0;
                                          uStack_208 = 0;
                                          local_200 = 0;
                                          local_1f8 = 0;
                                          if (*(ulonglong *)(lVar14 + 0x30) < 4) goto LAB_14008420c;
                                          if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                            puVar12 = (undefined8 *)*puVar12;
                                          }
                                          FUN_140003b50(&local_210,puVar12 + 1,
                                                        *(ulonglong *)(lVar14 + 0x30) != 4);
                                          pppppppuVar11 = &local_210;
                                          if (7 < local_1f8) {
                                            pppppppuVar11 = local_210;
                                          }
                                          uVar6 = FUN_14006e9d0(pppppppuVar11);
                                          *(undefined4 *)(local_70 + 0x40) = uVar6;
                                          pppppppuVar11 = &local_210;
                                          goto LAB_140083acc;
                                        }
                                      }
                                      else {
LAB_140083691:
                                        pppppppuVar11 = &local_60;
                                        if (7 < local_48) {
                                          pppppppuVar11 = local_60;
                                        }
                                        if (local_50 == 2) {
                                          psVar10 = &DAT_14038ae30;
                                          lVar14 = 2;
                                          do {
                                            if (*(short *)((longlong)(pppppppuVar11 + -0x280715c6) +
                                                          (longlong)psVar10) != *psVar10)
                                            goto LAB_1400838b1;
                                            psVar10 = psVar10 + 1;
                                            lVar14 = lVar14 + -1;
                                          } while (lVar14 != 0);
                                          if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                             (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                            *(undefined4 *)(local_70 + 0x24) = 9;
                                            *(undefined4 *)(local_70 + 0x28) = 5;
                                            lVar14 = *param_2;
                                            puVar12 = (undefined8 *)(lVar14 + 0x20);
                                            local_1f0 = (undefined8 *******)0x0;
                                            uStack_1e8 = 0;
                                            local_1e0 = 0;
                                            local_1d8 = 0;
                                            if (*(ulonglong *)(lVar14 + 0x30) < 2)
                                            goto LAB_14008420c;
                                            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                              puVar12 = (undefined8 *)*puVar12;
                                            }
                                            FUN_140003b50(&local_1f0,(longlong)puVar12 + 4,
                                                          *(ulonglong *)(lVar14 + 0x30) != 2);
                                            pppppppuVar11 = &local_1f0;
                                            if (7 < local_1d8) {
                                              pppppppuVar11 = local_1f0;
                                            }
                                            uVar6 = FUN_14006e9d0(pppppppuVar11);
                                            *(undefined4 *)(local_70 + 0x38) = uVar6;
                                            FUN_140002a40(&local_1f0);
                                            lVar14 = *param_2;
                                            puVar12 = (undefined8 *)(lVar14 + 0x20);
                                            local_1d0 = (undefined8 *******)0x0;
                                            uStack_1c8 = 0;
                                            local_1c0 = 0;
                                            local_1b8 = 0;
                                            if (*(ulonglong *)(lVar14 + 0x30) < 3)
                                            goto LAB_14008420c;
                                            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                              puVar12 = (undefined8 *)*puVar12;
                                            }
                                            FUN_140003b50(&local_1d0,(longlong)puVar12 + 6,
                                                          *(ulonglong *)(lVar14 + 0x30) != 3);
                                            pppppppuVar11 = &local_1d0;
                                            if (7 < local_1b8) {
                                              pppppppuVar11 = local_1d0;
                                            }
                                            uVar6 = FUN_14006e9d0(pppppppuVar11);
                                            *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                            FUN_140002a40(&local_1d0);
                                            lVar14 = *param_2;
                                            puVar12 = (undefined8 *)(lVar14 + 0x20);
                                            local_1b0 = (undefined8 *******)0x0;
                                            uStack_1a8 = 0;
                                            local_1a0 = 0;
                                            local_198 = 0;
                                            if (*(ulonglong *)(lVar14 + 0x30) < 4)
                                            goto LAB_14008420c;
                                            if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                              puVar12 = (undefined8 *)*puVar12;
                                            }
                                            FUN_140003b50(&local_1b0,puVar12 + 1,
                                                          *(ulonglong *)(lVar14 + 0x30) != 4);
                                            pppppppuVar11 = &local_1b0;
                                            if (7 < local_198) {
                                              pppppppuVar11 = local_1b0;
                                            }
                                            uVar6 = FUN_14006e9d0(pppppppuVar11);
                                            *(undefined4 *)(local_70 + 0x40) = uVar6;
                                            pppppppuVar11 = &local_1b0;
                                            goto LAB_140083acc;
                                          }
                                        }
                                        else {
LAB_1400838b1:
                                          pppppppuVar11 = &local_60;
                                          if (7 < local_48) {
                                            pppppppuVar11 = local_60;
                                          }
                                          if (local_50 == 2) {
                                            psVar10 = &DAT_14038ae38;
                                            lVar14 = 2;
                                            do {
                                              if (*(short *)((longlong)psVar10 +
                                                            (longlong)(pppppppuVar11 + -0x280715c7))
                                                  != *psVar10) goto LAB_140083af9;
                                              psVar10 = psVar10 + 1;
                                              lVar14 = lVar14 + -1;
                                            } while (lVar14 != 0);
                                            if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                               (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                              *(undefined4 *)(local_70 + 0x24) = 9;
                                              *(undefined4 *)(local_70 + 0x28) = 6;
                                              lVar14 = *param_2;
                                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                                              local_190 = (undefined8 *******)0x0;
                                              uStack_188 = 0;
                                              local_180 = 0;
                                              local_178 = 0;
                                              if (*(ulonglong *)(lVar14 + 0x30) < 2)
                                              goto LAB_14008420c;
                                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                puVar12 = (undefined8 *)*puVar12;
                                              }
                                              FUN_140003b50(&local_190,(longlong)puVar12 + 4,
                                                            *(ulonglong *)(lVar14 + 0x30) != 2);
                                              pppppppuVar11 = &local_190;
                                              if (7 < local_178) {
                                                pppppppuVar11 = local_190;
                                              }
                                              uVar6 = FUN_14006e9d0(pppppppuVar11);
                                              *(undefined4 *)(local_70 + 0x38) = uVar6;
                                              FUN_140002a40(&local_190);
                                              lVar14 = *param_2;
                                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                                              local_170 = (undefined8 *******)0x0;
                                              uStack_168 = 0;
                                              local_160 = 0;
                                              local_158 = 0;
                                              if (*(ulonglong *)(lVar14 + 0x30) < 3)
                                              goto LAB_14008420c;
                                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                puVar12 = (undefined8 *)*puVar12;
                                              }
                                              FUN_140003b50(&local_170,(longlong)puVar12 + 6,
                                                            *(ulonglong *)(lVar14 + 0x30) != 3);
                                              pppppppuVar11 = &local_170;
                                              if (7 < local_158) {
                                                pppppppuVar11 = local_170;
                                              }
                                              uVar6 = FUN_14006e9d0(pppppppuVar11);
                                              *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                              FUN_140002a40(&local_170);
                                              lVar14 = *param_2;
                                              puVar12 = (undefined8 *)(lVar14 + 0x20);
                                              local_150 = (undefined8 *******)0x0;
                                              uStack_148 = 0;
                                              local_140 = 0;
                                              local_138 = 0;
                                              if (*(ulonglong *)(lVar14 + 0x30) < 4)
                                              goto LAB_14008420c;
                                              if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                puVar12 = (undefined8 *)*puVar12;
                                              }
                                              FUN_140003b50(&local_150,puVar12 + 1,
                                                            *(ulonglong *)(lVar14 + 0x30) != 4);
                                              pppppppuVar11 = &local_150;
                                              if (7 < local_138) {
                                                pppppppuVar11 = local_150;
                                              }
                                              uVar6 = FUN_14006e9d0(pppppppuVar11);
                                              *(undefined4 *)(local_70 + 0x40) = uVar6;
                                              pppppppuVar11 = &local_150;
                                              goto LAB_140083acc;
                                            }
                                          }
                                          else {
LAB_140083af9:
                                            pppppppuVar11 = &local_60;
                                            if (7 < local_48) {
                                              pppppppuVar11 = local_60;
                                            }
                                            if (local_50 == 2) {
                                              psVar10 = &DAT_14038ae40;
                                              lVar14 = 2;
                                              do {
                                                if (*(short *)((longlong)psVar10 +
                                                              (longlong)
                                                              (pppppppuVar11 + -0x280715c8)) !=
                                                    *psVar10) goto LAB_140083d34;
                                                psVar10 = psVar10 + 1;
                                                lVar14 = lVar14 + -1;
                                              } while (lVar14 != 0);
                                              if ((5 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                 (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                                *(undefined4 *)(local_70 + 0x24) = 10;
                                                *(undefined4 *)(local_70 + 0x28) = 1;
                                                lVar14 = *param_2;
                                                puVar12 = (undefined8 *)(lVar14 + 0x20);
                                                local_690 = (undefined8 *******)0x0;
                                                uStack_688 = 0;
                                                local_680 = 0;
                                                local_678 = 0;
                                                if (*(ulonglong *)(lVar14 + 0x30) < 2)
                                                goto LAB_14008420c;
                                                if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                FUN_140003b50(&local_690,(longlong)puVar12 + 4,
                                                              *(ulonglong *)(lVar14 + 0x30) != 2);
                                                pppppppuVar11 = &local_690;
                                                if (7 < local_678) {
                                                  pppppppuVar11 = local_690;
                                                }
                                                uVar6 = FUN_14006e9d0(pppppppuVar11);
                                                *(undefined4 *)(local_70 + 0x38) = uVar6;
                                                FUN_140002a40(&local_690);
                                                lVar14 = *param_2;
                                                puVar12 = (undefined8 *)(lVar14 + 0x20);
                                                local_670 = (undefined8 *******)0x0;
                                                uStack_668 = 0;
                                                local_660 = 0;
                                                local_658 = 0;
                                                if (*(ulonglong *)(lVar14 + 0x30) < 3)
                                                goto LAB_14008420c;
                                                if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                FUN_140003b50(&local_670,(longlong)puVar12 + 6,
                                                              *(ulonglong *)(lVar14 + 0x30) != 3);
                                                pppppppuVar11 = &local_670;
                                                if (7 < local_658) {
                                                  pppppppuVar11 = local_670;
                                                }
                                                uVar6 = FUN_14006e9d0(pppppppuVar11);
                                                *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                                FUN_140002a40(&local_670);
                                                lVar14 = *param_2;
                                                puVar12 = (undefined8 *)(lVar14 + 0x20);
                                                local_650 = (undefined8 *******)0x0;
                                                uStack_648 = 0;
                                                local_640 = 0;
                                                local_638 = 0;
                                                if (*(ulonglong *)(lVar14 + 0x30) < 4)
                                                goto LAB_14008420c;
                                                if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                FUN_140003b50(&local_650,puVar12 + 1,
                                                              *(ulonglong *)(lVar14 + 0x30) != 4);
                                                pppppppuVar11 = &local_650;
                                                if (7 < local_638) {
                                                  pppppppuVar11 = local_650;
                                                }
                                                uVar6 = FUN_14006e9d0(pppppppuVar11);
                                                *(undefined4 *)(local_70 + 0x40) = uVar6;
                                                FUN_140002a40(&local_650);
                                                puVar12 = (undefined8 *)(*param_2 + 0x40);
                                                if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                uVar6 = FUN_1402a8c84(puVar12);
                                                *(undefined4 *)(local_70 + 0x98) = uVar6;
                                                lVar14 = *param_2;
                                                puVar12 = (undefined8 *)(lVar14 + 0x20);
                                                if (*(ulonglong *)(lVar14 + 0x30) < 6)
                                                goto LAB_14008420c;
                                                if (7 < *(ulonglong *)(lVar14 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                sVar3 = *(short *)((longlong)puVar12 + 10);
LAB_14008409a:
                                                if (sVar3 == 0x41) {
                                                  *(undefined4 *)(local_70 + 0x30) = 2;
                                                }
                                                goto LAB_1400840aa;
                                              }
                                            }
                                            else {
LAB_140083d34:
                                              pppppppuVar11 = &local_60;
                                              if (7 < local_48) {
                                                pppppppuVar11 = local_60;
                                              }
                                              if (local_50 == 2) {
                                                psVar10 = &DAT_14038ae50;
                                                lVar14 = 2;
                                                do {
                                                  if (*(short *)((longlong)
                                                                 (pppppppuVar11 + -0x280715ca) +
                                                                (longlong)psVar10) != *psVar10)
                                                  goto LAB_140083dd9;
                                                  psVar10 = psVar10 + 1;
                                                  lVar14 = lVar14 + -1;
                                                } while (lVar14 != 0);
                                                if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                   (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                                  *(undefined4 *)(local_70 + 0x24) = 10;
                                                  *(undefined4 *)(local_70 + 0x28) = 2;
                                                  uVar8 = FUN_140003580(*param_2 + 0x40);
                                                  uVar6 = FUN_1402a8c84(uVar8);
                                                  *(undefined4 *)(local_70 + 0x98) = uVar6;
                                                  goto LAB_1400840aa;
                                                }
                                              }
                                              else {
LAB_140083dd9:
                                                pppppppuVar11 = &local_60;
                                                if (7 < local_48) {
                                                  pppppppuVar11 = local_60;
                                                }
                                                if (local_50 == 2) {
                                                  psVar10 = &DAT_1403513d8;
                                                  lVar14 = 2;
                                                  do {
                                                    if (*(short *)((longlong)
                                                                   (pppppppuVar11 + -0x2806a27b) +
                                                                  (longlong)psVar10) != *psVar10)
                                                    goto LAB_140083f40;
                                                    psVar10 = psVar10 + 1;
                                                    lVar14 = lVar14 + -1;
                                                  } while (lVar14 != 0);
                                                  if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                     (2 < (ulonglong)(param_2[1] - *param_2 >> 5)))
                                                  {
                                                    *(undefined4 *)(local_70 + 0x24) = 10;
                                                    *(undefined4 *)(local_70 + 0x28) = 3;
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_130,
                                                                          2,1);
                                                    uVar6 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x38) = uVar6;
                                                    FUN_140002a40(local_130);
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_110,
                                                                          3,1);
                                                    uVar6 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                                    FUN_140002a40(local_110);
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_f0,4
                                                                          ,1);
                                                    uVar6 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x40) = uVar6;
                                                    FUN_140002a40(local_f0);
                                                    uVar8 = FUN_140003580(*param_2 + 0x40);
                                                    uVar6 = FUN_1402a8c84(uVar8);
                                                    *(undefined4 *)(local_70 + 0x98) = uVar6;
                                                    goto LAB_1400840aa;
                                                  }
                                                }
                                                else {
LAB_140083f40:
                                                  pppppppuVar11 = &local_60;
                                                  if (7 < local_48) {
                                                    pppppppuVar11 = local_60;
                                                  }
                                                  if ((local_50 == 2) &&
                                                     (iVar7 = FUN_140003770(pppppppuVar11,
                                                                            &DAT_14038ae58),
                                                     iVar7 == 0)) {
                                                    if ((5 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                       (2 < (ulonglong)(param_2[1] - *param_2 >> 5))
                                                       ) {
                                                      *(undefined4 *)(local_70 + 0x24) = 10;
                                                      *(undefined4 *)(local_70 + 0x28) = 5;
                                                      uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_d0
                                                                            ,2,1);
                                                      uVar6 = FUN_14008d370(uVar8);
                                                      *(undefined4 *)(local_70 + 0x38) = uVar6;
                                                      FUN_140002a40(local_d0);
                                                      uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_b0
                                                                            ,3,1);
                                                      uVar6 = FUN_14008d370(uVar8);
                                                      *(undefined4 *)(local_70 + 0x3c) = uVar6;
                                                      FUN_140002a40(local_b0);
                                                      uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_90
                                                                            ,4,1);
                                                      uVar6 = FUN_14008d370(uVar8);
                                                      *(undefined4 *)(local_70 + 0x40) = uVar6;
                                                      FUN_140002a40(local_90);
                                                      uVar8 = FUN_140003580(*param_2 + 0x40);
                                                      uVar6 = FUN_1402a8c84(uVar8);
                                                      *(undefined4 *)(local_70 + 0x98) = uVar6;
                                                      psVar10 = (short *)FUN_14008d060(*param_2 +
                                                                                       0x20,5);
                                                      sVar3 = *psVar10;
                                                      goto LAB_14008409a;
                                                    }
                                                  }
                                                  else {
LAB_1400840aa:
                                                    iVar7 = *(int *)(local_70 + 0x24);
                                                    if (iVar7 != 0) {
                                                      if (((((iVar7 == 6) &&
                                                            (*(int *)(local_70 + 0x28) == 5)) ||
                                                           ((iVar7 == 5 &&
                                                            (*(int *)(local_70 + 0x28) == 5)))) ||
                                                          ((iVar7 == 8 &&
                                                           ((*(int *)(local_70 + 0x28) == 5 ||
                                                            (*(int *)(local_70 + 0x28) == 6)))))) ||
                                                         (((iVar7 == 9 &&
                                                           ((*(int *)(local_70 + 0x28) == 5 ||
                                                            (*(int *)(local_70 + 0x28) == 6)))) ||
                                                          ((iVar7 == 10 &&
                                                           (*(int *)(local_70 + 0x28) == 5)))))) {
                                                        *(undefined4 *)(local_70 + 0x94) = 10;
                                                      }
                                                      if (*(int *)(local_70 + 0x24) == 7) {
                                                        *(undefined4 *)(local_70 + 0x94) = 5;
                                                      }
                                                      *(undefined4 *)(local_70 + 0x50) =
                                                           *(undefined4 *)(param_1 + 0x98);
                                                      *(undefined4 *)(param_1 + 0x9c) =
                                                           *(undefined4 *)(local_70 + 0x24);
                                                      plVar4 = *(longlong **)(param_1 + 0x40);
                                                      if (plVar4 == *(longlong **)(param_1 + 0x48))
                                                      {
                                                        FUN_1400209b0(param_1 + 0x38,plVar4,
                                                                      &local_70);
                                                      }
                                                      else {
                                                        *plVar4 = 0;
                                                        plVar4[1] = 0;
                                                        if (plStack_68 != (longlong *)0x0) {
                                                          LOCK();
                                                          *(int *)(plStack_68 + 1) =
                                                               (int)plStack_68[1] + 1;
                                                          UNLOCK();
                                                        }
                                                        *plVar4 = local_70;
                                                        plVar4[1] = (longlong)plStack_68;
                                                        *(longlong *)(param_1 + 0x40) =
                                                             *(longlong *)(param_1 + 0x40) + 0x10;
                                                      }
                                                      lVar14 = 1;
                                                      goto LAB_140084195;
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
  lVar14 = 0;
LAB_140084195:
  FUN_140002a40(&local_60);
  plVar4 = plStack_68;
  if (plStack_68 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_68 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plStack_68)(plStack_68);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  return lVar14;
}


=== FUN_140084280 140084280

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

longlong FUN_140084280(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  char cVar6;
  undefined4 uVar7;
  undefined8 uVar8;
  ulonglong uVar9;
  undefined8 *******pppppppuVar10;
  undefined1 *puVar11;
  undefined8 *puVar12;
  short *psVar13;
  ulonglong uVar14;
  longlong lVar15;
  undefined1 auStack_838 [40];
  undefined8 *******local_810;
  undefined8 uStack_808;
  undefined8 local_800;
  ulonglong local_7f8;
  undefined8 *******local_7f0;
  undefined8 uStack_7e8;
  undefined8 local_7e0;
  ulonglong local_7d8;
  undefined8 *******local_7d0;
  undefined8 uStack_7c8;
  undefined8 local_7c0;
  ulonglong local_7b8;
  undefined8 *******local_7b0;
  undefined8 uStack_7a8;
  undefined8 local_7a0;
  ulonglong local_798;
  undefined8 *******local_790;
  undefined8 uStack_788;
  undefined8 local_780;
  ulonglong local_778;
  undefined8 *******local_770;
  undefined8 uStack_768;
  undefined8 local_760;
  ulonglong local_758;
  undefined8 *******local_750;
  undefined8 uStack_748;
  undefined8 local_740;
  ulonglong local_738;
  undefined8 *******local_730;
  undefined8 uStack_728;
  undefined8 local_720;
  ulonglong local_718;
  undefined8 *******local_710;
  undefined8 uStack_708;
  undefined8 local_700;
  ulonglong local_6f8;
  undefined8 *******local_6f0;
  undefined8 uStack_6e8;
  undefined8 local_6e0;
  ulonglong local_6d8;
  undefined8 *******local_6d0;
  undefined8 uStack_6c8;
  undefined8 local_6c0;
  ulonglong local_6b8;
  undefined8 *******local_6b0;
  undefined8 uStack_6a8;
  undefined8 local_6a0;
  ulonglong local_698;
  undefined8 *******local_690;
  undefined8 uStack_688;
  undefined8 local_680;
  ulonglong local_678;
  undefined8 *******local_670;
  undefined8 uStack_668;
  undefined8 local_660;
  ulonglong local_658;
  undefined8 *******local_650;
  undefined8 uStack_648;
  undefined8 local_640;
  ulonglong local_638;
  undefined8 *******local_630;
  undefined8 uStack_628;
  undefined8 local_620;
  ulonglong local_618;
  undefined8 *******local_610;
  undefined8 uStack_608;
  undefined8 local_600;
  ulonglong local_5f8;
  undefined8 *******local_5f0;
  undefined8 uStack_5e8;
  undefined8 local_5e0;
  ulonglong local_5d8;
  undefined8 *******local_5d0;
  undefined8 uStack_5c8;
  undefined8 local_5c0;
  ulonglong local_5b8;
  undefined8 *******local_5b0;
  undefined8 uStack_5a8;
  undefined8 local_5a0;
  ulonglong local_598;
  undefined8 *******local_590;
  undefined8 uStack_588;
  undefined8 local_580;
  ulonglong local_578;
  undefined8 *******local_570;
  undefined8 uStack_568;
  undefined8 local_560;
  ulonglong local_558;
  undefined8 *******local_550;
  undefined8 uStack_548;
  undefined8 local_540;
  ulonglong local_538;
  undefined8 *******local_530;
  undefined8 uStack_528;
  undefined8 local_520;
  ulonglong local_518;
  undefined8 *******local_510;
  undefined8 uStack_508;
  undefined8 local_500;
  ulonglong local_4f8;
  undefined8 *******local_4f0;
  undefined8 uStack_4e8;
  undefined8 local_4e0;
  ulonglong local_4d8;
  undefined8 *******local_4d0;
  undefined8 uStack_4c8;
  undefined8 local_4c0;
  ulonglong local_4b8;
  undefined8 *******local_4b0;
  undefined8 uStack_4a8;
  undefined8 local_4a0;
  ulonglong local_498;
  undefined8 *******local_490;
  undefined8 uStack_488;
  undefined8 local_480;
  ulonglong local_478;
  undefined8 *******local_470;
  undefined8 uStack_468;
  undefined8 local_460;
  ulonglong local_458;
  undefined8 *******local_450;
  undefined8 uStack_448;
  undefined8 local_440;
  ulonglong local_438;
  undefined8 *******local_430;
  undefined8 uStack_428;
  undefined8 local_420;
  ulonglong local_418;
  undefined8 *******local_410;
  undefined8 uStack_408;
  undefined8 local_400;
  ulonglong local_3f8;
  undefined8 *******local_3f0;
  undefined8 uStack_3e8;
  undefined8 local_3e0;
  ulonglong local_3d8;
  undefined8 *******local_3d0;
  undefined8 uStack_3c8;
  undefined8 local_3c0;
  ulonglong local_3b8;
  undefined8 *******local_3b0;
  undefined8 uStack_3a8;
  undefined8 local_3a0;
  ulonglong local_398;
  undefined8 *******local_390;
  undefined8 uStack_388;
  undefined8 local_380;
  ulonglong local_378;
  undefined8 *******local_370;
  undefined8 uStack_368;
  undefined8 local_360;
  ulonglong local_358;
  undefined8 *******local_350;
  undefined8 uStack_348;
  undefined8 local_340;
  ulonglong local_338;
  undefined8 *******local_330;
  undefined8 uStack_328;
  undefined8 local_320;
  ulonglong local_318;
  undefined8 *******local_310;
  undefined8 uStack_308;
  undefined8 local_300;
  ulonglong local_2f8;
  undefined8 *******local_2f0;
  undefined8 uStack_2e8;
  undefined8 local_2e0;
  ulonglong local_2d8;
  undefined8 *******local_2d0;
  undefined8 uStack_2c8;
  undefined8 local_2c0;
  ulonglong local_2b8;
  undefined1 local_2b0 [32];
  undefined1 local_290 [32];
  undefined1 local_270 [32];
  undefined1 local_250 [32];
  undefined1 local_230 [32];
  undefined1 local_210 [32];
  undefined1 local_1f0 [32];
  undefined1 local_1d0 [32];
  undefined1 local_1b0 [32];
  undefined1 local_190 [32];
  undefined1 local_170 [32];
  undefined1 local_150 [32];
  undefined1 local_130 [32];
  undefined1 local_110 [32];
  undefined1 local_f0 [32];
  undefined1 local_d0 [32];
  undefined1 local_b0 [32];
  undefined1 local_90 [32];
  longlong local_70;
  longlong *plStack_68;
  undefined8 *******local_60;
  undefined8 uStack_58;
  longlong local_50;
  ulonglong local_48;
  undefined8 *******local_40;
  undefined8 uStack_38;
  longlong local_30;
  ulonglong local_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_838;
  if ((ulonglong)(param_2[1] - *param_2 >> 5) < 2) {
    return (ulonglong)(uint7)(param_2[1] - *param_2 >> 0xd) << 8;
  }
  local_70 = 0;
  plStack_68 = (longlong *)0x0;
  FUN_14008d250(&local_70);
  uVar8 = FUN_14008cd20(*param_2);
  *(undefined8 *)(local_70 + 0x88) = uVar8;
  lVar15 = *param_2;
  puVar12 = (undefined8 *)(lVar15 + 0x20);
  local_60 = (undefined8 *******)0x0;
  uStack_58 = 0;
  local_50 = 0;
  local_48 = 0;
  uVar8 = 2;
  if (*(ulonglong *)(lVar15 + 0x30) < 2) {
    uVar8 = *(undefined8 *)(lVar15 + 0x30);
  }
  if (7 < *(ulonglong *)(lVar15 + 0x38)) {
    puVar12 = (undefined8 *)*puVar12;
  }
  FUN_140003b50(&local_60,puVar12,uVar8);
  pppppppuVar10 = &local_60;
  if (7 < local_48) {
    pppppppuVar10 = local_60;
  }
  if (local_50 == 2) {
    psVar13 = &DAT_14038ad98;
    lVar15 = 2;
    do {
      if (*(short *)((longlong)(pppppppuVar10 + -0x280715b3) + (longlong)psVar13) != *psVar13)
      goto LAB_140084499;
      psVar13 = psVar13 + 1;
      lVar15 = lVar15 + -1;
    } while (lVar15 != 0);
    if (3 < *(ulonglong *)(*param_2 + 0x30)) {
      *(undefined4 *)(local_70 + 0x24) = 1;
      lVar15 = *param_2;
      puVar12 = (undefined8 *)(lVar15 + 0x20);
      local_7b0 = (undefined8 *******)0x0;
      uStack_7a8 = 0;
      local_7a0 = 0;
      local_798 = 0;
      if (*(ulonglong *)(lVar15 + 0x30) < 2) {
LAB_140087109:
                    /* WARNING: Subroutine does not return */
        FUN_140008620();
      }
      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      FUN_140003b50(&local_7b0,(longlong)puVar12 + 4,*(ulonglong *)(lVar15 + 0x30) != 2);
      pppppppuVar10 = &local_7b0;
      if (7 < local_798) {
        pppppppuVar10 = local_7b0;
      }
      uVar7 = FUN_14006e9d0(pppppppuVar10);
      *(undefined4 *)(local_70 + 0x38) = uVar7;
      FUN_140002a40(&local_7b0);
      lVar15 = *param_2;
      puVar12 = (undefined8 *)(lVar15 + 0x20);
      local_790 = (undefined8 *******)0x0;
      uStack_788 = 0;
      local_780 = 0;
      local_778 = 0;
      if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
        puVar12 = (undefined8 *)*puVar12;
      }
      FUN_140003b50(&local_790,(longlong)puVar12 + 6,*(ulonglong *)(lVar15 + 0x30) != 3);
      pppppppuVar10 = &local_790;
      if (7 < local_778) {
        pppppppuVar10 = local_790;
      }
      uVar7 = FUN_14006e9d0(pppppppuVar10);
      *(undefined4 *)(local_70 + 0x3c) = uVar7;
      FUN_140002a40(&local_790);
LAB_140086f9c:
      iVar3 = *(int *)(local_70 + 0x24);
      if (iVar3 != 0) {
        if (((((iVar3 == 6) && (*(int *)(local_70 + 0x28) == 5)) ||
             ((iVar3 == 5 && (*(int *)(local_70 + 0x28) == 5)))) ||
            ((iVar3 == 8 && ((*(int *)(local_70 + 0x28) == 5 || (*(int *)(local_70 + 0x28) == 6)))))
            ) || ((((iVar3 == 9 &&
                    ((*(int *)(local_70 + 0x28) == 5 || (*(int *)(local_70 + 0x28) == 6)))) ||
                   ((iVar3 == 10 && (*(int *)(local_70 + 0x28) == 5)))) ||
                  ((iVar3 == 0xc && (*(int *)(local_70 + 0x28) == 5)))))) {
          *(undefined4 *)(local_70 + 0x94) = 10;
        }
        if (*(int *)(local_70 + 0x24) == 7) {
          *(undefined4 *)(local_70 + 0x94) = 5;
        }
        *(undefined4 *)(local_70 + 0x50) = *(undefined4 *)(param_1 + 0x98);
        *(undefined4 *)(param_1 + 0x9c) = *(undefined4 *)(local_70 + 0x24);
        plVar4 = *(longlong **)(param_1 + 0x40);
        if (plVar4 == *(longlong **)(param_1 + 0x48)) {
          FUN_1400209b0(param_1 + 0x38,plVar4,&local_70);
        }
        else {
          *plVar4 = 0;
          plVar4[1] = 0;
          if (plStack_68 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_68 + 1) = (int)plStack_68[1] + 1;
            UNLOCK();
          }
          *plVar4 = local_70;
          plVar4[1] = (longlong)plStack_68;
          *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
        }
        lVar15 = 1;
        goto LAB_140087092;
      }
    }
  }
  else {
LAB_140084499:
    pppppppuVar10 = &local_60;
    if (7 < local_48) {
      pppppppuVar10 = local_60;
    }
    if (local_50 == 2) {
      psVar13 = &DAT_14038ada0;
      lVar15 = 2;
      do {
        if (*(short *)((longlong)(pppppppuVar10 + -0x280715b4) + (longlong)psVar13) != *psVar13)
        goto LAB_1400846d3;
        psVar13 = psVar13 + 1;
        lVar15 = lVar15 + -1;
      } while (lVar15 != 0);
      if (4 < *(ulonglong *)(*param_2 + 0x30)) {
        *(undefined4 *)(local_70 + 0x24) = 2;
        lVar15 = *param_2;
        puVar12 = (undefined8 *)(lVar15 + 0x20);
        local_770 = (undefined8 *******)0x0;
        uStack_768 = 0;
        local_760 = 0;
        local_758 = 0;
        if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        FUN_140003b50(&local_770,(longlong)puVar12 + 4,*(ulonglong *)(lVar15 + 0x30) != 2);
        pppppppuVar10 = &local_770;
        if (7 < local_758) {
          pppppppuVar10 = local_770;
        }
        uVar7 = FUN_14006e9d0(pppppppuVar10);
        *(undefined4 *)(local_70 + 0x38) = uVar7;
        FUN_140002a40(&local_770);
        lVar15 = *param_2;
        puVar12 = (undefined8 *)(lVar15 + 0x20);
        local_750 = (undefined8 *******)0x0;
        uStack_748 = 0;
        local_740 = 0;
        local_738 = 0;
        if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        FUN_140003b50(&local_750,(longlong)puVar12 + 6,*(ulonglong *)(lVar15 + 0x30) != 3);
        pppppppuVar10 = &local_750;
        if (7 < local_738) {
          pppppppuVar10 = local_750;
        }
        uVar7 = FUN_14006e9d0(pppppppuVar10);
        *(undefined4 *)(local_70 + 0x3c) = uVar7;
        FUN_140002a40(&local_750);
        lVar15 = *param_2;
        puVar12 = (undefined8 *)(lVar15 + 0x20);
        if (*(ulonglong *)(lVar15 + 0x30) < 5) goto LAB_140087109;
        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
          puVar12 = (undefined8 *)*puVar12;
        }
        switch(*(undefined2 *)(puVar12 + 1)) {
        case 0x41:
          *(undefined4 *)(local_70 + 0x2c) = 0xb;
          break;
        default:
          *(undefined4 *)(local_70 + 0x2c) = 2;
          break;
        case 0x43:
          *(undefined4 *)(local_70 + 0x2c) = 4;
          break;
        case 0x44:
          *(undefined4 *)(local_70 + 0x2c) = 3;
          break;
        case 0x49:
          *(undefined4 *)(local_70 + 0x2c) = 0xd;
          break;
        case 0x4c:
LAB_14008467b:
          *(undefined4 *)(local_70 + 0x2c) = 5;
          break;
        case 0x4f:
          *(undefined4 *)(local_70 + 0x2c) = 0xe;
          break;
        case 0x52:
          *(undefined4 *)(local_70 + 0x2c) = 6;
          break;
        case 0x57:
          *(undefined4 *)(local_70 + 0x2c) = 0xc;
        }
        goto LAB_140086f9c;
      }
    }
    else {
LAB_1400846d3:
      pppppppuVar10 = &local_60;
      if (7 < local_48) {
        pppppppuVar10 = local_60;
      }
      if (local_50 == 2) {
        psVar13 = &DAT_14038ada8;
        lVar15 = 2;
        do {
          if (*(short *)((longlong)psVar13 + (longlong)(pppppppuVar10 + -0x280715b5)) != *psVar13)
          goto LAB_14008485c;
          psVar13 = psVar13 + 1;
          lVar15 = lVar15 + -1;
        } while (lVar15 != 0);
        if (4 < *(ulonglong *)(*param_2 + 0x30)) {
          *(undefined4 *)(local_70 + 0x24) = 3;
          lVar15 = *param_2;
          puVar12 = (undefined8 *)(lVar15 + 0x20);
          local_730 = (undefined8 *******)0x0;
          uStack_728 = 0;
          local_720 = 0;
          local_718 = 0;
          if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          FUN_140003b50(&local_730,(longlong)puVar12 + 4,*(ulonglong *)(lVar15 + 0x30) != 2);
          pppppppuVar10 = &local_730;
          if (7 < local_718) {
            pppppppuVar10 = local_730;
          }
          uVar7 = FUN_14006e9d0(pppppppuVar10);
          *(undefined4 *)(local_70 + 0x38) = uVar7;
          FUN_140002a40(&local_730);
          lVar15 = *param_2;
          puVar12 = (undefined8 *)(lVar15 + 0x20);
          local_710 = (undefined8 *******)0x0;
          uStack_708 = 0;
          local_700 = 0;
          local_6f8 = 0;
          if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          FUN_140003b50(&local_710,(longlong)puVar12 + 6,*(ulonglong *)(lVar15 + 0x30) != 3);
          pppppppuVar10 = &local_710;
          if (7 < local_6f8) {
            pppppppuVar10 = local_710;
          }
          uVar7 = FUN_14006e9d0(pppppppuVar10);
          *(undefined4 *)(local_70 + 0x3c) = uVar7;
          FUN_140002a40(&local_710);
          lVar15 = *param_2;
          puVar12 = (undefined8 *)(lVar15 + 0x20);
          if (*(ulonglong *)(lVar15 + 0x30) < 5) goto LAB_140087109;
          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
            puVar12 = (undefined8 *)*puVar12;
          }
          if (*(short *)(puVar12 + 1) == 0x4c) goto LAB_14008467b;
          uVar7 = 6;
          if (*(short *)(puVar12 + 1) != 0x52) {
            uVar7 = 1;
          }
          *(undefined4 *)(local_70 + 0x2c) = uVar7;
          goto LAB_140086f9c;
        }
      }
      else {
LAB_14008485c:
        pppppppuVar10 = &local_60;
        if (7 < local_48) {
          pppppppuVar10 = local_60;
        }
        if (local_50 == 2) {
          psVar13 = &DAT_14038adb0;
          lVar15 = 2;
          do {
            if (*(short *)((longlong)(pppppppuVar10 + -0x280715b6) + (longlong)psVar13) != *psVar13)
            goto LAB_1400849b2;
            psVar13 = psVar13 + 1;
            lVar15 = lVar15 + -1;
          } while (lVar15 != 0);
          if (3 < *(ulonglong *)(*param_2 + 0x30)) {
            *(undefined4 *)(local_70 + 0x24) = 4;
            lVar15 = *param_2;
            puVar12 = (undefined8 *)(lVar15 + 0x20);
            local_6f0 = (undefined8 *******)0x0;
            uStack_6e8 = 0;
            local_6e0 = 0;
            local_6d8 = 0;
            if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
              puVar12 = (undefined8 *)*puVar12;
            }
            FUN_140003b50(&local_6f0,(longlong)puVar12 + 4,*(ulonglong *)(lVar15 + 0x30) != 2);
            pppppppuVar10 = &local_6f0;
            if (7 < local_6d8) {
              pppppppuVar10 = local_6f0;
            }
            uVar7 = FUN_14006e9d0(pppppppuVar10);
            *(undefined4 *)(local_70 + 0x38) = uVar7;
            FUN_140002a40(&local_6f0);
            lVar15 = *param_2;
            puVar12 = (undefined8 *)(lVar15 + 0x20);
            local_6d0 = (undefined8 *******)0x0;
            uStack_6c8 = 0;
            local_6c0 = 0;
            local_6b8 = 0;
            if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
              puVar12 = (undefined8 *)*puVar12;
            }
            FUN_140003b50(&local_6d0,(longlong)puVar12 + 6,*(ulonglong *)(lVar15 + 0x30) != 3);
            pppppppuVar10 = &local_6d0;
            if (7 < local_6b8) {
              pppppppuVar10 = local_6d0;
            }
            uVar7 = FUN_14006e9d0(pppppppuVar10);
            *(undefined4 *)(local_70 + 0x3c) = uVar7;
            FUN_140002a40(&local_6d0);
            goto LAB_140086f9c;
          }
        }
        else {
LAB_1400849b2:
          pppppppuVar10 = &local_60;
          if (7 < local_48) {
            pppppppuVar10 = local_60;
          }
          if (local_50 == 2) {
            psVar13 = &DAT_14038ade0;
            lVar15 = 2;
            do {
              if (*(short *)((longlong)(pppppppuVar10 + -0x280715bc) + (longlong)psVar13) !=
                  *psVar13) goto LAB_140084b60;
              psVar13 = psVar13 + 1;
              lVar15 = lVar15 + -1;
            } while (lVar15 != 0);
            if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
               (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
              *(undefined4 *)(local_70 + 0x24) = 5;
              *(undefined4 *)(local_70 + 0x28) = 1;
              lVar15 = *param_2;
              puVar12 = (undefined8 *)(lVar15 + 0x20);
              local_6b0 = (undefined8 *******)0x0;
              uStack_6a8 = 0;
              local_6a0 = 0;
              local_698 = 0;
              if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                puVar12 = (undefined8 *)*puVar12;
              }
              FUN_140003b50(&local_6b0,(longlong)puVar12 + 4,*(ulonglong *)(lVar15 + 0x30) != 2);
              pppppppuVar10 = &local_6b0;
              if (7 < local_698) {
                pppppppuVar10 = local_6b0;
              }
              uVar7 = FUN_14006e9d0(pppppppuVar10);
              *(undefined4 *)(local_70 + 0x38) = uVar7;
              FUN_140002a40(&local_6b0);
              lVar15 = *param_2;
              puVar12 = (undefined8 *)(lVar15 + 0x20);
              local_690 = (undefined8 *******)0x0;
              uStack_688 = 0;
              local_680 = 0;
              local_678 = 0;
              if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                puVar12 = (undefined8 *)*puVar12;
              }
              FUN_140003b50(&local_690,(longlong)puVar12 + 6,*(ulonglong *)(lVar15 + 0x30) != 3);
              pppppppuVar10 = &local_690;
              if (7 < local_678) {
                pppppppuVar10 = local_690;
              }
              uVar7 = FUN_14006e9d0(pppppppuVar10);
              *(undefined4 *)(local_70 + 0x3c) = uVar7;
              pppppppuVar10 = &local_690;
              goto LAB_140084b41;
            }
          }
          else {
LAB_140084b60:
            pppppppuVar10 = &local_60;
            if (7 < local_48) {
              pppppppuVar10 = local_60;
            }
            if (local_50 == 2) {
              psVar13 = &DAT_14038ade8;
              lVar15 = 2;
              do {
                if (*(short *)((longlong)(pppppppuVar10 + -0x280715bd) + (longlong)psVar13) !=
                    *psVar13) goto LAB_140084be8;
                psVar13 = psVar13 + 1;
                lVar15 = lVar15 + -1;
              } while (lVar15 != 0);
              if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                 (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                *(undefined4 *)(local_70 + 0x24) = 5;
                *(undefined4 *)(local_70 + 0x28) = 5;
                goto LAB_140084b46;
              }
            }
            else {
LAB_140084be8:
              pppppppuVar10 = &local_60;
              if (7 < local_48) {
                pppppppuVar10 = local_60;
              }
              if (local_50 == 2) {
                psVar13 = &DAT_14038adb8;
                lVar15 = 2;
                do {
                  if (*(short *)((longlong)(pppppppuVar10 + -0x280715b7) + (longlong)psVar13) !=
                      *psVar13) goto LAB_140084d86;
                  psVar13 = psVar13 + 1;
                  lVar15 = lVar15 + -1;
                } while (lVar15 != 0);
                if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                   (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                  *(undefined4 *)(local_70 + 0x24) = 6;
                  *(undefined4 *)(local_70 + 0x28) = 1;
                  lVar15 = *param_2;
                  puVar12 = (undefined8 *)(lVar15 + 0x20);
                  local_670 = (undefined8 *******)0x0;
                  uStack_668 = 0;
                  local_660 = 0;
                  local_658 = 0;
                  if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                  if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
                  FUN_140003b50(&local_670,(longlong)puVar12 + 4,*(ulonglong *)(lVar15 + 0x30) != 2)
                  ;
                  pppppppuVar10 = &local_670;
                  if (7 < local_658) {
                    pppppppuVar10 = local_670;
                  }
                  uVar7 = FUN_14006e9d0(pppppppuVar10);
                  *(undefined4 *)(local_70 + 0x38) = uVar7;
                  FUN_140002a40(&local_670);
                  lVar15 = *param_2;
                  puVar12 = (undefined8 *)(lVar15 + 0x20);
                  local_650 = (undefined8 *******)0x0;
                  uStack_648 = 0;
                  local_640 = 0;
                  local_638 = 0;
                  if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                  if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
                  FUN_140003b50(&local_650,(longlong)puVar12 + 6,*(ulonglong *)(lVar15 + 0x30) != 3)
                  ;
                  pppppppuVar10 = &local_650;
                  if (7 < local_638) {
                    pppppppuVar10 = local_650;
                  }
                  uVar7 = FUN_14006e9d0(pppppppuVar10);
                  *(undefined4 *)(local_70 + 0x3c) = uVar7;
                  pppppppuVar10 = &local_650;
LAB_140084b41:
                  FUN_140002a40(pppppppuVar10);
LAB_140084b46:
                  puVar12 = (undefined8 *)(*param_2 + 0x40);
                  if (7 < *(ulonglong *)(*param_2 + 0x58)) {
                    puVar12 = (undefined8 *)*puVar12;
                  }
LAB_140086f8a:
                  uVar7 = FUN_1402a8c84(puVar12);
                  *(undefined4 *)(local_70 + 0x98) = uVar7;
                  goto LAB_140086f9c;
                }
              }
              else {
LAB_140084d86:
                pppppppuVar10 = &local_60;
                if (7 < local_48) {
                  pppppppuVar10 = local_60;
                }
                if (local_50 == 2) {
                  psVar13 = &DAT_14038adc0;
                  lVar15 = 2;
                  do {
                    if (*(short *)((longlong)(pppppppuVar10 + -0x280715b8) + (longlong)psVar13) !=
                        *psVar13) goto LAB_140084f1b;
                    psVar13 = psVar13 + 1;
                    lVar15 = lVar15 + -1;
                  } while (lVar15 != 0);
                  if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                     (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                    *(undefined4 *)(local_70 + 0x24) = 6;
                    *(undefined4 *)(local_70 + 0x28) = 2;
                    lVar15 = *param_2;
                    puVar12 = (undefined8 *)(lVar15 + 0x20);
                    local_630 = (undefined8 *******)0x0;
                    uStack_628 = 0;
                    local_620 = 0;
                    local_618 = 0;
                    if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                    if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                      puVar12 = (undefined8 *)*puVar12;
                    }
                    FUN_140003b50(&local_630,(longlong)puVar12 + 4,
                                  *(ulonglong *)(lVar15 + 0x30) != 2);
                    pppppppuVar10 = &local_630;
                    if (7 < local_618) {
                      pppppppuVar10 = local_630;
                    }
                    uVar7 = FUN_14006e9d0(pppppppuVar10);
                    *(undefined4 *)(local_70 + 0x38) = uVar7;
                    FUN_140002a40(&local_630);
                    lVar15 = *param_2;
                    puVar12 = (undefined8 *)(lVar15 + 0x20);
                    local_610 = (undefined8 *******)0x0;
                    uStack_608 = 0;
                    local_600 = 0;
                    local_5f8 = 0;
                    if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                    if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                      puVar12 = (undefined8 *)*puVar12;
                    }
                    FUN_140003b50(&local_610,(longlong)puVar12 + 6,
                                  *(ulonglong *)(lVar15 + 0x30) != 3);
                    pppppppuVar10 = &local_610;
                    if (7 < local_5f8) {
                      pppppppuVar10 = local_610;
                    }
                    uVar7 = FUN_14006e9d0(pppppppuVar10);
                    *(undefined4 *)(local_70 + 0x3c) = uVar7;
                    pppppppuVar10 = &local_610;
                    goto LAB_140084b41;
                  }
                }
                else {
LAB_140084f1b:
                  pppppppuVar10 = &local_60;
                  if (7 < local_48) {
                    pppppppuVar10 = local_60;
                  }
                  if (local_50 == 2) {
                    psVar13 = &DAT_14038add0;
                    lVar15 = 2;
                    do {
                      if (*(short *)((longlong)(pppppppuVar10 + -0x280715ba) + (longlong)psVar13) !=
                          *psVar13) goto LAB_1400850ba;
                      psVar13 = psVar13 + 1;
                      lVar15 = lVar15 + -1;
                    } while (lVar15 != 0);
                    if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                       (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                      *(undefined4 *)(local_70 + 0x24) = 6;
                      *(undefined4 *)(local_70 + 0x28) = 3;
                      lVar15 = *param_2;
                      puVar12 = (undefined8 *)(lVar15 + 0x20);
                      local_5f0 = (undefined8 *******)0x0;
                      uStack_5e8 = 0;
                      local_5e0 = 0;
                      local_5d8 = 0;
                      if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                        puVar12 = (undefined8 *)*puVar12;
                      }
                      FUN_140003b50(&local_5f0,(longlong)puVar12 + 4,
                                    *(ulonglong *)(lVar15 + 0x30) != 2);
                      pppppppuVar10 = &local_5f0;
                      if (7 < local_5d8) {
                        pppppppuVar10 = local_5f0;
                      }
                      uVar7 = FUN_14006e9d0(pppppppuVar10);
                      *(undefined4 *)(local_70 + 0x38) = uVar7;
                      FUN_140002a40(&local_5f0);
                      lVar15 = *param_2;
                      puVar12 = (undefined8 *)(lVar15 + 0x20);
                      local_5d0 = (undefined8 *******)0x0;
                      uStack_5c8 = 0;
                      local_5c0 = 0;
                      local_5b8 = 0;
                      if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                        puVar12 = (undefined8 *)*puVar12;
                      }
                      FUN_140003b50(&local_5d0,(longlong)puVar12 + 6,
                                    *(ulonglong *)(lVar15 + 0x30) != 3);
                      pppppppuVar10 = &local_5d0;
                      if (7 < local_5b8) {
                        pppppppuVar10 = local_5d0;
                      }
                      uVar7 = FUN_14006e9d0(pppppppuVar10);
                      *(undefined4 *)(local_70 + 0x3c) = uVar7;
                      pppppppuVar10 = &local_5d0;
                      goto LAB_140084b41;
                    }
                  }
                  else {
LAB_1400850ba:
                    pppppppuVar10 = &local_60;
                    if (7 < local_48) {
                      pppppppuVar10 = local_60;
                    }
                    if (local_50 == 2) {
                      psVar13 = &DAT_14038add8;
                      lVar15 = 2;
                      do {
                        if (*(short *)((longlong)(pppppppuVar10 + -0x280715bb) + (longlong)psVar13)
                            != *psVar13) goto LAB_14008525a;
                        psVar13 = psVar13 + 1;
                        lVar15 = lVar15 + -1;
                      } while (lVar15 != 0);
                      if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                         (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                        *(undefined4 *)(local_70 + 0x24) = 6;
                        *(undefined4 *)(local_70 + 0x28) = 4;
                        lVar15 = *param_2;
                        puVar12 = (undefined8 *)(lVar15 + 0x20);
                        local_5b0 = (undefined8 *******)0x0;
                        uStack_5a8 = 0;
                        local_5a0 = 0;
                        local_598 = 0;
                        if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                          puVar12 = (undefined8 *)*puVar12;
                        }
                        FUN_140003b50(&local_5b0,(longlong)puVar12 + 4,
                                      *(ulonglong *)(lVar15 + 0x30) != 2);
                        pppppppuVar10 = &local_5b0;
                        if (7 < local_598) {
                          pppppppuVar10 = local_5b0;
                        }
                        uVar7 = FUN_14006e9d0(pppppppuVar10);
                        *(undefined4 *)(local_70 + 0x38) = uVar7;
                        FUN_140002a40(&local_5b0);
                        lVar15 = *param_2;
                        puVar12 = (undefined8 *)(lVar15 + 0x20);
                        local_590 = (undefined8 *******)0x0;
                        uStack_588 = 0;
                        local_580 = 0;
                        local_578 = 0;
                        if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                          puVar12 = (undefined8 *)*puVar12;
                        }
                        FUN_140003b50(&local_590,(longlong)puVar12 + 6,
                                      *(ulonglong *)(lVar15 + 0x30) != 3);
                        pppppppuVar10 = &local_590;
                        if (7 < local_578) {
                          pppppppuVar10 = local_590;
                        }
                        uVar7 = FUN_14006e9d0(pppppppuVar10);
                        *(undefined4 *)(local_70 + 0x3c) = uVar7;
                        pppppppuVar10 = &local_590;
                        goto LAB_140084b41;
                      }
                    }
                    else {
LAB_14008525a:
                      pppppppuVar10 = &local_60;
                      if (7 < local_48) {
                        pppppppuVar10 = local_60;
                      }
                      if (local_50 == 2) {
                        psVar13 = &DAT_14038adc8;
                        lVar15 = 2;
                        do {
                          if (*(short *)((longlong)(pppppppuVar10 + -0x280715b9) + (longlong)psVar13
                                        ) != *psVar13) goto LAB_1400853fa;
                          psVar13 = psVar13 + 1;
                          lVar15 = lVar15 + -1;
                        } while (lVar15 != 0);
                        if ((3 < *(ulonglong *)(*param_2 + 0x30)) &&
                           (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                          *(undefined4 *)(local_70 + 0x24) = 6;
                          *(undefined4 *)(local_70 + 0x28) = 5;
                          lVar15 = *param_2;
                          puVar12 = (undefined8 *)(lVar15 + 0x20);
                          local_570 = (undefined8 *******)0x0;
                          uStack_568 = 0;
                          local_560 = 0;
                          local_558 = 0;
                          if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                            puVar12 = (undefined8 *)*puVar12;
                          }
                          FUN_140003b50(&local_570,(longlong)puVar12 + 4,
                                        *(ulonglong *)(lVar15 + 0x30) != 2);
                          pppppppuVar10 = &local_570;
                          if (7 < local_558) {
                            pppppppuVar10 = local_570;
                          }
                          uVar7 = FUN_14006e9d0(pppppppuVar10);
                          *(undefined4 *)(local_70 + 0x38) = uVar7;
                          FUN_140002a40(&local_570);
                          lVar15 = *param_2;
                          puVar12 = (undefined8 *)(lVar15 + 0x20);
                          local_550 = (undefined8 *******)0x0;
                          uStack_548 = 0;
                          local_540 = 0;
                          local_538 = 0;
                          if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                            puVar12 = (undefined8 *)*puVar12;
                          }
                          FUN_140003b50(&local_550,(longlong)puVar12 + 6,
                                        *(ulonglong *)(lVar15 + 0x30) != 3);
                          pppppppuVar10 = &local_550;
                          if (7 < local_538) {
                            pppppppuVar10 = local_550;
                          }
                          uVar7 = FUN_14006e9d0(pppppppuVar10);
                          *(undefined4 *)(local_70 + 0x3c) = uVar7;
                          pppppppuVar10 = &local_550;
                          goto LAB_140084b41;
                        }
                      }
                      else {
LAB_1400853fa:
                        pppppppuVar10 = &local_60;
                        if (7 < local_48) {
                          pppppppuVar10 = local_60;
                        }
                        if (local_50 == 2) {
                          psVar13 = &DAT_14038adf0;
                          lVar15 = 2;
                          do {
                            if (*(short *)((longlong)(pppppppuVar10 + -0x280715be) +
                                          (longlong)psVar13) != *psVar13) goto LAB_1400857f0;
                            psVar13 = psVar13 + 1;
                            lVar15 = lVar15 + -1;
                          } while (lVar15 != 0);
                          if (6 < *(ulonglong *)(*param_2 + 0x30)) {
                            *(undefined4 *)(local_70 + 0x24) = 7;
                            lVar15 = *param_2;
                            puVar12 = (undefined8 *)(lVar15 + 0x20);
                            local_530 = (undefined8 *******)0x0;
                            uStack_528 = 0;
                            local_520 = 0;
                            local_518 = 0;
                            if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                              puVar12 = (undefined8 *)*puVar12;
                            }
                            FUN_140003b50(&local_530,(longlong)puVar12 + 4,
                                          *(ulonglong *)(lVar15 + 0x30) != 2);
                            pppppppuVar10 = &local_530;
                            if (7 < local_518) {
                              pppppppuVar10 = local_530;
                            }
                            uVar7 = FUN_14006e9d0(pppppppuVar10);
                            *(undefined4 *)(local_70 + 0x38) = uVar7;
                            FUN_140002a40(&local_530);
                            lVar15 = *param_2;
                            puVar12 = (undefined8 *)(lVar15 + 0x20);
                            local_510 = (undefined8 *******)0x0;
                            uStack_508 = 0;
                            local_500 = 0;
                            local_4f8 = 0;
                            if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                              puVar12 = (undefined8 *)*puVar12;
                            }
                            FUN_140003b50(&local_510,(longlong)puVar12 + 6,
                                          *(ulonglong *)(lVar15 + 0x30) != 3);
                            pppppppuVar10 = &local_510;
                            if (7 < local_4f8) {
                              pppppppuVar10 = local_510;
                            }
                            uVar7 = FUN_14006e9d0(pppppppuVar10);
                            *(undefined4 *)(local_70 + 0x3c) = uVar7;
                            FUN_140002a40(&local_510);
                            *(undefined4 *)(local_70 + 0x90) = *(undefined4 *)(param_1 + 0x9c);
                            if (*(int *)(local_70 + 0x90) - 1U < 6) {
                              lVar15 = *param_2;
                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                              local_40 = (undefined8 *******)0x0;
                              uStack_38 = 0;
                              local_30 = 0;
                              local_28 = 0;
                              if (*(ulonglong *)(lVar15 + 0x30) < 4) goto LAB_140087109;
                              uVar9 = *(ulonglong *)(lVar15 + 0x30) - 4;
                              uVar14 = 2;
                              if (uVar9 < 2) {
                                uVar14 = uVar9;
                              }
                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_40,puVar12 + 1,uVar14);
                              pppppppuVar10 = &local_40;
                              if (7 < local_28) {
                                pppppppuVar10 = local_40;
                              }
                              if (local_30 == 2) {
                                psVar13 = &DAT_14038ac5c;
                                lVar15 = 2;
                                do {
                                  if (*(short *)((longlong)pppppppuVar10 + -0x14038ac5c +
                                                (longlong)psVar13) != *psVar13) goto LAB_140085667;
                                  psVar13 = psVar13 + 1;
                                  lVar15 = lVar15 + -1;
                                } while (lVar15 != 0);
                                *(undefined4 *)(local_70 + 0x2c) = 3;
                              }
                              else {
LAB_140085667:
                                pppppppuVar10 = &local_40;
                                if (7 < local_28) {
                                  pppppppuVar10 = local_40;
                                }
                                if (local_30 == 2) {
                                  psVar13 = &DAT_1403513f8;
                                  lVar15 = 2;
                                  do {
                                    if (*(short *)((longlong)(pppppppuVar10 + -0x2806a27f) +
                                                  (longlong)psVar13) != *psVar13)
                                    goto LAB_1400856b7;
                                    psVar13 = psVar13 + 1;
                                    lVar15 = lVar15 + -1;
                                  } while (lVar15 != 0);
                                  *(undefined4 *)(local_70 + 0x2c) = 7;
                                }
                                else {
LAB_1400856b7:
                                  pppppppuVar10 = &local_40;
                                  if (7 < local_28) {
                                    pppppppuVar10 = local_40;
                                  }
                                  if (local_30 == 2) {
                                    psVar13 = &DAT_140351400;
                                    lVar15 = 2;
                                    do {
                                      if (*(short *)((longlong)(pppppppuVar10 + -0x2806a280) +
                                                    (longlong)psVar13) != *psVar13)
                                      goto LAB_140085707;
                                      psVar13 = psVar13 + 1;
                                      lVar15 = lVar15 + -1;
                                    } while (lVar15 != 0);
                                    *(undefined4 *)(local_70 + 0x2c) = 8;
                                  }
                                  else {
LAB_140085707:
                                    pppppppuVar10 = &local_40;
                                    if (7 < local_28) {
                                      pppppppuVar10 = local_40;
                                    }
                                    if (local_30 == 2) {
                                      psVar13 = &DAT_140351408;
                                      lVar15 = 2;
                                      do {
                                        if (*(short *)((longlong)(pppppppuVar10 + -0x2806a281) +
                                                      (longlong)psVar13) != *psVar13)
                                        goto LAB_140085754;
                                        psVar13 = psVar13 + 1;
                                        lVar15 = lVar15 + -1;
                                      } while (lVar15 != 0);
                                      *(undefined4 *)(local_70 + 0x2c) = 9;
                                    }
                                    else {
LAB_140085754:
                                      pppppppuVar10 = &local_40;
                                      if (7 < local_28) {
                                        pppppppuVar10 = local_40;
                                      }
                                      if (local_30 == 2) {
                                        psVar13 = &DAT_140351410;
                                        lVar15 = 2;
                                        do {
                                          if (*(short *)((longlong)(pppppppuVar10 + -0x2806a282) +
                                                        (longlong)psVar13) != *psVar13)
                                          goto LAB_1400857a4;
                                          psVar13 = psVar13 + 1;
                                          lVar15 = lVar15 + -1;
                                        } while (lVar15 != 0);
                                        *(undefined4 *)(local_70 + 0x2c) = 10;
                                      }
                                      else {
LAB_1400857a4:
                                        *(undefined4 *)(local_70 + 0x2c) = 2;
                                      }
                                    }
                                  }
                                }
                              }
                              lVar15 = *param_2;
                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                              if (*(ulonglong *)(lVar15 + 0x30) < 7) {
                    /* WARNING: Subroutine does not return */
                                FUN_140008620();
                              }
                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              if (*(short *)((longlong)puVar12 + 0xc) == 0x49) {
                                *(undefined4 *)(local_70 + 0x30) = 1;
                              }
                              FUN_140002a40(&local_40);
                              goto LAB_140086f9c;
                            }
                          }
                        }
                        else {
LAB_1400857f0:
                          pppppppuVar10 = &local_60;
                          if (7 < local_48) {
                            pppppppuVar10 = local_60;
                          }
                          if (local_50 == 2) {
                            psVar13 = &DAT_14038adf8;
                            lVar15 = 2;
                            do {
                              if (*(short *)((longlong)(pppppppuVar10 + -0x280715bf) +
                                            (longlong)psVar13) != *psVar13) goto LAB_140085a0d;
                              psVar13 = psVar13 + 1;
                              lVar15 = lVar15 + -1;
                            } while (lVar15 != 0);
                            if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                               (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                              *(undefined4 *)(local_70 + 0x24) = 8;
                              *(undefined4 *)(local_70 + 0x28) = 1;
                              lVar15 = *param_2;
                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                              local_4f0 = (undefined8 *******)0x0;
                              uStack_4e8 = 0;
                              local_4e0 = 0;
                              local_4d8 = 0;
                              if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_4f0,(longlong)puVar12 + 4,
                                            *(ulonglong *)(lVar15 + 0x30) != 2);
                              pppppppuVar10 = &local_4f0;
                              if (7 < local_4d8) {
                                pppppppuVar10 = local_4f0;
                              }
                              uVar7 = FUN_14006e9d0(pppppppuVar10);
                              *(undefined4 *)(local_70 + 0x38) = uVar7;
                              FUN_140002a40(&local_4f0);
                              lVar15 = *param_2;
                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                              local_4d0 = (undefined8 *******)0x0;
                              uStack_4c8 = 0;
                              local_4c0 = 0;
                              local_4b8 = 0;
                              if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_4d0,(longlong)puVar12 + 6,
                                            *(ulonglong *)(lVar15 + 0x30) != 3);
                              pppppppuVar10 = &local_4d0;
                              if (7 < local_4b8) {
                                pppppppuVar10 = local_4d0;
                              }
                              uVar7 = FUN_14006e9d0(pppppppuVar10);
                              *(undefined4 *)(local_70 + 0x3c) = uVar7;
                              FUN_140002a40(&local_4d0);
                              lVar15 = *param_2;
                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                              local_4b0 = (undefined8 *******)0x0;
                              uStack_4a8 = 0;
                              local_4a0 = 0;
                              local_498 = 0;
                              if (*(ulonglong *)(lVar15 + 0x30) < 4) goto LAB_140087109;
                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                puVar12 = (undefined8 *)*puVar12;
                              }
                              FUN_140003b50(&local_4b0,puVar12 + 1,
                                            *(ulonglong *)(lVar15 + 0x30) != 4);
                              pppppppuVar10 = &local_4b0;
                              if (7 < local_498) {
                                pppppppuVar10 = local_4b0;
                              }
                              uVar7 = FUN_14006e9d0(pppppppuVar10);
                              *(undefined4 *)(local_70 + 0x40) = uVar7;
                              pppppppuVar10 = &local_4b0;
                              goto LAB_140084b41;
                            }
                          }
                          else {
LAB_140085a0d:
                            pppppppuVar10 = &local_60;
                            if (7 < local_48) {
                              pppppppuVar10 = local_60;
                            }
                            if (local_50 == 2) {
                              psVar13 = &DAT_14038ae60;
                              lVar15 = 2;
                              do {
                                if (*(short *)((longlong)psVar13 +
                                              (longlong)(pppppppuVar10 + -0x280715cc)) != *psVar13)
                                goto LAB_140085a8c;
                                psVar13 = psVar13 + 1;
                                lVar15 = lVar15 + -1;
                              } while (lVar15 != 0);
                              if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                 (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                *(undefined4 *)(local_70 + 0x24) = 8;
                                *(undefined4 *)(local_70 + 0x28) = 2;
                                goto LAB_140084b46;
                              }
                            }
                            else {
LAB_140085a8c:
                              pppppppuVar10 = &local_60;
                              if (7 < local_48) {
                                pppppppuVar10 = local_60;
                              }
                              if (local_50 == 2) {
                                psVar13 = &DAT_14038ae08;
                                lVar15 = 2;
                                do {
                                  if (*(short *)((longlong)psVar13 +
                                                (longlong)(pppppppuVar10 + -0x280715c1)) != *psVar13
                                     ) goto LAB_140085b0b;
                                  psVar13 = psVar13 + 1;
                                  lVar15 = lVar15 + -1;
                                } while (lVar15 != 0);
                                if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                   (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                  *(undefined4 *)(local_70 + 0x24) = 8;
                                  *(undefined4 *)(local_70 + 0x28) = 5;
                                  goto LAB_140084b46;
                                }
                              }
                              else {
LAB_140085b0b:
                                pppppppuVar10 = &local_60;
                                if (7 < local_48) {
                                  pppppppuVar10 = local_60;
                                }
                                if (local_50 == 2) {
                                  psVar13 = &DAT_14038ae10;
                                  lVar15 = 2;
                                  do {
                                    if (*(short *)((longlong)psVar13 +
                                                  (longlong)(pppppppuVar10 + -0x280715c2)) !=
                                        *psVar13) goto LAB_140085b8a;
                                    psVar13 = psVar13 + 1;
                                    lVar15 = lVar15 + -1;
                                  } while (lVar15 != 0);
                                  if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                     (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                    *(undefined4 *)(local_70 + 0x24) = 8;
                                    *(undefined4 *)(local_70 + 0x28) = 6;
                                    goto LAB_140084b46;
                                  }
                                }
                                else {
LAB_140085b8a:
                                  pppppppuVar10 = &local_60;
                                  if (7 < local_48) {
                                    pppppppuVar10 = local_60;
                                  }
                                  if (local_50 == 2) {
                                    psVar13 = &DAT_14038ae18;
                                    lVar15 = 2;
                                    do {
                                      if (*(short *)((longlong)psVar13 +
                                                    (longlong)(pppppppuVar10 + -0x280715c3)) !=
                                          *psVar13) goto LAB_140085dad;
                                      psVar13 = psVar13 + 1;
                                      lVar15 = lVar15 + -1;
                                    } while (lVar15 != 0);
                                    if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                       (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                      *(undefined4 *)(local_70 + 0x24) = 9;
                                      *(undefined4 *)(local_70 + 0x28) = 1;
                                      lVar15 = *param_2;
                                      puVar12 = (undefined8 *)(lVar15 + 0x20);
                                      local_490 = (undefined8 *******)0x0;
                                      uStack_488 = 0;
                                      local_480 = 0;
                                      local_478 = 0;
                                      if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                                      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                        puVar12 = (undefined8 *)*puVar12;
                                      }
                                      FUN_140003b50(&local_490,(longlong)puVar12 + 4,
                                                    *(ulonglong *)(lVar15 + 0x30) != 2);
                                      pppppppuVar10 = &local_490;
                                      if (7 < local_478) {
                                        pppppppuVar10 = local_490;
                                      }
                                      uVar7 = FUN_14006e9d0(pppppppuVar10);
                                      *(undefined4 *)(local_70 + 0x38) = uVar7;
                                      FUN_140002a40(&local_490);
                                      lVar15 = *param_2;
                                      puVar12 = (undefined8 *)(lVar15 + 0x20);
                                      local_470 = (undefined8 *******)0x0;
                                      uStack_468 = 0;
                                      local_460 = 0;
                                      local_458 = 0;
                                      if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                                      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                        puVar12 = (undefined8 *)*puVar12;
                                      }
                                      FUN_140003b50(&local_470,(longlong)puVar12 + 6,
                                                    *(ulonglong *)(lVar15 + 0x30) != 3);
                                      pppppppuVar10 = &local_470;
                                      if (7 < local_458) {
                                        pppppppuVar10 = local_470;
                                      }
                                      uVar7 = FUN_14006e9d0(pppppppuVar10);
                                      *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                      FUN_140002a40(&local_470);
                                      lVar15 = *param_2;
                                      puVar12 = (undefined8 *)(lVar15 + 0x20);
                                      local_450 = (undefined8 *******)0x0;
                                      uStack_448 = 0;
                                      local_440 = 0;
                                      local_438 = 0;
                                      if (*(ulonglong *)(lVar15 + 0x30) < 4) goto LAB_140087109;
                                      if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                        puVar12 = (undefined8 *)*puVar12;
                                      }
                                      FUN_140003b50(&local_450,puVar12 + 1,
                                                    *(ulonglong *)(lVar15 + 0x30) != 4);
                                      pppppppuVar10 = &local_450;
                                      if (7 < local_438) {
                                        pppppppuVar10 = local_450;
                                      }
                                      uVar7 = FUN_14006e9d0(pppppppuVar10);
                                      *(undefined4 *)(local_70 + 0x40) = uVar7;
                                      pppppppuVar10 = &local_450;
                                      goto LAB_140084b41;
                                    }
                                  }
                                  else {
LAB_140085dad:
                                    pppppppuVar10 = &local_60;
                                    if (7 < local_48) {
                                      pppppppuVar10 = local_60;
                                    }
                                    if (local_50 == 2) {
                                      psVar13 = &DAT_14038ae68;
                                      lVar15 = 2;
                                      do {
                                        if (*(short *)((longlong)psVar13 +
                                                      (longlong)(pppppppuVar10 + -0x280715cd)) !=
                                            *psVar13) goto LAB_140085fd1;
                                        psVar13 = psVar13 + 1;
                                        lVar15 = lVar15 + -1;
                                      } while (lVar15 != 0);
                                      if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                         (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                        *(undefined4 *)(local_70 + 0x24) = 9;
                                        *(undefined4 *)(local_70 + 0x28) = 2;
                                        lVar15 = *param_2;
                                        puVar12 = (undefined8 *)(lVar15 + 0x20);
                                        local_430 = (undefined8 *******)0x0;
                                        uStack_428 = 0;
                                        local_420 = 0;
                                        local_418 = 0;
                                        if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                                        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                          puVar12 = (undefined8 *)*puVar12;
                                        }
                                        FUN_140003b50(&local_430,(longlong)puVar12 + 4,
                                                      *(ulonglong *)(lVar15 + 0x30) != 2);
                                        pppppppuVar10 = &local_430;
                                        if (7 < local_418) {
                                          pppppppuVar10 = local_430;
                                        }
                                        uVar7 = FUN_14006e9d0(pppppppuVar10);
                                        *(undefined4 *)(local_70 + 0x38) = uVar7;
                                        FUN_140002a40(&local_430);
                                        lVar15 = *param_2;
                                        puVar12 = (undefined8 *)(lVar15 + 0x20);
                                        local_410 = (undefined8 *******)0x0;
                                        uStack_408 = 0;
                                        local_400 = 0;
                                        local_3f8 = 0;
                                        if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                                        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                          puVar12 = (undefined8 *)*puVar12;
                                        }
                                        FUN_140003b50(&local_410,(longlong)puVar12 + 6,
                                                      *(ulonglong *)(lVar15 + 0x30) != 3);
                                        pppppppuVar10 = &local_410;
                                        if (7 < local_3f8) {
                                          pppppppuVar10 = local_410;
                                        }
                                        uVar7 = FUN_14006e9d0(pppppppuVar10);
                                        *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                        FUN_140002a40(&local_410);
                                        lVar15 = *param_2;
                                        puVar12 = (undefined8 *)(lVar15 + 0x20);
                                        local_3f0 = (undefined8 *******)0x0;
                                        uStack_3e8 = 0;
                                        local_3e0 = 0;
                                        local_3d8 = 0;
                                        if (*(ulonglong *)(lVar15 + 0x30) < 4) goto LAB_140087109;
                                        if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                          puVar12 = (undefined8 *)*puVar12;
                                        }
                                        FUN_140003b50(&local_3f0,puVar12 + 1,
                                                      *(ulonglong *)(lVar15 + 0x30) != 4);
                                        pppppppuVar10 = &local_3f0;
                                        if (7 < local_3d8) {
                                          pppppppuVar10 = local_3f0;
                                        }
                                        uVar7 = FUN_14006e9d0(pppppppuVar10);
                                        *(undefined4 *)(local_70 + 0x40) = uVar7;
                                        pppppppuVar10 = &local_3f0;
                                        goto LAB_140084b41;
                                      }
                                    }
                                    else {
LAB_140085fd1:
                                      pppppppuVar10 = &local_60;
                                      if (7 < local_48) {
                                        pppppppuVar10 = local_60;
                                      }
                                      if (local_50 == 2) {
                                        psVar13 = &DAT_14038ae28;
                                        lVar15 = 2;
                                        do {
                                          if (*(short *)((longlong)psVar13 +
                                                        (longlong)(pppppppuVar10 + -0x280715c5)) !=
                                              *psVar13) goto LAB_1400861f1;
                                          psVar13 = psVar13 + 1;
                                          lVar15 = lVar15 + -1;
                                        } while (lVar15 != 0);
                                        if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                           (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                          *(undefined4 *)(local_70 + 0x24) = 9;
                                          *(undefined4 *)(local_70 + 0x28) = 3;
                                          lVar15 = *param_2;
                                          puVar12 = (undefined8 *)(lVar15 + 0x20);
                                          local_3d0 = (undefined8 *******)0x0;
                                          uStack_3c8 = 0;
                                          local_3c0 = 0;
                                          local_3b8 = 0;
                                          if (*(ulonglong *)(lVar15 + 0x30) < 2) goto LAB_140087109;
                                          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                            puVar12 = (undefined8 *)*puVar12;
                                          }
                                          FUN_140003b50(&local_3d0,(longlong)puVar12 + 4,
                                                        *(ulonglong *)(lVar15 + 0x30) != 2);
                                          pppppppuVar10 = &local_3d0;
                                          if (7 < local_3b8) {
                                            pppppppuVar10 = local_3d0;
                                          }
                                          uVar7 = FUN_14006e9d0(pppppppuVar10);
                                          *(undefined4 *)(local_70 + 0x38) = uVar7;
                                          FUN_140002a40(&local_3d0);
                                          lVar15 = *param_2;
                                          puVar12 = (undefined8 *)(lVar15 + 0x20);
                                          local_3b0 = (undefined8 *******)0x0;
                                          uStack_3a8 = 0;
                                          local_3a0 = 0;
                                          local_398 = 0;
                                          if (*(ulonglong *)(lVar15 + 0x30) < 3) goto LAB_140087109;
                                          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                            puVar12 = (undefined8 *)*puVar12;
                                          }
                                          FUN_140003b50(&local_3b0,(longlong)puVar12 + 6,
                                                        *(ulonglong *)(lVar15 + 0x30) != 3);
                                          pppppppuVar10 = &local_3b0;
                                          if (7 < local_398) {
                                            pppppppuVar10 = local_3b0;
                                          }
                                          uVar7 = FUN_14006e9d0(pppppppuVar10);
                                          *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                          FUN_140002a40(&local_3b0);
                                          lVar15 = *param_2;
                                          puVar12 = (undefined8 *)(lVar15 + 0x20);
                                          local_390 = (undefined8 *******)0x0;
                                          uStack_388 = 0;
                                          local_380 = 0;
                                          local_378 = 0;
                                          if (*(ulonglong *)(lVar15 + 0x30) < 4) goto LAB_140087109;
                                          if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                            puVar12 = (undefined8 *)*puVar12;
                                          }
                                          FUN_140003b50(&local_390,puVar12 + 1,
                                                        *(ulonglong *)(lVar15 + 0x30) != 4);
                                          pppppppuVar10 = &local_390;
                                          if (7 < local_378) {
                                            pppppppuVar10 = local_390;
                                          }
                                          uVar7 = FUN_14006e9d0(pppppppuVar10);
                                          *(undefined4 *)(local_70 + 0x40) = uVar7;
                                          pppppppuVar10 = &local_390;
                                          goto LAB_140084b41;
                                        }
                                      }
                                      else {
LAB_1400861f1:
                                        pppppppuVar10 = &local_60;
                                        if (7 < local_48) {
                                          pppppppuVar10 = local_60;
                                        }
                                        if (local_50 == 2) {
                                          psVar13 = &DAT_14038ae30;
                                          lVar15 = 2;
                                          do {
                                            if (*(short *)((longlong)psVar13 +
                                                          (longlong)(pppppppuVar10 + -0x280715c6))
                                                != *psVar13) goto LAB_140086411;
                                            psVar13 = psVar13 + 1;
                                            lVar15 = lVar15 + -1;
                                          } while (lVar15 != 0);
                                          if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                             (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                            *(undefined4 *)(local_70 + 0x24) = 9;
                                            *(undefined4 *)(local_70 + 0x28) = 5;
                                            lVar15 = *param_2;
                                            puVar12 = (undefined8 *)(lVar15 + 0x20);
                                            local_370 = (undefined8 *******)0x0;
                                            uStack_368 = 0;
                                            local_360 = 0;
                                            local_358 = 0;
                                            if (*(ulonglong *)(lVar15 + 0x30) < 2)
                                            goto LAB_140087109;
                                            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                              puVar12 = (undefined8 *)*puVar12;
                                            }
                                            FUN_140003b50(&local_370,(longlong)puVar12 + 4,
                                                          *(ulonglong *)(lVar15 + 0x30) != 2);
                                            pppppppuVar10 = &local_370;
                                            if (7 < local_358) {
                                              pppppppuVar10 = local_370;
                                            }
                                            uVar7 = FUN_14006e9d0(pppppppuVar10);
                                            *(undefined4 *)(local_70 + 0x38) = uVar7;
                                            FUN_140002a40(&local_370);
                                            lVar15 = *param_2;
                                            puVar12 = (undefined8 *)(lVar15 + 0x20);
                                            local_350 = (undefined8 *******)0x0;
                                            uStack_348 = 0;
                                            local_340 = 0;
                                            local_338 = 0;
                                            if (*(ulonglong *)(lVar15 + 0x30) < 3)
                                            goto LAB_140087109;
                                            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                              puVar12 = (undefined8 *)*puVar12;
                                            }
                                            FUN_140003b50(&local_350,(longlong)puVar12 + 6,
                                                          *(ulonglong *)(lVar15 + 0x30) != 3);
                                            pppppppuVar10 = &local_350;
                                            if (7 < local_338) {
                                              pppppppuVar10 = local_350;
                                            }
                                            uVar7 = FUN_14006e9d0(pppppppuVar10);
                                            *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                            FUN_140002a40(&local_350);
                                            lVar15 = *param_2;
                                            puVar12 = (undefined8 *)(lVar15 + 0x20);
                                            local_330 = (undefined8 *******)0x0;
                                            uStack_328 = 0;
                                            local_320 = 0;
                                            local_318 = 0;
                                            if (*(ulonglong *)(lVar15 + 0x30) < 4)
                                            goto LAB_140087109;
                                            if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                              puVar12 = (undefined8 *)*puVar12;
                                            }
                                            FUN_140003b50(&local_330,puVar12 + 1,
                                                          *(ulonglong *)(lVar15 + 0x30) != 4);
                                            pppppppuVar10 = &local_330;
                                            if (7 < local_318) {
                                              pppppppuVar10 = local_330;
                                            }
                                            uVar7 = FUN_14006e9d0(pppppppuVar10);
                                            *(undefined4 *)(local_70 + 0x40) = uVar7;
                                            pppppppuVar10 = &local_330;
                                            goto LAB_140084b41;
                                          }
                                        }
                                        else {
LAB_140086411:
                                          pppppppuVar10 = &local_60;
                                          if (7 < local_48) {
                                            pppppppuVar10 = local_60;
                                          }
                                          if (local_50 == 2) {
                                            psVar13 = &DAT_14038ae38;
                                            lVar15 = 2;
                                            do {
                                              if (*(short *)((longlong)psVar13 +
                                                            (longlong)(pppppppuVar10 + -0x280715c7))
                                                  != *psVar13) goto LAB_140086631;
                                              psVar13 = psVar13 + 1;
                                              lVar15 = lVar15 + -1;
                                            } while (lVar15 != 0);
                                            if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                               (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                              *(undefined4 *)(local_70 + 0x24) = 9;
                                              *(undefined4 *)(local_70 + 0x28) = 6;
                                              lVar15 = *param_2;
                                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                                              local_310 = (undefined8 *******)0x0;
                                              uStack_308 = 0;
                                              local_300 = 0;
                                              local_2f8 = 0;
                                              if (*(ulonglong *)(lVar15 + 0x30) < 2)
                                              goto LAB_140087109;
                                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                                puVar12 = (undefined8 *)*puVar12;
                                              }
                                              FUN_140003b50(&local_310,(longlong)puVar12 + 4,
                                                            *(ulonglong *)(lVar15 + 0x30) != 2);
                                              pppppppuVar10 = &local_310;
                                              if (7 < local_2f8) {
                                                pppppppuVar10 = local_310;
                                              }
                                              uVar7 = FUN_14006e9d0(pppppppuVar10);
                                              *(undefined4 *)(local_70 + 0x38) = uVar7;
                                              FUN_140002a40(&local_310);
                                              lVar15 = *param_2;
                                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                                              local_2f0 = (undefined8 *******)0x0;
                                              uStack_2e8 = 0;
                                              local_2e0 = 0;
                                              local_2d8 = 0;
                                              if (*(ulonglong *)(lVar15 + 0x30) < 3)
                                              goto LAB_140087109;
                                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                                puVar12 = (undefined8 *)*puVar12;
                                              }
                                              FUN_140003b50(&local_2f0,(longlong)puVar12 + 6,
                                                            *(ulonglong *)(lVar15 + 0x30) != 3);
                                              pppppppuVar10 = &local_2f0;
                                              if (7 < local_2d8) {
                                                pppppppuVar10 = local_2f0;
                                              }
                                              uVar7 = FUN_14006e9d0(pppppppuVar10);
                                              *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                              FUN_140002a40(&local_2f0);
                                              lVar15 = *param_2;
                                              puVar12 = (undefined8 *)(lVar15 + 0x20);
                                              local_2d0 = (undefined8 *******)0x0;
                                              uStack_2c8 = 0;
                                              local_2c0 = 0;
                                              local_2b8 = 0;
                                              if (*(ulonglong *)(lVar15 + 0x30) < 4)
                                              goto LAB_140087109;
                                              if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                                puVar12 = (undefined8 *)*puVar12;
                                              }
                                              FUN_140003b50(&local_2d0,puVar12 + 1,
                                                            *(ulonglong *)(lVar15 + 0x30) != 4);
                                              pppppppuVar10 = &local_2d0;
                                              if (7 < local_2b8) {
                                                pppppppuVar10 = local_2d0;
                                              }
                                              uVar7 = FUN_14006e9d0(pppppppuVar10);
                                              *(undefined4 *)(local_70 + 0x40) = uVar7;
                                              pppppppuVar10 = &local_2d0;
                                              goto LAB_140084b41;
                                            }
                                          }
                                          else {
LAB_140086631:
                                            pppppppuVar10 = &local_60;
                                            if (7 < local_48) {
                                              pppppppuVar10 = local_60;
                                            }
                                            if (local_50 == 2) {
                                              psVar13 = &DAT_14038ae40;
                                              lVar15 = 2;
                                              do {
                                                if (*(short *)((longlong)
                                                               (pppppppuVar10 + -0x280715c8) +
                                                              (longlong)psVar13) != *psVar13)
                                                goto LAB_14008684f;
                                                psVar13 = psVar13 + 1;
                                                lVar15 = lVar15 + -1;
                                              } while (lVar15 != 0);
                                              if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                 (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                                *(undefined4 *)(local_70 + 0x24) = 10;
                                                *(undefined4 *)(local_70 + 0x28) = 1;
                                                lVar15 = *param_2;
                                                puVar12 = (undefined8 *)(lVar15 + 0x20);
                                                local_810 = (undefined8 *******)0x0;
                                                uStack_808 = 0;
                                                local_800 = 0;
                                                local_7f8 = 0;
                                                if (*(ulonglong *)(lVar15 + 0x30) < 2)
                                                goto LAB_140087109;
                                                if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                FUN_140003b50(&local_810,(longlong)puVar12 + 4,
                                                              *(ulonglong *)(lVar15 + 0x30) != 2);
                                                pppppppuVar10 = &local_810;
                                                if (7 < local_7f8) {
                                                  pppppppuVar10 = local_810;
                                                }
                                                uVar7 = FUN_14006e9d0(pppppppuVar10);
                                                *(undefined4 *)(local_70 + 0x38) = uVar7;
                                                FUN_140002a40(&local_810);
                                                lVar15 = *param_2;
                                                puVar12 = (undefined8 *)(lVar15 + 0x20);
                                                local_7f0 = (undefined8 *******)0x0;
                                                uStack_7e8 = 0;
                                                local_7e0 = 0;
                                                local_7d8 = 0;
                                                if (*(ulonglong *)(lVar15 + 0x30) < 3)
                                                goto LAB_140087109;
                                                if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                FUN_140003b50(&local_7f0,(longlong)puVar12 + 6,
                                                              *(ulonglong *)(lVar15 + 0x30) != 3);
                                                pppppppuVar10 = &local_7f0;
                                                if (7 < local_7d8) {
                                                  pppppppuVar10 = local_7f0;
                                                }
                                                uVar7 = FUN_14006e9d0(pppppppuVar10);
                                                *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                                FUN_140002a40(&local_7f0);
                                                lVar15 = *param_2;
                                                puVar12 = (undefined8 *)(lVar15 + 0x20);
                                                local_7d0 = (undefined8 *******)0x0;
                                                uStack_7c8 = 0;
                                                local_7c0 = 0;
                                                local_7b8 = 0;
                                                if (*(ulonglong *)(lVar15 + 0x30) < 4)
                                                goto LAB_140087109;
                                                if (7 < *(ulonglong *)(lVar15 + 0x38)) {
                                                  puVar12 = (undefined8 *)*puVar12;
                                                }
                                                FUN_140003b50(&local_7d0,puVar12 + 1,
                                                              *(ulonglong *)(lVar15 + 0x30) != 4);
                                                pppppppuVar10 = &local_7d0;
                                                if (7 < local_7b8) {
                                                  pppppppuVar10 = local_7d0;
                                                }
                                                uVar7 = FUN_14006e9d0(pppppppuVar10);
                                                *(undefined4 *)(local_70 + 0x40) = uVar7;
                                                FUN_140002a40(&local_7d0);
                                                uVar8 = FUN_140003580(*param_2 + 0x40);
                                                uVar7 = FUN_1402a8c84(uVar8);
                                                *(undefined4 *)(local_70 + 0x98) = uVar7;
                                                *(undefined4 *)(local_70 + 0x30) = 2;
                                                goto LAB_140086f9c;
                                              }
                                            }
                                            else {
LAB_14008684f:
                                              pppppppuVar10 = &local_60;
                                              if (7 < local_48) {
                                                pppppppuVar10 = local_60;
                                              }
                                              if (local_50 == 2) {
                                                psVar13 = &DAT_14038ae70;
                                                lVar15 = 2;
                                                do {
                                                  if (*(short *)((longlong)psVar13 +
                                                                (longlong)
                                                                (pppppppuVar10 + -0x280715ce)) !=
                                                      *psVar13) goto LAB_1400868ce;
                                                  psVar13 = psVar13 + 1;
                                                  lVar15 = lVar15 + -1;
                                                } while (lVar15 != 0);
                                                if ((1 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                   (2 < (ulonglong)(param_2[1] - *param_2 >> 5))) {
                                                  *(undefined4 *)(local_70 + 0x24) = 10;
                                                  *(undefined4 *)(local_70 + 0x28) = 2;
LAB_140086f7b:
                                                  puVar12 = (undefined8 *)
                                                            FUN_140003580(*param_2 + 0x40);
                                                  goto LAB_140086f8a;
                                                }
                                              }
                                              else {
LAB_1400868ce:
                                                pppppppuVar10 = &local_60;
                                                if (7 < local_48) {
                                                  pppppppuVar10 = local_60;
                                                }
                                                if (local_50 == 2) {
                                                  psVar13 = &DAT_1403513d8;
                                                  lVar15 = 2;
                                                  do {
                                                    if (*(short *)((longlong)psVar13 +
                                                                  (longlong)
                                                                  (pppppppuVar10 + -0x2806a27b)) !=
                                                        *psVar13) goto LAB_140086a0a;
                                                    psVar13 = psVar13 + 1;
                                                    lVar15 = lVar15 + -1;
                                                  } while (lVar15 != 0);
                                                  if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                     (2 < (ulonglong)(param_2[1] - *param_2 >> 5)))
                                                  {
                                                    *(undefined4 *)(local_70 + 0x24) = 10;
                                                    *(undefined4 *)(local_70 + 0x28) = 3;
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_2b0,
                                                                          2,1);
                                                    uVar7 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x38) = uVar7;
                                                    FUN_140002a40(local_2b0);
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_290,
                                                                          3,1);
                                                    uVar7 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                                    FUN_140002a40(local_290);
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_270,
                                                                          4,1);
                                                    uVar7 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x40) = uVar7;
                                                    puVar11 = local_270;
                                                    goto LAB_140086f76;
                                                  }
                                                }
                                                else {
LAB_140086a0a:
                                                  cVar6 = FUN_140003700(&local_60,&DAT_14038ae58);
                                                  if (cVar6 == '\0') {
                                                    cVar6 = FUN_140003700(&local_60,&DAT_14038ae78);
                                                    if (cVar6 == '\0') {
                                                      cVar6 = FUN_140003700(&local_60,&DAT_14038ae80
                                                                           );
                                                      if (cVar6 == '\0') {
                                                        cVar6 = FUN_140003700(&local_60,
                                                                              &DAT_14038ae88);
                                                        if (cVar6 == '\0') {
                                                          cVar6 = FUN_140003700(&local_60,
                                                                                &DAT_14038ae90);
                                                          if (cVar6 == '\0') goto LAB_140086f9c;
                                                          if ((4 < *(ulonglong *)(*param_2 + 0x30))
                                                             && (2 < (ulonglong)
                                                                     (param_2[1] - *param_2 >> 5)))
                                                          {
                                                            *(undefined4 *)(local_70 + 0x24) = 0xc;
                                                            *(undefined4 *)(local_70 + 0x28) = 5;
                                                            uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                                  local_d0,2,1);
                                                            uVar7 = FUN_14008d370(uVar8);
                                                            *(undefined4 *)(local_70 + 0x38) = uVar7
                                                            ;
                                                            FUN_140002a40(local_d0);
                                                            uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                                  local_b0,3,1);
                                                            uVar7 = FUN_14008d370(uVar8);
                                                            *(undefined4 *)(local_70 + 0x3c) = uVar7
                                                            ;
                                                            FUN_140002a40(local_b0);
                                                            uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                                  local_90,4,1);
                                                            uVar7 = FUN_14008d370(uVar8);
                                                            *(undefined4 *)(local_70 + 0x40) = uVar7
                                                            ;
                                                            puVar11 = local_90;
                                                            goto LAB_140086f76;
                                                          }
                                                        }
                                                        else if ((4 < *(ulonglong *)
                                                                       (*param_2 + 0x30)) &&
                                                                (2 < (ulonglong)
                                                                     (param_2[1] - *param_2 >> 5)))
                                                        {
                                                          *(undefined4 *)(local_70 + 0x24) = 0xc;
                                                          *(undefined4 *)(local_70 + 0x28) = 3;
                                                          uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                                local_130,2,1);
                                                          uVar7 = FUN_14008d370(uVar8);
                                                          *(undefined4 *)(local_70 + 0x38) = uVar7;
                                                          FUN_140002a40(local_130);
                                                          uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                                local_110,3,1);
                                                          uVar7 = FUN_14008d370(uVar8);
                                                          *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                                          FUN_140002a40(local_110);
                                                          uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                                local_f0,4,1);
                                                          uVar7 = FUN_14008d370(uVar8);
                                                          *(undefined4 *)(local_70 + 0x40) = uVar7;
                                                          puVar11 = local_f0;
                                                          goto LAB_140086f76;
                                                        }
                                                      }
                                                      else if ((4 < *(ulonglong *)(*param_2 + 0x30))
                                                              && (2 < (ulonglong)
                                                                      (param_2[1] - *param_2 >> 5)))
                                                      {
                                                        *(undefined4 *)(local_70 + 0x24) = 0xc;
                                                        *(undefined4 *)(local_70 + 0x28) = 1;
                                                        uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                              local_190,2,1);
                                                        uVar7 = FUN_14008d370(uVar8);
                                                        *(undefined4 *)(local_70 + 0x38) = uVar7;
                                                        FUN_140002a40(local_190);
                                                        uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                              local_170,3,1);
                                                        uVar7 = FUN_14008d370(uVar8);
                                                        *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                                        FUN_140002a40(local_170);
                                                        uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                              local_150,4,1);
                                                        uVar7 = FUN_14008d370(uVar8);
                                                        *(undefined4 *)(local_70 + 0x40) = uVar7;
                                                        puVar11 = local_150;
                                                        goto LAB_140086f76;
                                                      }
                                                    }
                                                    else if ((4 < *(ulonglong *)(*param_2 + 0x30))
                                                            && (2 < (ulonglong)
                                                                    (param_2[1] - *param_2 >> 5))) {
                                                      *(undefined4 *)(local_70 + 0x24) = 10;
                                                      *(undefined4 *)(local_70 + 0x28) = 5;
                                                      uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                            local_1f0,2,1);
                                                      uVar7 = FUN_14008d370(uVar8);
                                                      *(undefined4 *)(local_70 + 0x38) = uVar7;
                                                      FUN_140002a40(local_1f0);
                                                      uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                            local_1d0,3,1);
                                                      uVar7 = FUN_14008d370(uVar8);
                                                      *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                                      FUN_140002a40(local_1d0);
                                                      uVar8 = FUN_14002b4f0(*param_2 + 0x20,
                                                                            local_1b0,4,1);
                                                      uVar7 = FUN_14008d370(uVar8);
                                                      *(undefined4 *)(local_70 + 0x40) = uVar7;
                                                      puVar11 = local_1b0;
LAB_140086f76:
                                                      FUN_140002a40(puVar11);
                                                      goto LAB_140086f7b;
                                                    }
                                                  }
                                                  else if ((4 < *(ulonglong *)(*param_2 + 0x30)) &&
                                                          (2 < (ulonglong)
                                                               (param_2[1] - *param_2 >> 5))) {
                                                    *(undefined4 *)(local_70 + 0x24) = 10;
                                                    *(undefined4 *)(local_70 + 0x28) = 5;
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_250,
                                                                          2,1);
                                                    uVar7 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x38) = uVar7;
                                                    FUN_140002a40(local_250);
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_230,
                                                                          3,1);
                                                    uVar7 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x3c) = uVar7;
                                                    FUN_140002a40(local_230);
                                                    uVar8 = FUN_14002b4f0(*param_2 + 0x20,local_210,
                                                                          4,1);
                                                    uVar7 = FUN_14008d370(uVar8);
                                                    *(undefined4 *)(local_70 + 0x40) = uVar7;
                                                    FUN_140002a40(local_210);
                                                    uVar8 = FUN_140003580(*param_2 + 0x40);
                                                    uVar7 = FUN_1402a8c84(uVar8);
                                                    *(undefined4 *)(local_70 + 0x98) = uVar7;
                                                    *(undefined4 *)(local_70 + 0x30) = 2;
                                                    goto LAB_140086f9c;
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
  lVar15 = 0;
LAB_140087092:
  FUN_140002a40(&local_60);
  plVar4 = plStack_68;
  if (plStack_68 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_68 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plStack_68)(plStack_68);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  return lVar15;
}


