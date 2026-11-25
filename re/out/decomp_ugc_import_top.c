=== FUN_14007d5e0 14007d5e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14007d5e0(longlong param_1,longlong *param_2,char param_3)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  longlong *plVar4;
  short *psVar5;
  short sVar6;
  undefined4 uVar7;
  short *******pppppppsVar8;
  short *******pppppppsVar9;
  ulonglong uVar10;
  longlong *plVar11;
  longlong lVar12;
  undefined1 auStack_1e8 [32];
  undefined1 local_1c8;
  longlong *local_1c0;
  undefined8 local_1b0;
  undefined8 uStack_1a8;
  undefined8 local_1a0;
  undefined8 local_198;
  longlong *local_190;
  longlong local_188;
  longlong *plStack_180;
  undefined8 local_178;
  short *******local_170;
  undefined8 uStack_168;
  longlong local_160;
  ulonglong local_158;
  longlong local_148 [9];
  longlong alStack_100 [23];
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_1e8;
  local_1c0 = param_2;
  local_190 = param_2;
  if (*param_2 == 0) {
    plVar4 = (longlong *)param_2[1];
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar11 = plVar4 + 1;
      lVar12 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar12 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    return 0;
  }
  if (*(longlong *)(param_1 + 0x38) != *(longlong *)(param_1 + 0x40)) {
    FUN_140020260();
    *(undefined8 *)(param_1 + 0x40) = *(undefined8 *)(param_1 + 0x38);
  }
  if (*(longlong *)(param_1 + 0x50) != *(longlong *)(param_1 + 0x58)) {
    *(longlong *)(param_1 + 0x58) = *(longlong *)(param_1 + 0x50);
  }
  if (*(longlong *)(param_1 + 0x80) != *(longlong *)(param_1 + 0x88)) {
    *(longlong *)(param_1 + 0x88) = *(longlong *)(param_1 + 0x80);
  }
  *(undefined4 *)(param_1 + 0x98) = 0;
  *(undefined1 *)(param_1 + 200) = 0;
  FUN_140007970(param_1 + 0x28,local_1c0);
  *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 0x239) = 1;
  *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 0x23a) = 1;
  **(undefined4 **)(param_1 + 0x28) = 0x300;
  *(undefined4 *)(param_1 + 0x9c) = 0;
  FUN_1402d2e00(local_148,0,0xf8);
  FUN_140056be0(local_148,param_1 + 8);
  uStack_168 = 0;
  local_158 = 7;
  local_170 = (short *******)0x0;
LAB_14007d754:
  uVar10 = local_158;
  pppppppsVar8 = local_170;
LAB_14007d760:
  local_160 = 0;
  pppppppsVar9 = (short *******)&local_170;
  if (7 < uVar10) {
    pppppppsVar9 = pppppppsVar8;
  }
  *(short *)pppppppsVar9 = 0;
  do {
    plVar4 = *(longlong **)((longlong)alStack_100 + (longlong)*(int *)(local_148[0] + 4));
    if (*(longlong *)plVar4[7] == 0) {
LAB_14007d7b8:
      sVar6 = (**(code **)(*plVar4 + 0x38))();
    }
    else {
      iVar2 = *(int *)plVar4[10];
      if (iVar2 < 1) goto LAB_14007d7b8;
      *(int *)plVar4[10] = iVar2 + -1;
      psVar5 = *(short **)plVar4[7];
      *(short **)plVar4[7] = psVar5 + 1;
      sVar6 = *psVar5;
    }
    if (((sVar6 == -1) || (sVar6 == 10)) || (sVar6 == 0xd)) break;
    FUN_1400027d0(&local_170,sVar6);
  } while( true );
  if (local_160 == 0) goto code_r0x00014007d7ee;
  pppppppsVar8 = (short *******)&local_170;
  if (7 < local_158) {
    pppppppsVar8 = local_170;
  }
  if (*(short *)pppppppsVar8 != 0x40) {
    pppppppsVar9 = (short *******)&local_170;
    if (7 < local_158) {
      pppppppsVar9 = local_170;
    }
    uVar10 = local_158;
    pppppppsVar8 = local_170;
    if (*(short *)pppppppsVar9 != 0x23) goto LAB_14007d760;
  }
  local_188 = 0;
  plStack_180 = (longlong *)0x0;
  local_178 = 0;
  local_1b0 = 0;
  uStack_1a8 = 0;
  local_1a0 = 0;
  local_198 = 0;
  if (local_160 == 0) {
                    /* WARNING: Subroutine does not return */
    FUN_140008620();
  }
  lVar12 = -1;
  if (local_160 + -1 != -1) {
    lVar12 = local_160 + -1;
  }
  pppppppsVar8 = (short *******)&local_170;
  if (7 < local_158) {
    pppppppsVar8 = local_170;
  }
  FUN_140003b50(&local_1b0,(short *)((longlong)pppppppsVar8 + 2),lVar12);
  FUN_140060010(&local_188,&local_1b0,9,0);
  FUN_140002a40(&local_1b0);
  uVar10 = local_158;
  pppppppsVar8 = local_170;
  pppppppsVar9 = (short *******)&local_170;
  if (7 < local_158) {
    pppppppsVar9 = local_170;
  }
  if (*(short *)pppppppsVar9 == 0x40) {
    FUN_14007dba0(param_1,&local_188);
  }
  else {
    pppppppsVar9 = (short *******)&local_170;
    if (7 < local_158) {
      pppppppsVar9 = local_170;
    }
    if ((*(short *)pppppppsVar9 == 0x23) && (param_3 == '\0')) {
      uVar3 = *(uint *)(param_1 + 0xa0);
      if (uVar3 == 1) {
        FUN_140080230(param_1,&local_188);
      }
      else if (uVar3 == 2) {
        FUN_140081740(param_1,&local_188);
      }
      else if (uVar3 == 3) {
        FUN_140084280(param_1,&local_188);
      }
      else if (uVar3 < 9) {
        if (3 < uVar3) {
          FUN_140087180(param_1,&local_188);
        }
      }
      else {
        FUN_1400896f0(param_1,&local_188);
      }
    }
  }
  FUN_14002b460(&local_188);
  goto LAB_14007d760;
code_r0x00014007d7ee:
  if (sVar6 == -1) {
    if ((*(char *)(param_1 + 200) != '\0') && (3 < *(uint *)(param_1 + 0xa0))) {
      local_188 = 0;
      plStack_180 = (longlong *)0x0;
      FUN_14008d090(&local_188);
      *(undefined4 *)(local_188 + 0x24) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x24);
      *(undefined4 *)(local_188 + 0x28) = 7;
      *(undefined4 *)(local_188 + 0x98) = *(undefined4 *)(*(longlong *)(param_1 + 0xb0) + 0x98);
      *(undefined8 *)(local_188 + 0x88) = *(undefined8 *)(param_1 + 0xc0);
      *(int *)(local_188 + 0x8c) = *(int *)(local_188 + 0x8c) + 1;
      plVar4 = *(longlong **)(param_1 + 0x40);
      if (plVar4 == *(longlong **)(param_1 + 0x48)) {
        FUN_1400209b0(param_1 + 0x38,plVar4,&local_188);
      }
      else {
        *plVar4 = 0;
        plVar4[1] = 0;
        if (plStack_180 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_180 + 1) = (int)plStack_180[1] + 1;
          UNLOCK();
        }
        *plVar4 = local_188;
        plVar4[1] = (longlong)plStack_180;
        *(longlong *)(param_1 + 0x40) = *(longlong *)(param_1 + 0x40) + 0x10;
      }
      plVar4 = plStack_180;
      if (plStack_180 != (longlong *)0x0) {
        LOCK();
        plVar11 = plStack_180 + 1;
        lVar12 = *plVar11;
        *(int *)plVar11 = (int)*plVar11 + -1;
        UNLOCK();
        if ((int)lVar12 == 1) {
          (**(code **)*plStack_180)(plStack_180);
          LOCK();
          piVar1 = (int *)((longlong)plVar4 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
    }
    FUN_14006cd40(param_1);
    FUN_14008bc30(param_1);
    FUN_14008bdc0(param_1);
    uVar3 = *(uint *)(param_1 + 0xa0);
    plVar4 = *(longlong **)(param_1 + 0x40);
    for (plVar11 = *(longlong **)(param_1 + 0x38); plVar11 != plVar4; plVar11 = plVar11 + 2) {
      lVar12 = *plVar11;
      uVar7 = FUN_14008cf90(param_1,lVar12 + 0x88);
      *(undefined4 *)(lVar12 + 0x4c) = uVar7;
    }
    if (uVar3 < 4) {
      FUN_14006f0f0(*(longlong *)(param_1 + 0x38),*(longlong *)(param_1 + 0x40),
                    *(longlong *)(param_1 + 0x40) - *(longlong *)(param_1 + 0x38) >> 4,local_1c8);
    }
    FUN_14008c0b0(param_1);
    FUN_14008c7b0(param_1);
    FUN_14008cb40(param_1);
    FUN_14004aa40(*(longlong *)(param_1 + 0x28),*(longlong *)(param_1 + 0x28) + 0x328);
    FUN_140048ee0(*(undefined8 *)(param_1 + 0x28));
    FUN_1400489b0(*(undefined8 *)(param_1 + 0x28));
    *(undefined8 *)(param_1 + 0x28) = 0;
    plVar4 = *(longlong **)(param_1 + 0x30);
    *(undefined8 *)(param_1 + 0x30) = 0;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar11 = plVar4 + 1;
      lVar12 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar12 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    FUN_140002a40(&local_170);
    FUN_140043bf0(local_148);
    plVar4 = (longlong *)local_1c0[1];
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar11 = plVar4 + 1;
      lVar12 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar12 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    return 1;
  }
  goto LAB_14007d754;
}


=== FUN_140069cf0 140069cf0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140069cf0(longlong param_1,longlong *param_2,char param_3)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  double dVar9;
  double dVar10;
  char cVar11;
  short sVar12;
  longlong lVar13;
  short *******pppppppsVar14;
  short *psVar15;
  longlong *plVar16;
  longlong *plVar17;
  ulonglong uVar18;
  longlong *plVar19;
  int iVar20;
  ulonglong uVar21;
  double dVar22;
  double dVar23;
  double dVar24;
  undefined1 auStack_228 [32];
  undefined1 local_208;
  longlong *local_200;
  longlong *local_1f8;
  short *******local_1f0;
  undefined8 uStack_1e8;
  ulonglong local_1e0;
  ulonglong local_1d8;
  undefined8 local_1c8;
  undefined8 uStack_1c0;
  undefined8 local_1b8;
  undefined8 local_1b0;
  undefined8 local_1a8;
  undefined8 uStack_1a0;
  undefined8 local_198;
  undefined8 local_190;
  undefined8 local_188;
  undefined8 uStack_180;
  undefined8 local_178;
  undefined8 local_170;
  longlong local_168 [9];
  longlong alStack_120 [23];
  ulonglong local_68;
  
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_228;
  local_200 = param_2;
  local_1f8 = param_2;
  if (*param_2 == 0) {
    plVar6 = (longlong *)param_2[1];
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar17 = plVar6 + 1;
      lVar13 = *plVar17;
      *(int *)plVar17 = (int)*plVar17 + -1;
      UNLOCK();
      if ((int)lVar13 == 1) {
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    return 0;
  }
  if (*(longlong *)(param_1 + 0x38) != *(longlong *)(param_1 + 0x40)) {
    FUN_140020260();
    *(undefined8 *)(param_1 + 0x40) = *(undefined8 *)(param_1 + 0x38);
  }
  lVar13 = *(longlong *)(param_1 + 0x50);
  cVar11 = *(char *)((longlong)*(longlong **)(lVar13 + 8) + 0x19);
  plVar6 = *(longlong **)(lVar13 + 8);
  while (cVar11 == '\0') {
    FUN_140036540(param_1 + 0x50,param_1 + 0x50,plVar6[2]);
    plVar17 = (longlong *)*plVar6;
    FUN_140004c40(plVar6,0x30);
    plVar6 = plVar17;
    cVar11 = *(char *)((longlong)plVar17 + 0x19);
  }
  *(longlong *)(lVar13 + 8) = lVar13;
  *(longlong *)lVar13 = lVar13;
  *(longlong *)(lVar13 + 0x10) = lVar13;
  *(undefined8 *)(param_1 + 0x58) = 0;
  if (*(longlong *)(param_1 + 0x60) != *(longlong *)(param_1 + 0x68)) {
    *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x60);
  }
  if (*(longlong *)(param_1 + 0x78) != *(longlong *)(param_1 + 0x80)) {
    *(longlong *)(param_1 + 0x80) = *(longlong *)(param_1 + 0x78);
  }
  *(undefined8 *)(param_1 + 0x90) = 0;
  FUN_140007970(param_1 + 0x28,param_2);
  *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 0x239) = 1;
  *(undefined1 *)(*(longlong *)(param_1 + 0x28) + 0x23a) = 1;
  **(undefined4 **)(param_1 + 0x28) = 0x300;
  FUN_1402d2e00(local_168,0,0xf8);
  FUN_140056be0(local_168,param_1 + 8);
  uStack_1e8 = 0;
  local_1d8 = 7;
  local_1f0 = (short *******)0x0;
  uStack_1c0 = 0;
  local_1b8 = 0;
  local_1b0 = 7;
  local_1c8 = 0;
  uStack_1a0 = 0;
  local_198 = 0;
  local_190 = 7;
  local_1a8 = 0;
LAB_140069ee0:
  local_1e0 = 0;
  pppppppsVar14 = (short *******)&local_1f0;
  if (7 < local_1d8) {
    pppppppsVar14 = local_1f0;
  }
  *(short *)pppppppsVar14 = 0;
  do {
    plVar6 = *(longlong **)((longlong)alStack_120 + (longlong)*(int *)(local_168[0] + 4));
    if (*(longlong *)plVar6[7] == 0) {
LAB_140069f38:
      sVar12 = (**(code **)(*plVar6 + 0x38))();
    }
    else {
      iVar2 = *(int *)plVar6[10];
      if (iVar2 < 1) goto LAB_140069f38;
      *(int *)plVar6[10] = iVar2 + -1;
      psVar15 = *(short **)plVar6[7];
      *(short **)plVar6[7] = psVar15 + 1;
      sVar12 = *psVar15;
    }
    if (((sVar12 == -1) || (sVar12 == 10)) || (sVar12 == 0xd)) break;
    FUN_1400027d0(&local_1f0,sVar12);
  } while( true );
  if (local_1e0 == 0) {
    if (sVar12 == -1) {
      FUN_14006cd40(param_1);
      FUN_14006cee0(param_1);
      FUN_14006d3e0(param_1);
      dVar10 = DAT_140398750;
      dVar9 = DAT_140398678;
      plVar6 = *(longlong **)(param_1 + 0x40);
      plVar17 = *(longlong **)(param_1 + 0x38);
      if (plVar17 != plVar6) {
        do {
          lVar13 = *plVar17;
          iVar2 = *(int *)(lVar13 + 0x88);
          plVar7 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x378);
          plVar19 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x370);
          dVar22 = dVar9;
          for (plVar16 = plVar19;
              (plVar16 != plVar7 && (lVar8 = *plVar16, *(int *)(lVar8 + 0x20) <= iVar2));
              plVar16 = plVar16 + 2) {
            dVar22 = (double)*(int *)(lVar8 + 0x24) / (double)*(int *)(lVar8 + 0x28);
          }
          iVar3 = *(int *)(lVar13 + 0x8c);
          iVar4 = *(int *)(lVar13 + 0x90);
          dVar24 = 0.0;
          iVar20 = 0;
          if (0 < iVar2) {
            iVar20 = iVar2;
          }
          iVar2 = 0;
          dVar23 = dVar9;
          for (; plVar19 != plVar7; plVar19 = plVar19 + 2) {
            lVar8 = *plVar19;
            iVar5 = *(int *)(lVar8 + 0x20);
            if (iVar20 < iVar5) break;
            dVar24 = dVar24 + (double)((iVar5 - iVar2) * 0x780) * dVar23;
            dVar23 = (double)*(int *)(lVar8 + 0x24) / (double)*(int *)(lVar8 + 0x28);
            iVar2 = iVar5;
          }
          dVar24 = floor((double)((iVar20 - iVar2) * 0x780) * dVar23 + dVar24);
          *(int *)(lVar13 + 0x4c) = (int)dVar24 + ((int)(dVar22 * dVar10) * iVar3) / iVar4;
          plVar17 = plVar17 + 2;
        } while (plVar17 != plVar6);
        param_2 = local_200;
      }
      FUN_14006f0f0(*(longlong *)(param_1 + 0x38),*(longlong *)(param_1 + 0x40),
                    *(longlong *)(param_1 + 0x40) - *(longlong *)(param_1 + 0x38) >> 4,local_208);
      FUN_14006d650(param_1);
      FUN_14006da70(param_1);
      FUN_14006dca0(param_1);
      FUN_14004aa40(*(longlong *)(param_1 + 0x28),*(longlong *)(param_1 + 0x28) + 0x328);
      FUN_140048ee0(*(undefined8 *)(param_1 + 0x28));
      FUN_1400489b0(*(undefined8 *)(param_1 + 0x28));
      *(undefined8 *)(param_1 + 0x28) = 0;
      plVar6 = *(longlong **)(param_1 + 0x30);
      *(undefined8 *)(param_1 + 0x30) = 0;
      if (plVar6 != (longlong *)0x0) {
        LOCK();
        plVar17 = plVar6 + 1;
        lVar13 = *plVar17;
        *(int *)plVar17 = (int)*plVar17 + -1;
        UNLOCK();
        if ((int)lVar13 == 1) {
          (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      FUN_140002a40(&local_1a8);
      FUN_140002a40(&local_1c8);
      FUN_140002a40(&local_1f0);
      FUN_140043bf0(local_168);
      plVar6 = (longlong *)param_2[1];
      if (plVar6 != (longlong *)0x0) {
        LOCK();
        plVar17 = plVar6 + 1;
        lVar13 = *plVar17;
        *(int *)plVar17 = (int)*plVar17 + -1;
        UNLOCK();
        if ((int)lVar13 == 1) {
          (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      return 1;
    }
  }
  else {
    pppppppsVar14 = (short *******)&local_1f0;
    if (7 < local_1d8) {
      pppppppsVar14 = local_1f0;
    }
    uVar21 = local_1e0 - 1;
    if (*(short *)((longlong)pppppppsVar14 + uVar21 * 2) == 0xd) {
      local_1e0 = uVar21;
      pppppppsVar14 = (short *******)&local_1f0;
      if (7 < local_1d8) {
        pppppppsVar14 = local_1f0;
      }
      *(short *)((longlong)pppppppsVar14 + uVar21 * 2) = 0;
    }
    if (local_1e0 != 0) {
      psVar15 = (short *)&DAT_140351cfc;
      pppppppsVar14 = (short *******)&local_1f0;
      if (7 < local_1d8) {
        pppppppsVar14 = local_1f0;
      }
      sVar12 = 0xd;
      do {
        if (*(short *)pppppppsVar14 == sVar12) {
          uVar21 = 1;
          goto LAB_14006a00d;
        }
        psVar15 = psVar15 + 1;
        sVar12 = *psVar15;
      } while (sVar12 != 0);
      uVar21 = 0;
LAB_14006a00d:
      pppppppsVar14 = (short *******)&local_1f0;
      if (7 < local_1d8) {
        pppppppsVar14 = local_1f0;
      }
      psVar15 = (short *)&DAT_140351cfc;
      sVar12 = 0xd;
      do {
        if (*(short *)((longlong)pppppppsVar14 + (local_1e0 - 1) * 2) == sVar12) {
          lVar13 = 1;
          goto LAB_14006a04c;
        }
        psVar15 = psVar15 + 1;
        sVar12 = *psVar15;
      } while (sVar12 != 0);
      lVar13 = 0;
LAB_14006a04c:
      uVar18 = (local_1e0 - lVar13) - uVar21;
      local_188 = 0;
      uStack_180 = 0;
      local_178 = 0;
      local_170 = 0;
      if (local_1e0 < uVar21) {
                    /* WARNING: Subroutine does not return */
        FUN_140008620();
      }
      if (local_1e0 - uVar21 < uVar18) {
        uVar18 = local_1e0 - uVar21;
      }
      pppppppsVar14 = (short *******)&local_1f0;
      if (7 < local_1d8) {
        pppppppsVar14 = local_1f0;
      }
      FUN_140003b50(&local_188,(short *)((longlong)pppppppsVar14 + uVar21 * 2),uVar18);
      cVar11 = FUN_14006de30(&local_1c8,&local_188);
      if (((cVar11 != '\0') && (cVar11 = FUN_14006a330(param_1,&local_1c8), cVar11 == '\0')) &&
         (param_3 == '\0')) {
        FUN_14006bfb0(param_1,&local_1c8);
      }
      FUN_140002a40(&local_188);
    }
  }
  goto LAB_140069ee0;
}


