=== FUN_1400f01f0 1400f01f0

void FUN_1400f01f0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong lVar6;
  int iVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  bool bVar10;
  
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = *(longlong **)(param_1 + 0x18);
  lVar5 = param_2[1];
  *(longlong *)(param_1 + 0x10) = *param_2;
  *(longlong *)(param_1 + 0x18) = lVar5;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  lVar5 = *param_2;
  uVar8 = 0;
  uVar9 = 0;
  lVar6 = *(longlong *)(lVar5 + 0x78);
  if (lVar6 != 0) {
    iVar7 = *(int *)(lVar6 + 8);
    do {
      if (iVar7 == 0) goto LAB_1400f0288;
      LOCK();
      iVar3 = *(int *)(lVar6 + 8);
      bVar10 = iVar7 == iVar3;
      if (bVar10) {
        *(int *)(lVar6 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar3;
      }
      UNLOCK();
    } while (!bVar10);
    uVar8 = *(undefined8 *)(lVar5 + 0x70);
    uVar9 = *(undefined8 *)(lVar5 + 0x78);
  }
LAB_1400f0288:
  plVar4 = *(longlong **)(param_1 + 0x28);
  *(undefined8 *)(param_1 + 0x20) = uVar8;
  *(undefined8 *)(param_1 + 0x28) = uVar9;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  return;
}


=== FUN_1400f00e0 1400f00e0

void FUN_1400f00e0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 *puVar9;
  longlong *local_10;
  
  puVar9 = (undefined8 *)FUN_14004cee0();
  uVar4 = *puVar9;
  uVar5 = puVar9[1];
  *puVar9 = 0;
  puVar9[1] = 0;
  plVar6 = *(longlong **)(param_1 + 0x40);
  *(undefined8 *)(param_1 + 0x38) = uVar4;
  *(undefined8 *)(param_1 + 0x40) = uVar5;
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar6 + 1;
    lVar8 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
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
  if (local_10 != (longlong *)0x0) {
    LOCK();
    plVar6 = local_10 + 1;
    lVar8 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*local_10)(local_10);
      LOCK();
      piVar2 = (int *)((longlong)local_10 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*local_10 + 8))(local_10);
      }
    }
  }
  lVar8 = *param_2;
  lVar7 = *(longlong *)(param_1 + 0x38);
  *(undefined4 *)(lVar7 + 0x24) = *(undefined4 *)(lVar8 + 0x24);
  *(undefined4 *)(lVar7 + 0x28) = *(undefined4 *)(lVar8 + 0x28);
  *(undefined4 *)(lVar7 + 0x2c) = *(undefined4 *)(lVar8 + 0x2c);
  *(undefined4 *)(lVar7 + 0x30) = *(undefined4 *)(lVar8 + 0x30);
  *(undefined4 *)(lVar7 + 0x34) = *(undefined4 *)(lVar8 + 0x34);
  *(undefined4 *)(lVar7 + 0x38) = *(undefined4 *)(lVar8 + 0x38);
  *(undefined4 *)(lVar7 + 0x3c) = *(undefined4 *)(lVar8 + 0x3c);
  *(undefined4 *)(lVar7 + 0x40) = *(undefined4 *)(lVar8 + 0x40);
  *(undefined4 *)(lVar7 + 0x4c) = *(undefined4 *)(lVar8 + 0x4c);
  *(undefined4 *)(lVar7 + 0x50) = *(undefined4 *)(lVar8 + 0x50);
  *(undefined4 *)(lVar7 + 0x44) = *(undefined4 *)(lVar8 + 0x44);
  return;
}


=== FUN_1400eff70 1400eff70

void FUN_1400eff70(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 *puVar9;
  undefined1 local_18 [8];
  longlong *local_10;
  
  if (*(char *)(param_1 + 0x20) == '\0') {
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar4 = *(longlong **)(param_1 + 0x18);
    lVar5 = param_2[1];
    *(longlong *)(param_1 + 0x10) = *param_2;
    *(longlong *)(param_1 + 0x18) = lVar5;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar4 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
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
    puVar9 = (undefined8 *)FUN_14004cee0(local_18);
    uVar6 = *puVar9;
    uVar7 = puVar9[1];
    *puVar9 = 0;
    puVar9[1] = 0;
    plVar4 = *(longlong **)(param_1 + 0x30);
    *(undefined8 *)(param_1 + 0x28) = uVar6;
    *(undefined8 *)(param_1 + 0x30) = uVar7;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar4 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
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
    if (local_10 != (longlong *)0x0) {
      LOCK();
      plVar4 = local_10 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_10)(local_10);
        LOCK();
        piVar1 = (int *)((longlong)local_10 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*local_10 + 8))(local_10);
        }
      }
    }
    lVar5 = *param_2;
    lVar8 = *(longlong *)(param_1 + 0x28);
    *(undefined4 *)(lVar8 + 0x24) = *(undefined4 *)(lVar5 + 0x24);
    *(undefined4 *)(lVar8 + 0x28) = *(undefined4 *)(lVar5 + 0x28);
    *(undefined4 *)(lVar8 + 0x2c) = *(undefined4 *)(lVar5 + 0x2c);
    *(undefined4 *)(lVar8 + 0x30) = *(undefined4 *)(lVar5 + 0x30);
    *(undefined4 *)(lVar8 + 0x34) = *(undefined4 *)(lVar5 + 0x34);
    *(undefined4 *)(lVar8 + 0x38) = *(undefined4 *)(lVar5 + 0x38);
    *(undefined4 *)(lVar8 + 0x3c) = *(undefined4 *)(lVar5 + 0x3c);
    *(undefined4 *)(lVar8 + 0x40) = *(undefined4 *)(lVar5 + 0x40);
    *(undefined4 *)(lVar8 + 0x4c) = *(undefined4 *)(lVar5 + 0x4c);
    *(undefined4 *)(lVar8 + 0x50) = *(undefined4 *)(lVar5 + 0x50);
    *(undefined4 *)(lVar8 + 0x44) = *(undefined4 *)(lVar5 + 0x44);
    *(undefined1 *)(param_1 + 0x20) = 1;
  }
  return;
}


=== FUN_1400ad070 1400ad070

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_1400ad070(longlong *param_1,undefined8 *param_2,uint param_3)

{
  int *piVar1;
  char cVar2;
  undefined8 *puVar3;
  undefined8 *puVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  uint local_res18 [4];
  undefined1 auStack_68 [40];
  undefined1 local_40 [16];
  undefined8 *local_30;
  undefined8 *puStack_28;
  ulonglong local_20;
  
  local_20 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  puVar3 = (undefined8 *)*param_1;
  cVar2 = *(char *)((longlong)puVar3[1] + 0x19);
  puVar4 = puVar3;
  puVar6 = (undefined8 *)puVar3[1];
  while (cVar2 == '\0') {
    if (*(uint *)(puVar6 + 4) < param_3) {
      puVar5 = (undefined8 *)puVar6[2];
      puVar6 = puVar4;
    }
    else {
      puVar5 = (undefined8 *)*puVar6;
    }
    puVar4 = puVar6;
    puVar6 = puVar5;
    cVar2 = *(char *)((longlong)puVar5 + 0x19);
  }
  if (((*(char *)((longlong)puVar4 + 0x19) == '\0') && (*(uint *)(puVar4 + 4) <= param_3)) &&
     (puVar4 != puVar3)) {
    *param_2 = 0;
    param_2[1] = 0;
    if (puVar4[6] != 0) {
      LOCK();
      piVar1 = (int *)(puVar4[6] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *param_2 = puVar4[5];
    param_2[1] = puVar4[6];
  }
  else {
    local_res18[0] = param_3;
    local_30 = param_2;
    puStack_28 = (undefined8 *)FUN_1400f3188(0x58);
    if (puStack_28 == (undefined8 *)0x0) {
      puStack_28 = (undefined8 *)0x0;
    }
    else {
      *puStack_28 = 0;
      puStack_28[1] = 0;
      *(undefined4 *)(puStack_28 + 1) = 1;
      *(undefined4 *)((longlong)puStack_28 + 0xc) = 1;
      *puStack_28 = std::_Ref_count_obj2<UndoActionNoteProperty>::vftable;
      puStack_28[2] = 0;
      puStack_28[3] = 0;
      puStack_28[4] = 0;
      puStack_28[5] = 0;
      puStack_28[6] = 0;
      puStack_28[7] = 0;
      puStack_28[8] = 0;
      puStack_28[9] = 0;
      *(undefined1 *)(puStack_28 + 3) = 0;
      puStack_28[2] = UndoActionNoteProperty::vftable;
      puStack_28[4] = 0;
      puStack_28[5] = 0;
      *(undefined1 *)(puStack_28 + 6) = 0;
      puStack_28[7] = 0;
      puStack_28[8] = 0;
      puStack_28[9] = 0;
      puStack_28[10] = 0;
    }
    local_30 = puStack_28 + 2;
    FUN_1400ae470(param_1,local_40,local_res18,&local_30);
    *param_2 = local_30;
    param_2[1] = puStack_28;
  }
  return param_2;
}


=== FUN_14004d050 14004d050

undefined8 * FUN_14004d050(undefined8 *param_1,undefined8 *param_2,undefined8 *param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  
  for (; param_1 != param_2; param_1 = param_1 + 2) {
    uVar4 = *param_1;
    uVar5 = param_1[1];
    *param_1 = 0;
    param_1[1] = 0;
    plVar6 = (longlong *)param_3[1];
    *param_3 = uVar4;
    param_3[1] = uVar5;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar6 + 1;
      lVar7 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar7 == 1) {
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
    param_3 = param_3 + 2;
  }
  return param_3;
}


=== FUN_14003cb70 14003cb70

undefined4 * FUN_14003cb70(longlong *param_1,longlong param_2,undefined4 *param_3)

{
  longlong lVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  ulonglong uVar5;
  undefined4 *puVar6;
  undefined4 *puVar7;
  longlong lVar8;
  ulonglong uVar9;
  ulonglong uVar10;
  undefined4 *puVar11;
  
  lVar1 = *param_1;
  lVar8 = param_1[1] - lVar1 >> 4;
  if (lVar8 == 0xfffffffffffffff) {
                    /* WARNING: Subroutine does not return */
    FUN_1400092c0();
  }
  uVar9 = lVar8 + 1;
  uVar5 = param_1[2] - lVar1 >> 4;
  if (0xfffffffffffffff - (uVar5 >> 1) < uVar5) {
LAB_14003ccec:
                    /* WARNING: Subroutine does not return */
    FUN_140002740();
  }
  uVar5 = (uVar5 >> 1) + uVar5;
  uVar10 = uVar9;
  if (uVar9 <= uVar5) {
    uVar10 = uVar5;
  }
  if (0xfffffffffffffff < uVar10) goto LAB_14003ccec;
  uVar5 = uVar10 * 0x10;
  if (uVar5 == 0) {
    puVar7 = (undefined4 *)0x0;
  }
  else if (uVar5 < 0x1000) {
    puVar7 = (undefined4 *)FUN_1400f3188(uVar5);
  }
  else {
    if (uVar5 + 0x27 <= uVar5) goto LAB_14003ccec;
    lVar8 = FUN_1400f3188();
    if (lVar8 == 0) goto LAB_14003cce6;
    puVar7 = (undefined4 *)(lVar8 + 0x27U & 0xffffffffffffffe0);
    *(longlong *)(puVar7 + -2) = lVar8;
  }
  uVar2 = param_3[1];
  uVar3 = param_3[2];
  uVar4 = param_3[3];
  puVar11 = (undefined4 *)((param_2 - lVar1 & 0xfffffffffffffff0U) + (longlong)puVar7);
  *puVar11 = *param_3;
  puVar11[1] = uVar2;
  puVar11[2] = uVar3;
  puVar11[3] = uVar4;
  lVar1 = *param_1;
  if (param_2 == param_1[1]) {
    lVar8 = param_1[1] - lVar1;
    puVar6 = puVar7;
    param_2 = lVar1;
  }
  else {
    FUN_1402d2760(puVar7,lVar1,param_2 - lVar1);
    puVar6 = puVar11 + 4;
    lVar8 = param_1[1] - param_2;
  }
  FUN_1402d2760(puVar6,param_2,lVar8);
  lVar1 = *param_1;
  if (lVar1 != 0) {
    uVar5 = param_1[2] - lVar1 & 0xfffffffffffffff0;
    lVar8 = lVar1;
    if (0xfff < uVar5) {
      lVar8 = *(longlong *)(lVar1 + -8);
      uVar5 = uVar5 + 0x27;
      if (0x1f < (lVar1 - lVar8) - 8U) {
LAB_14003cce6:
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34();
      }
    }
    FUN_140004c40(lVar8,uVar5);
  }
  *param_1 = (longlong)puVar7;
  param_1[1] = (longlong)(puVar7 + uVar9 * 4);
  param_1[2] = (longlong)(puVar7 + uVar10 * 4);
  return puVar11;
}


=== FUN_14004e850 14004e850

undefined4 * FUN_14004e850(longlong *param_1,longlong param_2,undefined4 *param_3)

{
  ulonglong uVar1;
  undefined4 *puVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  longlong lVar6;
  ulonglong uVar7;
  undefined4 *puVar8;
  longlong lVar9;
  ulonglong uVar10;
  undefined4 *puVar11;
  longlong lVar12;
  
  lVar6 = *param_1;
  lVar9 = (param_2 - lVar6) / 0x12 + (param_2 - lVar6 >> 0x3f);
  lVar12 = (param_1[1] - lVar6) / 0x24;
  if (lVar12 == 0x71c71c71c71c71c) {
                    /* WARNING: Subroutine does not return */
    FUN_1400092c0();
  }
  uVar1 = lVar12 + 1;
  uVar10 = (param_1[2] - lVar6) / 0x24;
  if (0x71c71c71c71c71c - (uVar10 >> 1) < uVar10) {
LAB_14004ea55:
                    /* WARNING: Subroutine does not return */
    FUN_140002740();
  }
  uVar10 = (uVar10 >> 1) + uVar10;
  uVar7 = uVar1;
  if (uVar1 <= uVar10) {
    uVar7 = uVar10;
  }
  if (0x71c71c71c71c71c < uVar7) goto LAB_14004ea55;
  uVar10 = uVar7 * 0x24;
  if (uVar10 == 0) {
    puVar11 = (undefined4 *)0x0;
  }
  else if (uVar10 < 0x1000) {
    puVar11 = (undefined4 *)FUN_1400f3188(uVar10);
  }
  else {
    if (uVar10 + 0x27 <= uVar10) goto LAB_14004ea55;
    lVar6 = FUN_1400f3188();
    if (lVar6 == 0) goto LAB_14004ea4f;
    puVar11 = (undefined4 *)(lVar6 + 0x27U & 0xffffffffffffffe0);
    *(longlong *)(puVar11 + -2) = lVar6;
  }
  uVar3 = param_3[1];
  uVar4 = param_3[2];
  uVar5 = param_3[3];
  puVar2 = puVar11 + ((lVar9 >> 1) - (lVar9 >> 0x3f)) * 9;
  *puVar2 = *param_3;
  puVar2[1] = uVar3;
  puVar2[2] = uVar4;
  puVar2[3] = uVar5;
  uVar3 = param_3[5];
  uVar4 = param_3[6];
  uVar5 = param_3[7];
  puVar2[4] = param_3[4];
  puVar2[5] = uVar3;
  puVar2[6] = uVar4;
  puVar2[7] = uVar5;
  puVar2[8] = param_3[8];
  lVar6 = *param_1;
  if (param_2 == param_1[1]) {
    lVar12 = param_1[1] - lVar6;
    puVar8 = puVar11;
    param_2 = lVar6;
  }
  else {
    FUN_1402d2760(puVar11,lVar6,param_2 - lVar6);
    puVar8 = puVar2 + 9;
    lVar12 = param_1[1] - param_2;
  }
  FUN_1402d2760(puVar8,param_2,lVar12);
  lVar6 = *param_1;
  if (lVar6 != 0) {
    uVar10 = ((param_1[2] - lVar6) / 0x24) * 0x24;
    lVar12 = lVar6;
    if (0xfff < uVar10) {
      lVar12 = *(longlong *)(lVar6 + -8);
      uVar10 = uVar10 + 0x27;
      if (0x1f < (lVar6 - lVar12) - 8U) {
LAB_14004ea4f:
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34();
      }
    }
    FUN_140004c40(lVar12,uVar10);
  }
  *param_1 = (longlong)puVar11;
  param_1[1] = (longlong)(puVar11 + uVar1 * 9);
  param_1[2] = (longlong)(puVar11 + uVar7 * 9);
  return puVar2;
}


=== FUN_1400c7520 1400c7520

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c7520(longlong param_1,longlong *param_2,undefined4 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 uVar7;
  longlong *plVar8;
  int iVar9;
  bool bVar10;
  undefined1 auStack_a8 [32];
  longlong local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  undefined8 local_68;
  longlong local_58;
  longlong *plStack_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  local_48 = 0;
  plStack_40 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_48,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_48;
  FUN_1400eff70(local_48,param_2);
  *(undefined4 *)(*param_2 + 0x28) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar8 = plStack_40;
  lVar4 = *(longlong *)(param_1 + 400);
  if (plStack_40 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_40 + 1) = (int)plStack_40[1] + 1;
    UNLOCK();
  }
  local_58 = local_48;
  plStack_50 = plStack_40;
  if (((lVar6 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(lVar4 + 0x30);
    if (plVar5 == *(longlong **)(lVar4 + 0x38)) {
      FUN_140020c00(lVar4 + 0x28,plVar5,&local_58);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (plStack_40 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_40 + 1) = (int)plStack_40[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)plStack_40;
      *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
    }
  }
  plVar5 = plStack_50;
  if (plStack_50 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_50 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_50)(plStack_50);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  lVar4 = *param_2;
  local_58 = 0;
  plStack_50 = (longlong *)0x0;
  lVar6 = *(longlong *)(lVar4 + 0x78);
  if (lVar6 != 0) {
    iVar9 = *(int *)(lVar6 + 8);
    do {
      if (iVar9 == 0) goto LAB_1400c7677;
      LOCK();
      iVar3 = *(int *)(lVar6 + 8);
      bVar10 = iVar9 == iVar3;
      if (bVar10) {
        *(int *)(lVar6 + 8) = iVar9 + 1;
      }
      else {
        iVar9 = iVar3;
      }
      UNLOCK();
    } while (!bVar10);
    local_58 = *(longlong *)(lVar4 + 0x70);
    plStack_50 = *(longlong **)(lVar4 + 0x78);
  }
LAB_1400c7677:
  plVar5 = plStack_50;
  if (local_58 != 0) {
    uVar7 = *(undefined8 *)(param_1 + 0x180);
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
      UNLOCK();
    }
    local_78 = (longlong *)0x0;
    plStack_70 = (longlong *)0x0;
    local_68 = 0;
    local_88 = local_58;
    plStack_80 = plStack_50;
    FUN_1400adcc0(&local_78,1);
    *local_78 = 0;
    local_78[1] = 0;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
      UNLOCK();
    }
    *local_78 = local_88;
    local_78[1] = (longlong)plStack_80;
    plStack_70 = local_78 + 2;
    FUN_140048f50(uVar7,&local_78);
    FUN_1400201d0(&local_78);
    _eh_vector_destructor_iterator_(&local_88,0x10,1,FUN_1400048c0);
  }
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar5 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar2 = (int *)((longlong)plVar5 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar8 + 1;
    lVar4 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar2 = (int *)((longlong)plVar8 + 0xc);
      iVar9 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return 1;
}


=== FUN_1400adcc0 1400adcc0

void FUN_1400adcc0(ulonglong *param_1,ulonglong param_2)

{
  longlong lVar1;
  ulonglong uVar2;
  
  if (0xfffffffffffffff < param_2) {
                    /* WARNING: Subroutine does not return */
    FUN_1400092c0();
  }
  param_2 = param_2 * 0x10;
  if (param_2 == 0) {
    uVar2 = 0;
  }
  else if (param_2 < 0x1000) {
    uVar2 = FUN_1400f3188(param_2);
  }
  else {
    if (param_2 + 0x27 <= param_2) {
                    /* WARNING: Subroutine does not return */
      FUN_140002740();
    }
    lVar1 = FUN_1400f3188();
    if (lVar1 == 0) {
                    /* WARNING: Subroutine does not return */
      FUN_1402a2d34();
    }
    uVar2 = lVar1 + 0x27U & 0xffffffffffffffe0;
    *(longlong *)(uVar2 - 8) = lVar1;
  }
  *param_1 = uVar2;
  param_1[1] = uVar2;
  param_1[2] = uVar2 + param_2;
  return;
}


=== FUN_140047610 140047610

undefined8 FUN_140047610(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 uVar10;
  bool bVar11;
  undefined1 local_38;
  
  uVar10 = 0;
  plVar8 = (longlong *)0x0;
  lVar6 = *(longlong *)(param_1 + 0x18);
  if (lVar6 != 0) {
    iVar5 = *(int *)(lVar6 + 8);
    do {
      if (iVar5 == 0) goto LAB_14004765d;
      LOCK();
      iVar2 = *(int *)(lVar6 + 8);
      bVar11 = iVar5 == iVar2;
      if (bVar11) {
        *(int *)(lVar6 + 8) = iVar5 + 1;
      }
      else {
        iVar5 = iVar2;
      }
      UNLOCK();
    } while (!bVar11);
    uVar10 = *(undefined8 *)(param_1 + 0x10);
    plVar8 = *(longlong **)(param_1 + 0x18);
  }
LAB_14004765d:
  lVar6 = FUN_1402cebe8(uVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  plVar9 = plVar8;
  plVar3 = (longlong *)0x0;
  if (lVar6 == 0) {
    plVar9 = (longlong *)0x0;
    plVar3 = plVar8;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar3 + 1;
    lVar4 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  lVar4 = *param_2;
  lVar7 = 0;
  plVar8 = (longlong *)0x0;
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar9 + 0xc) = *(int *)((longlong)plVar9 + 0xc) + 1;
    UNLOCK();
    lVar7 = lVar6;
    plVar8 = plVar9;
  }
  *(longlong *)(lVar4 + 0x70) = lVar7;
  plVar3 = *(longlong **)(lVar4 + 0x78);
  *(longlong **)(lVar4 + 0x78) = plVar8;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar6 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  plVar8 = *(longlong **)(param_1 + 0x60);
  if (plVar8 == *(longlong **)(param_1 + 0x68)) {
    FUN_1400207a0(param_1 + 0x58,plVar8,param_2);
  }
  else {
    *plVar8 = 0;
    plVar8[1] = 0;
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *plVar8 = *param_2;
    plVar8[1] = param_2[1];
    *(longlong *)(param_1 + 0x60) = *(longlong *)(param_1 + 0x60) + 0x10;
  }
  FUN_14004d120(*(longlong *)(param_1 + 0x58),*(longlong *)(param_1 + 0x60),
                *(longlong *)(param_1 + 0x60) - *(longlong *)(param_1 + 0x58) >> 4,local_38);
  return 1;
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


=== FUN_1400c7260 1400c7260

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400c7260(longlong param_1,longlong *param_2,undefined4 param_3)

{
  uint *puVar1;
  int *piVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  ulonglong uVar8;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_38 = 0;
  uStack_30 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_38,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_38;
  FUN_1400eff70(local_38,param_2);
  *(undefined4 *)(*param_2 + 0x24) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar7 = uStack_30;
  uVar8 = *(ulonglong *)(param_1 + 400);
  if (uStack_30 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
    UNLOCK();
  }
  local_48 = (undefined4)local_38;
  uStack_44 = local_38._4_4_;
  uStack_40 = (undefined4)uStack_30;
  uStack_3c = uStack_30._4_4_;
  if (((lVar6 != 0) && (0 < *(int *)(uVar8 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(uVar8 + 0x30);
    if (plVar5 == *(longlong **)(uVar8 + 0x38)) {
      uVar8 = FUN_140020c00(uVar8 + 0x28,plVar5,&local_48);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (uStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)uStack_30;
      *(longlong *)(uVar8 + 0x30) = *(longlong *)(uVar8 + 0x30) + 0x10;
    }
  }
  plVar5 = (longlong *)CONCAT44(uStack_3c,uStack_40);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar5 + 1);
    uVar3 = *puVar1;
    uVar8 = (ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      puVar1 = (uint *)((longlong)plVar5 + 0xc);
      uVar3 = *puVar1;
      uVar8 = (ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        uVar8 = (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar7 + 1);
    uVar3 = *puVar1;
    uVar8 = (ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      uVar8 = (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        uVar8 = (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return uVar8 & 0xffffffffffffff00;
}


=== FUN_14004cee0 14004cee0

undefined8 * FUN_14004cee0(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong *plVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined8 *puVar9;
  undefined8 *puVar10;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(0x98);
  puVar9 = param_1 + 1;
  if (puVar5 == (undefined8 *)0x0) {
    puVar7 = (undefined8 *)0x10;
    *puVar9 = 0;
    *param_1 = 0x10;
    puVar10 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(void)'::`2'::DummyClass>
              ::vftable;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniNote>___cdecl_ChuniChartObject::create<ChuniNote>(void)'
                ::__l2::DummyClass::vftable;
    puVar7 = puVar5 + 2;
    *(undefined4 *)(puVar5 + 3) = 0;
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
    *param_1 = puVar7;
    *puVar9 = puVar5;
    if (puVar7 == (undefined8 *)0x0) {
      plVar8 = (longlong *)0x0;
      puVar10 = (undefined8 *)0x0;
      goto LAB_14004cfd3;
    }
    puVar10 = puVar7;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar7 = (undefined8 *)*param_1;
    }
  }
  plVar8 = (longlong *)*puVar9;
LAB_14004cfd3:
  plVar6 = (longlong *)0x0;
  puVar9 = (undefined8 *)0x0;
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar8 + 0xc) = *(int *)((longlong)plVar8 + 0xc) + 1;
    UNLOCK();
    plVar6 = plVar8;
    puVar9 = puVar10;
  }
  plVar3 = (longlong *)puVar7[3];
  puVar7[2] = puVar9;
  puVar7[3] = plVar6;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))(plVar3);
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar8 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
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


=== FUN_14004ce60 14004ce60

void FUN_14004ce60(longlong *param_1)

{
  longlong lVar1;
  longlong lVar2;
  ulonglong uVar3;
  
  lVar1 = *param_1;
  if (lVar1 != 0) {
    uVar3 = ((param_1[2] - lVar1) / 0x24) * 0x24;
    lVar2 = lVar1;
    if (0xfff < uVar3) {
      lVar2 = *(longlong *)(lVar1 + -8);
      if (0x1f < (lVar1 - lVar2) - 8U) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34(lVar1 - lVar2,uVar3 + 0x27);
      }
    }
    FUN_140004c40(lVar2);
    *param_1 = 0;
    param_1[1] = 0;
    param_1[2] = 0;
  }
  return;
}


=== FUN_140047f70 140047f70

undefined8 FUN_140047f70(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = (longlong *)param_2[1];
  for (plVar6 = *(longlong **)(param_1 + 0x328);
      (plVar6 != *(longlong **)(param_1 + 0x330) && (*plVar6 != *param_2)); plVar6 = plVar6 + 2) {
  }
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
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
  if (plVar6 == *(longlong **)(param_1 + 0x330)) {
    return 0;
  }
  FUN_14004d050(plVar6 + 2,*(longlong **)(param_1 + 0x330),plVar6);
  FUN_1400206a0(*(longlong *)(param_1 + 0x330) + -0x10);
  *(longlong *)(param_1 + 0x330) = *(longlong *)(param_1 + 0x330) + -0x10;
  return 1;
}


=== FUN_1400477a0 1400477a0

ulonglong FUN_1400477a0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong *plVar4;
  longlong lVar5;
  int iVar6;
  ulonglong uVar7;
  longlong lVar8;
  longlong lVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  undefined8 uVar13;
  bool bVar14;
  undefined1 local_48;
  
  plVar3 = (longlong *)param_2[1];
  plVar12 = (longlong *)*param_2;
  uVar7 = (longlong)plVar3 - (longlong)plVar12;
  if ((uVar7 & 0xfffffffffffffff0) != 0) {
    for (; plVar12 != plVar3; plVar12 = plVar12 + 2) {
      uVar13 = 0;
      plVar10 = (longlong *)0x0;
      lVar8 = *(longlong *)(param_1 + 0x18);
      if (lVar8 != 0) {
        iVar6 = *(int *)(lVar8 + 8);
        do {
          if (iVar6 == 0) goto LAB_14004780e;
          LOCK();
          iVar2 = *(int *)(lVar8 + 8);
          bVar14 = iVar6 == iVar2;
          if (bVar14) {
            *(int *)(lVar8 + 8) = iVar6 + 1;
          }
          else {
            iVar6 = iVar2;
          }
          UNLOCK();
        } while (!bVar14);
        uVar13 = *(undefined8 *)(param_1 + 0x10);
        plVar10 = *(longlong **)(param_1 + 0x18);
      }
LAB_14004780e:
      lVar8 = FUN_1402cebe8(uVar13,0,&ChuniChartObject::RTTI_Type_Descriptor,
                            &ChuniNote::RTTI_Type_Descriptor,0);
      plVar11 = plVar10;
      plVar4 = (longlong *)0x0;
      if (lVar8 == 0) {
        plVar11 = (longlong *)0x0;
        plVar4 = plVar10;
      }
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar4 + 1;
        lVar5 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar1 = (int *)((longlong)plVar4 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
      lVar5 = *plVar12;
      lVar9 = 0;
      plVar10 = (longlong *)0x0;
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        *(int *)((longlong)plVar11 + 0xc) = *(int *)((longlong)plVar11 + 0xc) + 1;
        UNLOCK();
        lVar9 = lVar8;
        plVar10 = plVar11;
      }
      *(longlong *)(lVar5 + 0x70) = lVar9;
      plVar4 = *(longlong **)(lVar5 + 0x78);
      *(longlong **)(lVar5 + 0x78) = plVar10;
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar4 + 8))();
        }
      }
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar11 + 1;
        lVar8 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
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
    }
    FUN_14004d3c0(param_1 + 0x58,*(undefined8 *)(param_1 + 0x60),*param_2,param_2[1] - *param_2 >> 4
                 );
    uVar7 = FUN_14004d120(*(longlong *)(param_1 + 0x58),*(longlong *)(param_1 + 0x60),
                          *(longlong *)(param_1 + 0x60) - *(longlong *)(param_1 + 0x58) >> 4,
                          local_48);
  }
  return uVar7 & 0xffffffffffffff00;
}


=== FUN_1400f02d0 1400f02d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400f02d0(longlong *param_1)

{
  ulonglong *puVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined4 *puVar4;
  int iVar5;
  longlong lVar6;
  undefined4 *puVar7;
  ulonglong uVar8;
  undefined4 *puVar9;
  ulonglong uVar11;
  ulonglong uVar10;
  undefined4 *puVar12;
  bool bVar13;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  longlong local_60;
  undefined4 local_58 [2];
  ulonglong local_50;
  longlong lStack_48;
  longlong local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  if (((int)param_1[2] < 1) ||
     (iVar5 = (int)param_1[2] + -1, *(int *)(param_1 + 2) = iVar5, 0 < iVar5)) {
    return 0;
  }
  puVar1 = (ulonglong *)(param_1 + 5);
  lVar2 = param_1[6];
  uVar11 = *puVar1;
  if ((lVar2 - uVar11 & 0xfffffffffffffff0) != 0) {
    local_50 = 0;
    lStack_48 = 0;
    local_40 = 0;
    local_68 = (undefined4)param_1[4];
    if (&local_50 != puVar1) {
      local_40 = param_1[7];
      *puVar1 = 0;
      param_1[6] = 0;
      param_1[7] = 0;
      local_50 = uVar11;
      lStack_48 = lVar2;
    }
    lVar2 = lStack_48;
    uVar11 = local_50;
    puVar12 = (undefined4 *)param_1[9];
    puVar7 = puVar12 + (ulonglong)*(uint *)((longlong)param_1 + 0x14) * -8;
    local_60 = local_40;
    local_58[0] = local_68;
    if (puVar7 != puVar12) {
      puVar12 = (undefined4 *)param_1[9];
      puVar9 = puVar7;
      do {
        FUN_1400200e0(puVar9 + 2);
        puVar9 = puVar9 + 8;
      } while (puVar9 != puVar12);
      param_1[9] = (longlong)puVar7;
      puVar12 = puVar7;
    }
    if (puVar12 == (undefined4 *)param_1[10]) {
      FUN_1400f08a0(param_1 + 8,puVar12,local_58);
    }
    else {
      *puVar12 = local_68;
      local_40 = 0;
      lStack_48 = 0;
      local_50 = 0;
      *(ulonglong *)(puVar12 + 2) = uVar11;
      *(longlong *)(puVar12 + 4) = lVar2;
      *(longlong *)(puVar12 + 6) = local_60;
      param_1[9] = param_1[9] + 0x20;
    }
    puVar7 = (undefined4 *)param_1[9];
    puVar12 = (undefined4 *)param_1[8];
    puVar9 = puVar12;
    if ((ulonglong)param_1[1] < (ulonglong)((longlong)puVar7 - (longlong)puVar12 >> 5)) {
      while (puVar4 = puVar9 + 8, puVar4 != puVar7) {
        *puVar12 = *puVar4;
        FUN_1400f07f0(puVar12 + 2,puVar9 + 10);
        puVar12 = puVar12 + 8;
        puVar9 = puVar4;
      }
      FUN_1400200e0(param_1[9] + -0x18);
      param_1[9] = param_1[9] + -0x20;
    }
    *(undefined4 *)((longlong)param_1 + 0x14) = 0;
    *(int *)(param_1 + 4) = (int)param_1[4] + 1;
    plVar3 = (longlong *)*param_1;
    if (plVar3 != (longlong *)0x0) {
      if (*(char *)((longlong)param_1 + 0x1c) == '\0') {
        lVar2 = param_1[8];
        if (lVar2 == param_1[9]) {
          (**(code **)(*plVar3 + 200))(plVar3,0);
        }
        else {
          lVar6 = param_1[9] - lVar2 >> 5;
          if (lVar6 == 0) {
            bVar13 = (int)param_1[3] == 0;
          }
          else {
            bVar13 = (int)param_1[3] == *(int *)(lVar6 * 0x20 + -0x20 + lVar2);
          }
          (**(code **)(*plVar3 + 200))(plVar3,!bVar13);
        }
      }
      else {
        (**(code **)(*plVar3 + 200))(plVar3,1);
      }
    }
    FUN_1400200e0(&local_50);
  }
  if (0 < (int)param_1[2]) {
    uVar11 = param_1[6];
    uVar8 = *puVar1;
    if (uVar11 != uVar8) {
      do {
        uVar10 = uVar11 - 0x10;
        (**(code **)(**(longlong **)(uVar11 - 0x10) + 8))(*(longlong **)(uVar11 - 0x10),*param_1);
        uVar8 = *puVar1;
        uVar11 = uVar10;
      } while (uVar10 != uVar8);
    }
    if (uVar8 != param_1[6]) {
      FUN_140020260();
      param_1[6] = *puVar1;
    }
    *(undefined4 *)(param_1 + 2) = 0;
  }
  return 1;
}


=== FUN_1400cea00 1400cea00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400cea00(longlong *param_1,longlong *param_2,longlong *param_3)

{
  longlong *plVar1;
  int *piVar2;
  longlong lVar3;
  longlong *plVar4;
  code *pcVar5;
  longlong lVar6;
  longlong *plVar7;
  int iVar8;
  int iVar9;
  int *piVar10;
  longlong *plVar11;
  longlong lVar12;
  ulonglong uVar13;
  undefined1 auStack_b8 [32];
  undefined4 local_98;
  longlong local_90;
  longlong *local_88;
  undefined1 local_80 [24];
  longlong local_68;
  longlong *plStack_60;
  longlong local_58;
  longlong *plStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  uVar13 = 0;
  plVar11 = (longlong *)*param_2;
  local_88 = (longlong *)param_2[1];
  if (plVar11 == local_88) {
    return;
  }
  lVar12 = 0;
  do {
    piVar10 = (int *)((longlong)param_1 + 0xc);
    local_58 = 0;
    plStack_50 = (longlong *)0x0;
    FUN_1400ad070(*param_1 + 0x218,&local_58,*(undefined4 *)(*plVar11 + 0x20));
    lVar6 = local_58;
    FUN_1400eff70(local_58,plVar11);
    if (param_3 == (longlong *)0x0) {
      iVar9 = *(int *)(*plVar11 + 0x4c);
    }
    else {
      if ((ulonglong)((param_3[1] - *param_3) / 0x28) <= uVar13) goto LAB_1400cecf5;
      iVar9 = *(int *)(lVar12 + *param_3);
    }
    iVar8 = (int)param_1[2];
    if (iVar8 == -0x1000000) {
      iVar8 = *piVar10;
    }
    *(int *)(*plVar11 + 0x4c) =
         (int)((float)(iVar9 - *piVar10) * *(float *)(param_1 + 1) + (float)iVar8);
    FUN_1400f00e0(lVar6,plVar11);
    plVar7 = plStack_50;
    lVar3 = *(longlong *)(*param_1 + 400);
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
      UNLOCK();
    }
    local_68 = local_58;
    plStack_60 = plStack_50;
    if (((lVar6 != 0) && (0 < *(int *)(lVar3 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
      *(undefined1 *)(lVar6 + 8) = 1;
      plVar4 = *(longlong **)(lVar3 + 0x30);
      if (plVar4 == *(longlong **)(lVar3 + 0x38)) {
        FUN_140020c00(lVar3 + 0x28,plVar4,&local_68);
      }
      else {
        *plVar4 = 0;
        plVar4[1] = 0;
        if (plStack_50 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_50 + 1) = (int)plStack_50[1] + 1;
          UNLOCK();
        }
        *plVar4 = lVar6;
        plVar4[1] = (longlong)plStack_50;
        *(longlong *)(lVar3 + 0x30) = *(longlong *)(lVar3 + 0x30) + 0x10;
      }
    }
    plVar4 = plStack_60;
    if (plStack_60 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_60 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_60)(plStack_60);
        LOCK();
        piVar2 = (int *)((longlong)plVar4 + 0xc);
        iVar9 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar9 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    local_68 = 0;
    plStack_60 = (longlong *)0x0;
    FUN_140047d60(*plVar11,&local_68);
    if (local_68 != 0) {
      FUN_1400ad270(param_1 + 3,local_80,&local_68);
    }
    plVar4 = plStack_60;
    if (plStack_60 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_60 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_60)(plStack_60);
        LOCK();
        piVar2 = (int *)((longlong)plVar4 + 0xc);
        iVar9 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar9 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar4 = plVar7 + 1;
      lVar6 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar2 = (int *)((longlong)plVar7 + 0xc);
        iVar9 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar9 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    if (param_3 == (longlong *)0x0) {
      local_90 = 0;
    }
    else {
      if ((ulonglong)((param_3[1] - *param_3) / 0x28) <= uVar13) {
        FUN_1400d39f0();
LAB_1400cecf5:
        FUN_1400d39f0();
        pcVar5 = (code *)swi(3);
        (*pcVar5)();
        return;
      }
      local_90 = *param_3 + 0x10 + lVar12;
    }
    local_98 = (undefined4)param_1[2];
    FUN_1400ce940(*param_1,*plVar11 + 0x58,(int)param_1[1],*piVar10);
    uVar13 = uVar13 + 1;
    lVar12 = lVar12 + 0x28;
    plVar11 = plVar11 + 2;
    if (plVar11 == local_88) {
      return;
    }
  } while( true );
}


=== FUN_1400caec0 1400caec0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400caec0(longlong param_1,longlong *param_2,int param_3,int param_4)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  longlong lVar9;
  undefined1 auStack_d8 [32];
  undefined1 local_b8;
  undefined4 local_b4;
  undefined4 local_b0;
  undefined4 local_ac;
  undefined4 local_a8;
  undefined4 local_a4;
  undefined4 local_98;
  undefined4 uStack_94;
  undefined4 uStack_90;
  undefined4 uStack_8c;
  longlong local_88;
  longlong *plStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  local_68 = 0;
  uStack_60 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_68,*(undefined4 *)(*param_2 + 0x20));
  lVar8 = local_68;
  FUN_1400eff70(local_68,param_2);
  *(int *)(*param_2 + 0x4c) = (param_4 - *(int *)(*param_2 + 0x4c)) + param_3;
  lVar4 = *(longlong *)(*param_2 + 0x60);
  for (lVar9 = *(longlong *)(*param_2 + 0x58); lVar9 != lVar4; lVar9 = lVar9 + 0x10) {
    FUN_1400caec0(param_1,lVar9,param_3,param_4);
  }
  lVar4 = *param_2;
  if ((((*(uint *)(lVar4 + 0x24) < 0xd) && ((0x1760U >> (*(uint *)(lVar4 + 0x24) & 0x1f) & 1) != 0))
      && (*(int *)(lVar4 + 0x28) == 1)) &&
     (lVar9 = *(longlong *)(lVar4 + 0x60), lVar9 - *(longlong *)(lVar4 + 0x58) >> 4 != 0)) {
    if (*(longlong *)(lVar9 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar9 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    lVar4 = *(longlong *)(lVar9 + -0x10);
    plVar5 = *(longlong **)(lVar9 + -8);
    local_b4 = *(undefined4 *)(lVar4 + 0x4c);
    local_b0 = *(undefined4 *)(lVar4 + 0x38);
    local_ac = *(undefined4 *)(lVar4 + 0x3c);
    local_a8 = *(undefined4 *)(lVar4 + 0x40);
    local_a4 = *(undefined4 *)(lVar4 + 0x50);
    local_78 = 0;
    uStack_70 = (longlong *)0x0;
    local_88 = lVar4;
    plStack_80 = plVar5;
    FUN_1400ad070(param_1 + 0x218,&local_78,*(undefined4 *)(lVar4 + 0x20));
    lVar9 = local_78;
    FUN_1400eff70(local_78,&local_88);
    *(undefined4 *)(lVar4 + 0x4c) = *(undefined4 *)(*param_2 + 0x4c);
    *(undefined4 *)(lVar4 + 0x38) = *(undefined4 *)(*param_2 + 0x38);
    *(undefined4 *)(lVar4 + 0x3c) = *(undefined4 *)(*param_2 + 0x3c);
    *(undefined4 *)(lVar4 + 0x40) = *(undefined4 *)(*param_2 + 0x40);
    *(undefined4 *)(lVar4 + 0x50) = *(undefined4 *)(*param_2 + 0x50);
    FUN_1400f00e0(lVar9,&local_88);
    plVar7 = uStack_70;
    lVar4 = *(longlong *)(param_1 + 400);
    if (uStack_70 != (longlong *)0x0) {
      LOCK();
      *(int *)(uStack_70 + 1) = (int)uStack_70[1] + 1;
      UNLOCK();
    }
    local_98 = (undefined4)local_78;
    uStack_94 = local_78._4_4_;
    uStack_90 = (undefined4)uStack_70;
    uStack_8c = uStack_70._4_4_;
    if (((lVar9 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar9 + 8) == '\0')) {
      *(undefined1 *)(lVar9 + 8) = 1;
      plVar6 = *(longlong **)(lVar4 + 0x30);
      if (plVar6 == *(longlong **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,plVar6,&local_98);
      }
      else {
        *plVar6 = 0;
        plVar6[1] = 0;
        if (uStack_70 != (longlong *)0x0) {
          LOCK();
          *(int *)(uStack_70 + 1) = (int)uStack_70[1] + 1;
          UNLOCK();
        }
        *plVar6 = lVar9;
        plVar6[1] = (longlong)uStack_70;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar6 = (longlong *)CONCAT44(uStack_8c,uStack_90);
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
    *(undefined4 *)(*param_2 + 0x4c) = local_b4;
    *(undefined4 *)(*param_2 + 0x38) = local_b0;
    *(undefined4 *)(*param_2 + 0x3c) = local_ac;
    *(undefined4 *)(*param_2 + 0x40) = local_a8;
    *(undefined4 *)(*param_2 + 0x50) = local_a4;
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar6 = plVar7 + 1;
      lVar4 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar7 = plVar5 + 1;
      lVar4 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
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
  }
  FUN_1400f00e0(lVar8,param_2);
  plVar5 = uStack_60;
  lVar4 = *(longlong *)(param_1 + 400);
  if (uStack_60 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_60 + 1) = (int)uStack_60[1] + 1;
    UNLOCK();
  }
  local_98 = (undefined4)local_68;
  uStack_94 = local_68._4_4_;
  uStack_90 = (undefined4)uStack_60;
  uStack_8c = uStack_60._4_4_;
  if (((lVar8 != 0) && (0 < *(int *)(lVar4 + 0x10))) && (*(char *)(lVar8 + 8) == '\0')) {
    *(undefined1 *)(lVar8 + 8) = 1;
    plVar7 = *(longlong **)(lVar4 + 0x30);
    if (plVar7 == *(longlong **)(lVar4 + 0x38)) {
      FUN_140020c00(lVar4 + 0x28,plVar7,&local_98);
    }
    else {
      *plVar7 = 0;
      plVar7[1] = 0;
      if (uStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_60 + 1) = (int)uStack_60[1] + 1;
        UNLOCK();
      }
      *plVar7 = lVar8;
      plVar7[1] = (longlong)uStack_60;
      *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
    }
  }
  plVar7 = (longlong *)CONCAT44(uStack_8c,uStack_90);
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar7 + 1;
    lVar4 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  lVar4 = *(longlong *)(*param_2 + 0x60);
  lVar9 = *(longlong *)(*param_2 + 0x58);
  FUN_14004d120(lVar9,lVar4,lVar4 - lVar9 >> 4,local_b8);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar7 = plVar5 + 1;
    lVar4 = *plVar7;
    *(int *)plVar7 = (int)*plVar7 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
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
  return;
}


=== FUN_1400c8b40 1400c8b40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c8b40(longlong param_1,int param_2,longlong param_3)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong *plVar3;
  int *piVar4;
  int iVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  longlong *plVar10;
  undefined1 auStack_b8 [32];
  longlong *local_98;
  longlong *local_90;
  longlong *local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  plVar9 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x388);
  do {
    if (plVar9 == *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x390)) {
      local_78 = (longlong *)0x0;
      plStack_70 = (longlong *)0x0;
LAB_1400c8bc0:
      plVar9 = plStack_70;
      if (local_78 == (longlong *)0x0) {
        local_98 = (longlong *)FUN_1400f3188(0x40);
        if (local_98 == (longlong *)0x0) {
          plStack_80 = (longlong *)0x0;
        }
        else {
          *local_98 = 0;
          local_98[1] = 0;
          *(undefined4 *)(local_98 + 1) = 1;
          *(undefined4 *)((longlong)local_98 + 0xc) = 1;
          *local_98 = (longlong)std::_Ref_count_obj2<ChuniChartEventNoteSpeedModifier>::vftable;
          local_98[2] = 0;
          local_98[3] = 0;
          local_98[4] = 0;
          local_98[5] = 0;
          local_98[6] = 0;
          local_98[7] = 0;
          *(undefined4 *)(local_98 + 3) = 0;
          local_98[4] = 0;
          local_98[5] = 0;
          local_98[2] = (longlong)ChuniChartEventNoteSpeedModifier::vftable;
          *(undefined4 *)(local_98 + 6) = 0;
          local_98[7] = 0;
          plStack_80 = local_98;
        }
        local_88 = plStack_80 + 2;
        *(int *)(plStack_80 + 6) = param_2;
        plStack_80[7] = param_3;
        lVar6 = *(longlong *)(param_1 + 0x180);
        piVar4 = (int *)(lVar6 + 0x418);
        *piVar4 = *piVar4 + 1;
        *(undefined4 *)(plStack_80 + 3) = *(undefined4 *)(lVar6 + 0x418);
        FUN_140048650(*(undefined8 *)(param_1 + 0x180),&local_88);
        local_98 = (longlong *)FUN_1400f3188(0x30);
        plVar3 = plStack_80;
        if (local_98 == (longlong *)0x0) {
          plVar10 = (longlong *)0x0;
        }
        else {
          *local_98 = 0;
          local_98[1] = 0;
          *(undefined4 *)(local_98 + 1) = 1;
          *(undefined4 *)((longlong)local_98 + 0xc) = 1;
          *local_98 = (longlong)
                      std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventNoteSpeedModifier>_>
                      ::vftable;
          local_98[2] = 0;
          local_98[3] = 0;
          local_98[4] = 0;
          local_98[5] = 0;
          *(undefined1 *)(local_98 + 3) = 0;
          local_98[2] = (longlong)UndoActionEventInsert<ChuniChartEventNoteSpeedModifier>::vftable;
          local_98[4] = 0;
          local_98[5] = 0;
          plVar10 = local_98;
        }
        plVar1 = plVar10 + 2;
        if (plStack_80 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
          UNLOCK();
        }
        plVar10[4] = (longlong)local_88;
        plVar7 = (longlong *)plVar10[5];
        plVar10[5] = (longlong)plStack_80;
        local_68 = plVar1;
        plStack_60 = plVar10;
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar7 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar4 = (int *)((longlong)plVar7 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        lVar6 = *(longlong *)(param_1 + 400);
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
          UNLOCK();
        }
        local_98 = plVar1;
        local_90 = plVar10;
        if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar10[3] == '\0')) {
          *(undefined1 *)(plVar10 + 3) = 1;
          puVar8 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar8,&local_98);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar1;
            puVar8[1] = plVar10;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar1 = local_90;
        if (local_90 != (longlong *)0x0) {
          LOCK();
          plVar7 = local_90 + 1;
          lVar6 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_90)(local_90);
            LOCK();
            piVar4 = (int *)((longlong)plVar1 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar10 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar10)(plVar10);
            LOCK();
            piVar4 = (int *)((longlong)plVar10 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar10 = plVar3 + 1;
          lVar6 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar4 = (int *)((longlong)plVar3 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
      }
      else {
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
          UNLOCK();
        }
        local_88 = local_78;
        plStack_80 = plStack_70;
        FUN_1400c9480(param_1,&local_88,param_2,(int)param_3);
      }
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar9 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar9)(plVar9);
          LOCK();
          piVar4 = (int *)((longlong)plVar9 + 0xc);
          iVar5 = *piVar4;
          *piVar4 = *piVar4 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar9 + 8))(plVar9);
          }
        }
      }
      return 1;
    }
    if (param_2 == *(int *)(*plVar9 + 0x20)) {
      if (plVar9[1] != 0) {
        LOCK();
        piVar4 = (int *)(plVar9[1] + 8);
        *piVar4 = *piVar4 + 1;
        UNLOCK();
      }
      local_78 = (longlong *)*plVar9;
      plStack_70 = (longlong *)plVar9[1];
      goto LAB_1400c8bc0;
    }
    plVar9 = plVar9 + 2;
  } while( true );
}


=== FUN_1400c8780 1400c8780

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c8780(longlong param_1,int param_2,longlong param_3,int param_4)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  longlong *plVar10;
  undefined1 auStack_c8 [32];
  int local_a8;
  longlong *local_98;
  longlong *local_90;
  longlong *local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  plVar5 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x348);
  plVar9 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x340);
  if (plVar9 != plVar5) {
    do {
      if ((param_4 == *(int *)(*plVar9 + 0x24)) && (param_2 == *(int *)(*plVar9 + 0x20))) break;
      plVar9 = plVar9 + 2;
    } while (plVar9 != plVar5);
    if (plVar9 != plVar5) {
      if (plVar9[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar9[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_78 = (longlong *)*plVar9;
      plStack_70 = (longlong *)plVar9[1];
      goto LAB_1400c8832;
    }
  }
  local_78 = (longlong *)0x0;
  plStack_70 = (longlong *)0x0;
LAB_1400c8832:
  plVar5 = plStack_70;
  if (local_78 == (longlong *)0x0) {
    local_98 = (longlong *)FUN_1400f3188(0x40);
    if (local_98 == (longlong *)0x0) {
      plStack_80 = (longlong *)0x0;
    }
    else {
      *local_98 = 0;
      local_98[1] = 0;
      *(undefined4 *)(local_98 + 1) = 1;
      *(undefined4 *)((longlong)local_98 + 0xc) = 1;
      *local_98 = (longlong)std::_Ref_count_obj2<ChuniChartEventTimeline>::vftable;
      local_98[2] = 0;
      local_98[3] = 0;
      local_98[4] = 0;
      local_98[5] = 0;
      local_98[6] = 0;
      local_98[7] = 0;
      *(undefined4 *)(local_98 + 3) = 0;
      local_98[4] = 0;
      local_98[5] = 0;
      local_98[2] = (longlong)ChuniChartEventTimeline::vftable;
      local_98[6] = 0;
      local_98[7] = 0;
      plStack_80 = local_98;
    }
    local_88 = plStack_80 + 2;
    *(int *)((longlong)plStack_80 + 0x34) = param_4;
    *(int *)(plStack_80 + 6) = param_2;
    plStack_80[7] = param_3;
    lVar6 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar6 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)(plStack_80 + 3) = *(undefined4 *)(lVar6 + 0x418);
    FUN_140048310(*(undefined8 *)(param_1 + 0x180),&local_88);
    local_98 = (longlong *)FUN_1400f3188(0x30);
    plVar9 = plStack_80;
    if (local_98 == (longlong *)0x0) {
      plVar10 = (longlong *)0x0;
    }
    else {
      *local_98 = 0;
      local_98[1] = 0;
      *(undefined4 *)(local_98 + 1) = 1;
      *(undefined4 *)((longlong)local_98 + 0xc) = 1;
      *local_98 = (longlong)
                  std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventTimeline>_>::vftable;
      local_98[2] = 0;
      local_98[3] = 0;
      local_98[4] = 0;
      local_98[5] = 0;
      *(undefined1 *)(local_98 + 3) = 0;
      local_98[2] = (longlong)UndoActionEventInsert<ChuniChartEventTimeline>::vftable;
      local_98[4] = 0;
      local_98[5] = 0;
      plVar10 = local_98;
    }
    plVar2 = plVar10 + 2;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
      UNLOCK();
    }
    plVar10[4] = (longlong)local_88;
    plVar7 = (longlong *)plVar10[5];
    plVar10[5] = (longlong)plStack_80;
    local_68 = plVar2;
    plStack_60 = plVar10;
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar3 = plVar7 + 1;
      lVar6 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar7)(plVar7);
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
    lVar6 = *(longlong *)(param_1 + 400);
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
    }
    local_98 = plVar2;
    local_90 = plVar10;
    if (((plVar2 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) && ((char)plVar10[3] == '\0'))
    {
      *(undefined1 *)(plVar10 + 3) = 1;
      puVar8 = *(undefined8 **)(lVar6 + 0x30);
      if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
        FUN_140020c00(lVar6 + 0x28,puVar8,&local_98);
      }
      else {
        *puVar8 = 0;
        puVar8[1] = 0;
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
          UNLOCK();
        }
        *puVar8 = plVar2;
        puVar8[1] = plVar10;
        *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
      }
    }
    plVar2 = local_90;
    if (local_90 != (longlong *)0x0) {
      LOCK();
      plVar7 = local_90 + 1;
      lVar6 = *plVar7;
      *(int *)plVar7 = (int)*plVar7 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*local_90)(local_90);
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
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar10 + 1;
      lVar6 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar10 = plVar9 + 1;
      lVar6 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
  }
  else {
    if (plStack_70 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
      UNLOCK();
    }
    local_a8 = param_4;
    local_88 = local_78;
    plStack_80 = plStack_70;
    FUN_1400c91a0(param_1,&local_88,param_2,(int)param_3);
  }
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar9 = plVar5 + 1;
    lVar6 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  return 1;
}


=== FUN_1400c7d40 1400c7d40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c7d40(longlong param_1,int param_2,double param_3)

{
  longlong *plVar1;
  longlong *plVar2;
  longlong *plVar3;
  int *piVar4;
  int iVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 *puVar8;
  longlong *plVar9;
  longlong *plVar10;
  undefined4 uVar11;
  undefined4 uVar12;
  undefined1 auStack_b8 [32];
  longlong *local_98;
  longlong *local_90;
  longlong *local_88;
  longlong *plStack_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  uVar12 = (undefined4)((ulonglong)param_3 >> 0x20);
  uVar11 = SUB84(param_3,0);
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  plVar10 = *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x358);
  do {
    if (plVar10 == *(longlong **)(*(longlong *)(param_1 + 0x180) + 0x360)) {
      local_78 = (longlong *)0x0;
      plStack_70 = (longlong *)0x0;
LAB_1400c7dc0:
      plVar10 = plStack_70;
      if (local_78 == (longlong *)0x0) {
        local_98 = (longlong *)FUN_1400f3188(0x40);
        if (local_98 == (longlong *)0x0) {
          plStack_80 = (longlong *)0x0;
        }
        else {
          *local_98 = 0;
          local_98[1] = 0;
          *(undefined4 *)(local_98 + 1) = 1;
          *(undefined4 *)((longlong)local_98 + 0xc) = 1;
          *local_98 = (longlong)std::_Ref_count_obj2<ChuniChartEventBPMChange>::vftable;
          local_98[2] = 0;
          local_98[3] = 0;
          local_98[4] = 0;
          local_98[5] = 0;
          local_98[6] = 0;
          local_98[7] = 0;
          *(undefined4 *)(local_98 + 3) = 0;
          local_98[4] = 0;
          local_98[5] = 0;
          local_98[2] = (longlong)ChuniChartEventBPMChange::vftable;
          *(undefined4 *)(local_98 + 6) = 0;
          local_98[7] = 0;
          plStack_80 = local_98;
        }
        local_88 = plStack_80 + 2;
        *(int *)(plStack_80 + 6) = param_2;
        if (param_3 <= DAT_140398678) {
          uVar11 = SUB84(DAT_140398678,0);
          uVar12 = (undefined4)((ulonglong)DAT_140398678 >> 0x20);
        }
        plStack_80[7] = CONCAT44(uVar12,uVar11);
        lVar6 = *(longlong *)(param_1 + 0x180);
        piVar4 = (int *)(lVar6 + 0x418);
        *piVar4 = *piVar4 + 1;
        *(undefined4 *)(plStack_80 + 3) = *(undefined4 *)(lVar6 + 0x418);
        FUN_140048430(*(undefined8 *)(param_1 + 0x180),&local_88);
        local_98 = (longlong *)FUN_1400f3188(0x30);
        plVar3 = plStack_80;
        if (local_98 == (longlong *)0x0) {
          plVar9 = (longlong *)0x0;
        }
        else {
          *local_98 = 0;
          local_98[1] = 0;
          *(undefined4 *)(local_98 + 1) = 1;
          *(undefined4 *)((longlong)local_98 + 0xc) = 1;
          *local_98 = (longlong)
                      std::_Ref_count_obj2<UndoActionEventInsert<ChuniChartEventBPMChange>_>::
                      vftable;
          local_98[2] = 0;
          local_98[3] = 0;
          local_98[4] = 0;
          local_98[5] = 0;
          *(undefined1 *)(local_98 + 3) = 0;
          local_98[2] = (longlong)UndoActionEventInsert<ChuniChartEventBPMChange>::vftable;
          local_98[4] = 0;
          local_98[5] = 0;
          plVar9 = local_98;
        }
        plVar1 = plVar9 + 2;
        if (plStack_80 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
          UNLOCK();
        }
        plVar9[4] = (longlong)local_88;
        plVar7 = (longlong *)plVar9[5];
        plVar9[5] = (longlong)plStack_80;
        local_68 = plVar1;
        plStack_60 = plVar9;
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar7 + 1;
          lVar6 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar7)(plVar7);
            LOCK();
            piVar4 = (int *)((longlong)plVar7 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar7 + 8))(plVar7);
            }
          }
        }
        lVar6 = *(longlong *)(param_1 + 400);
        if (plVar9 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
          UNLOCK();
        }
        local_98 = plVar1;
        local_90 = plVar9;
        if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
           ((char)plVar9[3] == '\0')) {
          *(undefined1 *)(plVar9 + 3) = 1;
          puVar8 = *(undefined8 **)(lVar6 + 0x30);
          if (puVar8 == *(undefined8 **)(lVar6 + 0x38)) {
            FUN_140020c00(lVar6 + 0x28,puVar8,&local_98);
          }
          else {
            *puVar8 = 0;
            puVar8[1] = 0;
            if (plVar9 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar9 + 1) = (int)plVar9[1] + 1;
              UNLOCK();
            }
            *puVar8 = plVar1;
            puVar8[1] = plVar9;
            *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
          }
        }
        plVar1 = local_90;
        if (local_90 != (longlong *)0x0) {
          LOCK();
          plVar7 = local_90 + 1;
          lVar6 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*local_90)(local_90);
            LOCK();
            piVar4 = (int *)((longlong)plVar1 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar1 + 8))(plVar1);
            }
          }
        }
        if (plVar9 != (longlong *)0x0) {
          LOCK();
          plVar1 = plVar9 + 1;
          lVar6 = *plVar1;
          *(int *)plVar1 = (int)*plVar1 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar9)(plVar9);
            LOCK();
            piVar4 = (int *)((longlong)plVar9 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar9 + 8))(plVar9);
            }
          }
        }
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar9 = plVar3 + 1;
          lVar6 = *plVar9;
          *(int *)plVar9 = (int)*plVar9 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar4 = (int *)((longlong)plVar3 + 0xc);
            iVar5 = *piVar4;
            *piVar4 = *piVar4 + -1;
            UNLOCK();
            if (iVar5 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
      }
      else {
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
          UNLOCK();
        }
        local_88 = local_78;
        plStack_80 = plStack_70;
        FUN_1400c8ef0(param_1,&local_88,param_2,uVar11);
      }
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar10 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar10)(plVar10);
          LOCK();
          piVar4 = (int *)((longlong)plVar10 + 0xc);
          iVar5 = *piVar4;
          *piVar4 = *piVar4 + -1;
          UNLOCK();
          if (iVar5 == 1) {
            (**(code **)(*plVar10 + 8))(plVar10);
          }
        }
      }
      return 1;
    }
    if (param_2 == *(int *)(*plVar10 + 0x20)) {
      if (plVar10[1] != 0) {
        LOCK();
        piVar4 = (int *)(plVar10[1] + 8);
        *piVar4 = *piVar4 + 1;
        UNLOCK();
      }
      local_78 = (longlong *)*plVar10;
      plStack_70 = (longlong *)plVar10[1];
      goto LAB_1400c7dc0;
    }
    plVar10 = plVar10 + 2;
  } while( true );
}


=== FUN_1400c73c0 1400c73c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400c73c0(longlong param_1,longlong *param_2,undefined4 param_3)

{
  uint *puVar1;
  int *piVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  ulonglong uVar8;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_38 = 0;
  uStack_30 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_38,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_38;
  FUN_1400eff70(local_38,param_2);
  *(undefined4 *)(*param_2 + 0x2c) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar7 = uStack_30;
  uVar8 = *(ulonglong *)(param_1 + 400);
  if (uStack_30 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
    UNLOCK();
  }
  local_48 = (undefined4)local_38;
  uStack_44 = local_38._4_4_;
  uStack_40 = (undefined4)uStack_30;
  uStack_3c = uStack_30._4_4_;
  if (((lVar6 != 0) && (0 < *(int *)(uVar8 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(uVar8 + 0x30);
    if (plVar5 == *(longlong **)(uVar8 + 0x38)) {
      uVar8 = FUN_140020c00(uVar8 + 0x28,plVar5,&local_48);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (uStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)uStack_30;
      *(longlong *)(uVar8 + 0x30) = *(longlong *)(uVar8 + 0x30) + 0x10;
    }
  }
  plVar5 = (longlong *)CONCAT44(uStack_3c,uStack_40);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar5 + 1);
    uVar3 = *puVar1;
    uVar8 = (ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      puVar1 = (uint *)((longlong)plVar5 + 0xc);
      uVar3 = *puVar1;
      uVar8 = (ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        uVar8 = (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar7 + 1);
    uVar3 = *puVar1;
    uVar8 = (ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      uVar8 = (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        uVar8 = (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return uVar8 & 0xffffffffffffff00;
}


=== FUN_1400c30f0 1400c30f0

void FUN_1400c30f0(longlong *param_1)

{
  longlong lVar1;
  
  lVar1 = *param_1;
  FUN_14006ed30(param_1,param_1,*(undefined8 *)(lVar1 + 8));
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  param_1[1] = 0;
  lVar1 = param_1[2];
  FUN_14006ed30(param_1 + 2,param_1 + 2,*(undefined8 *)(lVar1 + 8));
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  param_1[3] = 0;
  lVar1 = param_1[4];
  FUN_14006ed30(param_1 + 4,param_1 + 4,*(undefined8 *)(lVar1 + 8));
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  param_1[5] = 0;
  return;
}


=== FUN_1400ad3a0 1400ad3a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400ad3a0(undefined8 param_1,longlong *param_2,longlong *param_3)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  undefined1 auStack_68 [32];
  undefined8 local_48;
  undefined4 local_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  if (param_2 != param_3) {
    local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
    do {
      if (param_2[5] != 0) {
        LOCK();
        piVar1 = (int *)(param_2[5] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_38 = param_2[4];
      plVar4 = (longlong *)param_2[5];
      local_40 = *(undefined4 *)(local_38 + 0x4c);
      plVar5 = *(longlong **)(local_38 + 0x60);
      plStack_30 = plVar4;
      local_48 = param_1;
      for (plVar8 = *(longlong **)(local_38 + 0x58); plVar8 != plVar5; plVar8 = plVar8 + 2) {
        FUN_1400ad7d0(plVar8,&local_48);
        plVar7 = (longlong *)(*plVar8 + 0x58);
        if (*plVar7 != *(longlong *)(*plVar8 + 0x60)) {
          FUN_14004af90(plVar7,FUN_1400ad7d0,&local_48);
        }
      }
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar5 = plVar4 + 1;
        lVar6 = *plVar5;
        *(int *)plVar5 = (int)*plVar5 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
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
      plVar4 = (longlong *)param_2[2];
      if (*(char *)((longlong)plVar4 + 0x19) == '\0') {
        cVar3 = *(char *)(*plVar4 + 0x19);
        param_2 = plVar4;
        plVar4 = (longlong *)*plVar4;
        while (cVar3 == '\0') {
          cVar3 = *(char *)(*plVar4 + 0x19);
          param_2 = plVar4;
          plVar4 = (longlong *)*plVar4;
        }
      }
      else {
        cVar3 = *(char *)(param_2[1] + 0x19);
        plVar5 = (longlong *)param_2[1];
        plVar4 = param_2;
        while ((param_2 = plVar5, cVar3 == '\0' && (plVar4 == (longlong *)param_2[2]))) {
          cVar3 = *(char *)(param_2[1] + 0x19);
          plVar5 = (longlong *)param_2[1];
          plVar4 = param_2;
        }
      }
    } while (param_2 != param_3);
  }
  return;
}


=== FUN_140047d60 140047d60

longlong * FUN_140047d60(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong lVar10;
  bool bVar11;
  
  *param_2 = 0;
  param_2[1] = 0;
  uVar9 = 0;
  plVar7 = (longlong *)0x0;
  lVar5 = *(longlong *)(param_1 + 0x18);
  if (lVar5 != 0) {
    iVar4 = *(int *)(lVar5 + 8);
    do {
      if (iVar4 == 0) goto LAB_140047da8;
      LOCK();
      iVar2 = *(int *)(lVar5 + 8);
      bVar11 = iVar4 == iVar2;
      if (bVar11) {
        *(int *)(lVar5 + 8) = iVar4 + 1;
      }
      else {
        iVar4 = iVar2;
      }
      UNLOCK();
    } while (!bVar11);
    uVar9 = *(undefined8 *)(param_1 + 0x10);
    plVar7 = *(longlong **)(param_1 + 0x18);
  }
LAB_140047da8:
  lVar5 = FUN_1402cebe8(uVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar5 == 0) {
    plVar6 = (longlong *)0x0;
    lVar5 = 0;
  }
  else {
    plVar6 = plVar7;
    plVar7 = (longlong *)0x0;
  }
  *param_2 = lVar5;
  param_2[1] = (longlong)plVar6;
  do {
    while( true ) {
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar7 + 1;
        lVar5 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar7)(plVar7);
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
      lVar5 = *param_2;
      lVar3 = *(longlong *)(lVar5 + 0x78);
      if ((lVar3 == 0) || (*(int *)(lVar3 + 8) == 0)) {
        return param_2;
      }
      lVar8 = 0;
      lVar10 = 0;
      iVar4 = *(int *)(lVar3 + 8);
      if (iVar4 != 0) break;
LAB_140047e55:
      *param_2 = lVar8;
      plVar7 = (longlong *)param_2[1];
      param_2[1] = lVar10;
    }
    do {
      LOCK();
      iVar2 = *(int *)(lVar3 + 8);
      bVar11 = iVar4 == iVar2;
      if (bVar11) {
        *(int *)(lVar3 + 8) = iVar4 + 1;
      }
      else {
        iVar4 = iVar2;
      }
      UNLOCK();
      if (bVar11) {
        lVar8 = *(longlong *)(lVar5 + 0x70);
        lVar10 = *(longlong *)(lVar5 + 0x78);
        goto LAB_140047e55;
      }
    } while (iVar4 != 0);
    *param_2 = 0;
    plVar7 = (longlong *)param_2[1];
    param_2[1] = 0;
  } while( true );
}


=== FUN_14004a460 14004a460

/* WARNING: Function: __chkstk replaced with injection: alloca_probe */
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14004a460(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  undefined1 *puVar3;
  ulonglong uVar4;
  ulonglong uVar5;
  longlong lVar6;
  undefined1 auStack_1088 [32];
  ulonglong local_1068;
  undefined1 local_1060;
  undefined1 local_1058;
  undefined1 *local_1048;
  ulonglong local_1040;
  undefined1 local_1038 [4096];
  ulonglong local_38;
  undefined8 local_30;
  
  local_30 = 0x14004a48a;
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_1088;
  lVar1 = *(longlong *)(param_1 + 0x348);
  lVar2 = *(longlong *)(param_1 + 0x340);
  lVar6 = lVar1 - lVar2 >> 4;
  if (lVar6 < 0x21) {
    FUN_14004da40(lVar2,lVar1);
  }
  else {
    uVar5 = lVar6 - (lVar6 - (lVar1 - lVar2 >> 0x3f) >> 1);
    uVar4 = 0x7fffffffffffffff;
    if ((longlong)uVar5 < 0x7fffffffffffffff) {
      uVar4 = uVar5;
    }
    if (0x100 < uVar5) {
      if ((uVar4 < 0x1000000000000000) && (0 < (longlong)uVar4)) {
        do {
          local_1048 = (undefined1 *)FUN_14029cadc(uVar4 << 4,&DAT_1402ec426);
          if (local_1048 != (undefined1 *)0x0) {
            if (0x100 < uVar4) goto LAB_14004a55e;
            goto LAB_14004a547;
          }
          uVar4 = uVar4 >> 1;
        } while (uVar4 != 0);
      }
      local_1048 = (undefined1 *)0x0;
LAB_14004a547:
      FUN_1400f3180(local_1048);
      uVar5 = 0x100;
    }
    uVar4 = uVar5;
    local_1048 = local_1038;
LAB_14004a55e:
    local_1060 = local_1058;
    local_1068 = uVar4;
    local_1040 = uVar4;
    FUN_14004dbc0(lVar2,lVar1,lVar6);
    if (0x100 < local_1040) {
      FUN_1400f3180(local_1048);
    }
  }
  lVar1 = *(longlong *)(param_1 + 0x360);
  lVar2 = *(longlong *)(param_1 + 0x358);
  lVar6 = lVar1 - lVar2 >> 4;
  if (lVar6 < 0x21) {
    FUN_14004da40(lVar2,lVar1);
  }
  else {
    uVar5 = lVar6 - (lVar6 - (lVar1 - lVar2 >> 0x3f) >> 1);
    uVar4 = 0x7fffffffffffffff;
    if ((longlong)uVar5 < 0x7fffffffffffffff) {
      uVar4 = uVar5;
    }
    if (0x100 < uVar5) {
      if ((uVar4 < 0x1000000000000000) && (0 < (longlong)uVar4)) {
        do {
          puVar3 = (undefined1 *)FUN_14029cadc(uVar4 << 4,&DAT_1402ec426);
          if (puVar3 != (undefined1 *)0x0) {
            if (uVar4 < 0x101) goto LAB_14004a637;
            local_1048 = puVar3;
            goto LAB_14004a64e;
          }
          uVar4 = uVar4 >> 1;
        } while (uVar4 != 0);
      }
      puVar3 = (undefined1 *)0x0;
LAB_14004a637:
      FUN_1400f3180(puVar3);
      uVar5 = 0x100;
    }
    uVar4 = uVar5;
    local_1048 = local_1038;
LAB_14004a64e:
    local_1060 = local_1058;
    local_1068 = uVar4;
    local_1040 = uVar4;
    FUN_14004dbc0(lVar2,lVar1,lVar6);
    if (0x100 < local_1040) {
      FUN_1400f3180(local_1048);
    }
  }
  lVar1 = *(longlong *)(param_1 + 0x378);
  lVar2 = *(longlong *)(param_1 + 0x370);
  lVar6 = lVar1 - lVar2 >> 4;
  if (lVar6 < 0x21) {
    FUN_14004da40(lVar2,lVar1);
  }
  else {
    uVar5 = lVar6 - (lVar6 - (lVar1 - lVar2 >> 0x3f) >> 1);
    uVar4 = 0x7fffffffffffffff;
    if ((longlong)uVar5 < 0x7fffffffffffffff) {
      uVar4 = uVar5;
    }
    if (0x100 < uVar5) {
      if ((uVar4 < 0x1000000000000000) && (0 < (longlong)uVar4)) {
        do {
          puVar3 = (undefined1 *)FUN_14029cadc(uVar4 << 4,&DAT_1402ec426);
          if (puVar3 != (undefined1 *)0x0) {
            if (uVar4 < 0x101) goto LAB_14004a727;
            local_1048 = puVar3;
            goto LAB_14004a73e;
          }
          uVar4 = uVar4 >> 1;
        } while (uVar4 != 0);
      }
      puVar3 = (undefined1 *)0x0;
LAB_14004a727:
      FUN_1400f3180(puVar3);
      uVar5 = 0x100;
    }
    uVar4 = uVar5;
    local_1048 = local_1038;
LAB_14004a73e:
    local_1060 = local_1058;
    local_1068 = uVar4;
    local_1040 = uVar4;
    FUN_14004dbc0(lVar2,lVar1,lVar6);
    if (0x100 < local_1040) {
      FUN_1400f3180(local_1048);
    }
  }
  lVar1 = *(longlong *)(param_1 + 0x390);
  lVar2 = *(longlong *)(param_1 + 0x388);
  lVar6 = lVar1 - lVar2 >> 4;
  if (lVar6 < 0x21) {
    FUN_14004da40(lVar2,lVar1);
  }
  else {
    uVar4 = lVar6 - (lVar6 - (lVar1 - lVar2 >> 0x3f) >> 1);
    uVar5 = 0x7fffffffffffffff;
    if ((longlong)uVar4 < 0x7fffffffffffffff) {
      uVar5 = uVar4;
    }
    if (0x100 < uVar4) {
      if ((uVar5 < 0x1000000000000000) && (0 < (longlong)uVar5)) {
        do {
          puVar3 = (undefined1 *)FUN_14029cadc(uVar5 << 4,&DAT_1402ec426);
          if (puVar3 != (undefined1 *)0x0) {
            if (uVar5 < 0x101) goto LAB_14004a817;
            local_1048 = puVar3;
            goto LAB_14004a82e;
          }
          uVar5 = uVar5 >> 1;
        } while (uVar5 != 0);
      }
      puVar3 = (undefined1 *)0x0;
LAB_14004a817:
      FUN_1400f3180(puVar3);
      uVar4 = 0x100;
    }
    uVar5 = uVar4;
    local_1048 = local_1038;
LAB_14004a82e:
    local_1060 = local_1058;
    local_1068 = uVar5;
    local_1040 = uVar5;
    FUN_14004dbc0(lVar2,lVar1,lVar6);
    if (0x100 < local_1040) {
      FUN_1400f3180(local_1048);
    }
  }
  return;
}


=== FUN_140048200 140048200

void FUN_140048200(longlong param_1,uint param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  ulonglong uVar3;
  longlong *plVar4;
  longlong *plVar5;
  
  plVar1 = *(longlong **)(param_1 + 0x330);
  uVar3 = (ulonglong)param_2;
  for (plVar4 = *(longlong **)(param_1 + 0x328); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x4c) = *(int *)(*plVar4 + 0x4c) + (int)uVar3;
    plVar5 = *(longlong **)(*plVar4 + 0x60);
    plVar2 = *(longlong **)(*plVar4 + 0x58);
    if (plVar2 != plVar5) {
      do {
        *(int *)(*plVar2 + 0x4c) = *(int *)(*plVar2 + 0x4c) + (int)uVar3;
        FUN_140047e80(*plVar2,uVar3 & 0xffffffff);
        plVar2 = plVar2 + 2;
      } while (plVar2 != plVar5);
    }
    param_2 = (uint)uVar3;
  }
  plVar1 = *(longlong **)(param_1 + 0x360);
  for (plVar4 = *(longlong **)(param_1 + 0x358); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x20) = *(int *)(*plVar4 + 0x20) + param_2;
  }
  plVar1 = *(longlong **)(param_1 + 0x390);
  for (plVar4 = *(longlong **)(param_1 + 0x388); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x20) = *(int *)(*plVar4 + 0x20) + param_2;
  }
  plVar1 = *(longlong **)(param_1 + 0x348);
  for (plVar4 = *(longlong **)(param_1 + 0x340); plVar4 != plVar1; plVar4 = plVar4 + 2) {
    *(int *)(*plVar4 + 0x20) = *(int *)(*plVar4 + 0x20) + param_2;
  }
  return;
}


=== FUN_140048150 140048150

undefined8 FUN_140048150(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  longlong *plVar4;
  
  lVar3 = *param_2;
  plVar4 = *(longlong **)(lVar3 + 0x78);
  *(undefined8 *)(lVar3 + 0x70) = 0;
  *(undefined8 *)(lVar3 + 0x78) = 0;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar4 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar4 + 8))();
    }
  }
  plVar4 = *(longlong **)(param_1 + 0x330);
  if (plVar4 == *(longlong **)(param_1 + 0x338)) {
    FUN_1400207a0(param_1 + 0x328,plVar4,param_2);
    return 1;
  }
  *plVar4 = 0;
  plVar4[1] = 0;
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *plVar4 = *param_2;
  plVar4[1] = param_2[1];
  *(longlong *)(param_1 + 0x330) = *(longlong *)(param_1 + 0x330) + 0x10;
  return 1;
}


=== FUN_140048040 140048040

longlong * FUN_140048040(longlong param_1,longlong *param_2,longlong *param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  
  if (param_3[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_3[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = (longlong *)param_3[1];
  for (plVar6 = *(longlong **)(param_1 + 0x328);
      (plVar6 != *(longlong **)(param_1 + 0x330) && (*plVar6 != *param_3)); plVar6 = plVar6 + 2) {
  }
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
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
  if (plVar6 == *(longlong **)(param_1 + 0x330)) {
    *param_2 = 0;
    param_2[1] = 0;
    return param_2;
  }
  FUN_14004d050(plVar6 + 2,*(longlong **)(param_1 + 0x330),plVar6);
  FUN_1400206a0(*(longlong *)(param_1 + 0x330) + -0x10);
  *(longlong *)(param_1 + 0x330) = *(longlong *)(param_1 + 0x330) + -0x10;
  *param_2 = 0;
  param_2[1] = 0;
  if (param_3[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_3[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *param_2 = *param_3;
  param_2[1] = param_3[1];
  return param_2;
}


=== FUN_140047ed0 140047ed0

void FUN_140047ed0(longlong param_1,char param_2)

{
  undefined8 *puVar1;
  int iVar2;
  undefined8 *puVar3;
  
  iVar2 = *(int *)(param_1 + 0x2c);
  *(int *)(param_1 + 0x38) = (0x10 - *(int *)(param_1 + 0x3c)) - *(int *)(param_1 + 0x38);
  switch(iVar2) {
  case 5:
  case 7:
  case 9:
  case 0xb:
    iVar2 = iVar2 + 1;
    break;
  case 6:
  case 8:
  case 10:
  case 0xc:
    iVar2 = iVar2 + -1;
    break;
  default:
    goto switchD_140047f08_default;
  }
  *(int *)(param_1 + 0x2c) = iVar2;
switchD_140047f08_default:
  if (param_2 != '\0') {
    puVar1 = *(undefined8 **)(param_1 + 0x60);
    for (puVar3 = *(undefined8 **)(param_1 + 0x58); puVar3 != puVar1; puVar3 = puVar3 + 2) {
      FUN_140047ed0(*puVar3,1);
    }
  }
  return;
}


=== FUN_14000fe20 14000fe20

undefined8 * FUN_14000fe20(longlong param_1,undefined8 *param_2,undefined8 *param_3)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  double dVar13;
  double dVar14;
  float local_68;
  float fStack_60;
  int iStack_5c;
  
  lVar6 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  plVar10 = param_3 + 1;
  if (lVar6 == 0) {
    lVar6 = 0;
    plVar8 = (longlong *)0x0;
  }
  else {
    if (*plVar10 != 0) {
      LOCK();
      piVar1 = (int *)(*plVar10 + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar8 = (longlong *)*plVar10;
  }
  if (lVar6 == 0) {
    lVar6 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniChartEventBPMChange::RTTI_Type_Descriptor,0);
    if (lVar6 == 0) {
      lVar6 = 0;
      plVar7 = (longlong *)0x0;
    }
    else {
      if (*plVar10 != 0) {
        LOCK();
        piVar1 = (int *)(*plVar10 + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar7 = (longlong *)*plVar10;
    }
    if (lVar6 == 0) {
      lVar6 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                            &ChuniChartEventTimeline::RTTI_Type_Descriptor,0);
      if (lVar6 == 0) {
        lVar6 = 0;
        plVar11 = (longlong *)0x0;
      }
      else {
        if (*plVar10 != 0) {
          LOCK();
          piVar1 = (int *)(*plVar10 + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        plVar11 = (longlong *)*plVar10;
      }
      if (lVar6 == 0) {
        lVar6 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                              &ChuniChartEventNoteSpeedModifier::RTTI_Type_Descriptor,0);
        if (lVar6 == 0) {
          lVar6 = 0;
          plVar12 = (longlong *)0x0;
        }
        else {
          if (*plVar10 != 0) {
            LOCK();
            piVar1 = (int *)(*plVar10 + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          plVar12 = (longlong *)*plVar10;
        }
        if (lVar6 == 0) {
          lVar6 = FUN_1402cebe8(*param_3,0,&ChuniChartObject::RTTI_Type_Descriptor,
                                &ChuniChartEventBeatChange::RTTI_Type_Descriptor,0);
          if (lVar6 == 0) {
            lVar6 = 0;
            plVar10 = (longlong *)0x0;
          }
          else {
            if (*plVar10 != 0) {
              LOCK();
              piVar1 = (int *)(*plVar10 + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            plVar10 = (longlong *)*plVar10;
          }
          if (lVar6 == 0) {
            *param_2 = 0;
            param_2[1] = 0;
            if (plVar10 != (longlong *)0x0) {
              LOCK();
              plVar9 = plVar10 + 1;
              lVar6 = *plVar9;
              *(int *)plVar9 = (int)*plVar9 + -1;
              UNLOCK();
              if ((int)lVar6 == 1) {
                (**(code **)*plVar10)(plVar10);
                LOCK();
                piVar1 = (int *)((longlong)plVar10 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar10 + 8))(plVar10);
                }
              }
            }
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar10 = plVar12 + 1;
              lVar6 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar6 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar1 = (int *)((longlong)plVar12 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
            if (plVar11 != (longlong *)0x0) {
              LOCK();
              plVar10 = plVar11 + 1;
              lVar6 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar6 == 1) {
                (**(code **)*plVar11)(plVar11);
                LOCK();
                piVar1 = (int *)((longlong)plVar11 + 0xc);
                iVar2 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar2 == 1) {
                  (**(code **)(*plVar11 + 8))(plVar11);
                }
              }
            }
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar10 = plVar7 + 1;
              lVar6 = *plVar10;
              *(int *)plVar10 = (int)*plVar10 + -1;
              UNLOCK();
              if ((int)lVar6 == 1) {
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
            if (plVar8 == (longlong *)0x0) {
              return param_2;
            }
            LOCK();
            plVar10 = plVar8 + 1;
            lVar6 = *plVar10;
            *(int *)plVar10 = (int)*plVar10 + -1;
            UNLOCK();
            if ((int)lVar6 != 1) {
              return param_2;
            }
            (**(code **)*plVar8)(plVar8);
            LOCK();
            piVar1 = (int *)((longlong)plVar8 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar8 + 8))(plVar8);
              return param_2;
            }
            return param_2;
          }
          dVar14 = 0.0;
          lVar4 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
          iVar2 = 0;
          dVar13 = DAT_140398678;
          for (plVar9 = *(longlong **)(lVar4 + 0x370); plVar9 != *(longlong **)(lVar4 + 0x378);
              plVar9 = plVar9 + 2) {
            lVar5 = *plVar9;
            iVar3 = *(int *)(lVar5 + 0x20);
            if (*(int *)(lVar6 + 0x20) < iVar3) break;
            dVar14 = dVar14 + (double)((iVar3 - iVar2) * 0x780) * dVar13;
            dVar13 = (double)*(int *)(lVar5 + 0x24) / (double)*(int *)(lVar5 + 0x28);
            iVar2 = iVar3;
          }
          iStack_5c = (int)((double)((*(int *)(lVar6 + 0x20) - iVar2) * 0x780) * dVar13 + dVar14);
          if (plVar10 != (longlong *)0x0) {
            LOCK();
            plVar9 = plVar10 + 1;
            lVar6 = *plVar9;
            *(int *)plVar9 = (int)*plVar9 + -1;
            UNLOCK();
            if ((int)lVar6 == 1) {
              (**(code **)*plVar10)(plVar10);
              LOCK();
              piVar1 = (int *)((longlong)plVar10 + 0xc);
              iVar2 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar2 == 1) {
                (**(code **)(*plVar10 + 8))(plVar10);
              }
            }
          }
        }
        else {
          iStack_5c = *(int *)(lVar6 + 0x20);
        }
        if (plVar12 != (longlong *)0x0) {
          LOCK();
          plVar10 = plVar12 + 1;
          lVar6 = *plVar10;
          *(int *)plVar10 = (int)*plVar10 + -1;
          UNLOCK();
          if ((int)lVar6 == 1) {
            (**(code **)*plVar12)(plVar12);
            LOCK();
            piVar1 = (int *)((longlong)plVar12 + 0xc);
            iVar2 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar2 == 1) {
              (**(code **)(*plVar12 + 8))(plVar12);
            }
          }
        }
      }
      else {
        iStack_5c = *(int *)(lVar6 + 0x20);
      }
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar11 + 1;
        lVar6 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar11)(plVar11);
          LOCK();
          piVar1 = (int *)((longlong)plVar11 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar11 + 8))(plVar11);
          }
        }
      }
    }
    else {
      iStack_5c = *(int *)(lVar6 + 0x20);
    }
    fStack_60 = 16.0;
    local_68 = 16.0;
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar10 = plVar7 + 1;
      lVar6 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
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
  }
  else if (*(int *)(lVar6 + 0x24) == 0xb) {
    local_68 = 0.0;
    fStack_60 = 16.0;
    iStack_5c = *(int *)(lVar6 + 0x4c);
  }
  else {
    local_68 = (float)*(int *)(lVar6 + 0x38);
    fStack_60 = (float)(*(int *)(lVar6 + 0x3c) + *(int *)(lVar6 + 0x38));
    iStack_5c = *(int *)(lVar6 + 0x4c);
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar10 = plVar8 + 1;
    lVar6 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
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
  *param_2 = CONCAT44(iStack_5c,local_68);
  param_2[1] = CONCAT44(iStack_5c,fStack_60);
  return param_2;
}


=== FUN_1400ad270 1400ad270

undefined8 * FUN_1400ad270(longlong *param_1,undefined8 *param_2,ulonglong *param_3)

{
  int *piVar1;
  longlong *plVar2;
  undefined1 uVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong *local_48;
  undefined8 uStack_40;
  longlong *local_38;
  uint uStack_30;
  undefined4 uStack_2c;
  
  plVar2 = (longlong *)*param_1;
  local_38 = (longlong *)plVar2[1];
  uStack_30 = 0;
  plVar5 = plVar2;
  if (*(char *)((longlong)local_38 + 0x19) == '\0') {
    plVar4 = local_38;
    do {
      local_38 = plVar4;
      if ((ulonglong)local_38[4] < *param_3) {
        plVar4 = (longlong *)local_38[2];
      }
      else {
        plVar4 = (longlong *)*local_38;
        plVar5 = local_38;
      }
      uStack_30 = (uint)(*param_3 <= (ulonglong)local_38[4]);
    } while (*(char *)((longlong)plVar4 + 0x19) == '\0');
  }
  if ((*(char *)((longlong)plVar5 + 0x19) == '\0') && ((ulonglong)plVar5[4] <= *param_3)) {
    uVar3 = 0;
  }
  else {
    if (param_1[1] == 0x555555555555555) {
                    /* WARNING: Subroutine does not return */
      FUN_140008790();
    }
    uStack_40 = 0;
    local_48 = param_1;
    plVar5 = (longlong *)FUN_1400f3188(0x30);
    plVar5[4] = 0;
    plVar5[5] = 0;
    if (param_3[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_3[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar5[4] = *param_3;
    plVar5[5] = param_3[1];
    *plVar5 = (longlong)plVar2;
    plVar5[1] = (longlong)plVar2;
    plVar5[2] = (longlong)plVar2;
    *(undefined2 *)(plVar5 + 3) = 0;
    local_48 = local_38;
    uStack_40 = CONCAT44(uStack_2c,uStack_30);
    plVar5 = (longlong *)FUN_140007ce0(param_1,&local_48);
    uVar3 = 1;
  }
  *param_2 = plVar5;
  *(undefined1 *)(param_2 + 1) = uVar3;
  return param_2;
}


