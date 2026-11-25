=== FUN_1400cfeb0 1400cfeb0

undefined1 FUN_1400cfeb0(longlong param_1)

{
  longlong lVar1;
  char cVar2;
  
  if (*(longlong *)(*(longlong *)(param_1 + 400) + 0x30) -
      *(longlong *)(*(longlong *)(param_1 + 400) + 0x28) >> 4 != 0) {
    FUN_1401643b8(param_1,0,0x7002,0);
  }
  cVar2 = FUN_1400f02d0(*(undefined8 *)(param_1 + 400));
  if (cVar2 == '\0') {
    return 0;
  }
  lVar1 = *(longlong *)(param_1 + 0x218);
  FUN_14006ed30(param_1 + 0x218,param_1 + 0x218,*(undefined8 *)(lVar1 + 8));
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  *(undefined8 *)(param_1 + 0x220) = 0;
  FUN_1400c30f0(param_1 + 0x228);
  FUN_14004a460(*(undefined8 *)(param_1 + 0x180));
  return 1;
}


=== FUN_1400eb1f0 1400eb1f0

undefined8 FUN_1400eb1f0(undefined8 param_1,longlong *param_2)

{
  longlong *plVar1;
  int iVar2;
  undefined8 uVar3;
  longlong *plVar4;
  longlong *plVar5;
  undefined1 local_148 [304];
  
  if (param_2 != (longlong *)0x0) {
    uVar3 = (**(code **)(*param_2 + 0x390))(param_2);
    iVar2 = FUN_14010941c(uVar3,0x1f86,0);
    if (-1 < iVar2) {
      FUN_14017c410(param_2,iVar2);
      plVar1 = DAT_140406988;
      plVar5 = (longlong *)*DAT_140406988;
      if (plVar5 != DAT_140406988) {
        iVar2 = 0x1f72;
        do {
          plVar4 = plVar5 + 10;
          if (7 < (ulonglong)plVar5[0xd]) {
            plVar4 = (longlong *)*plVar4;
          }
          uVar3 = FUN_14018a108(local_148,iVar2,0,0xffffffff,plVar4,0);
          FUN_14017969c(param_2,uVar3);
          FUN_14018a208(local_148);
          iVar2 = iVar2 + 1;
          plVar5 = (longlong *)*plVar5;
        } while (plVar5 != plVar1);
      }
      return 1;
    }
    uVar3 = (**(code **)(*param_2 + 0x390))(param_2);
    iVar2 = FUN_14010941c(uVar3,0x2008,0);
    if (-1 < iVar2) {
      FUN_1400e9700();
    }
  }
  uVar3 = OnShowPopupMenu(param_1,param_2);
  return uVar3;
}


=== FUN_1400c4850 1400c4850

void FUN_1400c4850(longlong param_1,undefined4 param_2)

{
  longlong *plVar1;
  longlong lVar2;
  
  *(undefined4 *)(param_1 + 0x90) = param_2;
  plVar1 = (longlong *)FUN_14010423c();
  if (plVar1 != (longlong *)0x0) {
    lVar2 = (**(code **)(*plVar1 + 0xe8))();
    if (lVar2 != 0) {
      plVar1 = (longlong *)FUN_14010423c();
      if (plVar1 == (longlong *)0x0) {
                    /* WARNING: Could not recover jumptable at 0x0001400c48b5. Too many branches */
                    /* WARNING: Treating indirect jump as call */
        (**(code **)(lRam0000000000000000 + 0x348))(0,1);
        return;
      }
      plVar1 = (longlong *)(**(code **)(*plVar1 + 0xe8))(plVar1);
                    /* WARNING: Could not recover jumptable at 0x0001400c48a0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(*plVar1 + 0x348))(plVar1,1);
      return;
    }
  }
  return;
}


=== FUN_1400f0770 1400f0770

void FUN_1400f0770(longlong *param_1)

{
  longlong *plVar1;
  longlong lVar2;
  ulonglong uVar3;
  bool bVar4;
  
  plVar1 = (longlong *)*param_1;
  if (plVar1 == (longlong *)0x0) {
    return;
  }
  if (*(char *)((longlong)param_1 + 0x1c) != '\0') {
                    /* WARNING: Could not recover jumptable at 0x0001400f0789. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    (**(code **)(*plVar1 + 200))(plVar1,1);
    return;
  }
  lVar2 = param_1[8];
  if (lVar2 == param_1[9]) {
                    /* WARNING: Could not recover jumptable at 0x0001400f07a2. Too many branches */
                    /* WARNING: Treating indirect jump as call */
    (**(code **)(*plVar1 + 200))(plVar1,0);
    return;
  }
  uVar3 = param_1[9] - lVar2 >> 5;
  if (uVar3 == *(uint *)((longlong)param_1 + 0x14)) {
    bVar4 = (int)param_1[3] == 0;
  }
  else {
    bVar4 = (int)param_1[3] ==
            *(int *)(((uVar3 - *(uint *)((longlong)param_1 + 0x14)) + -1) * 0x20 + lVar2);
  }
                    /* WARNING: Could not recover jumptable at 0x0001400f07e0. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*plVar1 + 200))(plVar1,!bVar4);
  return;
}


=== FUN_1400e4090 1400e4090

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400e4090(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  char cVar4;
  uint uVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  HMENU pHVar9;
  longlong *plVar10;
  longlong *plVar11;
  ulonglong *puVar12;
  longlong *plVar13;
  longlong lVar14;
  longlong lVar15;
  ulonglong uVar16;
  longlong *plVar17;
  UINT UVar18;
  ulonglong uVar19;
  longlong *plVar20;
  undefined4 uVar21;
  undefined8 uVar22;
  ulonglong uVar23;
  bool bVar24;
  undefined1 auStackY_568 [32];
  longlong *local_520;
  longlong local_518;
  longlong *plStack_510;
  tagPOINT local_508;
  longlong *local_500;
  longlong *plStack_4f8;
  longlong *local_4f0;
  longlong local_4e8;
  longlong *plStack_4e0;
  longlong *local_4d8;
  longlong *plStack_4d0;
  longlong local_4c8;
  longlong *plStack_4c0;
  char local_4b8 [72];
  int local_470;
  undefined8 local_468;
  longlong *local_460;
  undefined **local_458 [46];
  undefined1 local_2e8;
  undefined8 local_2e0;
  undefined8 local_2d8;
  undefined8 uStack_2d0;
  undefined1 local_2c8;
  undefined8 local_2c0;
  undefined8 local_2b8;
  undefined4 local_2b0;
  undefined **local_2a8 [29];
  undefined1 local_1c0;
  undefined **local_1b8 [29];
  undefined1 local_d0;
  ulonglong local_c8 [10];
  ulonglong local_78 [10];
  
  local_78[8] = DAT_1403f19c0 ^ (ulonglong)auStackY_568;
  FUN_1400e2ed0(param_1,local_4b8,0,1);
  if ((local_4b8[0] == '\0') || (local_470 != 1)) goto LAB_1400e5ef9;
  local_4c8 = 0;
  plStack_4c0 = (longlong *)0x0;
  uVar22 = 0;
  local_4c8 = FUN_1402cebe8(local_468,0,&ChuniChartObject::RTTI_Type_Descriptor,
                            &ChuniNote::RTTI_Type_Descriptor);
  if (local_4c8 == 0) {
    local_4c8 = 0;
    plStack_4c0 = (longlong *)0x0;
  }
  else {
    if (local_460 != (longlong *)0x0) {
      LOCK();
      *(int *)(local_460 + 1) = (int)local_460[1] + 1;
      UNLOCK();
    }
    plStack_4c0 = local_460;
  }
  local_520 = plStack_4c0;
  lVar14 = local_4c8;
  iVar6 = *(int *)(local_4c8 + 0x24);
  iVar8 = *(int *)(local_4c8 + 0x28);
  iVar7 = *(int *)(local_4c8 + 0x30);
  local_500 = (longlong *)0x0;
  plStack_4f8 = (longlong *)0x0;
  local_4f0 = (longlong *)0x0;
  plVar10 = *(longlong **)(*(longlong *)(param_1 + 0xf8) + 0xf0);
  plVar11 = *(longlong **)(*(longlong *)(param_1 + 0xf8) + 0xf8);
  if (plVar10 != plVar11) {
    plVar20 = plVar10;
    do {
      if (*plVar20 == local_4c8) goto LAB_1400e41c3;
      plVar20 = plVar20 + 2;
    } while (plVar20 != plVar11);
  }
  goto LAB_1400e42ad;
LAB_1400e41c3:
  do {
    local_4e8 = 0;
    plStack_4e0 = (longlong *)0x0;
    local_4e8 = FUN_1402cebe8(*plVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniNote::RTTI_Type_Descriptor);
    if (local_4e8 == 0) {
      local_4e8 = 0;
      plStack_4e0 = (longlong *)0x0;
    }
    else {
      if (plVar10[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar10[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plStack_4e0 = (longlong *)plVar10[1];
    }
    if (local_4e8 != 0) {
      if (plStack_4f8 == local_4f0) {
        FUN_1400207a0(&local_500,plStack_4f8,&local_4e8);
      }
      else {
        *plStack_4f8 = 0;
        plStack_4f8[1] = 0;
        if (plStack_4e0 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_4e0 + 1) = (int)plStack_4e0[1] + 1;
          UNLOCK();
        }
        *plStack_4f8 = local_4e8;
        plStack_4f8[1] = (longlong)plStack_4e0;
        plStack_4f8 = plStack_4f8 + 2;
      }
    }
    plVar20 = plStack_4e0;
    if (plStack_4e0 != (longlong *)0x0) {
      LOCK();
      plVar13 = plStack_4e0 + 1;
      lVar3 = *plVar13;
      *(int *)plVar13 = (int)*plVar13 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*plStack_4e0)(plStack_4e0);
        LOCK();
        piVar1 = (int *)((longlong)plVar20 + 0xc);
        iVar2 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar2 == 1) {
          (**(code **)(*plVar20 + 8))(plVar20);
        }
      }
    }
    plVar10 = plVar10 + 2;
  } while (plVar10 != plVar11);
LAB_1400e42ad:
  if (local_500 == plStack_4f8) {
    if (plStack_4f8 == local_4f0) {
      FUN_1400207a0(&local_500,plStack_4f8,&local_4c8);
      local_520 = plStack_4c0;
      lVar14 = local_4c8;
    }
    else {
      *plStack_4f8 = 0;
      plStack_4f8[1] = 0;
      if (local_520 != (longlong *)0x0) {
        LOCK();
        *(int *)(local_520 + 1) = (int)local_520[1] + 1;
        UNLOCK();
      }
      *plStack_4f8 = lVar14;
      plStack_4f8[1] = (longlong)local_520;
      plStack_4f8 = plStack_4f8 + 2;
    }
  }
  GetCursorPos(&local_508);
  if (iVar6 == 2) {
    pHVar9 = GetSubMenu(DAT_1404068f0,1);
    uVar19 = 2;
    local_78[0] = 2;
    local_78[1] = 3;
    local_78[2] = 4;
    local_78[3] = 5;
    local_78[4] = 6;
    local_78[5] = 0xb;
    local_78[6] = 0xc;
    local_78[7] = 0xd;
    uVar23 = 8000;
    UVar18 = 8000;
    puVar12 = local_78;
    do {
      if ((longlong)*(int *)(lVar14 + 0x2c) == *puVar12) {
        CheckMenuRadioItem(pHVar9,8000,0x1f47,UVar18,0);
        break;
      }
      UVar18 = UVar18 + 1;
      puVar12 = puVar12 + 1;
    } while (puVar12 != local_78 + 8);
    CheckMenuRadioItem(pHVar9,0x1f53,0x1f56,0x1f54,0);
    plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
    uVar5 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
    uVar16 = (ulonglong)uVar5;
    if (uVar16 - 8000 < 8) {
      puVar12 = local_78;
      do {
        if (uVar23 == uVar16) {
          uVar19 = *puVar12 & 0xffffffff;
          break;
        }
        uVar23 = uVar23 + 1;
        puVar12 = puVar12 + 1;
      } while (puVar12 != local_78 + 8);
      lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar14 + 0x10) < 1) &&
         (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
      }
      plVar11 = plStack_4f8;
      *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
      for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
        if (plVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_518 = *plVar10;
        plStack_510 = (longlong *)plVar10[1];
        if (*(int *)(local_518 + 0x24) == 2) {
          FUN_1400c73c0(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar19);
        }
        plVar20 = plStack_510;
        if (plStack_510 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_510 + 1;
          lVar14 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_510)(plStack_510);
            LOCK();
            piVar1 = (int *)((longlong)plVar20 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar20 + 8))(plVar20);
            }
          }
        }
      }
      lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if (*(longlong *)(lVar14 + 0x30) - *(longlong *)(lVar14 + 0x28) >> 4 != 0) {
        FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
      }
      lVar14 = *(longlong *)(param_1 + 0xe8);
      if (*(longlong *)(*(longlong *)(lVar14 + 400) + 0x30) -
          *(longlong *)(*(longlong *)(lVar14 + 400) + 0x28) >> 4 != 0) {
        FUN_1401643b8(lVar14,0,0x7002,0);
      }
      cVar4 = FUN_1400f02d0(*(undefined8 *)(lVar14 + 400));
      if (cVar4 != '\0') {
        lVar3 = *(longlong *)(lVar14 + 0x218);
        FUN_14006ed30(lVar14 + 0x218,lVar14 + 0x218,*(undefined8 *)(lVar3 + 8));
        *(longlong *)(lVar3 + 8) = lVar3;
        *(longlong *)lVar3 = lVar3;
        *(longlong *)(lVar3 + 0x10) = lVar3;
        *(undefined8 *)(lVar14 + 0x220) = 0;
        FUN_1400c30f0(lVar14 + 0x228);
        FUN_14004a460(*(undefined8 *)(lVar14 + 0x180));
      }
    }
    else if (uVar16 - 0x1f53 < 4) {
      if (uVar16 == 0x1f53) {
        uVar21 = 1;
      }
      else {
        if (uVar16 == 0x1f54) goto LAB_1400e5eba;
        if (uVar16 == 0x1f55) {
          uVar21 = 3;
        }
        else {
          uVar21 = 0;
          if (uVar16 == 0x1f56) {
            uVar21 = 4;
          }
        }
      }
      lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar14 + 0x10) < 1) &&
         (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
      }
      plVar11 = plStack_4f8;
      *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
      for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
        if (plVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_518 = *plVar10;
        plStack_510 = (longlong *)plVar10[1];
        if (*(int *)(local_518 + 0x24) == 2) {
          FUN_1400c7260(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar21);
        }
        plVar20 = plStack_510;
        if (plStack_510 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_510 + 1;
          lVar14 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_510)(plStack_510);
            LOCK();
            piVar1 = (int *)((longlong)plVar20 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar20 + 8))(plVar20);
            }
          }
        }
      }
      goto LAB_1400e5e7e;
    }
  }
  else {
    if (iVar6 == 3) {
      uVar19 = 2;
      pHVar9 = GetSubMenu(DAT_1404068f0,2);
      local_c8[0] = 1;
      local_c8[1] = 5;
      local_c8[2] = 6;
      uVar23 = 8000;
      UVar18 = 8000;
      puVar12 = local_c8;
      do {
        if ((longlong)*(int *)(lVar14 + 0x2c) == *puVar12) {
          CheckMenuRadioItem(pHVar9,8000,0x1f42,UVar18,0);
          break;
        }
        UVar18 = UVar18 + 1;
        puVar12 = puVar12 + 1;
      } while (puVar12 != local_c8 + 3);
      CheckMenuRadioItem(pHVar9,0x1f53,0x1f56,0x1f55,0);
      plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
      uVar5 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
      uVar16 = (ulonglong)uVar5;
      if (uVar16 - 8000 < 3) {
        puVar12 = local_c8;
        do {
          if (uVar23 == uVar16) {
            uVar19 = *puVar12 & 0xffffffff;
            break;
          }
          uVar23 = uVar23 + 1;
          puVar12 = puVar12 + 1;
        } while (puVar12 != local_c8 + 3);
        lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
        if ((*(int *)(lVar14 + 0x10) < 1) &&
           (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
          FUN_140020260();
          *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
        }
        plVar11 = plStack_4f8;
        *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
        for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
          if (plVar10[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar10[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          local_518 = *plVar10;
          plStack_510 = (longlong *)plVar10[1];
          if (*(int *)(local_518 + 0x24) == 3) {
            FUN_1400c73c0(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar19);
          }
          plVar20 = plStack_510;
          if (plStack_510 != (longlong *)0x0) {
            LOCK();
            plVar13 = plStack_510 + 1;
            lVar14 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar14 == 1) {
              (**(code **)*plStack_510)(plStack_510);
              LOCK();
              piVar1 = (int *)((longlong)plVar20 + 0xc);
              iVar6 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar6 == 1) {
                (**(code **)(*plVar20 + 8))(plVar20);
              }
            }
          }
        }
        goto LAB_1400e5e7e;
      }
      if (3 < uVar16 - 0x1f53) goto LAB_1400e5eba;
      if (uVar16 == 0x1f53) {
        uVar21 = 1;
      }
      else if (uVar16 == 0x1f54) {
        uVar21 = 2;
      }
      else {
        if (uVar16 == 0x1f55) goto LAB_1400e5eba;
        uVar21 = 0;
        if (uVar16 == 0x1f56) {
          uVar21 = 4;
        }
      }
      lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar14 + 0x10) < 1) &&
         (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
      }
      plVar11 = plStack_4f8;
      *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
      for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
        if (plVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_518 = *plVar10;
        plStack_510 = (longlong *)plVar10[1];
        if (*(int *)(local_518 + 0x24) == 3) {
          FUN_1400c7260(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar21);
        }
        plVar20 = plStack_510;
        if (plStack_510 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_510 + 1;
          lVar14 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_510)(plStack_510);
            LOCK();
            piVar1 = (int *)((longlong)plVar20 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar20 + 8))(plVar20);
            }
          }
        }
      }
    }
    else {
      if (iVar6 != 7) {
        if ((iVar6 - 8U < 2) && (iVar8 - 5U < 2)) {
LAB_1400e547b:
          pHVar9 = GetSubMenu(DAT_1404068f0,3);
          if (iVar6 == 10) {
            lVar15 = 0;
            plVar10 = (longlong *)0x0;
            lVar3 = *(longlong *)(lVar14 + 0x78);
            if (lVar3 != 0) {
              iVar6 = *(int *)(lVar3 + 8);
              iVar8 = _DAT_00000044;
              do {
                _DAT_00000044 = iVar8;
                if (iVar6 == 0) goto LAB_1400e5502;
                LOCK();
                iVar8 = *(int *)(lVar3 + 8);
                bVar24 = iVar6 == iVar8;
                if (bVar24) {
                  *(int *)(lVar3 + 8) = iVar6 + 1;
                }
                else {
                  iVar6 = iVar8;
                }
                UNLOCK();
                iVar8 = _DAT_00000044;
              } while (!bVar24);
              lVar15 = *(longlong *)(lVar14 + 0x70);
              plVar10 = *(longlong **)(lVar14 + 0x78);
            }
            iVar8 = *(int *)(lVar15 + 0x44);
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              plVar11 = plVar10 + 1;
              lVar14 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar14 == 1) {
                (**(code **)*plVar10)(plVar10);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar6 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar6 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
LAB_1400e5502:
            bVar24 = 0x7ffffffd < iVar8 - 1U;
          }
          else {
            bVar24 = iVar8 != 5;
          }
          CheckMenuRadioItem(pHVar9,8000,0x1f41,bVar24 + 8000,0);
          plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
          iVar6 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
          if (iVar6 - 8000U < 0x1e) {
            lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
            if (*(int *)(lVar14 + 0x10) < 1) {
              if (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30)) {
                FUN_140020260(*(longlong *)(lVar14 + 0x28),*(longlong *)(lVar14 + 0x30));
                *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
              }
            }
            *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
            local_4d8 = plStack_4f8;
            plVar10 = local_500;
            if (local_500 != plStack_4f8) {
              do {
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                lVar14 = *plVar10;
                plVar11 = (longlong *)plVar10[1];
                local_4e8 = lVar14;
                plStack_4e0 = plVar11;
                if ((*(int *)(lVar14 + 0x24) - 8U < 2) && (*(int *)(lVar14 + 0x28) - 5U < 2)) {
                  FUN_1400c7520(*(undefined8 *)(param_1 + 0xe8),&local_4e8,(iVar6 != 8000) + '\x05')
                  ;
                  plVar11 = plStack_4e0;
                }
                else if (*(int *)(lVar14 + 0x24) == 10) {
                  if (*(int *)(lVar14 + 0x28) == 1) {
                    if ((iVar6 == 8000) != (*(int *)(lVar14 + 0x44) != 0)) {
                      uVar21 = 0;
                      if (iVar6 == 8000) {
                        uVar21 = DAT_1404066d0;
                      }
                      FUN_1400c7920(*(undefined8 *)(param_1 + 0xe8),&local_4e8,uVar21);
                      plVar11 = plStack_4e0;
                    }
                  }
                  else if (*(int *)(lVar14 + 0x28) == 5) {
                    lVar15 = 0;
                    plVar20 = (longlong *)0x0;
                    lVar3 = *(longlong *)(lVar14 + 0x78);
                    if (lVar3 != 0) {
                      iVar8 = *(int *)(lVar3 + 8);
                      iVar7 = _DAT_00000044;
                      do {
                        _DAT_00000044 = iVar7;
                        if (iVar8 == 0) goto LAB_1400e570d;
                        LOCK();
                        iVar7 = *(int *)(lVar3 + 8);
                        bVar24 = iVar8 == iVar7;
                        if (bVar24) {
                          *(int *)(lVar3 + 8) = iVar8 + 1;
                        }
                        else {
                          iVar8 = iVar7;
                        }
                        UNLOCK();
                        iVar7 = _DAT_00000044;
                      } while (!bVar24);
                      lVar15 = *(longlong *)(lVar14 + 0x70);
                      plVar20 = *(longlong **)(lVar14 + 0x78);
                    }
                    iVar7 = *(int *)(lVar15 + 0x44);
                    if (plVar20 != (longlong *)0x0) {
                      LOCK();
                      plVar13 = plVar20 + 1;
                      lVar3 = *plVar13;
                      *(int *)plVar13 = (int)*plVar13 + -1;
                      UNLOCK();
                      if ((int)lVar3 == 1) {
                        (**(code **)*plVar20)(plVar20);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar20 + 0xc);
                        iVar8 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar8 == 1) {
                          (**(code **)(*plVar20 + 8))(plVar20);
                        }
                      }
                    }
LAB_1400e570d:
                    if ((iVar6 == 8000) != iVar7 - 1U < 0x7ffffffe) {
                      uVar22 = *(undefined8 *)(param_1 + 0xe8);
                      uVar21 = 0x7fffffff;
                      if (iVar6 == 8000) {
                        uVar21 = DAT_1404066d0;
                      }
                      local_518 = 0;
                      plStack_510 = (longlong *)0x0;
                      lVar3 = *(longlong *)(lVar14 + 0x78);
                      if (lVar3 != 0) {
                        iVar8 = *(int *)(lVar3 + 8);
                        do {
                          if (iVar8 == 0) goto LAB_1400e5782;
                          LOCK();
                          iVar7 = *(int *)(lVar3 + 8);
                          bVar24 = iVar8 == iVar7;
                          if (bVar24) {
                            *(int *)(lVar3 + 8) = iVar8 + 1;
                          }
                          else {
                            iVar8 = iVar7;
                          }
                          UNLOCK();
                        } while (!bVar24);
                        local_518 = *(longlong *)(lVar14 + 0x70);
                        plStack_510 = *(longlong **)(lVar14 + 0x78);
                      }
LAB_1400e5782:
                      FUN_1400c7920(uVar22,&local_518,uVar21);
                      plVar20 = plStack_510;
                      if (plStack_510 != (longlong *)0x0) {
                        LOCK();
                        plVar13 = plStack_510 + 1;
                        lVar14 = *plVar13;
                        *(int *)plVar13 = (int)*plVar13 + -1;
                        UNLOCK();
                        if ((int)lVar14 == 1) {
                          (**(code **)*plStack_510)(plStack_510);
                          LOCK();
                          piVar1 = (int *)((longlong)plVar20 + 0xc);
                          iVar8 = *piVar1;
                          *piVar1 = *piVar1 + -1;
                          UNLOCK();
                          if (iVar8 == 1) {
                            (**(code **)(*plVar20 + 8))(plVar20);
                          }
                        }
                      }
                    }
                  }
                }
                if (plVar11 != (longlong *)0x0) {
                  LOCK();
                  plVar20 = plVar11 + 1;
                  lVar14 = *plVar20;
                  *(int *)plVar20 = (int)*plVar20 + -1;
                  UNLOCK();
                  if ((int)lVar14 == 1) {
                    (**(code **)*plVar11)(plVar11);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar11 + 0xc);
                    iVar8 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar8 == 1) {
                      (**(code **)(*plVar11 + 8))(plVar11);
                    }
                  }
                }
                plVar10 = plVar10 + 2;
              } while (plVar10 != local_4d8);
            }
            goto LAB_1400e5e7e;
          }
        }
        else if (iVar6 == 10) {
          if (iVar8 == 5) goto LAB_1400e547b;
          if (iVar8 == 1) {
            pHVar9 = GetSubMenu(DAT_1404068f0,4);
            if (*(int *)(lVar14 + 0x44) == 0x7fffffff) {
              UVar18 = 0x1f42;
            }
            else {
              UVar18 = 0x1f41 - (*(int *)(lVar14 + 0x44) != 0);
            }
            CheckMenuRadioItem(pHVar9,8000,0x1f42,UVar18,0);
            if (*(int *)(lVar14 + 0x30) == 4) {
              UVar18 = 0x1f4a;
            }
            else {
              UVar18 = 0x1f49;
              if (*(int *)(lVar14 + 0x30) == 5) {
                UVar18 = 0x1f4b;
              }
            }
            CheckMenuRadioItem(pHVar9,0x1f49,0x1f4b,UVar18,0);
            CheckMenuRadioItem(pHVar9,0x80c5,33000,*(int *)(lVar14 + 0x34) + 0x80c5,0);
            plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
            uVar5 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
            uVar19 = (ulonglong)uVar5;
            if ((uVar19 - 8000 < 0x1e) || (uVar19 - 0x80c5 < 0x24)) {
              lVar3 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
              if (*(int *)(lVar3 + 0x10) < 1) {
                if (*(longlong *)(lVar3 + 0x28) != *(longlong *)(lVar3 + 0x30)) {
                  FUN_140020260(*(longlong *)(lVar3 + 0x28),*(longlong *)(lVar3 + 0x30));
                  *(undefined8 *)(lVar3 + 0x30) = *(undefined8 *)(lVar3 + 0x28);
                }
              }
              plVar10 = plStack_4f8;
              *(int *)(lVar3 + 0x10) = *(int *)(lVar3 + 0x10) + 1;
              if (uVar19 - 8000 < 3) {
                local_4d8 = plStack_4f8;
                plVar10 = local_500;
                if (local_500 != plStack_4f8) {
                  do {
                    if (plVar10[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar10[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                    }
                    lVar14 = *plVar10;
                    plVar11 = (longlong *)plVar10[1];
                    local_4e8 = lVar14;
                    plStack_4e0 = plVar11;
                    if (*(int *)(lVar14 + 0x24) == 10) {
                      if (*(int *)(lVar14 + 0x28) == 1) {
                        if (uVar19 == 8000) {
                          uVar21 = DAT_1404066d0;
                        }
                        else if (uVar19 == 0x1f41) {
                          uVar21 = 0;
                        }
                        else {
                          if (uVar19 != 0x1f42) goto LAB_1400e5430;
                          uVar21 = 0x7fffffff;
                        }
                        FUN_1400c7920(*(undefined8 *)(param_1 + 0xe8),&local_4e8,uVar21);
                        plVar11 = plStack_4e0;
                      }
                      else if (*(int *)(lVar14 + 0x28) == 5) {
                        lVar15 = 0;
                        plVar20 = (longlong *)0x0;
                        lVar3 = *(longlong *)(lVar14 + 0x78);
                        if (lVar3 != 0) {
                          iVar6 = *(int *)(lVar3 + 8);
                          iVar8 = _DAT_00000044;
                          do {
                            _DAT_00000044 = iVar8;
                            if (iVar6 == 0) goto LAB_1400e536e;
                            LOCK();
                            iVar8 = *(int *)(lVar3 + 8);
                            bVar24 = iVar6 == iVar8;
                            if (bVar24) {
                              *(int *)(lVar3 + 8) = iVar6 + 1;
                            }
                            else {
                              iVar6 = iVar8;
                            }
                            UNLOCK();
                            iVar8 = _DAT_00000044;
                          } while (!bVar24);
                          lVar15 = *(longlong *)(lVar14 + 0x70);
                          plVar20 = *(longlong **)(lVar14 + 0x78);
                        }
                        iVar8 = *(int *)(lVar15 + 0x44);
                        if (plVar20 != (longlong *)0x0) {
                          LOCK();
                          plVar13 = plVar20 + 1;
                          lVar3 = *plVar13;
                          *(int *)plVar13 = (int)*plVar13 + -1;
                          UNLOCK();
                          if ((int)lVar3 == 1) {
                            (**(code **)*plVar20)(plVar20);
                            LOCK();
                            piVar1 = (int *)((longlong)plVar20 + 0xc);
                            iVar6 = *piVar1;
                            *piVar1 = *piVar1 + -1;
                            UNLOCK();
                            if (iVar6 == 1) {
                              (**(code **)(*plVar20 + 8))(plVar20);
                            }
                          }
                        }
LAB_1400e536e:
                        if ((uVar19 == 8000) != iVar8 - 1U < 0x7ffffffe) {
                          uVar22 = *(undefined8 *)(param_1 + 0xe8);
                          uVar21 = 0x7fffffff;
                          if (uVar19 == 8000) {
                            uVar21 = DAT_1404066d0;
                          }
                          local_518 = 0;
                          plStack_510 = (longlong *)0x0;
                          lVar3 = *(longlong *)(lVar14 + 0x78);
                          if (lVar3 != 0) {
                            iVar6 = *(int *)(lVar3 + 8);
                            do {
                              if (iVar6 == 0) goto LAB_1400e53e4;
                              LOCK();
                              iVar8 = *(int *)(lVar3 + 8);
                              bVar24 = iVar6 == iVar8;
                              if (bVar24) {
                                *(int *)(lVar3 + 8) = iVar6 + 1;
                              }
                              else {
                                iVar6 = iVar8;
                              }
                              UNLOCK();
                            } while (!bVar24);
                            local_518 = *(longlong *)(lVar14 + 0x70);
                            plStack_510 = *(longlong **)(lVar14 + 0x78);
                          }
LAB_1400e53e4:
                          FUN_1400c7920(uVar22,&local_518,uVar21);
                          plVar20 = plStack_510;
                          if (plStack_510 != (longlong *)0x0) {
                            LOCK();
                            plVar13 = plStack_510 + 1;
                            lVar14 = *plVar13;
                            *(int *)plVar13 = (int)*plVar13 + -1;
                            UNLOCK();
                            if ((int)lVar14 == 1) {
                              (**(code **)*plStack_510)(plStack_510);
                              LOCK();
                              piVar1 = (int *)((longlong)plVar20 + 0xc);
                              iVar6 = *piVar1;
                              *piVar1 = *piVar1 + -1;
                              UNLOCK();
                              if (iVar6 == 1) {
                                (**(code **)(*plVar20 + 8))(plVar20);
                              }
                            }
                          }
                        }
                      }
                    }
LAB_1400e5430:
                    if (plVar11 != (longlong *)0x0) {
                      LOCK();
                      plVar20 = plVar11 + 1;
                      lVar14 = *plVar20;
                      *(int *)plVar20 = (int)*plVar20 + -1;
                      UNLOCK();
                      if ((int)lVar14 == 1) {
                        (**(code **)*plVar11)(plVar11);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar11 + 0xc);
                        iVar6 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar6 == 1) {
                          (**(code **)(*plVar11 + 8))(plVar11);
                        }
                      }
                    }
                    plVar10 = plVar10 + 2;
                  } while (plVar10 != local_4d8);
                }
              }
              else if (uVar19 == 0x1f43) {
                FUN_1402d2e00(local_458,0,0x390);
                FUN_140102524(local_458,0x23b,0);
                local_2e8 = 1;
                local_2e0 = 0;
                local_2d8 = 0;
                uStack_2d0 = 0;
                local_2c8 = 1;
                local_2c0 = 0;
                local_2b8 = 0;
                local_458[0] = CDialogAirCrushInterval::vftable;
                local_2b0 = 0;
                CWnd::CWnd((CWnd *)local_2a8);
                local_2a8[0] = CDarkComboBox::vftable;
                local_1c0 = 0;
                CWnd::CWnd((CWnd *)local_1b8);
                local_1b8[0] = CDarkComboBox::vftable;
                local_d0 = 0;
                local_2b0 = *(undefined4 *)(lVar14 + 0x44);
                lVar14 = FUN_1400ff748(local_458);
                plVar11 = plStack_4f8;
                plVar10 = local_500;
                if (lVar14 == 1) {
                  for (; plVar10 != plVar11; plVar10 = plVar10 + 2) {
                    if (plVar10[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar10[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                    }
                    local_518 = *plVar10;
                    plStack_510 = (longlong *)plVar10[1];
                    if ((*(int *)(local_518 + 0x24) == 10) && (*(int *)(local_518 + 0x28) == 1)) {
                      FUN_1400c7920(*(undefined8 *)(param_1 + 0xe8),&local_518,local_2b0);
                    }
                    plVar20 = plStack_510;
                    if (plStack_510 != (longlong *)0x0) {
                      LOCK();
                      plVar13 = plStack_510 + 1;
                      lVar14 = *plVar13;
                      *(int *)plVar13 = (int)*plVar13 + -1;
                      UNLOCK();
                      if ((int)lVar14 == 1) {
                        (**(code **)*plStack_510)(plStack_510);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar20 + 0xc);
                        iVar6 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar6 == 1) {
                          (**(code **)(*plVar20 + 8))(plVar20);
                        }
                      }
                    }
                  }
                }
                local_458[0] = CDialogAirCrushInterval::vftable;
                local_1b8[0] = CDarkComboBox::vftable;
                FUN_140128d84(local_1b8);
                local_2a8[0] = CDarkComboBox::vftable;
                FUN_140128d84(local_2a8);
                FUN_140004cf0(local_458);
              }
              else {
                plVar11 = local_500;
                if (uVar19 - 0x1f49 < 3) {
                  for (; plVar11 != plVar10; plVar11 = plVar11 + 2) {
                    if (plVar11[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar11[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                    }
                    local_4d8 = (longlong *)*plVar11;
                    plStack_4d0 = (longlong *)plVar11[1];
                    if ((*(int *)((longlong)local_4d8 + 0x24) == 10) && ((int)local_4d8[5] == 1)) {
                      if (uVar19 == 0x1f49) {
                        uVar22 = 0;
                      }
                      else if (uVar19 == 0x1f4a) {
                        uVar22 = 4;
                      }
                      else {
                        if (uVar19 != 0x1f4b) goto LAB_1400e5207;
                        uVar22 = 5;
                      }
                      FUN_1400c77c0(*(undefined8 *)(param_1 + 0xe8),&local_4d8,uVar22);
                    }
LAB_1400e5207:
                    plVar20 = plStack_4d0;
                    if (plStack_4d0 != (longlong *)0x0) {
                      LOCK();
                      plVar13 = plStack_4d0 + 1;
                      lVar14 = *plVar13;
                      *(int *)plVar13 = (int)*plVar13 + -1;
                      UNLOCK();
                      if ((int)lVar14 == 1) {
                        (**(code **)*plStack_4d0)(plStack_4d0);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar20 + 0xc);
                        iVar6 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar6 == 1) {
                          (**(code **)(*plVar20 + 8))(plVar20);
                        }
                      }
                    }
                  }
                }
                else if (uVar19 - 0x80c5 < 0x24) {
                  for (; plVar11 != plVar10; plVar11 = plVar11 + 2) {
                    if (plVar11[1] != 0) {
                      LOCK();
                      piVar1 = (int *)(plVar11[1] + 8);
                      *piVar1 = *piVar1 + 1;
                      UNLOCK();
                    }
                    local_518 = *plVar11;
                    plStack_510 = (longlong *)plVar11[1];
                    if ((*(int *)(local_518 + 0x24) == 10) && (*(int *)(local_518 + 0x28) == 1)) {
                      FUN_1400c7a80(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar5 - 0x80c5);
                    }
                    plVar20 = plStack_510;
                    if (plStack_510 != (longlong *)0x0) {
                      LOCK();
                      plVar13 = plStack_510 + 1;
                      lVar14 = *plVar13;
                      *(int *)plVar13 = (int)*plVar13 + -1;
                      UNLOCK();
                      if ((int)lVar14 == 1) {
                        (**(code **)*plStack_510)(plStack_510);
                        LOCK();
                        piVar1 = (int *)((longlong)plVar20 + 0xc);
                        iVar6 = *piVar1;
                        *piVar1 = *piVar1 + -1;
                        UNLOCK();
                        if (iVar6 == 1) {
                          (**(code **)(*plVar20 + 8))(plVar20);
                        }
                      }
                    }
                  }
                }
              }
              goto LAB_1400e5e7e;
            }
          }
          else {
LAB_1400e5cbc:
            pHVar9 = GetSubMenu(DAT_1404068f0,7);
            plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
            (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
          }
        }
        else if (((iVar6 == 6) || (iVar6 == 9)) && (iVar8 - 2U < 2)) {
          pHVar9 = GetSubMenu(DAT_1404068f0,6);
          CheckMenuRadioItem(pHVar9,8000,0x1f41,(iVar8 != 2) + 8000,0);
          plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
          iVar8 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
          if (iVar8 - 8000U < 0x1e) {
            lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
            if ((*(int *)(lVar14 + 0x10) < 1) &&
               (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
              FUN_140020260();
              *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
            }
            *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
            local_4d8 = plStack_4f8;
            plVar10 = local_500;
            if (local_500 != plStack_4f8) {
              do {
                if (plVar10[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar10[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                local_518 = *plVar10;
                plStack_510 = (longlong *)plVar10[1];
                if ((*(int *)(local_518 + 0x24) == iVar6) && (*(int *)(local_518 + 0x28) - 2U < 2))
                {
                  FUN_1400c7520(*(undefined8 *)(param_1 + 0xe8),&local_518,(iVar8 != 8000) + '\x02')
                  ;
                }
                plVar11 = plStack_510;
                if (plStack_510 != (longlong *)0x0) {
                  LOCK();
                  plVar20 = plStack_510 + 1;
                  lVar14 = *plVar20;
                  *(int *)plVar20 = (int)*plVar20 + -1;
                  UNLOCK();
                  if ((int)lVar14 == 1) {
                    (**(code **)*plStack_510)(plStack_510);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar11 + 0xc);
                    iVar7 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar7 == 1) {
                      (**(code **)(*plVar11 + 8))(plVar11);
                    }
                  }
                }
                plVar10 = plVar10 + 2;
              } while (plVar10 != local_4d8);
            }
            goto LAB_1400e5e7e;
          }
        }
        else if (iVar6 == 1) {
          pHVar9 = GetSubMenu(DAT_1404068f0,8);
          CheckMenuRadioItem(pHVar9,0x1f53,0x1f56,0x1f53,0);
          plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
          iVar6 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
          if ((iVar6 - 0x1f53U < 4) && (iVar6 != 0x1f53)) {
            if (iVar6 == 0x1f54) {
              uVar21 = 2;
            }
            else if (iVar6 == 0x1f55) {
              uVar21 = 3;
            }
            else {
              uVar21 = 0;
              if (iVar6 == 0x1f56) {
                uVar21 = 4;
              }
            }
            lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
            if ((*(int *)(lVar14 + 0x10) < 1) &&
               (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
              FUN_140020260();
              *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
            }
            plVar11 = plStack_4f8;
            *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
            for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
              if (plVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              local_518 = *plVar10;
              plStack_510 = (longlong *)plVar10[1];
              if (*(int *)(local_518 + 0x24) == 1) {
                FUN_1400c7260(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar21);
              }
              plVar20 = plStack_510;
              if (plStack_510 != (longlong *)0x0) {
                LOCK();
                plVar13 = plStack_510 + 1;
                lVar14 = *plVar13;
                *(int *)plVar13 = (int)*plVar13 + -1;
                UNLOCK();
                if ((int)lVar14 == 1) {
                  (**(code **)*plStack_510)(plStack_510);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar20 + 0xc);
                  iVar6 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar6 == 1) {
                    (**(code **)(*plVar20 + 8))(plVar20);
                  }
                }
              }
            }
            goto LAB_1400e5e7e;
          }
        }
        else if (iVar6 == 4) {
          pHVar9 = GetSubMenu(DAT_1404068f0,9);
          CheckMenuRadioItem(pHVar9,0x1f53,0x1f56,0x1f56,0);
          plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
          iVar6 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
          if (iVar6 - 0x1f53U < 4) {
            if (iVar6 == 0x1f53) {
              uVar22 = 1;
            }
            else if (iVar6 == 0x1f54) {
              uVar22 = 2;
            }
            else if (iVar6 == 0x1f55) {
              uVar22 = 3;
            }
            else if (iVar6 == 0x1f56) goto LAB_1400e5eba;
            lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
            if ((*(int *)(lVar14 + 0x10) < 1) &&
               (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
              FUN_140020260();
              *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
            }
            plVar11 = plStack_4f8;
            *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
            for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
              if (plVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              local_518 = *plVar10;
              plStack_510 = (longlong *)plVar10[1];
              if (*(int *)(local_518 + 0x24) == 4) {
                FUN_1400c7260(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar22);
              }
              plVar20 = plStack_510;
              if (plStack_510 != (longlong *)0x0) {
                LOCK();
                plVar13 = plStack_510 + 1;
                lVar14 = *plVar13;
                *(int *)plVar13 = (int)*plVar13 + -1;
                UNLOCK();
                if ((int)lVar14 == 1) {
                  (**(code **)*plStack_510)(plStack_510);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar20 + 0xc);
                  iVar6 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar6 == 1) {
                    (**(code **)(*plVar20 + 8))(plVar20);
                  }
                }
              }
            }
            goto LAB_1400e5e7e;
          }
        }
        else {
          if ((iVar6 != 6) || (iVar8 != 1)) goto LAB_1400e5cbc;
          pHVar9 = GetSubMenu(DAT_1404068f0,10);
          UVar18 = 0x80ca;
          if (*(int *)(lVar14 + 0x34) == 0x23) {
            UVar18 = 33000;
          }
          CheckMenuRadioItem(pHVar9,0x80c5,33000,UVar18,0);
          plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
          uVar5 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
          if ((ulonglong)uVar5 - 0x80c5 < 0x24) {
            lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
            if ((*(int *)(lVar14 + 0x10) < 1) &&
               (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
              FUN_140020260();
              *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
            }
            plVar11 = plStack_4f8;
            *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
            for (plVar10 = local_500; plVar10 != plVar11; plVar10 = plVar10 + 2) {
              if (plVar10[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar10[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              local_518 = *plVar10;
              plStack_510 = (longlong *)plVar10[1];
              if ((*(int *)(local_518 + 0x24) == 6) && (*(int *)(local_518 + 0x28) == 1)) {
                uVar22 = 0;
                if ((ulonglong)uVar5 == 33000) {
                  uVar22 = 0x23;
                }
                FUN_1400c7a80(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar22);
              }
              plVar20 = plStack_510;
              if (plStack_510 != (longlong *)0x0) {
                LOCK();
                plVar13 = plStack_510 + 1;
                lVar14 = *plVar13;
                *(int *)plVar13 = (int)*plVar13 + -1;
                UNLOCK();
                if ((int)lVar14 == 1) {
                  (**(code **)*plStack_510)(plStack_510);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar20 + 0xc);
                  iVar6 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar6 == 1) {
                    (**(code **)(*plVar20 + 8))(plVar20);
                  }
                }
              }
            }
            goto LAB_1400e5e7e;
          }
        }
        goto LAB_1400e5eba;
      }
      plVar10 = *(longlong **)(lVar14 + 0x60);
      plVar11 = *(longlong **)(lVar14 + 0x58);
      for (plVar20 = plVar11;
          (plVar20 != plVar10 &&
          ((*(int *)(*plVar20 + 0x24) != 8 || (*(int *)(*plVar20 + 0x28) != 1))));
          plVar20 = plVar20 + 2) {
      }
      if (plVar20 == plVar10) {
        if (plVar11 != plVar10) {
          do {
            if ((*(int *)(*plVar11 + 0x24) == 9) && (*(int *)(*plVar11 + 0x28) == 1)) break;
            plVar11 = plVar11 + 2;
          } while (plVar11 != plVar10);
          if (plVar11 != plVar10) goto LAB_1400e4a76;
        }
        iVar6 = 0;
      }
      else {
LAB_1400e4a76:
        iVar6 = 5;
      }
      pHVar9 = GetSubMenu(DAT_1404068f0,iVar6);
      uVar19 = 2;
      local_c8[3] = 2;
      local_c8[4] = 7;
      local_c8[5] = 8;
      local_c8[6] = 3;
      local_c8[7] = 9;
      local_c8[8] = 10;
      uVar23 = 8000;
      UVar18 = 8000;
      puVar12 = local_c8 + 3;
      do {
        if ((longlong)*(int *)(lVar14 + 0x2c) == *puVar12) {
          CheckMenuRadioItem(pHVar9,8000,0x1f5d,UVar18,0);
          break;
        }
        UVar18 = UVar18 + 1;
        puVar12 = puVar12 + 1;
      } while (puVar12 != local_c8 + 9);
      UVar18 = 0;
      if (iVar7 == 1) {
        UVar18 = 8;
      }
      CheckMenuItem(pHVar9,0x1f49,UVar18);
      plVar10 = (longlong *)FUN_140169060(&DAT_140406500);
      uVar5 = (**(code **)(*plVar10 + 0x28))(plVar10,pHVar9,local_508.x,local_508.y);
      uVar16 = (ulonglong)uVar5;
      if (0x1d < uVar16 - 8000) goto LAB_1400e5eba;
      lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
      if ((*(int *)(lVar14 + 0x10) < 1) &&
         (*(longlong *)(lVar14 + 0x28) != *(longlong *)(lVar14 + 0x30))) {
        FUN_140020260();
        *(undefined8 *)(lVar14 + 0x30) = *(undefined8 *)(lVar14 + 0x28);
      }
      plVar11 = plStack_4f8;
      *(int *)(lVar14 + 0x10) = *(int *)(lVar14 + 0x10) + 1;
      plVar10 = local_500;
      if (uVar16 != 0x1f49) {
        puVar12 = local_c8 + 3;
        do {
          if (uVar23 == uVar16) {
            uVar19 = *puVar12 & 0xffffffff;
            break;
          }
          uVar23 = uVar23 + 1;
          puVar12 = puVar12 + 1;
        } while (puVar12 != local_c8 + 9);
        do {
          if (plVar10 == plVar11) goto LAB_1400e5e7e;
          if (plVar10[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar10[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          local_518 = *plVar10;
          plStack_510 = (longlong *)plVar10[1];
          if (*(int *)(local_518 + 0x24) == 7) {
            plVar20 = *(longlong **)(local_518 + 0x60);
            plVar13 = *(longlong **)(local_518 + 0x58);
            for (plVar17 = plVar13;
                (plVar17 != plVar20 &&
                ((*(int *)(*plVar17 + 0x24) != 8 || (*(int *)(*plVar17 + 0x28) != 1))));
                plVar17 = plVar17 + 2) {
            }
            if (plVar17 == plVar20) {
              if (plVar13 != plVar20) {
                do {
                  if ((*(int *)(*plVar13 + 0x24) == 9) && (*(int *)(*plVar13 + 0x28) == 1)) break;
                  plVar13 = plVar13 + 2;
                } while (plVar13 != plVar20);
                if (plVar13 != plVar20) goto LAB_1400e4d4a;
              }
              FUN_1400c73c0(*(undefined8 *)(param_1 + 0xe8),&local_518,uVar19);
            }
          }
LAB_1400e4d4a:
          plVar20 = plStack_510;
          if (plStack_510 != (longlong *)0x0) {
            LOCK();
            plVar13 = plStack_510 + 1;
            lVar14 = *plVar13;
            *(int *)plVar13 = (int)*plVar13 + -1;
            UNLOCK();
            if ((int)lVar14 == 1) {
              (**(code **)*plStack_510)(plStack_510);
              LOCK();
              piVar1 = (int *)((longlong)plVar20 + 0xc);
              iVar6 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar6 == 1) {
                (**(code **)(*plVar20 + 8))(plVar20);
              }
            }
          }
          plVar10 = plVar10 + 2;
        } while( true );
      }
      for (; plVar10 != plVar11; plVar10 = plVar10 + 2) {
        if (plVar10[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar10[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        local_518 = *plVar10;
        plStack_510 = (longlong *)plVar10[1];
        if (*(int *)(local_518 + 0x24) == 7) {
          FUN_1400c77c0(*(undefined8 *)(param_1 + 0xe8),&local_518,iVar7 != 1);
        }
        plVar20 = plStack_510;
        if (plStack_510 != (longlong *)0x0) {
          LOCK();
          plVar13 = plStack_510 + 1;
          lVar14 = *plVar13;
          *(int *)plVar13 = (int)*plVar13 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plStack_510)(plStack_510);
            LOCK();
            piVar1 = (int *)((longlong)plVar20 + 0xc);
            iVar6 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar6 == 1) {
              (**(code **)(*plVar20 + 8))(plVar20);
            }
          }
        }
      }
    }
LAB_1400e5e7e:
    lVar14 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(longlong *)(lVar14 + 0x30) - *(longlong *)(lVar14 + 0x28) >> 4 != 0) {
      FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  }
LAB_1400e5eba:
  FUN_1400201d0(&local_500);
  if (local_520 != (longlong *)0x0) {
    LOCK();
    plVar10 = local_520 + 1;
    lVar14 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar14 == 1) {
      (**(code **)*local_520)(local_520);
      LOCK();
      piVar1 = (int *)((longlong)local_520 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*local_520 + 8))(local_520);
      }
    }
  }
LAB_1400e5ef9:
  if (local_460 != (longlong *)0x0) {
    LOCK();
    plVar10 = local_460 + 1;
    lVar14 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar14 == 1) {
      (**(code **)*local_460)(local_460);
      LOCK();
      piVar1 = (int *)((longlong)local_460 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*local_460 + 8))(local_460);
      }
    }
  }
  return;
}


