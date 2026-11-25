=== FUN_14007d4d0 14007d4d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_14007d4d0(undefined8 *param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  undefined1 auStack_48 [32];
  undefined8 *local_28;
  undefined8 *local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  *param_1 = ChuniChartUgcParser::vftable;
  puVar1 = param_1 + 1;
  *puVar1 = 0;
  param_1[2] = 0;
  param_1[3] = 0;
  param_1[4] = 7;
  *(undefined2 *)puVar1 = 0;
  param_1[5] = 0;
  param_1[6] = 0;
  param_1[7] = 0;
  param_1[8] = 0;
  param_1[9] = 0;
  param_1[10] = 0;
  param_1[0xb] = 0;
  param_1[0xc] = 0;
  param_1[0xd] = 0;
  param_1[0xe] = 0;
  param_1[0xf] = 0;
  param_1[0x10] = 0;
  param_1[0x11] = 0;
  param_1[0x12] = 0;
  param_1[0x13] = 0;
  *(undefined4 *)(param_1 + 0x14) = 0;
  *(undefined1 *)((longlong)param_1 + 0xa4) = 0;
  param_1[0x15] = 0x3ff0000000000000;
  param_1[0x16] = 0;
  param_1[0x17] = 0;
  param_1[0x18] = 0;
  *(undefined1 *)(param_1 + 0x19) = 0;
  local_28 = param_1;
  local_18 = param_2;
  if (puVar1 != param_2) {
    puVar2 = param_2;
    if (7 < (ulonglong)param_2[3]) {
      puVar2 = (undefined8 *)*param_2;
    }
    FUN_14000cf80(puVar1,puVar2,param_2[2]);
  }
  FUN_140002a40(param_2);
  return param_1;
}


=== FUN_140002ef0 140002ef0

ulonglong * FUN_140002ef0(ulonglong *param_1,ulonglong *param_2)

{
  ulonglong uVar1;
  ulonglong uVar2;
  longlong lVar3;
  ulonglong uVar4;
  
  uVar2 = 0;
  *param_1 = 0;
  param_1[1] = 0;
  param_1[2] = 0;
  param_1[3] = 0;
  uVar1 = param_2[2];
  if (0xf < param_2[3]) {
    param_2 = (ulonglong *)*param_2;
  }
  if (0x7fffffffffffffff < uVar1) {
                    /* WARNING: Subroutine does not return */
    FUN_140002600();
  }
  if (uVar1 < 0x10) {
    param_1[2] = uVar1;
    param_1[3] = 0xf;
    uVar1 = param_2[1];
    *param_1 = *param_2;
    param_1[1] = uVar1;
    return param_1;
  }
  uVar4 = uVar1 | 0xf;
  if (uVar4 < 0x8000000000000000) {
    if (uVar4 < 0x16) {
      uVar4 = 0x16;
    }
    if (uVar4 == 0xffffffffffffffff) goto LAB_140002fc7;
    if (uVar4 + 1 < 0x1000) {
      uVar2 = FUN_1400f3188();
      goto LAB_140002fc7;
    }
    uVar2 = uVar4 + 0x28;
    if (uVar2 <= uVar4 + 1) {
                    /* WARNING: Subroutine does not return */
      FUN_140002740();
    }
  }
  else {
    uVar2 = 0x8000000000000027;
    uVar4 = 0x7fffffffffffffff;
  }
  lVar3 = FUN_1400f3188(uVar2);
  if (lVar3 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_1402a2d34();
  }
  uVar2 = lVar3 + 0x27U & 0xffffffffffffffe0;
  *(longlong *)(uVar2 - 8) = lVar3;
LAB_140002fc7:
  *param_1 = uVar2;
  param_1[2] = uVar1;
  param_1[3] = uVar4;
  FUN_1402d2760(uVar2,param_2,uVar1 + 1);
  return param_1;
}


=== FUN_1400037b0 1400037b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400037b0(undefined8 *param_1,LPCSTR param_2)

{
  int cchWideChar;
  LPWSTR lpWideCharStr;
  LPCSTR pCVar1;
  undefined1 auStackY_88 [32];
  WCHAR local_48;
  undefined2 uStack_46;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStackY_88;
  if (*(longlong *)(param_2 + 0x10) == 0) {
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
    param_1[3] = 0;
    FUN_140003b50(0,&DAT_14034796c,0);
  }
  else {
    pCVar1 = param_2;
    if (0xf < *(ulonglong *)(param_2 + 0x18)) {
      pCVar1 = *(LPCSTR *)param_2;
    }
    cchWideChar = MultiByteToWideChar(0xfde9,0,pCVar1,(int)*(longlong *)(param_2 + 0x10),(LPWSTR)0x0
                                      ,0);
    FUN_140003e70(&local_48,(longlong)cchWideChar,0);
    lpWideCharStr = &local_48;
    if (7 < uStack_30) {
      lpWideCharStr = (LPWSTR)CONCAT44(uStack_44,CONCAT22(uStack_46,local_48));
    }
    pCVar1 = param_2;
    if (0xf < *(ulonglong *)(param_2 + 0x18)) {
      pCVar1 = *(LPCSTR *)param_2;
    }
    MultiByteToWideChar(0xfde9,0,pCVar1,*(int *)(param_2 + 0x10),lpWideCharStr,cchWideChar);
    *(uint *)param_1 = CONCAT22(uStack_46,local_48);
    *(undefined4 *)((longlong)param_1 + 4) = uStack_44;
    *(undefined4 *)(param_1 + 1) = uStack_40;
    *(undefined4 *)((longlong)param_1 + 0xc) = uStack_3c;
    *(undefined4 *)(param_1 + 2) = (undefined4)local_38;
    *(undefined4 *)((longlong)param_1 + 0x14) = local_38._4_4_;
    *(undefined4 *)(param_1 + 3) = (undefined4)uStack_30;
    *(undefined4 *)((longlong)param_1 + 0x1c) = uStack_30._4_4_;
    local_38 = 0;
    uStack_30 = 7;
    local_48 = L'\0';
    FUN_140002a40(&local_48);
  }
  FUN_140003430(param_2);
  return param_1;
}


=== FUN_140063ba0 140063ba0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140063ba0(longlong *param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  double dVar6;
  double dVar7;
  bool bVar8;
  bool bVar9;
  bool bVar10;
  double dVar11;
  undefined4 uVar12;
  longlong lVar13;
  int iVar14;
  int iVar15;
  longlong *plVar16;
  longlong *plVar17;
  longlong *plVar18;
  longlong *plVar19;
  longlong *plVar20;
  longlong lVar21;
  longlong *plVar22;
  longlong *plVar23;
  float fVar24;
  float fVar25;
  undefined1 auStack_178 [32];
  int local_158;
  int local_148;
  int local_144;
  longlong *local_140;
  int local_138;
  longlong *local_130;
  longlong **local_128;
  longlong *local_120;
  longlong *local_118;
  longlong *plStack_110;
  longlong *local_108;
  longlong *local_100;
  longlong *local_f8;
  longlong *local_f0;
  longlong *local_e8;
  longlong *plStack_e0;
  longlong *local_d8;
  longlong *local_c8;
  longlong *plStack_c0;
  longlong *local_b8;
  longlong *plStack_b0;
  undefined8 local_a8;
  longlong *local_98;
  longlong *plStack_90;
  longlong local_88;
  longlong *plStack_80;
  ulonglong local_78;
  
  dVar11 = DAT_140398678;
  local_78 = DAT_1403f19c0 ^ (ulonglong)auStack_178;
  local_b8 = (longlong *)0x0;
  plStack_b0 = (longlong *)0x0;
  local_a8 = 0;
  local_128 = &local_b8;
  local_108 = *(longlong **)(*param_1 + 0x328);
  local_f0 = *(longlong **)(*param_1 + 0x330);
  local_120 = param_1;
  plVar22 = local_b8;
  plVar3 = plStack_b0;
  if (local_108 != local_f0) {
    do {
      plVar22 = local_108;
      if (local_108[1] != 0) {
        LOCK();
        piVar1 = (int *)(local_108[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar3 = (longlong *)*local_108;
      plVar16 = (longlong *)local_108[1];
      local_140 = plVar3;
      local_f8 = plVar16;
      local_98 = plVar3;
      plStack_90 = plVar16;
      if (((*(int *)((longlong)plVar3 + 0x24) == 10) && ((int)plVar3[5] == 1)) &&
         (*(int *)((longlong)plVar3 + 0x44) == 0)) {
        plVar18 = (longlong *)plVar3[0xc];
        local_138 = (int)plVar3[6];
        local_144 = *(int *)(plVar18[-2] + 0x30);
        bVar10 = false;
        bVar8 = true;
        bVar9 = false;
        iVar14 = *(int *)((longlong)plVar3 + 0x4c);
        for (plVar19 = (longlong *)plVar3[0xb]; plVar19 != plVar18; plVar19 = plVar19 + 2) {
          lVar4 = *plVar19;
          if ((*(int *)(lVar4 + 0x28) == 2) ||
             ((iVar15 = iVar14, *(int *)(lVar4 + 0x28) == 5 && (*(int *)(lVar4 + 0x30) == 2)))) {
            bVar10 = true;
            if (bVar9) {
              iVar15 = *(int *)(lVar4 + 0x4c);
              if (iVar15 - iVar14 != local_148) {
                bVar8 = false;
                break;
              }
            }
            else {
              local_148 = *(int *)(lVar4 + 0x4c) - iVar14;
              bVar9 = true;
              iVar15 = *(int *)(lVar4 + 0x4c);
            }
          }
          iVar14 = iVar15;
        }
        *(undefined4 *)(plVar3 + 6) = 0;
        *(undefined4 *)(plVar18[-2] + 0x30) = 0;
        local_118 = plVar18;
        if (local_138 == 2) {
          if (local_144 == 2) {
            if ((bVar10) && (bVar8)) {
              iVar14 = *(int *)(plVar18[-2] + 0x4c) - *(int *)((longlong)plVar3 + 0x4c);
              if (bVar9) {
                iVar14 = local_148;
              }
              *(int *)((longlong)plVar3 + 0x44) = iVar14;
              plVar18 = (longlong *)plVar3[0xc];
              plVar19 = (longlong *)plVar3[0xb];
              if (plVar19 != plVar18) {
                do {
                  if (*(int *)(*plVar19 + 0x28) == 2) break;
                  plVar19 = plVar19 + 2;
                } while (plVar19 != plVar18);
                plVar17 = plVar19;
                if (plVar19 != plVar18) {
                  while( true ) {
                    plVar17 = plVar17 + 2;
                    local_140 = plVar3;
                    if (plVar17 == plVar18) break;
                    lVar4 = *plVar17;
                    if (*(int *)(lVar4 + 0x28) != 2) {
                      lVar21 = plVar17[1];
                      *plVar17 = 0;
                      plVar17[1] = 0;
                      *plVar19 = lVar4;
                      plVar3 = (longlong *)plVar19[1];
                      plVar19[1] = lVar21;
                      if (plVar3 != (longlong *)0x0) {
                        LOCK();
                        plVar20 = plVar3 + 1;
                        lVar4 = *plVar20;
                        *(int *)plVar20 = (int)*plVar20 + -1;
                        UNLOCK();
                        if ((int)lVar4 == 1) {
                          (**(code **)*plVar3)(plVar3);
                          LOCK();
                          piVar1 = (int *)((longlong)plVar3 + 0xc);
                          iVar14 = *piVar1;
                          *piVar1 = *piVar1 + -1;
                          UNLOCK();
                          if (iVar14 == 1) {
                            (**(code **)(*plVar3 + 8))(plVar3);
                          }
                        }
                      }
                      plVar19 = plVar19 + 2;
                      plVar3 = local_140;
                    }
                  }
                  if (plVar19 != plVar18) {
                    lVar13 = FUN_14004d050(plVar18,plVar3[0xc],plVar19);
                    lVar4 = plVar3[0xc];
                    for (lVar21 = lVar13; lVar21 != lVar4; lVar21 = lVar21 + 0x10) {
                      FUN_1400206a0(lVar21);
                    }
                    plVar3[0xc] = lVar13;
                  }
                }
              }
              goto LAB_140063eb6;
            }
          }
          else if (!bVar10) {
            *(undefined4 *)((longlong)plVar3 + 0x44) = 0x7fffffff;
            goto LAB_140063d50;
          }
LAB_1400640c2:
          local_e8 = (longlong *)0x0;
          plStack_e0 = (longlong *)0x0;
          local_d8 = (longlong *)0x0;
          if (plVar16 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar16 + 1) = (int)plVar16[1] + 1;
            UNLOCK();
          }
          local_130 = (longlong *)plVar3[0xb];
          plVar22 = (longlong *)plVar3[0xc];
          local_100 = plVar22;
          local_c8 = plVar3;
          plStack_c0 = plVar16;
          if (local_130 != plVar22) {
            plVar18 = (longlong *)0x0;
            do {
              plVar19 = local_130;
              if (*(int *)(*local_130 + 0x28) == 2) {
                if (plVar18 == local_d8) {
                  FUN_1400207a0(&local_e8,plVar18,local_130);
                  plVar20 = plStack_c0;
                  goto LAB_140064364;
                }
                *plVar18 = 0;
                plVar18[1] = 0;
                if (local_130[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(local_130[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                *plVar18 = *local_130;
                plVar18[1] = local_130[1];
                plStack_e0 = plStack_e0 + 2;
                plVar18 = plStack_e0;
                plVar20 = plStack_c0;
              }
              else {
                plVar19 = local_e8;
                if (local_e8 != plVar18) {
                  do {
                    plVar22 = local_c8;
                    if (plVar19[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar19[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                    }
                    local_88 = *plVar19;
                    plVar17 = (longlong *)plVar19[1];
                    iVar14 = *(int *)(local_88 + 0x4c);
                    lVar4 = *local_130;
                    dVar7 = (double)(((float)iVar14 - (float)*(int *)((longlong)local_c8 + 0x4c)) /
                                    ((float)*(int *)(lVar4 + 0x4c) -
                                    (float)*(int *)((longlong)local_c8 + 0x4c)));
                    dVar6 = dVar11 - dVar7;
                    plStack_80 = plVar17;
                    fVar24 = floorf((float)((double)(int)local_c8[7] * dVar6 +
                                           (double)*(int *)(lVar4 + 0x38) * dVar7));
                    fVar25 = ceilf((float)((double)*(int *)((longlong)plVar22 + 0x3c) * dVar6 +
                                          (double)*(int *)(lVar4 + 0x3c) * dVar7));
                    FUN_1402ad884((float)((double)(int)local_c8[8] * dVar6 +
                                         (double)*(int *)(lVar4 + 0x40) * dVar7));
                    local_158 = iVar14;
                    FUN_140064590(&local_128,(int)fVar24,(int)fVar25);
                    if (plVar17 != (longlong *)0x0) {
                      LOCK();
                      plVar22 = plVar17 + 1;
                      lVar4 = *plVar22;
                      *(int *)plVar22 = (int)*plVar22 + -1;
                      UNLOCK();
                      if ((int)lVar4 == 1) {
                        (**(code **)*plVar17)(plVar17);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar17 + 0xc);
                        iVar14 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar14 == 1) {
                          (**(code **)(*plVar17 + 8))(plVar17);
                        }
                      }
                    }
                    plVar19 = plVar19 + 2;
                  } while (plVar19 != plVar18);
                  plVar18 = plStack_e0;
                  plVar22 = local_100;
                }
                plVar19 = local_130;
                plVar17 = local_e8;
                if (local_e8 != plVar18) {
                  do {
                    FUN_1400206a0(plVar17);
                    plVar17 = plVar17 + 2;
                  } while (plVar17 != plVar18);
                  plStack_e0 = local_e8;
                  plVar18 = local_e8;
                }
                plVar17 = plStack_c0;
                if (plVar19[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar19[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                  plVar18 = plStack_e0;
                }
                local_c8 = (longlong *)*plVar19;
                plVar20 = (longlong *)plVar19[1];
                if (plStack_c0 != (longlong *)0x0) {
                  LOCK();
                  plVar18 = plStack_c0 + 1;
                  lVar4 = *plVar18;
                  *(int *)plVar18 = (int)*plVar18 + -1;
                  UNLOCK();
                  if ((int)lVar4 == 1) {
                    puVar5 = (undefined8 *)*plStack_c0;
                    plStack_c0 = plVar20;
                    (*(code *)*puVar5)(plVar17);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar17 + 0xc);
                    iVar14 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    plVar20 = plStack_c0;
                    if (iVar14 == 1) {
                      (**(code **)(*plVar17 + 8))(plVar17);
                      plVar20 = plStack_c0;
                    }
                  }
LAB_140064364:
                  plStack_c0 = plVar20;
                  plVar18 = plStack_e0;
                  plVar20 = plStack_c0;
                }
              }
              plStack_c0 = plVar20;
              local_130 = plVar19 + 2;
            } while (local_130 != plVar22);
          }
          plVar19 = local_f8;
          plVar22 = local_108;
          plVar18 = local_140;
          uVar12 = 0;
          if (local_138 == 2) {
            uVar12 = 0x7fffffff;
          }
          *(undefined4 *)((longlong)local_140 + 0x44) = uVar12;
          if (local_144 == 2) {
            lVar4 = local_118[-2];
            local_158 = *(int *)(lVar4 + 0x4c);
            FUN_140064590(&local_128,*(undefined4 *)(lVar4 + 0x38),*(undefined4 *)(lVar4 + 0x3c));
          }
          plVar17 = (longlong *)plVar18[0xc];
          plVar20 = (longlong *)plVar18[0xb];
          if (plVar20 != plVar17) {
            do {
              if (*(int *)(*plVar20 + 0x28) == 2) break;
              plVar20 = plVar20 + 2;
            } while (plVar20 != plVar17);
            if (plVar20 != plVar17) {
              plVar23 = plVar20 + 2;
              if (plVar23 != plVar17) {
                do {
                  lVar4 = *plVar23;
                  if (*(int *)(lVar4 + 0x28) != 2) {
                    lVar21 = plVar23[1];
                    *plVar23 = 0;
                    plVar23[1] = 0;
                    *plVar20 = lVar4;
                    plVar18 = (longlong *)plVar20[1];
                    plVar20[1] = lVar21;
                    if (plVar18 != (longlong *)0x0) {
                      LOCK();
                      plVar2 = plVar18 + 1;
                      lVar4 = *plVar2;
                      *(int *)plVar2 = (int)*plVar2 + -1;
                      UNLOCK();
                      if ((int)lVar4 == 1) {
                        (**(code **)*plVar18)(plVar18);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar18 + 0xc);
                        iVar14 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar14 == 1) {
                          (**(code **)(*plVar18 + 8))(plVar18);
                        }
                      }
                    }
                    plVar20 = plVar20 + 2;
                  }
                  plVar23 = plVar23 + 2;
                } while (plVar23 != plVar17);
                plVar18 = local_140;
              }
              if (plVar20 != plVar17) {
                lVar13 = FUN_14004d050(plVar17,plVar18[0xc],plVar20);
                lVar4 = plVar18[0xc];
                for (lVar21 = lVar13; lVar21 != lVar4; lVar21 = lVar21 + 0x10) {
                  FUN_1400206a0(lVar21);
                }
                plVar18[0xc] = lVar13;
              }
            }
          }
          if (plVar19 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar19 + 1) = (int)plVar19[1] + 1;
            UNLOCK();
          }
          local_118 = plVar3;
          plStack_110 = plVar16;
          FUN_140063aa0(local_120,0x15,&local_118);
          plVar3 = plStack_c0;
          if (plStack_c0 != (longlong *)0x0) {
            LOCK();
            plVar16 = plStack_c0 + 1;
            lVar4 = *plVar16;
            *(int *)plVar16 = (int)*plVar16 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plStack_c0)(plStack_c0);
              LOCK();
              piVar1 = (int *)((longlong)plVar3 + 0xc);
              iVar14 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar14 == 1) {
                (**(code **)(*plVar3 + 8))(plVar3);
              }
            }
          }
          FUN_1400201d0(&local_e8);
          plVar16 = plVar19;
        }
        else {
          if (local_144 != 2) {
            if (!bVar10) {
              *(undefined4 *)((longlong)plVar3 + 0x44) = 0;
              goto LAB_140063d50;
            }
            goto LAB_1400640c2;
          }
          if (bVar10) goto LAB_1400640c2;
          *(undefined4 *)((longlong)plVar3 + 0x44) = 0;
          plVar19 = (longlong *)plVar3[0xc];
          plVar17 = (longlong *)plVar3[0xb];
          if (plVar17 != plVar19) {
            do {
              if (*(int *)(*plVar17 + 0x28) == 2) break;
              plVar17 = plVar17 + 2;
            } while (plVar17 != plVar19);
            plVar20 = plVar17;
            if (plVar17 != plVar19) {
              while( true ) {
                plVar20 = plVar20 + 2;
                local_140 = plVar3;
                if (plVar20 == plVar19) break;
                lVar4 = *plVar20;
                if (*(int *)(lVar4 + 0x28) != 2) {
                  lVar21 = plVar20[1];
                  *plVar20 = 0;
                  plVar20[1] = 0;
                  *plVar17 = lVar4;
                  plVar3 = (longlong *)plVar17[1];
                  plVar17[1] = lVar21;
                  if (plVar3 != (longlong *)0x0) {
                    LOCK();
                    plVar23 = plVar3 + 1;
                    lVar4 = *plVar23;
                    *(int *)plVar23 = (int)*plVar23 + -1;
                    UNLOCK();
                    if ((int)lVar4 == 1) {
                      (**(code **)*plVar3)(plVar3);
                      LOCK();
                      piVar1 = (int *)((longlong)plVar3 + 0xc);
                      iVar14 = *piVar1;
                      *piVar1 = *piVar1 + -1;
                      UNLOCK();
                      if (iVar14 == 1) {
                        (**(code **)(*plVar3 + 8))(plVar3);
                      }
                    }
                  }
                  plVar17 = plVar17 + 2;
                  plVar3 = local_140;
                }
              }
              if (plVar17 != plVar19) {
                lVar13 = FUN_14004d050(plVar19,plVar3[0xc],plVar17);
                lVar4 = plVar3[0xc];
                for (lVar21 = lVar13; lVar21 != lVar4; lVar21 = lVar21 + 0x10) {
                  FUN_1400206a0(lVar21);
                }
                plVar3[0xc] = lVar13;
              }
            }
          }
          lVar4 = plVar18[-2];
          local_158 = *(int *)(lVar4 + 0x4c);
          FUN_140064590(&local_128,*(undefined4 *)(lVar4 + 0x38),*(undefined4 *)(lVar4 + 0x3c));
        }
LAB_140063eb6:
        if (plVar16 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar16 + 1;
          lVar4 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plVar16)(plVar16);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar14 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar14 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      else {
LAB_140063d50:
        if (plVar16 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar16 + 1;
          lVar4 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar4 == 1) {
            (**(code **)*plVar16)(plVar16);
            LOCK();
            piVar1 = (int *)((longlong)plVar16 + 0xc);
            iVar14 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar14 == 1) {
              (**(code **)(*plVar16 + 8))(plVar16);
            }
          }
        }
      }
      local_108 = plVar22 + 2;
      plVar22 = local_b8;
      plVar3 = plStack_b0;
    } while (local_108 != local_f0);
  }
  for (; plVar16 = plStack_b0, plVar22 != plStack_b0; plVar22 = plVar22 + 2) {
    lVar4 = *local_120;
    lVar21 = *plVar22;
    *(undefined8 *)(lVar21 + 0x70) = 0;
    plVar18 = *(longlong **)(lVar21 + 0x78);
    *(undefined8 *)(lVar21 + 0x78) = 0;
    plStack_b0 = plVar3;
    if (plVar18 != (longlong *)0x0) {
      LOCK();
      piVar1 = (int *)((longlong)plVar18 + 0xc);
      iVar14 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar14 == 1) {
        (**(code **)(*plVar18 + 8))();
      }
    }
    plVar3 = *(longlong **)(lVar4 + 0x330);
    if (plVar3 == *(longlong **)(lVar4 + 0x338)) {
      FUN_1400207a0(lVar4 + 0x328,plVar3,plVar22);
    }
    else {
      *plVar3 = 0;
      plVar3[1] = 0;
      if (plVar22[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar22[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      *plVar3 = *plVar22;
      plVar3[1] = plVar22[1];
      *(longlong *)(lVar4 + 0x330) = *(longlong *)(lVar4 + 0x330) + 0x10;
    }
    plVar3 = plStack_b0;
    plStack_b0 = plVar16;
  }
  plStack_b0 = plVar3;
  FUN_1400201d0(&local_b8);
  return 1;
}


=== FUN_140064720 140064720

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140064720(longlong *param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  ulonglong *puVar4;
  longlong *plVar5;
  longlong lVar6;
  ulonglong uVar7;
  ulonglong *puVar8;
  undefined1 auStack_58 [32];
  ulonglong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  longlong *plStack_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  puVar4 = *(ulonglong **)(*param_1 + 0x330);
  uVar7 = local_38;
  for (puVar8 = *(ulonglong **)(*param_1 + 0x328); puVar8 != puVar4; puVar8 = puVar8 + 2) {
    if (puVar8[1] != 0) {
      LOCK();
      piVar1 = (int *)(puVar8[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_38 = *puVar8;
    plVar5 = (longlong *)puVar8[1];
    local_28 = local_38;
    plStack_20 = plVar5;
    if ((*(int *)(local_38 + 0x24) == 2) && (*(int *)(local_38 + 0x2c) == 0xe)) {
      *(undefined4 *)(local_38 + 0x2c) = 4;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar5 + 1) = (int)plVar5[1] + 1;
        UNLOCK();
      }
      plStack_30 = plVar5;
      FUN_140063aa0(param_1,0x14,&local_38);
      uVar7 = local_38;
    }
    local_38 = uVar7;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar5 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar1 = (int *)((longlong)plVar5 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
    uVar7 = local_38;
  }
  return 1;
}


