=== FUN_14000e680 14000e680

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_14000e680(longlong param_1,longlong *param_2,longlong *param_3,longlong param_4,
                      char param_5)

{
  int iVar1;
  int iVar2;
  int iVar3;
  bool bVar4;
  double dVar5;
  longlong lVar6;
  double dVar7;
  undefined8 uVar8;
  char cVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  int *piVar12;
  int iVar13;
  longlong *plVar14;
  ulonglong uVar15;
  longlong lVar16;
  undefined1 (*pauVar17) [16];
  undefined1 (*pauVar18) [16];
  int iVar19;
  longlong lVar20;
  int iVar21;
  int iVar22;
  int iVar23;
  longlong *plVar24;
  int iVar25;
  int iVar26;
  float fVar27;
  double dVar28;
  float fVar29;
  float fVar30;
  float fVar31;
  double dVar32;
  double dVar33;
  double dVar34;
  undefined1 auStack_238 [32];
  undefined1 local_218;
  int local_208;
  int local_204;
  int local_200;
  int local_1fc;
  int local_1f8;
  int local_1f4;
  int local_1f0;
  int local_1ec;
  longlong local_1e8;
  longlong local_1e0;
  longlong *local_1d8;
  longlong *local_1d0;
  undefined1 local_1c8 [16];
  undefined8 local_1b8;
  undefined8 uStack_1b0;
  undefined8 local_1a8;
  undefined8 uStack_1a0;
  undefined8 local_198;
  undefined8 uStack_190;
  undefined8 local_188;
  int local_180;
  longlong *local_178;
  undefined1 (*local_170) [16];
  longlong *local_168;
  longlong *local_160;
  longlong *local_158;
  undefined1 local_148 [16];
  undefined8 local_138;
  undefined8 uStack_130;
  longlong local_128;
  longlong *plStack_120;
  undefined8 local_118;
  undefined8 uStack_110;
  longlong *local_108;
  longlong local_100;
  undefined4 local_f8;
  ulonglong local_f0;
  
  local_f0 = DAT_1403f19c0 ^ (ulonglong)auStack_238;
  local_1b8 = 0;
  uStack_1b0 = 0;
  local_1a8 = 0;
  uStack_1a0 = 0;
  local_198 = 0;
  uStack_190 = 0;
  local_188 = 0;
  local_180 = 0;
  local_1e8 = param_1;
  local_1e0 = param_4;
  local_1d8 = param_3;
  local_168 = param_2;
  local_158 = param_3;
  if (*param_2 != param_2[1]) {
    FUN_140020260();
    param_2[1] = *param_2;
  }
  lVar20 = *(longlong *)(param_1 + 8);
  if ((lVar20 != 0) && (*(longlong *)(param_1 + 0x20) != 0)) {
    cVar9 = FUN_14001b080(param_1,lVar20,&local_1b8);
    dVar7 = DAT_140398678;
    if ((cVar9 != '\0') && (*(char *)(lVar20 + 0xd8) != '\0')) {
      fVar30 = *(float *)(lVar20 + 0xdc);
      fVar27 = *(float *)(lVar20 + 0xe4);
      if (fVar27 <= fVar30) {
        fVar29 = fVar27;
      }
      else {
        fVar29 = fVar30;
      }
      if (fVar30 <= fVar27) {
        fVar30 = fVar27;
      }
      local_1f0 = (int)fVar29;
      local_1ec = (int)fVar30 + 1;
      iVar25 = *(int *)(lVar20 + 0xe0);
      iVar19 = *(int *)(lVar20 + 0xe8);
      local_1f8 = iVar25;
      if (iVar19 <= iVar25) {
        local_1f8 = iVar19;
      }
      if (iVar25 <= iVar19) {
        iVar25 = iVar19;
      }
      dVar33 = (double)local_180;
      dVar28 = (double)(local_1f8 - (int)local_188) / dVar33;
      dVar34 = (double)local_1b8._4_4_;
      dVar32 = (double)uStack_1b0._4_4_;
      local_1f4 = iVar25;
      dVar28 = (double)FUN_1402a8ee4((DAT_140398678 - dVar28) * dVar32 + dVar34 * dVar28);
      local_1fc = (int)dVar28;
      dVar28 = (double)(int)local_1b8;
      dVar5 = (double)(int)uStack_1b0;
      iVar19 = (int)((dVar7 - (double)(fVar30 * DAT_1403985ec)) * dVar28 +
                    dVar5 * (double)(fVar30 * DAT_1403985ec));
      dVar33 = (double)(iVar25 - (int)local_188) / dVar33;
      local_204 = iVar19;
      dVar33 = (double)FUN_1402a8ee4((dVar7 - dVar33) * dVar32 + dVar34 * dVar33);
      fVar30 = DAT_14039860c;
      iVar25 = (int)dVar33;
      local_200 = (int)((dVar7 - (double)(fVar29 * DAT_1403985ec)) * dVar28 +
                       dVar5 * (double)(fVar29 * DAT_1403985ec));
      local_208 = iVar25;
      if (param_5 == '\0') {
        if (*local_1d8 == 0) {
          plVar10 = (longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
        }
        else {
          plVar10 = (longlong *)(*local_1d8 + 0x58);
        }
        local_1d0 = (longlong *)*plVar10;
        local_160 = (longlong *)plVar10[1];
        if (local_1d0 != local_160) {
          do {
            if (local_1d0[1] != 0) {
              LOCK();
              piVar12 = (int *)(local_1d0[1] + 8);
              *piVar12 = *piVar12 + 1;
              UNLOCK();
            }
            local_128 = *local_1d0;
            plStack_120 = (longlong *)local_1d0[1];
            cVar9 = FUN_14000e560(&local_128,param_4);
            plVar10 = plStack_120;
            lVar20 = local_1e8;
            if (cVar9 == '\0') {
              if (plStack_120 != (longlong *)0x0) {
                LOCK();
                plVar24 = plStack_120 + 1;
                lVar20 = *plVar24;
                *(int *)plVar24 = (int)*plVar24 + -1;
                UNLOCK();
                if ((int)lVar20 == 1) {
                  (**(code **)*plStack_120)(plStack_120);
                  LOCK();
                  piVar12 = (int *)((longlong)plVar10 + 0xc);
                  iVar25 = *piVar12;
                  *piVar12 = *piVar12 + -1;
                  UNLOCK();
                  if (iVar25 == 1) {
                    (**(code **)(*plVar10 + 8))(plVar10);
                  }
                }
              }
            }
            else {
              local_138 = 0;
              uStack_130 = 0;
              if (local_128 == 0) {
                uStack_130._0_4_ = 0;
                local_138._0_4_ = 0;
                iVar25 = (int)local_138;
                iVar19 = (int)uStack_130;
              }
              else {
                iVar25 = *(int *)(local_128 + 0x38);
                iVar19 = *(int *)(local_128 + 0x3c) + iVar25;
                iVar22 = *(int *)(local_128 + 0x4c);
                uStack_130 = CONCAT44(iVar22,iVar19);
                local_138 = CONCAT44(iVar22,iVar25);
                if ((*(int *)(local_128 + 0x24) == 10) && (*(int *)(local_128 + 0x28) == 1)) {
                  local_118 = (longlong *)0x0;
                  uStack_110 = (longlong *)0x0;
                  local_108 = (longlong *)0x0;
                  if (plStack_120 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plStack_120 + 1) = (int)plStack_120[1] + 1;
                    UNLOCK();
                  }
                  local_148._8_8_ = plStack_120;
                  local_148._0_8_ = local_128;
                  local_170 = *(undefined1 (**) [16])(local_128 + 0x60);
                  pauVar18 = *(undefined1 (**) [16])(local_128 + 0x58);
                  plVar10 = (longlong *)0x0;
                  if (pauVar18 != local_170) {
                    plVar24 = plStack_120;
                    iVar26 = iVar25;
                    iVar21 = iVar19;
                    iVar23 = iVar22;
                    do {
                      lVar20 = *(longlong *)*pauVar18;
                      if (*(int *)(lVar20 + 0x28) == 2) {
                        if (plVar10 == local_108) {
                          FUN_140020c00(&local_118,plVar10,pauVar18);
                          goto LAB_14000ecda;
                        }
                        *plVar10 = 0;
                        plVar10[1] = 0;
                        if (*(longlong *)(*pauVar18 + 8) != 0) {
                          LOCK();
                          piVar12 = (int *)(*(longlong *)(*pauVar18 + 8) + 8);
                          *piVar12 = *piVar12 + 1;
                          UNLOCK();
                        }
                        *plVar10 = *(longlong *)*pauVar18;
                        plVar10[1] = *(longlong *)(*pauVar18 + 8);
                        uStack_110 = uStack_110 + 2;
                        plVar10 = uStack_110;
                      }
                      else {
                        local_178 = local_118;
                        plVar14 = plVar24;
                        if (local_118 != plVar10) {
                          iVar26 = *(int *)(lVar20 + 0x4c);
                          iVar21 = *(int *)(local_148._0_8_ + 0x4c);
                          iVar23 = *(int *)(lVar20 + 0x3c);
                          iVar13 = *(int *)(lVar20 + 0x38);
                          iVar1 = *(int *)(local_148._0_8_ + 0x3c);
                          iVar2 = *(int *)(local_148._0_8_ + 0x38);
                          plVar24 = local_118;
                          do {
                            iVar3 = *(int *)(*plVar24 + 0x4c);
                            dVar28 = (double)(((float)iVar3 - (float)iVar21) /
                                             ((float)iVar26 - (float)iVar21));
                            fVar31 = (float)((dVar7 - dVar28) *
                                             (double)((float)iVar2 + (float)iVar1 * fVar30) +
                                            dVar28 * (double)((float)iVar13 + (float)iVar23 * fVar30
                                                             ));
                            fVar29 = (float)((double)iVar1 * (dVar7 - dVar28) +
                                            (double)iVar23 * dVar28) * fVar30;
                            fVar27 = floorf(fVar31 - fVar29);
                            if ((int)fVar27 < iVar25) {
                              iVar25 = (int)fVar27;
                            }
                            fVar27 = ceilf(fVar29 + fVar31);
                            if (iVar19 < (int)fVar27) {
                              iVar19 = (int)fVar27;
                            }
                            if (iVar22 < iVar3) {
                              iVar22 = iVar3;
                            }
                            plVar24 = plVar24 + 2;
                          } while (plVar24 != plVar10);
                          plVar14 = (longlong *)local_148._8_8_;
                          iVar26 = iVar25;
                          iVar21 = iVar19;
                          iVar23 = iVar22;
                        }
                        if (local_118 != plVar10) {
                          FUN_140020260(local_118,plVar10);
                          uStack_110 = local_118;
                          plVar10 = local_118;
                        }
                        lVar20 = *(longlong *)*pauVar18;
                        iVar13 = *(int *)(lVar20 + 0x38);
                        bVar4 = iVar13 < iVar25;
                        iVar25 = iVar26;
                        if (bVar4) {
                          iVar25 = iVar13;
                        }
                        local_138 = CONCAT44(local_138._4_4_,iVar25);
                        iVar13 = iVar13 + *(int *)(lVar20 + 0x3c);
                        bVar4 = iVar19 < iVar13;
                        iVar19 = iVar21;
                        if (bVar4) {
                          iVar19 = iVar13;
                        }
                        bVar4 = iVar22 < *(int *)(lVar20 + 0x4c);
                        iVar22 = iVar23;
                        if (bVar4) {
                          iVar22 = *(int *)(lVar20 + 0x4c);
                        }
                        uStack_130 = CONCAT44(iVar22,iVar19);
                        if (*(longlong *)(*pauVar18 + 8) != 0) {
                          LOCK();
                          piVar12 = (int *)(*(longlong *)(*pauVar18 + 8) + 8);
                          *piVar12 = *piVar12 + 1;
                          UNLOCK();
                          plVar10 = uStack_110;
                        }
                        plVar24 = *(longlong **)(*pauVar18 + 8);
                        local_148 = *pauVar18;
                        iVar26 = iVar25;
                        iVar21 = iVar19;
                        iVar23 = iVar22;
                        if (plVar14 != (longlong *)0x0) {
                          LOCK();
                          plVar10 = plVar14 + 1;
                          lVar20 = *plVar10;
                          *(int *)plVar10 = (int)*plVar10 + -1;
                          UNLOCK();
                          if ((int)lVar20 == 1) {
                            (**(code **)*plVar14)(plVar14);
                            LOCK();
                            piVar12 = (int *)((longlong)plVar14 + 0xc);
                            iVar13 = *piVar12;
                            *piVar12 = *piVar12 + -1;
                            UNLOCK();
                            if (iVar13 == 1) {
                              (**(code **)(*plVar14 + 8))(plVar14);
                            }
                          }
LAB_14000ecda:
                          plVar10 = uStack_110;
                        }
                      }
                      pauVar18 = pauVar18 + 1;
                    } while (pauVar18 != local_170);
                    param_2 = local_168;
                  }
                  uVar8 = local_148._8_8_;
                  if ((longlong *)local_148._8_8_ != (longlong *)0x0) {
                    LOCK();
                    plVar10 = (longlong *)(local_148._8_8_ + 8);
                    lVar20 = *plVar10;
                    *(int *)plVar10 = (int)*plVar10 + -1;
                    UNLOCK();
                    if ((int)lVar20 == 1) {
                      (*(code *)**(undefined8 **)local_148._8_8_)(local_148._8_8_);
                      LOCK();
                      piVar12 = (int *)(uVar8 + 0xc);
                      iVar22 = *piVar12;
                      *piVar12 = *piVar12 + -1;
                      UNLOCK();
                      if (iVar22 == 1) {
                        (**(code **)(*(longlong *)uVar8 + 8))(uVar8);
                      }
                    }
                    plVar10 = uStack_110;
                  }
                  if (local_118 != (longlong *)0x0) {
                    FUN_140020260(local_118,plVar10);
                    uVar15 = (longlong)local_108 - (longlong)local_118 & 0xfffffffffffffff0;
                    if (0xfff < uVar15) {
                      if (0x1f < (ulonglong)((longlong)local_118 + (-8 - local_118[-1]))) {
                    /* WARNING: Subroutine does not return */
                        FUN_1402a2d34(local_118[-1],uVar15 + 0x27);
                      }
                    }
                    FUN_140004c40();
                  }
                }
                else {
                  lVar6 = *(longlong *)(local_128 + 0x60);
                  lVar16 = *(longlong *)(local_128 + 0x58);
                  if (lVar16 != lVar6) {
                    do {
                      puVar11 = (undefined8 *)FUN_1400108e0(lVar20,local_1c8,lVar16,&local_138);
                      local_138 = *puVar11;
                      uStack_130 = puVar11[1];
                      lVar16 = lVar16 + 0x10;
                    } while (lVar16 != lVar6);
                    param_1 = lVar20;
                    iVar25 = (int)local_138;
                    iVar19 = (int)uStack_130;
                    goto LAB_14000ed7e;
                  }
                }
                param_1 = local_1e8;
              }
LAB_14000ed7e:
              if ((((local_1f8 <= (int)((ulonglong)local_138 >> 0x20)) &&
                   ((int)((ulonglong)uStack_130 >> 0x20) <= local_1f4)) && (local_1f0 <= iVar25)) &&
                 (iVar19 <= local_1ec)) {
                plVar10 = (longlong *)param_2[1];
                if (plVar10 == (longlong *)param_2[2]) {
                  FUN_1400209b0(param_2,plVar10,&local_128);
                }
                else {
                  *plVar10 = 0;
                  plVar10[1] = 0;
                  if (plStack_120 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plStack_120 + 1) = (int)plStack_120[1] + 1;
                    UNLOCK();
                  }
                  *plVar10 = local_128;
                  plVar10[1] = (longlong)plStack_120;
                  param_2[1] = param_2[1] + 0x10;
                }
                plVar10 = *(longlong **)(local_128 + 0x60);
                for (plVar24 = *(longlong **)(local_128 + 0x58); plVar24 != plVar10;
                    plVar24 = plVar24 + 2) {
                  FUN_14000f520(plVar24,param_2);
                  plVar14 = (longlong *)(*plVar24 + 0x58);
                  if (*plVar14 != *(longlong *)(*plVar24 + 0x60)) {
                    FUN_14004af90(plVar14,FUN_14000f520,param_2);
                  }
                }
              }
              plVar10 = plStack_120;
              if (plStack_120 != (longlong *)0x0) {
                LOCK();
                plVar24 = plStack_120 + 1;
                lVar20 = *plVar24;
                *(int *)plVar24 = (int)*plVar24 + -1;
                UNLOCK();
                if ((int)lVar20 == 1) {
                  (**(code **)*plStack_120)(plStack_120);
                  LOCK();
                  piVar12 = (int *)((longlong)plVar10 + 0xc);
                  iVar25 = *piVar12;
                  *piVar12 = *piVar12 + -1;
                  UNLOCK();
                  if (iVar25 == 1) {
                    (**(code **)(*plVar10 + 8))(plVar10);
                  }
                }
              }
              param_4 = local_1e0;
            }
            local_1d0 = local_1d0 + 2;
          } while (local_1d0 != local_160);
          iVar19 = local_204;
          iVar25 = local_208;
        }
      }
      else {
        local_118 = (longlong *)CONCAT44(local_1ec,local_1f0);
        uStack_110 = (longlong *)CONCAT44(local_1f4,local_1f8);
        local_f8 = 0;
        local_108 = param_2;
        local_100 = param_4;
        if (*local_1d8 == 0) {
          FUN_14000f420(&local_118,*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328);
        }
        else {
          FUN_14000f420(&local_118,*local_1d8 + 0x58);
        }
      }
      if (*(char *)(param_4 + 0xd) != '\0') {
        lVar20 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
        pauVar18 = *(undefined1 (**) [16])(lVar20 + 0x348);
        for (pauVar17 = *(undefined1 (**) [16])(lVar20 + 0x340); pauVar17 != pauVar18;
            pauVar17 = pauVar17 + 1) {
          if (*(int *)(*(longlong *)*pauVar17 + 0x24) ==
              **(int **)(*(longlong *)(param_1 + 8) + 0x130)) {
            if (*(longlong *)(*pauVar17 + 8) != 0) {
              LOCK();
              piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
              *piVar12 = *piVar12 + 1;
              UNLOCK();
            }
            local_148 = *pauVar17;
            local_218 = 0;
            piVar12 = (int *)FUN_14000f570(param_1,local_1c8,local_148,&local_1b8);
            if (((*piVar12 < local_200) || (piVar12[1] < iVar25)) ||
               ((iVar19 < piVar12[2] || (local_1fc < piVar12[3])))) {
              bVar4 = false;
            }
            else {
              bVar4 = true;
            }
            uVar8 = local_148._8_8_;
            if ((longlong *)local_148._8_8_ != (longlong *)0x0) {
              LOCK();
              plVar10 = (longlong *)(local_148._8_8_ + 8);
              lVar20 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar20 == 1) {
                (*(code *)**(undefined8 **)local_148._8_8_)(local_148._8_8_);
                LOCK();
                piVar12 = (int *)(uVar8 + 0xc);
                iVar25 = *piVar12;
                *piVar12 = *piVar12 + -1;
                UNLOCK();
                if (iVar25 == 1) {
                  (**(code **)(*(longlong *)uVar8 + 8))(uVar8);
                }
              }
            }
            if (bVar4) {
              puVar11 = (undefined8 *)param_2[1];
              if (puVar11 == (undefined8 *)param_2[2]) {
                FUN_1400209b0(param_2,puVar11,pauVar17);
              }
              else {
                *puVar11 = 0;
                puVar11[1] = 0;
                if (*(longlong *)(*pauVar17 + 8) != 0) {
                  LOCK();
                  piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
                  *piVar12 = *piVar12 + 1;
                  UNLOCK();
                }
                *puVar11 = *(undefined8 *)*pauVar17;
                puVar11[1] = *(undefined8 *)(*pauVar17 + 8);
                param_2[1] = param_2[1] + 0x10;
              }
            }
          }
          iVar19 = local_204;
          iVar25 = local_208;
        }
        lVar20 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
        pauVar18 = *(undefined1 (**) [16])(lVar20 + 0x390);
        for (pauVar17 = *(undefined1 (**) [16])(lVar20 + 0x388); pauVar17 != pauVar18;
            pauVar17 = pauVar17 + 1) {
          if (*(longlong *)(*pauVar17 + 8) != 0) {
            LOCK();
            piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
            *piVar12 = *piVar12 + 1;
            UNLOCK();
          }
          local_148 = *pauVar17;
          local_218 = 0;
          piVar12 = (int *)FUN_14000f570(param_1,local_1c8,local_148,&local_1b8);
          if (((*piVar12 < local_200) || (piVar12[1] < local_208)) ||
             ((local_204 < piVar12[2] || (local_1fc < piVar12[3])))) {
            bVar4 = false;
          }
          else {
            bVar4 = true;
          }
          uVar8 = local_148._8_8_;
          if ((longlong *)local_148._8_8_ != (longlong *)0x0) {
            LOCK();
            plVar10 = (longlong *)(local_148._8_8_ + 8);
            lVar20 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar20 == 1) {
              (*(code *)**(undefined8 **)local_148._8_8_)(local_148._8_8_);
              LOCK();
              piVar12 = (int *)(uVar8 + 0xc);
              iVar25 = *piVar12;
              *piVar12 = *piVar12 + -1;
              UNLOCK();
              if (iVar25 == 1) {
                (**(code **)(*(longlong *)uVar8 + 8))(uVar8);
              }
            }
          }
          if (bVar4) {
            puVar11 = (undefined8 *)param_2[1];
            if (puVar11 == (undefined8 *)param_2[2]) {
              FUN_1400209b0(param_2,puVar11,pauVar17);
            }
            else {
              *puVar11 = 0;
              puVar11[1] = 0;
              if (*(longlong *)(*pauVar17 + 8) != 0) {
                LOCK();
                piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
                *piVar12 = *piVar12 + 1;
                UNLOCK();
              }
              *puVar11 = *(undefined8 *)*pauVar17;
              puVar11[1] = *(undefined8 *)(*pauVar17 + 8);
              param_2[1] = param_2[1] + 0x10;
            }
          }
        }
        lVar20 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
        pauVar18 = *(undefined1 (**) [16])(lVar20 + 0x360);
        for (pauVar17 = *(undefined1 (**) [16])(lVar20 + 0x358); pauVar17 != pauVar18;
            pauVar17 = pauVar17 + 1) {
          if (*(longlong *)(*pauVar17 + 8) != 0) {
            LOCK();
            piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
            *piVar12 = *piVar12 + 1;
            UNLOCK();
          }
          local_148 = *pauVar17;
          local_218 = 0;
          piVar12 = (int *)FUN_14000f570(param_1,local_1c8,local_148,&local_1b8);
          if ((((*piVar12 < local_200) || (piVar12[1] < local_208)) || (local_204 < piVar12[2])) ||
             (local_1fc < piVar12[3])) {
            bVar4 = false;
          }
          else {
            bVar4 = true;
          }
          uVar8 = local_148._8_8_;
          if ((longlong *)local_148._8_8_ != (longlong *)0x0) {
            LOCK();
            plVar10 = (longlong *)(local_148._8_8_ + 8);
            lVar20 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar20 == 1) {
              (*(code *)**(undefined8 **)local_148._8_8_)(local_148._8_8_);
              LOCK();
              piVar12 = (int *)(uVar8 + 0xc);
              iVar25 = *piVar12;
              *piVar12 = *piVar12 + -1;
              UNLOCK();
              if (iVar25 == 1) {
                (**(code **)(*(longlong *)uVar8 + 8))(uVar8);
              }
            }
          }
          if (bVar4) {
            puVar11 = (undefined8 *)param_2[1];
            if (puVar11 == (undefined8 *)param_2[2]) {
              FUN_1400209b0(param_2,puVar11,pauVar17);
            }
            else {
              *puVar11 = 0;
              puVar11[1] = 0;
              if (*(longlong *)(*pauVar17 + 8) != 0) {
                LOCK();
                piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
                *piVar12 = *piVar12 + 1;
                UNLOCK();
              }
              *puVar11 = *(undefined8 *)*pauVar17;
              puVar11[1] = *(undefined8 *)(*pauVar17 + 8);
              param_2[1] = param_2[1] + 0x10;
            }
          }
        }
        lVar20 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
        pauVar18 = *(undefined1 (**) [16])(lVar20 + 0x378);
        for (pauVar17 = *(undefined1 (**) [16])(lVar20 + 0x370); pauVar17 != pauVar18;
            pauVar17 = pauVar17 + 1) {
          if (*(longlong *)(*pauVar17 + 8) != 0) {
            LOCK();
            piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
            *piVar12 = *piVar12 + 1;
            UNLOCK();
          }
          local_148 = *pauVar17;
          local_218 = 0;
          piVar12 = (int *)FUN_14000f570(param_1,local_1c8,local_148,&local_1b8);
          if (((*piVar12 < local_200) || (piVar12[1] < local_208)) ||
             ((local_204 < piVar12[2] || (local_1fc < piVar12[3])))) {
            bVar4 = false;
          }
          else {
            bVar4 = true;
          }
          uVar8 = local_148._8_8_;
          if ((longlong *)local_148._8_8_ != (longlong *)0x0) {
            LOCK();
            plVar10 = (longlong *)(local_148._8_8_ + 8);
            lVar20 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar20 == 1) {
              (*(code *)**(undefined8 **)local_148._8_8_)(local_148._8_8_);
              LOCK();
              piVar12 = (int *)(uVar8 + 0xc);
              iVar25 = *piVar12;
              *piVar12 = *piVar12 + -1;
              UNLOCK();
              if (iVar25 == 1) {
                (**(code **)(*(longlong *)uVar8 + 8))(uVar8);
              }
            }
          }
          if (bVar4) {
            puVar11 = (undefined8 *)param_2[1];
            if (puVar11 == (undefined8 *)param_2[2]) {
              FUN_1400209b0(param_2,puVar11,pauVar17);
            }
            else {
              *puVar11 = 0;
              puVar11[1] = 0;
              if (*(longlong *)(*pauVar17 + 8) != 0) {
                LOCK();
                piVar12 = (int *)(*(longlong *)(*pauVar17 + 8) + 8);
                *piVar12 = *piVar12 + 1;
                UNLOCK();
              }
              *puVar11 = *(undefined8 *)*pauVar17;
              puVar11[1] = *(undefined8 *)(*pauVar17 + 8);
              param_2[1] = param_2[1] + 0x10;
            }
          }
        }
      }
      lVar20 = param_2[1] - *param_2 >> 4;
      plVar10 = (longlong *)local_1d8[1];
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        plVar24 = plVar10 + 1;
        lVar6 = *plVar24;
        *(int *)plVar24 = (int)*plVar24 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar10)(plVar10);
          LOCK();
          piVar12 = (int *)((longlong)plVar10 + 0xc);
          iVar25 = *piVar12;
          *piVar12 = *piVar12 + -1;
          UNLOCK();
          if (iVar25 == 1) {
            (**(code **)(*plVar10 + 8))(plVar10);
          }
        }
      }
      goto LAB_14000f3b8;
    }
  }
  plVar10 = (longlong *)param_3[1];
  if (plVar10 != (longlong *)0x0) {
    LOCK();
    plVar24 = plVar10 + 1;
    lVar20 = *plVar24;
    *(int *)plVar24 = (int)*plVar24 + -1;
    UNLOCK();
    if ((int)lVar20 == 1) {
      (**(code **)*plVar10)(plVar10);
      LOCK();
      piVar12 = (int *)((longlong)plVar10 + 0xc);
      iVar25 = *piVar12;
      *piVar12 = *piVar12 + -1;
      UNLOCK();
      if (iVar25 == 1) {
        (**(code **)(*plVar10 + 8))(plVar10);
      }
    }
  }
  lVar20 = 0;
LAB_14000f3b8:
  return lVar20;
}


=== FUN_1400dc970 1400dc970

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400dc970(longlong param_1,longlong *param_2,char param_3)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong *plVar8;
  char cVar9;
  longlong lVar10;
  undefined1 auStack_b8 [32];
  undefined4 local_98;
  undefined8 *local_88;
  longlong *local_80;
  char local_78;
  longlong *local_70;
  longlong local_68;
  longlong *plStack_60;
  longlong local_58;
  longlong *plStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  cVar9 = '\0';
  lVar10 = *(longlong *)(param_1 + 0xf8);
  plVar7 = *(longlong **)(lVar10 + 0xf0);
  local_70 = param_2;
  if (plVar7 != *(longlong **)(lVar10 + 0xf8)) {
    do {
      if (*plVar7 == *param_2) {
        if (param_3 == '\0') goto LAB_1400dcc96;
        FUN_14004d050(plVar7 + 2);
        plVar7 = *(longlong **)(*(longlong *)(lVar10 + 0xf8) + -8);
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar8 = plVar7 + 1;
          lVar3 = *plVar8;
          *(int *)plVar8 = (int)*plVar8 + -1;
          UNLOCK();
          if ((int)lVar3 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar1 = (int *)((longlong)plVar7 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        *(longlong *)(lVar10 + 0xf8) = *(longlong *)(lVar10 + 0xf8) + -0x10;
        goto LAB_1400dca7a;
      }
      plVar7 = plVar7 + 2;
    } while (plVar7 != *(longlong **)(lVar10 + 0xf8));
  }
  plVar7 = *(longlong **)(lVar10 + 0xf8);
  if (plVar7 == *(longlong **)(lVar10 + 0x100)) {
    FUN_1400209b0((longlong *)(lVar10 + 0xf0),plVar7,param_2);
  }
  else {
    *plVar7 = 0;
    plVar7[1] = 0;
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *plVar7 = *param_2;
    plVar7[1] = param_2[1];
    *(longlong *)(lVar10 + 0xf8) = *(longlong *)(lVar10 + 0xf8) + 0x10;
  }
  cVar9 = '\x01';
LAB_1400dca7a:
  local_58 = 0;
  plStack_50 = (longlong *)0x0;
  local_98 = 0;
  local_58 = FUN_1402cebe8(*param_2,0,&ChuniChartObject::RTTI_Type_Descriptor,
                           &ChuniNote::RTTI_Type_Descriptor);
  if (local_58 == 0) {
    local_58 = 0;
    plStack_50 = (longlong *)0x0;
  }
  else {
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_50 = (longlong *)param_2[1];
  }
  if (local_58 != 0) {
    local_88 = (undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf0);
    local_80 = &local_58;
    local_68 = 0;
    plStack_60 = (longlong *)0x0;
    local_78 = cVar9;
    FUN_140047d60(local_58,&local_68);
    lVar10 = local_68;
    puVar4 = local_88;
    if (*(int *)(*local_80 + 0x4c) == *(int *)(local_68 + 0x4c)) {
      plVar7 = (longlong *)local_88[1];
      for (plVar8 = (longlong *)*local_88; plVar8 != plVar7; plVar8 = plVar8 + 2) {
        if (*plVar8 == local_68) {
          if (local_78 == '\0') {
            FUN_14004d050(plVar8 + 2,plVar7);
            plVar7 = *(longlong **)(puVar4[1] + -8);
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar7 + 1;
              lVar3 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            plVar7 = puVar4 + 1;
            *plVar7 = *plVar7 + -0x10;
          }
          goto LAB_1400dcbe8;
        }
      }
      if (local_78 != '\0') {
        if (plVar7 == (longlong *)local_88[2]) {
          FUN_1400209b0(local_88,plVar7,&local_68);
          lVar10 = local_68;
        }
        else {
          *plVar7 = 0;
          plVar7[1] = 0;
          if (plStack_60 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
            UNLOCK();
          }
          *plVar7 = local_68;
          plVar7[1] = (longlong)plStack_60;
          local_88[1] = local_88[1] + 0x10;
        }
      }
    }
LAB_1400dcbe8:
    plVar5 = plStack_60;
    plVar7 = *(longlong **)(lVar10 + 0x60);
    for (plVar8 = *(longlong **)(lVar10 + 0x58); plVar8 != plVar7; plVar8 = plVar8 + 2) {
      FUN_1400dce00(plVar8,&local_88);
      plVar6 = (longlong *)(*plVar8 + 0x58);
      if (*plVar6 != *(longlong *)(*plVar8 + 0x60)) {
        FUN_14004af90(plVar6,FUN_1400dce00,&local_88);
      }
    }
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar7 = plVar5 + 1;
      lVar10 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar1 = (int *)((longlong)plVar5 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
  }
  plVar7 = plStack_50;
  if (plStack_50 != (longlong *)0x0) {
    LOCK();
    plVar8 = plStack_50 + 1;
    lVar10 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar10 == 1) {
      (**(code **)*plStack_50)(plStack_50);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
LAB_1400dcc96:
  plVar7 = (longlong *)param_2[1];
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar7 + 1;
    lVar10 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar10 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return;
}


=== FUN_1400a7de0 1400a7de0

bool FUN_1400a7de0(undefined8 param_1,longlong param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong lVar6;
  longlong lVar7;
  
  if (*(longlong *)(param_2 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_2 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = *(longlong **)(param_2 + 0x100);
  lVar5 = *(longlong *)(*(longlong *)(param_2 + 0xf8) + 0xf0);
  lVar6 = *(longlong *)(*(longlong *)(param_2 + 0xf8) + 0xf8);
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar7 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  if (lVar5 == lVar6) {
    return false;
  }
  return *(int *)(param_3 + 0x48) == 6;
}


=== FUN_1400a7e90 1400a7e90

undefined8 FUN_1400a7e90(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 *puVar10;
  undefined1 local_18 [16];
  
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar5 = *(longlong *)(lVar4 + 0xf8);
  plVar6 = *(longlong **)(lVar4 + 0x100);
  puVar10 = (undefined4 *)FUN_140010320(*(longlong *)(param_1 + 0x68) + 0x108,local_18,lVar5 + 0xf0)
  ;
  uVar7 = puVar10[1];
  uVar8 = puVar10[2];
  uVar9 = puVar10[3];
  *(undefined4 *)(param_1 + 0x78) = *puVar10;
  *(undefined4 *)(param_1 + 0x7c) = uVar7;
  *(undefined4 *)(param_1 + 0x80) = uVar8;
  *(undefined4 *)(param_1 + 0x84) = uVar9;
  *(undefined1 *)(lVar5 + 0x108) = 1;
  *(undefined8 *)(lVar5 + 0x110) = 0;
  *(undefined4 *)(lVar5 + 0x10c) = *(undefined4 *)(param_1 + 0x7c);
  *(undefined4 *)(lVar5 + 0x118) = 0x3f800000;
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return 1;
}


=== FUN_1400a7f50 1400a7f50

void FUN_1400a7f50(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  char cVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  float fVar8;
  float fVar9;
  undefined1 local_28 [12];
  float local_1c;
  int local_10;
  
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar5 = *(longlong *)(lVar4 + 0xf8);
  plVar6 = *(longlong **)(lVar4 + 0x100);
  fVar8 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,(int)((float)(int)param_3 * fVar8),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar8));
  local_1c = local_1c - *(float *)(param_1 + 0x18);
  cVar3 = *(char *)(*(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180) + 0xc
                   );
  iVar7 = 0x20;
  if (cVar3 == '\0') {
    iVar7 = 0x10;
  }
  fVar9 = (float)iVar7 - *(float *)(param_1 + 0x80);
  fVar8 = (float)(int)(-(uint)(cVar3 != '\0') & 0xfffffff0) - *(float *)(param_1 + 0x78);
  if (fVar8 <= local_1c) {
    fVar8 = local_1c;
  }
  if (fVar8 <= fVar9) {
    fVar9 = fVar8;
  }
  *(int *)(lVar5 + 0x110) = (int)fVar9;
  local_10 = local_10 - *(int *)(param_1 + 0x24);
  iVar7 = -*(int *)(param_1 + 0x7c);
  if (-*(int *)(param_1 + 0x7c) <= local_10) {
    iVar7 = local_10;
  }
  *(int *)(lVar5 + 0x114) = iVar7;
  *(int *)(param_1 + 0x8c) = iVar7;
  *(float *)(param_1 + 0x88) = fVar9;
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return;
}


=== FUN_1400a80b0 1400a80b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a80b0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  int iVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong lVar10;
  longlong *plVar11;
  longlong *plVar12;
  longlong *plVar13;
  undefined1 auStack_138 [32];
  undefined4 local_118;
  longlong local_108;
  longlong *local_100;
  int local_f8;
  int local_f4;
  longlong *local_f0;
  longlong *local_e8;
  longlong local_e0;
  longlong *local_d8;
  longlong *plStack_d0;
  longlong local_c8;
  char *local_c0;
  undefined1 local_b8;
  char local_b0 [8];
  longlong *local_a8;
  longlong *plStack_a0;
  longlong *local_98;
  longlong *plStack_90;
  longlong *local_88;
  longlong *plStack_80;
  longlong local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  lVar10 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar10 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar10 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_e0 = *(longlong *)(lVar10 + 0xf8);
  local_e8 = *(longlong **)(lVar10 + 0x100);
  local_f8 = (int)*(float *)(param_1 + 0x88);
  local_a8 = *(longlong **)(local_e0 + 0xf0);
  plVar13 = *(longlong **)(local_e0 + 0xf8);
  local_108 = param_1;
  local_100 = plVar13;
  local_48 = local_e0;
  plStack_40 = local_e8;
  if (local_a8 != plVar13) {
    do {
      plVar11 = local_a8;
      local_78 = 0;
      plStack_70 = (longlong *)0x0;
      local_118 = 0;
      local_78 = FUN_1402cebe8(*local_a8,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniNote::RTTI_Type_Descriptor);
      if (local_78 == 0) {
        local_78 = 0;
        plStack_70 = (longlong *)0x0;
      }
      else {
        if (plVar11[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar11[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plStack_70 = (longlong *)plVar11[1];
      }
      lVar10 = local_78;
      local_f0 = plStack_70;
      if (local_78 == 0) {
        local_68 = (longlong *)0x0;
        plStack_60 = (longlong *)0x0;
        local_118 = 0;
        local_68 = (longlong *)
                   FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                 &ChuniChartEventBPMChange::RTTI_Type_Descriptor);
        if (local_68 == (longlong *)0x0) {
          local_68 = (longlong *)0x0;
          plStack_60 = (longlong *)0x0;
        }
        else {
          if (plVar11[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar11[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plStack_60 = (longlong *)plVar11[1];
        }
        plVar2 = plStack_60;
        plVar13 = local_68;
        if (local_68 == (longlong *)0x0) {
          local_58 = (longlong *)0x0;
          plStack_50 = (longlong *)0x0;
          local_118 = 0;
          local_58 = (longlong *)
                     FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniChartEventTimeline::RTTI_Type_Descriptor);
          if (local_58 == (longlong *)0x0) {
            local_58 = (longlong *)0x0;
            plStack_50 = (longlong *)0x0;
          }
          else {
            if (plVar11[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar11[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plStack_50 = (longlong *)plVar11[1];
          }
          plVar12 = plStack_50;
          plVar13 = local_58;
          if (local_58 == (longlong *)0x0) {
            local_98 = (longlong *)0x0;
            plStack_90 = (longlong *)0x0;
            local_118 = 0;
            local_98 = (longlong *)
                       FUN_1402cebe8(*plVar11,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                     &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor);
            if (local_98 == (longlong *)0x0) {
              local_98 = (longlong *)0x0;
              plStack_90 = (longlong *)0x0;
            }
            else {
              if (plVar11[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar11[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              plStack_90 = (longlong *)plVar11[1];
            }
            plVar11 = plStack_90;
            plVar13 = local_98;
            if (local_98 != (longlong *)0x0) {
              local_f4 = *(int *)(param_1 + 0x8c) + (int)local_98[4];
              local_88 = (longlong *)0x0;
              plStack_80 = (longlong *)0x0;
              FUN_1400acdd0(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x248,&local_88,
                            (int)local_98[1]);
              plVar7 = local_88;
              if ((char)local_88[4] == '\0') {
                if (plVar11 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
                  UNLOCK();
                }
                local_88[2] = (longlong)plVar13;
                plVar8 = (longlong *)local_88[3];
                local_88[3] = (longlong)plVar11;
                if (plVar8 != (longlong *)0x0) {
                  LOCK();
                  plVar3 = plVar8 + 1;
                  lVar10 = *plVar3;
                  *(int *)plVar3 = (int)*plVar3 + -1;
                  UNLOCK();
                  if ((int)lVar10 == 1) {
                    (**(code **)*plVar8)(plVar8);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar8 + 0xc);
                    iVar4 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar4 == 1) {
                      (**(code **)(*plVar8 + 8))(plVar8);
                    }
                  }
                }
                (**(code **)(*plVar13 + 0x10))(plVar13,plVar7 + 5);
                *(undefined1 *)(plVar7 + 4) = 1;
                param_1 = local_108;
              }
              *(int *)(plVar13 + 4) = local_f4;
              (**(code **)(*plVar13 + 0x10))(plVar13);
              plVar13 = plStack_80;
              lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 400);
              if (plStack_80 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                UNLOCK();
              }
              local_d8 = local_88;
              plStack_d0 = plStack_80;
              if ((0 < *(int *)(lVar10 + 0x10)) && ((char)plVar7[1] == '\0')) {
                *(undefined1 *)(plVar7 + 1) = 1;
                puVar6 = *(undefined8 **)(lVar10 + 0x30);
                if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
                  FUN_140020c00(lVar10 + 0x28,puVar6,&local_d8);
                }
                else {
                  *puVar6 = 0;
                  puVar6[1] = 0;
                  if (plStack_80 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                    UNLOCK();
                  }
                  *puVar6 = plVar7;
                  puVar6[1] = plStack_80;
                  *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
                }
              }
              plVar7 = plStack_d0;
              if (plStack_d0 != (longlong *)0x0) {
                LOCK();
                plVar8 = plStack_d0 + 1;
                lVar10 = *plVar8;
                *(int *)plVar8 = (int)*plVar8 + -1;
                UNLOCK();
                if ((int)lVar10 == 1) {
                  (**(code **)*plStack_d0)(plStack_d0);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar7 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar7 + 8))(plVar7);
                  }
                }
              }
              if (plVar13 != (longlong *)0x0) {
                LOCK();
                plVar7 = plVar13 + 1;
                lVar10 = *plVar7;
                *(int *)plVar7 = (int)*plVar7 + -1;
                UNLOCK();
                if ((int)lVar10 == 1) {
                  (**(code **)*plVar13)(plVar13);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar13 + 0xc);
                  iVar4 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar4 == 1) {
                    (**(code **)(*plVar13 + 8))(plVar13);
                  }
                }
              }
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar11 + 1;
              lVar10 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  lVar10 = *plVar11;
                  goto LAB_1400a8913;
                }
              }
            }
          }
          else {
            iVar4 = *(int *)(param_1 + 0x8c);
            lVar10 = local_58[4];
            local_88 = (longlong *)0x0;
            plStack_80 = (longlong *)0x0;
            FUN_1400aceb0(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x238,&local_88,
                          (int)local_58[1]);
            plVar7 = local_88;
            if ((char)local_88[4] == '\0') {
              if (plVar12 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
                UNLOCK();
              }
              local_88[2] = (longlong)plVar13;
              plVar11 = (longlong *)local_88[3];
              local_88[3] = (longlong)plVar12;
              if (plVar11 != (longlong *)0x0) {
                LOCK();
                plVar8 = plVar11 + 1;
                lVar9 = *plVar8;
                *(int *)plVar8 = (int)*plVar8 + -1;
                UNLOCK();
                if ((int)lVar9 == 1) {
                  (**(code **)*plVar11)(plVar11);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar5 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar5 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
              (**(code **)(*plVar13 + 0x10))(plVar13,plVar7 + 5);
              *(undefined1 *)(plVar7 + 4) = 1;
            }
            *(int *)(plVar13 + 4) = iVar4 + (int)lVar10;
            (**(code **)(*plVar13 + 0x10))(plVar13);
            plVar11 = plStack_80;
            lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(local_108 + 0x68) + 0xe8) + 400);
            if (plStack_80 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
              UNLOCK();
            }
            local_98 = local_88;
            plStack_90 = plStack_80;
            if ((0 < *(int *)(lVar10 + 0x10)) && ((char)plVar7[1] == '\0')) {
              *(undefined1 *)(plVar7 + 1) = 1;
              puVar6 = *(undefined8 **)(lVar10 + 0x30);
              if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
                FUN_140020c00(lVar10 + 0x28,puVar6,&local_98);
              }
              else {
                *puVar6 = 0;
                puVar6[1] = 0;
                if (plStack_80 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
                  UNLOCK();
                }
                *puVar6 = plVar7;
                puVar6[1] = plStack_80;
                *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
              }
            }
            plVar13 = plStack_90;
            if (plStack_90 != (longlong *)0x0) {
              LOCK();
              plVar7 = plStack_90 + 1;
              lVar10 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plStack_90)(plStack_90);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar11 + 1;
              lVar10 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar4 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar4 == 1) {
                  lVar10 = *plVar11;
LAB_1400a8913:
                  (**(code **)(lVar10 + 8))(plVar11);
                }
              }
            }
          }
          if (plVar12 != (longlong *)0x0) {
            LOCK();
            plVar13 = plVar12 + 1;
            lVar10 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plVar12)(plVar12);
              LOCK();
              piVar1 = (int *)((longlong)plVar12 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar12 + 8))(plVar12);
              }
            }
          }
          plVar11 = local_a8;
        }
        else {
          iVar4 = *(int *)(param_1 + 0x8c);
          lVar10 = local_68[4];
          local_a8 = (longlong *)0x0;
          plStack_a0 = (longlong *)0x0;
          FUN_1400acf90(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x228,&local_a8,
                        (int)local_68[1]);
          plVar12 = local_a8;
          if ((char)local_a8[4] == '\0') {
            if (plVar2 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar2 + 1) = (int)plVar2[1] + 1;
              UNLOCK();
            }
            local_a8[2] = (longlong)plVar13;
            plVar7 = (longlong *)local_a8[3];
            local_a8[3] = (longlong)plVar2;
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar8 = plVar7 + 1;
              lVar9 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar9 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar5 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar5 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            (**(code **)(*plVar13 + 0x10))(plVar13,plVar12 + 5);
            *(undefined1 *)(plVar12 + 4) = 1;
          }
          *(int *)(plVar13 + 4) = iVar4 + (int)lVar10;
          (**(code **)(*plVar13 + 0x10))(plVar13);
          plVar13 = plStack_a0;
          lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(local_108 + 0x68) + 0xe8) + 400);
          if (plStack_a0 != (longlong *)0x0) {
            LOCK();
            *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
            UNLOCK();
          }
          local_98 = local_a8;
          plStack_90 = plStack_a0;
          if ((0 < *(int *)(lVar10 + 0x10)) && ((char)plVar12[1] == '\0')) {
            *(undefined1 *)(plVar12 + 1) = 1;
            puVar6 = *(undefined8 **)(lVar10 + 0x30);
            if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
              FUN_140020c00(lVar10 + 0x28,puVar6,&local_98);
            }
            else {
              *puVar6 = 0;
              puVar6[1] = 0;
              if (plStack_a0 != (longlong *)0x0) {
                LOCK();
                *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
                UNLOCK();
              }
              *puVar6 = plVar12;
              puVar6[1] = plStack_a0;
              *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
            }
          }
          plVar12 = plStack_90;
          if (plStack_90 != (longlong *)0x0) {
            LOCK();
            plVar7 = plStack_90 + 1;
            lVar10 = *plVar7;
            *(int *)plVar7 = (int)*plVar7 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plStack_90)(plStack_90);
              LOCK();
              piVar1 = (int *)((longlong)plVar12 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar12 + 8))(plVar12);
              }
            }
          }
          if (plVar13 != (longlong *)0x0) {
            LOCK();
            plVar12 = plVar13 + 1;
            lVar10 = *plVar12;
            *(int *)plVar12 = (int)*plVar12 + -1;
            UNLOCK();
            if ((int)lVar10 == 1) {
              (**(code **)*plVar13)(plVar13);
              LOCK();
              piVar1 = (int *)((longlong)plVar13 + 0xc);
              iVar4 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar4 == 1) {
                (**(code **)(*plVar13 + 8))(plVar13);
              }
            }
          }
        }
        if (plVar2 != (longlong *)0x0) {
          LOCK();
          plVar13 = plVar2 + 1;
          lVar10 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar10 == 1) {
            (**(code **)*plVar2)(plVar2);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        plVar13 = local_100;
        param_1 = local_108;
      }
      else {
        local_a8 = (longlong *)0x0;
        plStack_a0 = (longlong *)0x0;
        FUN_1400ad070(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x218,&local_a8,
                      *(undefined4 *)(local_78 + 0x20));
        plVar2 = local_a8;
        FUN_1400eff70(local_a8,&local_78);
        *(int *)(lVar10 + 0x38) = *(int *)(lVar10 + 0x38) + local_f8;
        *(int *)(lVar10 + 0x4c) = *(int *)(lVar10 + 0x4c) + *(int *)(param_1 + 0x8c);
        *(uint *)(lVar10 + 0x48) = *(uint *)(lVar10 + 0x48) | 5;
        FUN_1400f00e0(plVar2);
        plVar12 = plStack_a0;
        lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 400);
        if (plStack_a0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
          UNLOCK();
        }
        local_98 = local_a8;
        plStack_90 = plStack_a0;
        if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar10 + 0x10))) &&
           ((char)plVar2[1] == '\0')) {
          *(undefined1 *)(plVar2 + 1) = 1;
          puVar6 = *(undefined8 **)(lVar10 + 0x30);
          if (puVar6 == *(undefined8 **)(lVar10 + 0x38)) {
            FUN_140020c00(lVar10 + 0x28,puVar6,&local_98);
          }
          else {
            *puVar6 = 0;
            puVar6[1] = 0;
            if (plStack_a0 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_a0 + 1) = (int)plStack_a0[1] + 1;
              UNLOCK();
            }
            *puVar6 = plVar2;
            puVar6[1] = plStack_a0;
            *(longlong *)(lVar10 + 0x30) = *(longlong *)(lVar10 + 0x30) + 0x10;
          }
        }
        plVar2 = plStack_90;
        if (plStack_90 != (longlong *)0x0) {
          LOCK();
          plVar7 = plStack_90 + 1;
          lVar10 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar10 == 1) {
            (**(code **)*plStack_90)(plStack_90);
            LOCK();
            piVar1 = (int *)((longlong)plVar2 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar2 + 8))(plVar2);
            }
          }
        }
        if (plVar12 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar12 + 1;
          lVar10 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar10 == 1) {
            (**(code **)*plVar12)(plVar12);
            LOCK();
            piVar1 = (int *)((longlong)plVar12 + 0xc);
            iVar4 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar4 == 1) {
              (**(code **)(*plVar12 + 8))(plVar12);
            }
          }
        }
      }
      plVar2 = local_f0;
      if (local_f0 != (longlong *)0x0) {
        LOCK();
        plVar12 = local_f0 + 1;
        lVar10 = *plVar12;
        *(int *)plVar12 = (int)*plVar12 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
          (**(code **)*local_f0)(local_f0);
          LOCK();
          piVar1 = (int *)((longlong)plVar2 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar2 + 8))(plVar2);
          }
        }
      }
      local_a8 = plVar11 + 2;
    } while (local_a8 != plVar13);
  }
  plVar2 = local_e8;
  local_b0[0] = '\0';
  lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
  plVar13 = *(longlong **)(lVar10 + 0x330);
  for (plVar11 = *(longlong **)(lVar10 + 0x328); plVar11 != plVar13; plVar11 = plVar11 + 2) {
    FUN_1400a8e30(plVar11,param_1);
    plVar12 = (longlong *)(*plVar11 + 0x58);
    if (*plVar12 != *(longlong *)(*plVar11 + 0x60)) {
      FUN_14004af90(plVar12,FUN_1400a8e30,param_1);
    }
  }
  local_c0 = local_b0;
  local_b8 = 0;
  lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
  plVar13 = *(longlong **)(lVar10 + 0x330);
  local_c8 = param_1;
  for (plVar11 = *(longlong **)(lVar10 + 0x328); plVar11 != plVar13; plVar11 = plVar11 + 2) {
    FUN_1400a9180(plVar11,&local_c8);
    plVar12 = (longlong *)(*plVar11 + 0x58);
    if (*plVar12 != *(longlong *)(*plVar11 + 0x60)) {
      FUN_14004af90(plVar12,FUN_1400a9180,&local_c8);
    }
  }
  *(undefined1 *)(local_e0 + 0x108) = 0;
  if (local_b0[0] == '\0') {
    lVar10 = *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180);
    FUN_140048f50(lVar10,lVar10 + 0x328);
  }
  else {
    FUN_1400cff60(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8));
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
    MessageBeep(0x40);
  }
  if (plVar2 != (longlong *)0x0) {
    LOCK();
    plVar13 = plVar2 + 1;
    lVar10 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar10 == 1) {
      (**(code **)*plVar2)(plVar2);
      LOCK();
      piVar1 = (int *)((longlong)plVar2 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar2 + 8))(plVar2);
      }
    }
  }
  return;
}


