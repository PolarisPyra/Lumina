=== FUN_14006cd40 14006cd40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006cd40(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 auStack_48 [32];
  undefined1 local_28;
  longlong *local_20;
  longlong *plStack_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  for (plVar7 = *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x370);
      plVar7 != *(longlong **)(*(longlong *)(param_1 + 0x28) + 0x378); plVar7 = plVar7 + 2) {
    if (*(int *)(*plVar7 + 0x20) == 0) goto LAB_14006ce96;
  }
  plStack_18 = (longlong *)FUN_1400f3188(0x40);
  if (plStack_18 == (longlong *)0x0) {
    plStack_18 = (longlong *)0x0;
  }
  else {
    *plStack_18 = 0;
    plStack_18[1] = 0;
    *(undefined4 *)(plStack_18 + 1) = 1;
    *(undefined4 *)((longlong)plStack_18 + 0xc) = 1;
    *plStack_18 = (longlong)std::_Ref_count_obj2<ChuniChartEventBeatChange>::vftable;
    plStack_18[2] = 0;
    plStack_18[3] = 0;
    plStack_18[4] = 0;
    plStack_18[5] = 0;
    plStack_18[6] = 0;
    plStack_18[7] = 0;
    *(undefined4 *)(plStack_18 + 3) = 0;
    plStack_18[4] = 0;
    plStack_18[5] = 0;
    plStack_18[2] = (longlong)ChuniChartEventBeatChange::vftable;
    plStack_18[6] = 0;
    *(undefined4 *)(plStack_18 + 7) = 1;
  }
  local_20 = plStack_18 + 2;
  *(undefined4 *)(plStack_18 + 6) = 0;
  *(undefined4 *)((longlong)plStack_18 + 0x34) = 4;
  *(undefined4 *)(plStack_18 + 7) = 4;
  lVar4 = *(longlong *)(param_1 + 0x28);
  puVar5 = *(undefined8 **)(lVar4 + 0x378);
  if (puVar5 == *(undefined8 **)(lVar4 + 0x380)) {
    FUN_1400207a0(lVar4 + 0x370,puVar5,&local_20);
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    if (plStack_18 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_18 + 1) = (int)plStack_18[1] + 1;
      UNLOCK();
    }
    *puVar5 = local_20;
    puVar5[1] = plStack_18;
    *(longlong *)(lVar4 + 0x378) = *(longlong *)(lVar4 + 0x378) + 0x10;
  }
  plVar7 = plStack_18;
  if (plStack_18 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_18 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_18)(plStack_18);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
LAB_14006ce96:
  lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x28) + 0x378);
  lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x28) + 0x370);
  FUN_14006ee50(lVar6,lVar4,lVar4 - lVar6 >> 4,local_28);
  return;
}


=== FUN_14008bc30 14008bc30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14008bc30(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 *puVar6;
  undefined4 uVar7;
  longlong *plVar8;
  longlong lVar9;
  undefined1 auStack_68 [32];
  longlong *local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  lVar4 = *(longlong *)(param_1 + 0x58);
  for (lVar9 = *(longlong *)(param_1 + 0x50); lVar9 != lVar4; lVar9 = lVar9 + 0x10) {
    plVar8 = (longlong *)FUN_1400f3188(0x40);
    if (plVar8 == (longlong *)0x0) {
      plVar8 = (longlong *)0x0;
    }
    else {
      *plVar8 = 0;
      plVar8[1] = 0;
      *(undefined4 *)(plVar8 + 1) = 1;
      *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
      *plVar8 = (longlong)std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
      plVar8[2] = 0;
      plVar8[3] = 0;
      plVar8[4] = 0;
      plVar8[5] = 0;
      plVar8[6] = 0;
      plVar8[7] = 0;
      *(undefined4 *)(plVar8 + 3) = 0;
      plVar8[4] = 0;
      plVar8[5] = 0;
      plVar8[2] = (longlong)ChuniChartEventBPMChange::vftable;
      *(undefined4 *)(plVar8 + 6) = 0;
      plVar8[7] = 0;
    }
    local_48 = plVar8 + 2;
    plStack_40 = plVar8;
    uVar7 = FUN_14008cf90(param_1,lVar9);
    *(undefined4 *)(plVar8 + 6) = uVar7;
    plVar8[7] = *(longlong *)(lVar9 + 8);
    lVar5 = *(longlong *)(param_1 + 0x28);
    puVar6 = *(undefined8 **)(lVar5 + 0x360);
    if (puVar6 == *(undefined8 **)(lVar5 + 0x368)) {
      FUN_1400207a0(lVar5 + 0x358,puVar6,&local_48);
      plVar8 = plStack_40;
    }
    else {
      *puVar6 = 0;
      puVar6[1] = 0;
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      *puVar6 = plVar8 + 2;
      puVar6[1] = plVar8;
      *(longlong *)(lVar5 + 0x360) = *(longlong *)(lVar5 + 0x360) + 0x10;
    }
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar8 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar2 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
  }
  return;
}


=== FUN_14008bdc0 14008bdc0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14008bdc0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined4 *puVar4;
  undefined8 *puVar5;
  longlong lVar6;
  longlong lVar7;
  undefined4 uVar8;
  longlong *plVar9;
  undefined4 *puVar10;
  longlong lVar11;
  undefined1 auStack_68 [32];
  undefined1 local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  puVar4 = *(undefined4 **)(param_1 + 0x88);
  for (puVar10 = *(undefined4 **)(param_1 + 0x80); puVar10 != puVar4; puVar10 = puVar10 + 6) {
    plVar9 = (longlong *)FUN_1400f3188(0x40);
    if (plVar9 == (longlong *)0x0) {
      plVar9 = (longlong *)0x0;
    }
    else {
      *plVar9 = 0;
      plVar9[1] = 0;
      *(undefined4 *)(plVar9 + 1) = 1;
      *(undefined4 *)((longlong)plVar9 + 0xc) = 1;
      *plVar9 = (longlong)std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
      plVar9[2] = 0;
      plVar9[3] = 0;
      plVar9[4] = 0;
      plVar9[5] = 0;
      plVar9[6] = 0;
      plVar9[7] = 0;
      *(undefined4 *)(plVar9 + 3) = 0;
      plVar9[4] = 0;
      plVar9[5] = 0;
      plVar9[2] = (longlong)ChuniChartEventTimeline::vftable;
      plVar9[6] = 0;
      plVar9[7] = 0;
    }
    *(undefined4 *)((longlong)plVar9 + 0x34) = *puVar10;
    local_40 = plVar9 + 2;
    plStack_38 = plVar9;
    uVar8 = FUN_14008cf90(param_1,puVar10 + 1);
    *(undefined4 *)(plVar9 + 6) = uVar8;
    plVar9[7] = *(longlong *)(puVar10 + 4);
    lVar11 = *(longlong *)(param_1 + 0x28);
    puVar5 = *(undefined8 **)(lVar11 + 0x348);
    if (puVar5 == *(undefined8 **)(lVar11 + 0x350)) {
      FUN_1400207a0(lVar11 + 0x340,puVar5,&local_40);
      plVar9 = plStack_38;
    }
    else {
      *puVar5 = 0;
      puVar5[1] = 0;
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
        UNLOCK();
      }
      *puVar5 = plVar9 + 2;
      puVar5[1] = plVar9;
      *(longlong *)(lVar11 + 0x348) = *(longlong *)(lVar11 + 0x348) + 0x10;
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar9 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar2 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
  }
  lVar11 = *(longlong *)(*(longlong *)(param_1 + 0x28) + 0x348);
  lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x28) + 0x340);
  FUN_14006ee50(lVar6,lVar11,lVar11 - lVar6 >> 4,local_48);
  lVar6 = *(longlong *)(param_1 + 0x70);
  for (lVar11 = *(longlong *)(param_1 + 0x68); lVar11 != lVar6; lVar11 = lVar11 + 0x10) {
    plVar9 = (longlong *)FUN_1400f3188(0x40);
    if (plVar9 == (longlong *)0x0) {
      plVar9 = (longlong *)0x0;
    }
    else {
      *plVar9 = 0;
      plVar9[1] = 0;
      *(undefined4 *)(plVar9 + 1) = 1;
      *(undefined4 *)((longlong)plVar9 + 0xc) = 1;
      *plVar9 = (longlong)std::_Ref_count_obj2<ChuniChartEventNoteSpeedModifier>::vftable;
      plVar9[2] = 0;
      plVar9[3] = 0;
      plVar9[4] = 0;
      plVar9[5] = 0;
      plVar9[6] = 0;
      plVar9[7] = 0;
      *(undefined4 *)(plVar9 + 3) = 0;
      plVar9[4] = 0;
      plVar9[5] = 0;
      plVar9[2] = (longlong)ChuniChartEventNoteSpeedModifier::vftable;
      *(undefined4 *)(plVar9 + 6) = 0;
      plVar9[7] = 0;
    }
    local_40 = plVar9 + 2;
    plStack_38 = plVar9;
    uVar8 = FUN_14008cf90(param_1,lVar11);
    *(undefined4 *)(plVar9 + 6) = uVar8;
    plVar9[7] = *(longlong *)(lVar11 + 8);
    lVar7 = *(longlong *)(param_1 + 0x28);
    puVar5 = *(undefined8 **)(lVar7 + 0x390);
    if (puVar5 == *(undefined8 **)(lVar7 + 0x398)) {
      FUN_1400207a0(lVar7 + 0x388,puVar5,&local_40);
      plVar9 = plStack_38;
    }
    else {
      *puVar5 = 0;
      puVar5[1] = 0;
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
        UNLOCK();
      }
      *puVar5 = plVar9 + 2;
      puVar5[1] = plVar9;
      *(longlong *)(lVar7 + 0x390) = *(longlong *)(lVar7 + 0x390) + 0x10;
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar9 + 1;
      lVar7 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar7 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar2 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
  }
  return;
}


=== FUN_14008cf90 14008cf90

int FUN_14008cf90(longlong param_1,int *param_2)

{
  int iVar1;
  int *piVar2;
  longlong lVar3;
  int iVar4;
  longlong *plVar5;
  int iVar6;
  double dVar7;
  double dVar8;
  
  piVar2 = *(int **)(param_1 + 0x28);
  iVar6 = *param_2;
  dVar8 = 0.0;
  plVar5 = *(longlong **)(piVar2 + 0xdc);
  if (iVar6 < 1) {
    iVar6 = 0;
  }
  iVar4 = 0;
  dVar7 = DAT_140398678;
  for (; plVar5 != *(longlong **)(piVar2 + 0xde); plVar5 = plVar5 + 2) {
    lVar3 = *plVar5;
    iVar1 = *(int *)(lVar3 + 0x20);
    if (iVar6 < iVar1) break;
    dVar8 = dVar8 + (double)((iVar1 - iVar4) * 0x780) * dVar7;
    dVar7 = (double)*(int *)(lVar3 + 0x24) / (double)*(int *)(lVar3 + 0x28);
    iVar4 = iVar1;
  }
  dVar8 = floor((double)((iVar6 - iVar4) * 0x780) * dVar7 + dVar8);
  return (param_2[1] * 0x780) / *piVar2 + (int)dVar8;
}


=== FUN_14006f0f0 14006f0f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14006f0f0(longlong *param_1,undefined8 *param_2,longlong param_3,undefined1 param_4)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  ulonglong uVar8;
  undefined8 *puVar9;
  longlong lVar10;
  longlong lVar11;
  undefined1 auStack_88 [32];
  undefined1 local_68;
  undefined8 *local_58;
  longlong *local_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  uVar8 = (longlong)param_2 - (longlong)param_1;
  while( true ) {
    if ((longlong)(uVar8 & 0xfffffffffffffff0) < 0x201) {
      FUN_140075a60(param_1,param_2);
      return;
    }
    if (param_3 < 1) break;
    FUN_140075c70(&local_58,param_1,param_2,param_4);
    plVar6 = local_50;
    puVar9 = local_58;
    param_3 = (param_3 >> 1) + (param_3 >> 2);
    if ((longlong)((longlong)local_58 - (longlong)param_1 & 0xfffffffffffffff0U) <
        (longlong)((longlong)param_2 - (longlong)local_50 & 0xfffffffffffffff0U)) {
      FUN_14006f0f0(param_1,local_58,param_3,param_4);
      puVar9 = param_2;
      param_1 = plVar6;
    }
    else {
      FUN_14006f0f0(local_50,param_2,param_3,param_4);
    }
    uVar8 = (longlong)puVar9 - (longlong)param_1;
    param_2 = puVar9;
  }
  lVar10 = (longlong)param_2 - (longlong)param_1 >> 4;
  lVar11 = (longlong)param_2 - (longlong)param_1 >> 5;
  if (0 < lVar11) {
    puVar9 = param_1 + lVar11 * 2 + -1;
    do {
      local_58 = (undefined8 *)puVar9[-1];
      lVar11 = lVar11 + -1;
      local_50 = (longlong *)*puVar9;
      puVar9[-1] = 0;
      *puVar9 = 0;
      local_68 = param_4;
      FUN_140076280(param_1,lVar11,lVar10,&local_58);
      plVar6 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_50 + 1;
        lVar7 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar7 == 1) {
          (**(code **)*local_50)(local_50);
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
      puVar9 = puVar9 + -2;
    } while (0 < lVar11);
  }
  if (lVar10 < 2) {
    return;
  }
  do {
    puVar9 = param_2 + -2;
    local_58 = (undefined8 *)*puVar9;
    *puVar9 = 0;
    local_50 = (longlong *)param_2[-1];
    param_2[-1] = 0;
    uVar4 = param_1[1];
    param_1[1] = 0;
    uVar5 = *param_1;
    *param_1 = 0;
    plVar6 = (longlong *)param_2[-1];
    *puVar9 = uVar5;
    param_2[-1] = uVar4;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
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
    local_68 = param_4;
    FUN_140076280(param_1,0,(longlong)puVar9 - (longlong)param_1 >> 4,&local_58);
    plVar6 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar1 = local_50 + 1;
      lVar11 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar11 == 1) {
        (**(code **)*local_50)(local_50);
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
    param_2 = puVar9;
  } while (0x1f < (longlong)((longlong)puVar9 - (longlong)param_1 & 0xfffffffffffffff0U));
  return;
}


=== FUN_14008c0b0 14008c0b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14008c0b0(longlong param_1)

{
  int *piVar1;
  char cVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  longlong lVar11;
  longlong *plVar12;
  undefined8 **ppuVar13;
  longlong lVar14;
  ulonglong uVar15;
  longlong *plVar16;
  undefined1 auStack_d8 [32];
  undefined1 local_b8 [16];
  undefined8 *local_a8 [12];
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  local_a8[10] = (undefined8 *)0x0;
  local_a8[0xb] = (undefined8 *)0x0;
  local_a8[10] = (undefined8 *)FUN_1400f3188(0x38);
  *local_a8[10] = local_a8[10];
  local_a8[10][1] = local_a8[10];
  local_a8[10][2] = local_a8[10];
  *(undefined2 *)(local_a8[10] + 3) = 0x101;
  local_a8[8] = (undefined8 *)0x0;
  local_a8[9] = (undefined8 *)0x0;
  local_a8[8] = (undefined8 *)FUN_1400f3188(0x38);
  *local_a8[8] = local_a8[8];
  local_a8[8][1] = local_a8[8];
  local_a8[8][2] = local_a8[8];
  *(undefined2 *)(local_a8[8] + 3) = 0x101;
  local_a8[6] = (undefined8 *)0x0;
  local_a8[7] = (undefined8 *)0x0;
  local_a8[6] = (undefined8 *)FUN_1400f3188(0x38);
  *local_a8[6] = local_a8[6];
  local_a8[6][1] = local_a8[6];
  local_a8[6][2] = local_a8[6];
  *(undefined2 *)(local_a8[6] + 3) = 0x101;
  local_a8[4] = (undefined8 *)0x0;
  local_a8[5] = (undefined8 *)0x0;
  local_a8[4] = (undefined8 *)FUN_1400f3188(0x38);
  *local_a8[4] = local_a8[4];
  local_a8[4][1] = local_a8[4];
  local_a8[4][2] = local_a8[4];
  *(undefined2 *)(local_a8[4] + 3) = 0x101;
  local_a8[2] = (undefined8 *)0x0;
  local_a8[3] = (undefined8 *)0x0;
  local_a8[2] = (undefined8 *)FUN_1400f3188(0x38);
  *local_a8[2] = local_a8[2];
  local_a8[2][1] = local_a8[2];
  local_a8[2][2] = local_a8[2];
  *(undefined2 *)(local_a8[2] + 3) = 0x101;
  local_a8[0] = (undefined8 *)0x0;
  local_a8[1] = (undefined8 *)0x0;
  local_a8[0] = (undefined8 *)FUN_1400f3188(0x38);
  *local_a8[0] = local_a8[0];
  local_a8[0][1] = local_a8[0];
  local_a8[0][2] = local_a8[0];
  *(undefined2 *)(local_a8[0] + 3) = 0x101;
  plVar16 = *(longlong **)(param_1 + 0x38);
  plVar5 = *(longlong **)(param_1 + 0x40);
  do {
    if (plVar16 == plVar5) {
      FUN_14006ed30(local_a8,local_a8,local_a8[0][1]);
      FUN_140004c40(local_a8[0],0x38);
      FUN_14006ed30(local_a8 + 2,local_a8 + 2,local_a8[2][1]);
      FUN_140004c40(local_a8[2],0x38);
      FUN_14006ed30(local_a8 + 4,local_a8 + 4,local_a8[4][1]);
      FUN_140004c40(local_a8[4],0x38);
      FUN_14006ed30(local_a8 + 6,local_a8 + 6,local_a8[6][1]);
      FUN_140004c40(local_a8[6],0x38);
      FUN_14006ed30(local_a8 + 8,local_a8 + 8,local_a8[8][1]);
      FUN_140004c40(local_a8[8],0x38);
      FUN_14006ed30(local_a8 + 10,local_a8 + 10,local_a8[10][1]);
      FUN_140004c40(local_a8[10],0x38);
      return;
    }
    lVar14 = *plVar16;
    uVar3 = *(uint *)(lVar14 + 0x24);
    if ((uVar3 < 0xd) && ((0x1760U >> (uVar3 & 0x1f) & 1) != 0)) {
      local_48 = 0;
      plStack_40 = (longlong *)0x0;
      if (uVar3 == 6) {
        ppuVar13 = local_a8 + 10;
        puVar10 = local_a8[10];
      }
      else if (uVar3 == 5) {
        ppuVar13 = local_a8 + 8;
        puVar10 = local_a8[8];
      }
      else if (uVar3 == 8) {
        ppuVar13 = local_a8 + 6;
        puVar10 = local_a8[6];
      }
      else if (uVar3 == 9) {
        ppuVar13 = local_a8 + 4;
        puVar10 = local_a8[4];
      }
      else if (uVar3 == 10) {
        ppuVar13 = local_a8 + 2;
        puVar10 = local_a8[2];
      }
      else {
        if (uVar3 != 0xc) goto LAB_14008c681;
        ppuVar13 = local_a8;
        puVar10 = local_a8[0];
      }
      if (*(int *)(lVar14 + 0x28) == 1) {
        if (uVar3 == 0xc) {
          *(undefined4 *)(lVar14 + 0x24) = 10;
        }
        FUN_14006f390(ppuVar13,local_b8,*plVar16 + 0x98,plVar16);
LAB_14008c644:
        plVar12 = plStack_40;
      }
      else {
        puVar9 = (undefined8 *)puVar10[1];
        if (*(int *)(lVar14 + 0x28) == 7) {
          if (*(char *)((longlong)puVar9 + 0x19) == '\0') {
            do {
              if (*(int *)(puVar9 + 4) < *(int *)(lVar14 + 0x98)) {
                puVar7 = (undefined8 *)puVar9[2];
              }
              else {
                puVar7 = (undefined8 *)*puVar9;
                puVar10 = puVar9;
              }
              puVar9 = puVar7;
            } while (*(char *)((longlong)puVar7 + 0x19) == '\0');
          }
          if ((*(char *)((longlong)puVar10 + 0x19) != '\0') ||
             (iVar4 = *(int *)(lVar14 + 0x98), iVar4 < *(int *)(puVar10 + 4))) goto LAB_14008c644;
          puVar10 = (undefined8 *)(*ppuVar13)[1];
          cVar2 = *(char *)((longlong)puVar10 + 0x19);
          puVar9 = *ppuVar13;
          while (cVar2 == '\0') {
            if (*(int *)(puVar10 + 4) < iVar4) {
              puVar7 = (undefined8 *)puVar10[2];
              puVar10 = puVar9;
            }
            else {
              puVar7 = (undefined8 *)*puVar10;
            }
            puVar9 = puVar10;
            puVar10 = puVar7;
            cVar2 = *(char *)((longlong)puVar7 + 0x19);
          }
          if ((*(char *)((longlong)puVar9 + 0x19) != '\0') || (iVar4 < *(int *)(puVar9 + 4)))
          goto LAB_14008c797;
          if (puVar9[6] != 0) {
            LOCK();
            piVar1 = (int *)(puVar9[6] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          local_48 = puVar9[5];
          plVar12 = (longlong *)puVar9[6];
          lVar14 = *(longlong *)(local_48 + 0xa8);
          if ((lVar14 - *(longlong *)(local_48 + 0xa0) & 0xfffffffffffffff0U) != 0) {
            iVar4 = *(int *)(local_48 + 0x24);
            if ((iVar4 == 5) || (iVar4 == 6)) {
              *(undefined4 *)(*(longlong *)(lVar14 + -0x10) + 0x28) = 5;
            }
            else if (iVar4 == 8) {
              *(uint *)(*(longlong *)(lVar14 + -0x10) + 0x28) =
                   (*(int *)(*(longlong *)(lVar14 + -0x10) + 0x28) == 3) + 5;
              uVar15 = 0;
              lVar14 = *(longlong *)(local_48 + 0xa0);
              if (*(longlong *)(local_48 + 0xa8) - lVar14 >> 4 != 1) {
                lVar11 = 0;
                do {
                  *(undefined4 *)(*(longlong *)(lVar14 + lVar11) + 0x28) = 2;
                  uVar15 = uVar15 + 1;
                  lVar11 = lVar11 + 0x10;
                  lVar14 = *(longlong *)(local_48 + 0xa0);
                } while (uVar15 < (*(longlong *)(local_48 + 0xa8) - lVar14 >> 4) - 1U);
              }
            }
            else if (iVar4 == 9) {
              *(uint *)(*(longlong *)(lVar14 + -0x10) + 0x28) =
                   (*(int *)(*(longlong *)(lVar14 + -0x10) + 0x28) == 3) + 5;
            }
            else if (iVar4 == 10) {
              if ((*(uint *)(param_1 + 0xa0) < 8) &&
                 (*(int *)(*(longlong *)(lVar14 + -0x10) + 0x28) == 2)) {
                *(undefined4 *)(*(longlong *)(lVar14 + -0x10) + 0x30) = 2;
              }
              *(undefined4 *)(*(longlong *)(*(longlong *)(local_48 + 0xa8) + -0x10) + 0x28) = 5;
            }
          }
        }
        else {
          if (*(char *)((longlong)puVar9 + 0x19) == '\0') {
            do {
              if (*(int *)(puVar9 + 4) < *(int *)(lVar14 + 0x98)) {
                puVar7 = (undefined8 *)puVar9[2];
              }
              else {
                puVar7 = (undefined8 *)*puVar9;
                puVar10 = puVar9;
              }
              puVar9 = puVar7;
            } while (*(char *)((longlong)puVar7 + 0x19) == '\0');
          }
          if ((*(char *)((longlong)puVar10 + 0x19) != '\0') ||
             (iVar4 = *(int *)(lVar14 + 0x98), iVar4 < *(int *)(puVar10 + 4))) goto LAB_14008c644;
          puVar10 = (undefined8 *)(*ppuVar13)[1];
          cVar2 = *(char *)((longlong)puVar10 + 0x19);
          puVar9 = *ppuVar13;
          while (cVar2 == '\0') {
            if (*(int *)(puVar10 + 4) < iVar4) {
              puVar7 = (undefined8 *)puVar10[2];
              puVar10 = puVar9;
            }
            else {
              puVar7 = (undefined8 *)*puVar10;
            }
            puVar9 = puVar10;
            puVar10 = puVar7;
            cVar2 = *(char *)((longlong)puVar7 + 0x19);
          }
          if ((*(char *)((longlong)puVar9 + 0x19) != '\0') || (iVar4 < *(int *)(puVar9 + 4))) {
LAB_14008c797:
                    /* WARNING: Subroutine does not return */
            FUN_1400f0d5c("invalid map<K, T> key");
          }
          if (puVar9[6] != 0) {
            LOCK();
            piVar1 = (int *)(puVar9[6] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar14 = puVar9[5];
          plVar12 = (longlong *)puVar9[6];
          local_48 = lVar14;
          plStack_40 = plVar12;
          if (((*(longlong *)(lVar14 + 0xa8) - *(longlong *)(lVar14 + 0xa0) & 0xfffffffffffffff0U)
               == 0) ||
             (*(int *)(*(longlong *)(*(longlong *)(lVar14 + 0xa8) + -0x10) + 0x4c) !=
              *(int *)(*plVar16 + 0x4c))) {
            if (*(int *)(*plVar16 + 0x24) == 0xc) {
              *(undefined4 *)(*plVar16 + 0x24) = 10;
            }
            plVar6 = *(longlong **)(lVar14 + 0xa8);
            if (plVar6 == *(longlong **)(lVar14 + 0xb0)) {
              FUN_1400209b0((longlong *)(lVar14 + 0xa0),plVar6,plVar16);
            }
            else {
              *plVar6 = 0;
              plVar6[1] = 0;
              if (plVar16[1] != 0) {
                LOCK();
                piVar1 = (int *)(plVar16[1] + 8);
                *piVar1 = *piVar1 + 1;
                UNLOCK();
              }
              *plVar6 = *plVar16;
              plVar6[1] = plVar16[1];
              *(longlong *)(lVar14 + 0xa8) = *(longlong *)(lVar14 + 0xa8) + 0x10;
            }
          }
          if ((*(int *)(lVar14 + 0x24) == 5) || (*(int *)(lVar14 + 0x24) == 8)) {
            *(undefined4 *)(*plVar16 + 0x38) = *(undefined4 *)(lVar14 + 0x38);
            *(undefined4 *)(*plVar16 + 0x3c) = *(undefined4 *)(lVar14 + 0x3c);
          }
          lVar14 = *plVar16;
          if (*(int *)(lVar14 + 0x28) - 5U < 2) {
            puVar10 = *ppuVar13;
            puVar9 = puVar10;
            if (*(char *)((longlong)puVar10[1] + 0x19) == '\0') {
              puVar7 = (undefined8 *)puVar10[1];
              do {
                if (*(int *)(puVar7 + 4) < *(int *)(lVar14 + 0x98)) {
                  puVar8 = (undefined8 *)puVar7[2];
                }
                else {
                  if ((*(char *)((longlong)puVar10 + 0x19) != '\0') &&
                     (*(int *)(lVar14 + 0x98) < *(int *)(puVar7 + 4))) {
                    puVar10 = puVar7;
                  }
                  puVar8 = (undefined8 *)*puVar7;
                  puVar9 = puVar7;
                }
                puVar7 = puVar8;
              } while (*(char *)((longlong)puVar8 + 0x19) == '\0');
            }
            if (*(char *)((longlong)puVar10 + 0x19) == '\0') {
              puVar7 = puVar10;
            }
            else {
              puVar7 = *ppuVar13 + 1;
            }
            if (*(char *)((longlong)*puVar7 + 0x19) == '\0') {
              puVar7 = (undefined8 *)*puVar7;
              do {
                if (*(int *)(lVar14 + 0x98) < *(int *)(puVar7 + 4)) {
                  puVar8 = (undefined8 *)*puVar7;
                  puVar10 = puVar7;
                }
                else {
                  puVar8 = (undefined8 *)puVar7[2];
                }
                puVar7 = puVar8;
              } while (*(char *)((longlong)puVar8 + 0x19) == '\0');
            }
            FUN_14006e850(ppuVar13,puVar9,puVar10);
          }
        }
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar12 + 1;
        lVar14 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar14 == 1) {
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
LAB_14008c681:
    plVar16 = plVar16 + 2;
  } while( true );
}


=== FUN_14008c7b0 14008c7b0

void FUN_14008c7b0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  
  plVar3 = *(longlong **)(param_1 + 0x40);
  for (plVar9 = *(longlong **)(param_1 + 0x38); plVar9 != plVar3; plVar9 = plVar9 + 2) {
    lVar4 = *plVar9;
    if (*(int *)(lVar4 + 0x24) == 7) {
      plVar10 = *(longlong **)(param_1 + 0x38);
      if (plVar10 != *(longlong **)(param_1 + 0x40)) {
        do {
          lVar5 = *plVar10;
          if (((((*(int *)(lVar4 + 0x4c) == *(int *)(lVar5 + 0x4c)) &&
                (*(int *)(lVar4 + 0x38) == *(int *)(lVar5 + 0x38))) &&
               (*(int *)(lVar4 + 0x3c) == *(int *)(lVar5 + 0x3c))) &&
              (iVar2 = *(int *)(lVar5 + 0x24), *(int *)(lVar4 + 0x90) == iVar2)) &&
             ((iVar2 - 1U < 4 || ((iVar2 - 5U < 2 && (*(int *)(lVar5 + 0x28) - 5U < 2)))))) {
            plVar7 = *(longlong **)(lVar5 + 0xa0);
            while( true ) {
              if (plVar7 == *(longlong **)(lVar5 + 0xa8)) {
                plVar10 = *(longlong **)(lVar5 + 0xa8);
                if (plVar10 == *(longlong **)(lVar5 + 0xb0)) {
                  FUN_1400209b0((undefined8 *)(lVar5 + 0xa0),plVar10,plVar9);
                }
                else {
                  *plVar10 = 0;
                  plVar10[1] = 0;
                  if (plVar9[1] != 0) {
                    LOCK();
                    piVar1 = (int *)(plVar9[1] + 8);
                    *piVar1 = *piVar1 + 1;
                    UNLOCK();
                  }
                  *plVar10 = *plVar9;
                  plVar10[1] = plVar9[1];
                  *(longlong *)(lVar5 + 0xa8) = *(longlong *)(lVar5 + 0xa8) + 0x10;
                }
                goto LAB_14008c8c5;
              }
              if (*(int *)(*plVar7 + 0x24) == 7) break;
              plVar7 = plVar7 + 2;
            }
          }
          plVar10 = plVar10 + 2;
        } while (plVar10 != *(longlong **)(param_1 + 0x40));
      }
    }
LAB_14008c8c5:
  }
  plVar3 = *(longlong **)(param_1 + 0x40);
  for (plVar9 = *(longlong **)(param_1 + 0x38); plVar9 != plVar3; plVar9 = plVar9 + 2) {
    lVar4 = *plVar9;
    if ((*(int *)(lVar4 + 0x24) == 8) && (*(int *)(lVar4 + 0x28) == 1)) {
      plVar10 = *(longlong **)(param_1 + 0x38);
      if (plVar10 != *(longlong **)(param_1 + 0x40)) {
        do {
          lVar5 = *plVar10;
          if ((((*(int *)(lVar4 + 0x4c) == *(int *)(lVar5 + 0x4c)) &&
               (*(int *)(lVar4 + 0x38) == *(int *)(lVar5 + 0x38))) &&
              (*(int *)(lVar4 + 0x3c) == *(int *)(lVar5 + 0x3c))) &&
             ((*(int *)(lVar5 + 0x24) == 7 && (*(int *)(lVar5 + 0x2c) == 2)))) {
            plVar7 = *(longlong **)(lVar5 + 0xa8);
            plVar6 = *(longlong **)(lVar5 + 0xa0);
            for (plVar8 = plVar6;
                (plVar8 != plVar7 &&
                ((*(int *)(*plVar8 + 0x24) != 8 || (*(int *)(*plVar8 + 0x28) != 1))));
                plVar8 = plVar8 + 2) {
            }
            if (plVar8 == plVar7) {
              if (plVar6 != plVar7) {
                do {
                  if ((*(int *)(*plVar6 + 0x24) == 9) && (*(int *)(*plVar6 + 0x28) == 1)) break;
                  plVar6 = plVar6 + 2;
                } while (plVar6 != plVar7);
                if (plVar6 != plVar7) goto LAB_14008c9a2;
              }
              plVar10 = *(longlong **)(lVar5 + 0xa8);
              if (plVar10 == *(longlong **)(lVar5 + 0xb0)) {
                FUN_1400209b0((longlong *)(lVar5 + 0xa0),plVar10,plVar9);
              }
              else {
                *plVar10 = 0;
                plVar10[1] = 0;
                if (plVar9[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar9[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                *plVar10 = *plVar9;
                plVar10[1] = plVar9[1];
                *(longlong *)(lVar5 + 0xa8) = *(longlong *)(lVar5 + 0xa8) + 0x10;
              }
              break;
            }
          }
LAB_14008c9a2:
          plVar10 = plVar10 + 2;
        } while (plVar10 != *(longlong **)(param_1 + 0x40));
      }
    }
  }
  plVar3 = *(longlong **)(param_1 + 0x40);
  plVar9 = *(longlong **)(param_1 + 0x38);
  do {
    if (plVar9 == plVar3) {
      return;
    }
    lVar4 = *plVar9;
    if ((*(int *)(lVar4 + 0x24) == 9) && (*(int *)(lVar4 + 0x28) == 1)) {
      plVar10 = *(longlong **)(param_1 + 0x38);
      if (plVar10 != *(longlong **)(param_1 + 0x40)) {
        do {
          lVar5 = *plVar10;
          if ((((*(int *)(lVar4 + 0x4c) == *(int *)(lVar5 + 0x4c)) &&
               (*(int *)(lVar4 + 0x38) == *(int *)(lVar5 + 0x38))) &&
              (*(int *)(lVar4 + 0x3c) == *(int *)(lVar5 + 0x3c))) &&
             ((*(int *)(lVar5 + 0x24) == 7 && (*(int *)(lVar5 + 0x2c) == 2)))) {
            plVar7 = *(longlong **)(lVar5 + 0xa8);
            plVar6 = *(longlong **)(lVar5 + 0xa0);
            for (plVar8 = plVar6;
                (plVar8 != plVar7 &&
                ((*(int *)(*plVar8 + 0x24) != 8 || (*(int *)(*plVar8 + 0x28) != 1))));
                plVar8 = plVar8 + 2) {
            }
            if (plVar8 == plVar7) {
              if (plVar6 != plVar7) {
                do {
                  if ((*(int *)(*plVar6 + 0x24) == 9) && (*(int *)(*plVar6 + 0x28) == 1)) break;
                  plVar6 = plVar6 + 2;
                } while (plVar6 != plVar7);
                if (plVar6 != plVar7) goto LAB_14008cabf;
              }
              plVar10 = *(longlong **)(lVar5 + 0xa8);
              if (plVar10 == *(longlong **)(lVar5 + 0xb0)) {
                FUN_1400209b0((longlong *)(lVar5 + 0xa0),plVar10,plVar9);
              }
              else {
                *plVar10 = 0;
                plVar10[1] = 0;
                if (plVar9[1] != 0) {
                  LOCK();
                  piVar1 = (int *)(plVar9[1] + 8);
                  *piVar1 = *piVar1 + 1;
                  UNLOCK();
                }
                *plVar10 = *plVar9;
                plVar10[1] = plVar9[1];
                *(longlong *)(lVar5 + 0xa8) = *(longlong *)(lVar5 + 0xa8) + 0x10;
              }
              break;
            }
          }
LAB_14008cabf:
          plVar10 = plVar10 + 2;
        } while (plVar10 != *(longlong **)(param_1 + 0x40));
      }
    }
    plVar9 = plVar9 + 2;
  } while( true );
}


=== FUN_14008cb40 14008cb40

void FUN_14008cb40(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  undefined1 local_18 [8];
  longlong *local_10;
  
  plVar9 = *(longlong **)(param_1 + 0x38);
  plVar3 = *(longlong **)(param_1 + 0x40);
  do {
    if (plVar9 == plVar3) {
      return;
    }
    lVar4 = *plVar9;
    iVar2 = *(int *)(lVar4 + 0x24);
    if ((((iVar2 == 0xb) || (iVar2 == 1)) || (iVar2 == 2)) || ((iVar2 == 3 || (iVar2 == 4)))) {
LAB_14008cbb8:
      iVar2 = *(int *)(lVar4 + 0x24);
      if (((iVar2 == 5) || (iVar2 == 6)) ||
         ((iVar2 == 8 || (((iVar2 == 9 || (iVar2 == 10)) || (iVar2 == 0xc)))))) {
        if ((*(longlong *)(lVar4 + 0xa0) == *(longlong *)(lVar4 + 0xa8)) ||
           (1 < *(int *)(*(longlong *)(*(longlong *)(lVar4 + 0xa8) + -0x10) + 0x28) - 5U))
        goto LAB_14008cceb;
        if ((iVar2 == 8) && (*(int *)(lVar4 + 0x40) != 8)) {
          *(undefined4 *)(lVar4 + 0x24) = 9;
          plVar5 = *(longlong **)(*plVar9 + 0xa8);
          for (plVar7 = *(longlong **)(*plVar9 + 0xa0); plVar7 != plVar5; plVar7 = plVar7 + 2) {
            *(undefined4 *)(*plVar7 + 0x24) = 9;
          }
        }
      }
      lVar4 = *(longlong *)(param_1 + 0x28);
      puVar8 = (undefined8 *)FUN_14008cde0(param_1,local_18,plVar9);
      puVar6 = *(undefined8 **)(lVar4 + 0x330);
      if (puVar6 == *(undefined8 **)(lVar4 + 0x338)) {
        FUN_140075fc0(lVar4 + 0x328);
      }
      else {
        *puVar6 = 0;
        puVar6[1] = 0;
        *puVar6 = *puVar8;
        puVar6[1] = puVar8[1];
        *puVar8 = 0;
        puVar8[1] = 0;
        *(longlong *)(lVar4 + 0x330) = *(longlong *)(lVar4 + 0x330) + 0x10;
      }
      plVar5 = local_10;
      if (local_10 != (longlong *)0x0) {
        LOCK();
        plVar7 = local_10 + 1;
        lVar4 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*local_10)(local_10);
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
    else {
      if (iVar2 == 5) {
        if (*(int *)(lVar4 + 0x28) != 1) goto LAB_14008cba2;
        goto LAB_14008cbb8;
      }
      if (iVar2 == 6) {
        iVar2 = *(int *)(lVar4 + 0x28);
joined_r0x00014008cbb2:
        if (iVar2 == 1) goto LAB_14008cbb8;
      }
      else {
LAB_14008cba2:
        if (iVar2 == 10) {
          iVar2 = *(int *)(lVar4 + 0x28);
          goto joined_r0x00014008cbb2;
        }
      }
    }
LAB_14008cceb:
    plVar9 = plVar9 + 2;
  } while( true );
}


=== FUN_14004aa40 14004aa40

void FUN_14004aa40(undefined8 param_1,longlong *param_2)

{
  longlong lVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong *plVar4;
  
  plVar3 = (longlong *)*param_2;
  plVar2 = (longlong *)param_2[1];
  if (plVar3 != plVar2) {
    do {
      lVar1 = *plVar3;
      switch(*(undefined4 *)(lVar1 + 0x24)) {
      case 1:
      case 2:
      case 3:
      case 4:
        if ((*(longlong *)(lVar1 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar1 + 0x78) + 8) == 0))
        break;
LAB_14004ab11:
        FUN_14004d050(plVar3 + 2,plVar2,plVar3);
        FUN_1400206a0(param_2[1] + -0x10);
        param_2[1] = param_2[1] + -0x10;
        plVar4 = plVar3;
        goto LAB_14004aaa4;
      case 5:
      case 6:
      case 10:
        if (*(int *)(lVar1 + 0x28) == 1) {
          if ((*(longlong *)(lVar1 + 0x78) == 0) || (*(int *)(*(longlong *)(lVar1 + 0x78) + 8) == 0)
             ) goto LAB_14004ab00;
          goto LAB_14004ab11;
        }
        break;
      case 8:
      case 9:
        if (*(int *)(lVar1 + 0x28) == 1) {
LAB_14004ab00:
          if ((*(longlong *)(lVar1 + 0x60) - *(longlong *)(lVar1 + 0x58) & 0xfffffffffffffff0U) == 0
             ) goto LAB_14004ab11;
        }
      }
      plVar4 = plVar3 + 2;
LAB_14004aaa4:
      plVar2 = (longlong *)(*plVar3 + 0x58);
      if (*(longlong *)(*plVar3 + 0x60) - *plVar2 >> 4 != 0) {
        FUN_14004aa40(param_1,plVar2,0);
      }
      plVar2 = (longlong *)param_2[1];
      plVar3 = plVar4;
    } while (plVar4 != plVar2);
  }
  return;
}


=== FUN_140048ee0 140048ee0

void FUN_140048ee0(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined4 uVar6;
  undefined8 local_18;
  longlong *plStack_10;
  
  local_18 = 0;
  plStack_10 = (longlong *)0x0;
  uVar6 = FUN_14004a930(0,&local_18,0);
  plVar5 = plStack_10;
  *(undefined4 *)(param_1 + 800) = uVar6;
  if (plStack_10 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_10 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_10)(plStack_10);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return;
}


=== FUN_1400489b0 1400489b0

void FUN_1400489b0(longlong param_1)

{
  longlong *plVar1;
  longlong *plVar2;
  int *piVar3;
  
  plVar1 = *(longlong **)(param_1 + 0x330);
  piVar3 = (int *)(param_1 + 0x418);
  for (plVar2 = *(longlong **)(param_1 + 0x328); plVar2 != plVar1; plVar2 = plVar2 + 2) {
    *piVar3 = *piVar3 + 1;
    *(int *)(*plVar2 + 0x20) = *piVar3;
    FUN_14004a8b0(param_1,plVar2);
  }
  plVar1 = *(longlong **)(param_1 + 0x360);
  plVar2 = *(longlong **)(param_1 + 0x358);
  if (plVar2 != plVar1) {
    do {
      *piVar3 = *piVar3 + 1;
      *(int *)(*plVar2 + 8) = *piVar3;
      plVar2 = plVar2 + 2;
    } while (plVar2 != plVar1);
    piVar3 = (int *)(param_1 + 0x418);
  }
  plVar1 = *(longlong **)(param_1 + 0x378);
  plVar2 = *(longlong **)(param_1 + 0x370);
  if (plVar2 != plVar1) {
    do {
      *piVar3 = *piVar3 + 1;
      *(int *)(*plVar2 + 8) = *piVar3;
      plVar2 = plVar2 + 2;
    } while (plVar2 != plVar1);
    piVar3 = (int *)(param_1 + 0x418);
  }
  plVar1 = *(longlong **)(param_1 + 0x348);
  plVar2 = *(longlong **)(param_1 + 0x340);
  if (plVar2 != plVar1) {
    do {
      *piVar3 = *piVar3 + 1;
      *(int *)(*plVar2 + 8) = *piVar3;
      plVar2 = plVar2 + 2;
    } while (plVar2 != plVar1);
    piVar3 = (int *)(param_1 + 0x418);
  }
  plVar1 = *(longlong **)(param_1 + 0x390);
  plVar2 = *(longlong **)(param_1 + 0x388);
  if (plVar2 != plVar1) {
    do {
      *piVar3 = *piVar3 + 1;
      *(int *)(*plVar2 + 8) = *piVar3;
      plVar2 = plVar2 + 2;
    } while (plVar2 != plVar1);
    piVar3 = (int *)(param_1 + 0x418);
  }
  plVar1 = *(longlong **)(param_1 + 0x3a8);
  plVar2 = *(longlong **)(param_1 + 0x3a0);
  if (plVar2 != plVar1) {
    do {
      *piVar3 = *piVar3 + 1;
      *(int *)(*plVar2 + 8) = *piVar3;
      plVar2 = plVar2 + 2;
    } while (plVar2 != plVar1);
    piVar3 = (int *)(param_1 + 0x418);
  }
  plVar1 = *(longlong **)(param_1 + 0x3c0);
  for (plVar2 = *(longlong **)(param_1 + 0x3b8); plVar2 != plVar1; plVar2 = plVar2 + 2) {
    *piVar3 = *piVar3 + 1;
    *(int *)(*plVar2 + 8) = *piVar3;
  }
  return;
}


=== FUN_14008d090 14008d090

undefined8 * FUN_14008d090(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(200);
  if (puVar5 == (undefined8 *)0x0) {
    puVar6 = (undefined8 *)0x10;
    param_1[1] = 0;
    *param_1 = 0x10;
    puVar9 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniChartUgcParser::UgcRawNote>___cdecl_ChuniChartObject::create<ChuniChartUgcParser::UgcRawNote>(void)'::`2'::DummyClass>
              ::vftable;
    FUN_1402d2e00(puVar5 + 2,0,0xb8);
    *(undefined4 *)(puVar5 + 3) = 0;
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniChartUgcParser::UgcRawNote>___cdecl_ChuniChartObject::create<ChuniChartUgcParser::UgcRawNote>(void)'
                ::__l2::DummyClass::vftable;
    puVar6 = puVar5 + 2;
    puVar5[4] = 0;
    puVar5[5] = 0;
    puVar5[6] = 0;
    puVar5[7] = 0;
    puVar5[8] = 0;
    *(undefined4 *)(puVar5 + 9) = 0;
    *(undefined4 *)((longlong)puVar5 + 0x4c) = 1;
    puVar5[10] = 0x50;
    puVar5[0xb] = 0;
    *(undefined4 *)(puVar5 + 0xc) = 0;
    puVar5[0xd] = 0;
    puVar5[0xe] = 0;
    puVar5[0xf] = 0;
    puVar5[0x10] = 0;
    puVar5[0x11] = 0;
    puVar5[0x12] = 0;
    puVar5[0x13] = 0;
    puVar5[0x14] = 0;
    *(undefined4 *)(puVar5 + 0x15) = 0;
    puVar5[0x16] = 0;
    puVar5[0x17] = 0;
    puVar5[0x18] = 0;
    *param_1 = puVar6;
    param_1[1] = puVar5;
    if (puVar6 == (undefined8 *)0x0) {
      plVar8 = (longlong *)0x0;
      puVar9 = (undefined8 *)0x0;
      goto LAB_14008d1d1;
    }
    puVar9 = puVar6;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar6 = (undefined8 *)*param_1;
    }
  }
  plVar8 = (longlong *)param_1[1];
LAB_14008d1d1:
  plVar7 = (longlong *)0x0;
  puVar5 = (undefined8 *)0x0;
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar8 + 0xc) = *(int *)((longlong)plVar8 + 0xc) + 1;
    UNLOCK();
    plVar7 = plVar8;
    puVar5 = puVar9;
  }
  plVar3 = (longlong *)puVar6[3];
  puVar6[2] = puVar5;
  puVar6[3] = plVar7;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar7 = plVar8 + 1;
    lVar4 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return param_1;
}


=== FUN_140056be0 140056be0

longlong * FUN_140056be0(longlong *param_1,undefined8 *param_2)

{
  longlong *plVar1;
  undefined8 *puVar2;
  
  *param_1 = (longlong)&DAT_14034af98;
  param_1[2] = (longlong)&DAT_14034af90;
  param_1[0x14] = 0;
  param_1[0x15] = 0;
  *(undefined4 *)(param_1 + 0x16) = 0;
  param_1[0x17] = 0;
  param_1[0x18] = 0;
  param_1[0x19] = 0;
  param_1[0x1a] = 0;
  param_1[0x1b] = 0;
  param_1[0x13] = (longlong)std::basic_ios<wchar_t,std::char_traits<wchar_t>_>::vftable;
  param_1[0x1c] = 0;
  param_1[0x1d] = 0;
  *(undefined2 *)(param_1 + 0x1e) = 0;
  plVar1 = param_1 + 3;
  FUN_140046750(param_1,plVar1);
  *(undefined ***)((longlong)*(int *)(*param_1 + 4) + (longlong)param_1) =
       std::basic_stringstream<wchar_t,std::char_traits<wchar_t>,std::allocator<wchar_t>_>::vftable;
  *(int *)((longlong)*(int *)(*param_1 + 4) + -4 + (longlong)param_1) =
       *(int *)(*param_1 + 4) + -0x98;
  FUN_1400468e0(plVar1);
  *plVar1 = (longlong)
            std::basic_stringbuf<wchar_t,std::char_traits<wchar_t>,std::allocator<wchar_t>_>::
            vftable;
  puVar2 = param_2 + 2;
  if (7 < (ulonglong)param_2[3]) {
    param_2 = (undefined8 *)*param_2;
  }
  FUN_140058540(plVar1,param_2,*puVar2,0);
  return param_1;
}


=== FUN_140060010 140060010

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong FUN_140060010(longlong *param_1,undefined8 param_2,undefined2 param_3,ulonglong param_4)

{
  byte bVar1;
  longlong lVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 ***pppuVar5;
  ulonglong uVar6;
  longlong lVar7;
  undefined1 auStack_178 [32];
  undefined8 ***local_158;
  undefined8 uStack_150;
  undefined8 local_148;
  ulonglong local_140;
  undefined1 local_138 [256];
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_178;
  FUN_1402d2e00(local_138,0,0xf8);
  FUN_140056be0(local_138,param_2);
  uStack_150 = 0;
  local_148 = 0;
  local_140 = 7;
  local_158 = (undefined8 ***)0x0;
  lVar7 = *param_1;
  lVar4 = param_1[1];
  if (lVar7 != lVar4) {
    do {
      FUN_140002a40(lVar7);
      lVar7 = lVar7 + 0x20;
    } while (lVar7 != lVar4);
    param_1[1] = *param_1;
  }
  plVar3 = (longlong *)FUN_140059dd0(local_138,&local_158,param_3);
  bVar1 = *(byte *)((longlong)*(int *)(*plVar3 + 4) + 0x10 + (longlong)plVar3);
  lVar7 = 0;
  uVar6 = param_4;
  while ((bVar1 & 6) == 0) {
    lVar4 = lVar7;
    if ((uVar6 == 0) && (1 < param_4)) {
      lVar2 = param_1[1];
      uVar6 = 0;
      if (*param_1 == lVar2) {
        if (lVar2 == param_1[2]) {
          FUN_14003e8b0(param_1,lVar2,&local_158);
        }
        else {
          FUN_1400034a0(lVar2,&local_158);
          param_1[1] = param_1[1] + 0x20;
        }
      }
      else {
        pppuVar5 = &local_158;
        if (7 < local_140) {
          pppuVar5 = local_158;
        }
        FUN_140008910(lVar7 * 0x20 + *param_1,pppuVar5,local_148);
      }
    }
    else {
      lVar4 = param_1[1];
      if (lVar4 == param_1[2]) {
        FUN_14003e8b0(param_1,lVar4,&local_158);
      }
      else {
        FUN_1400034a0(lVar4,&local_158);
        param_1[1] = param_1[1] + 0x20;
      }
      lVar4 = lVar7 + 1;
      if (uVar6 == param_4) {
        lVar4 = lVar7;
      }
      uVar6 = uVar6 - 1;
    }
    plVar3 = (longlong *)FUN_140059dd0(local_138,&local_158,param_3);
    lVar7 = lVar4;
    bVar1 = *(byte *)((longlong)*(int *)(*plVar3 + 4) + 0x10 + (longlong)plVar3);
  }
  lVar7 = param_1[1];
  lVar4 = *param_1;
  FUN_140002a40(&local_158);
  FUN_140043bf0(local_138);
  return lVar7 - lVar4 >> 5;
}


=== FUN_14008cd20 14008cd20

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14008cd20(undefined8 param_1)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined8 *puVar3;
  undefined1 auStack_48 [32];
  undefined8 *local_28;
  longlong lStack_20;
  undefined8 local_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  local_28 = (undefined8 *)0x0;
  lStack_20 = 0;
  uVar2 = 0;
  local_18 = 0;
  FUN_140060010(&local_28,param_1,0x27,2);
  puVar3 = local_28;
  if (7 < (ulonglong)local_28[3]) {
    puVar3 = (undefined8 *)*local_28;
  }
  uVar1 = FUN_1402a8c84(puVar3);
  if ((lStack_20 - (longlong)local_28 & 0xffffffffffffffe0U) == 0x40) {
    puVar3 = local_28 + 4;
    if (7 < (ulonglong)local_28[7]) {
      puVar3 = (undefined8 *)*puVar3;
    }
    uVar2 = FUN_1402a8c84(puVar3);
  }
  FUN_14002b460(&local_28);
  return CONCAT44(uVar2,uVar1);
}


