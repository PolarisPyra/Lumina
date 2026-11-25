=== 1400e3f40 <no function>
=== FUN_1400e3f50 1400e3f50

void FUN_1400e3f50(longlong param_1,undefined4 param_2,undefined8 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  longlong lVar6;
  
  plVar4 = (longlong *)**(longlong **)(param_1 + 0xf8);
  if (plVar4 != (longlong *)0x0) {
    if ((char)(*(longlong **)(param_1 + 0xf8))[2] != '\0') {
      (**(code **)(*plVar4 + 0x60))();
    }
    if (*(char *)((longlong)*(undefined8 **)(param_1 + 0xf8) + 0x12) != '\0') {
      plVar4 = (longlong *)**(undefined8 **)(param_1 + 0xf8);
      (**(code **)(*plVar4 + 0x90))(plVar4,param_2,param_3);
    }
    plVar4 = (longlong *)**(longlong **)(param_1 + 0xf8);
    *(undefined1 *)(plVar4 + 0xe) = 0;
    (**(code **)(*plVar4 + 0x38))();
    puVar5 = *(undefined8 **)(param_1 + 0xf8);
    plVar4 = (longlong *)puVar5[1];
    *puVar5 = 0;
    puVar5[1] = 0;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar4 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar4)(plVar4);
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
  }
  FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  ReleaseCapture();
  if (*(uint *)(param_1 + 0x3e4) != 0) {
    KillTimer(*(HWND *)(param_1 + 0x40),(ulonglong)*(uint *)(param_1 + 0x3e4));
  }
  lVar6 = *(longlong *)(param_1 + 0xf8);
  *(undefined4 *)(param_1 + 0x3e4) = 0;
  if (*(uint *)(lVar6 + 0x18) != 0) {
    KillTimer(*(HWND *)(param_1 + 0x40),(ulonglong)*(uint *)(lVar6 + 0x18));
    lVar6 = *(longlong *)(param_1 + 0xf8);
  }
  *(undefined4 *)(lVar6 + 0x18) = 0;
  return;
}


=== FUN_1400e39b0 1400e39b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400e39b0(longlong param_1,ulonglong param_2,undefined8 param_3)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 *puVar4;
  bool bVar5;
  char cVar6;
  BOOL BVar7;
  longlong lVar8;
  HCURSOR pHVar9;
  undefined8 *puVar10;
  longlong *plVar11;
  longlong lVar12;
  undefined1 uVar13;
  int iVar14;
  undefined8 uVar15;
  char *pcVar16;
  ulonglong uVar17;
  float fVar18;
  double dVar19;
  undefined1 auStack_158 [32];
  tagPOINT local_138;
  tagTRACKMOUSEEVENT local_130;
  undefined4 local_118;
  undefined4 uStack_114;
  undefined4 uStack_110;
  undefined4 uStack_10c;
  undefined4 uStack_108;
  undefined4 uStack_104;
  undefined4 uStack_100;
  undefined4 uStack_fc;
  undefined8 local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  undefined8 uStack_e0;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  longlong *plStack_c0;
  char local_b8 [16];
  float local_a8;
  undefined4 local_9c;
  int local_70;
  longlong local_68;
  longlong *local_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_158;
  uVar17 = param_2 & 0xffffffff;
  local_130.cbSize = 0x18;
  lVar12 = 0;
  local_130.hwndTrack = (HWND)0x0;
  if (param_1 != 0) {
    local_130.hwndTrack = *(HWND *)(param_1 + 0x40);
  }
  local_130.dwFlags = 2;
  TrackMouseEvent(&local_130);
  plVar11 = (longlong *)**(longlong **)(param_1 + 0xf8);
  if ((plVar11 != (longlong *)0x0) &&
     (*(char *)((longlong)*(longlong **)(param_1 + 0xf8) + 0x12) != '\0')) {
    (**(code **)(*plVar11 + 0x88))(plVar11,uVar17,param_3);
    plVar11 = (longlong *)**(longlong **)(param_1 + 0xf8);
    cVar6 = (**(code **)(*plVar11 + 0x40))(plVar11,param_1,plVar11 + 1,param_2 & 0xffffffff);
    if ((cVar6 != '\0') &&
       (lVar8 = (**(code **)(*plVar11 + 0xa8))(plVar11,param_1,plVar11 + 1,uVar17), lVar8 != 0)) {
      pHVar9 = (HCURSOR)FUN_1400c0ea0(&DAT_140406500,lVar8);
      SetCursor(pHVar9);
    }
    lVar8 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(longlong *)(lVar8 + 0x30) - *(longlong *)(lVar8 + 0x28) >> 4 != 0) {
      FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
    }
  }
  iVar14 = DAT_1404066cc;
  if (**(longlong **)(param_1 + 0xf8) != 0) {
    return;
  }
  if (DAT_1404066cc == 0x8026) {
    uVar15 = 8;
  }
  else if (DAT_1404066cc - 0x8027U < 2) {
    uVar15 = 9;
  }
  else {
    uVar15 = 10;
    if (1 < DAT_1404066cc - 0x8029U) {
      uVar15 = 0;
    }
  }
  FUN_1400e2ed0(param_1,local_b8,uVar15,
                CONCAT31((uint3)(uVar17 >> 8) >> 3,(char)((uint)param_2 >> 3)) & 0xffffff01);
  BVar7 = GetCursorPos(&local_138);
  if (BVar7 == 0) {
    local_118 = 0;
    uStack_114 = 0;
    uStack_110 = 0;
    uStack_10c = 0;
    uStack_108 = 0;
    uStack_104 = 0;
    uStack_100 = 0;
    uStack_fc = 0;
    local_f8 = 0;
    uStack_f0 = 0;
    local_e8 = 0;
    uStack_e0 = 0;
    local_d8 = 0;
    uStack_d0 = 0;
    local_c8 = 0;
    plStack_c0 = (longlong *)0x0;
  }
  else {
    ScreenToClient(*(HWND *)(param_1 + 0x40),&local_138);
    FUN_14000e240(param_1 + 0x108,&local_118,(int)((float)local_138.x * *(float *)(param_1 + 0x3d8))
                  ,(int)((float)local_138.y * *(float *)(param_1 + 0x3dc)));
  }
  puVar10 = (undefined8 *)(param_1 + 0x400);
  if (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) == '\0') {
    puVar10 = (undefined8 *)(param_1 + 1000);
  }
  puVar4 = (undefined8 *)puVar10[1];
  for (puVar10 = (undefined8 *)*puVar10; puVar10 != puVar4; puVar10 = puVar10 + 2) {
    cVar6 = (**(code **)(*(longlong *)*puVar10 + 0x10))();
    plVar11 = (longlong *)*puVar10;
    if (cVar6 == '\0') {
      cVar6 = (**(code **)(*plVar11 + 0x40))(plVar11,param_1,local_b8,uVar17);
      if (cVar6 == '\0') goto LAB_1400e3c56;
      pcVar16 = local_b8;
LAB_1400e3c42:
      lVar8 = (**(code **)(*plVar11 + 0xa8))(plVar11,param_1,pcVar16,uVar17);
    }
    else {
      cVar6 = (**(code **)(*plVar11 + 0x40))();
      if (cVar6 != '\0') {
        pcVar16 = (char *)&local_118;
        goto LAB_1400e3c42;
      }
LAB_1400e3c56:
      lVar8 = 0;
    }
    if (lVar8 != 0) goto LAB_1400e3cb4;
  }
  if (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x30) == '\0') {
    if (DAT_1404066cc == 0x8017) {
      lVar8 = 0x215;
    }
    else if (DAT_1404066cc == 0x8018) {
      lVar8 = 0x214;
    }
    else {
      lVar8 = 0x7f00;
      if (DAT_1404066cc == 0x8045) {
        lVar8 = 0x216;
      }
    }
  }
  else {
    lVar8 = 0x7f88;
  }
LAB_1400e3cb4:
  pHVar9 = (HCURSOR)FUN_1400c0ea0(&DAT_140406500,lVar8);
  SetCursor(pHVar9);
  if (((*(char *)(param_1 + 0x170) == local_b8[0]) && (*(int *)(param_1 + 0x1b8) == local_70)) &&
     (*(longlong *)(param_1 + 0x1c0) == local_68)) {
    bVar5 = false;
  }
  else {
    FUN_1400d4ad0((char *)(param_1 + 0x170),local_b8);
    bVar5 = true;
  }
  if (iVar14 == 0x8016) {
    if (DAT_140406702 == '\0') goto LAB_1400e3e1d;
    cVar6 = *(char *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180) + 0xc);
    iVar14 = 0x20;
    if (cVar6 == '\0') {
      iVar14 = 0x10;
    }
    if ((local_a8 < (float)(int)(-(uint)(cVar6 != '\0') & 0xfffffff0)) || ((float)iVar14 < local_a8)
       ) {
      uVar13 = 0;
    }
    else {
      uVar13 = 1;
    }
    *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x170) = uVar13;
    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x178) = local_9c;
    iVar3 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x120);
    fVar18 = (float)FUN_1402ad884(local_a8 - (float)iVar3 * DAT_14039860c);
    uVar15 = FUN_1402ad848((double)fVar18);
    dVar19 = (double)FUN_1402ad80c(uVar15,(double)(iVar14 - iVar3));
    *(int *)(*(longlong *)(param_1 + 0xf8) + 0x174) = (int)dVar19;
    *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x17c) =
         *(undefined4 *)(*(longlong *)(param_1 + 0xf8) + 0x120);
  }
  else if ((DAT_140406702 == '\0') || (*(char *)(*(longlong *)(param_1 + 0xf8) + 0x170) == '\0')) {
LAB_1400e3e1d:
    if (!bVar5) goto LAB_1400e3e56;
  }
  else {
    *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x170) = 0;
  }
  FUN_1400f576c(param_1);
  plVar11 = (longlong *)FUN_14010423c();
  if (plVar11 != (longlong *)0x0) {
    lVar12 = (**(code **)(*plVar11 + 0xe8))(plVar11);
  }
  (**(code **)(*(longlong *)(lVar12 + 0x7d20) + 0x748))();
LAB_1400e3e56:
  plVar11 = plStack_c0;
  if (plStack_c0 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_c0 + 1;
    lVar12 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*plStack_c0)(plStack_c0);
      LOCK();
      piVar2 = (int *)((longlong)plVar11 + 0xc);
      iVar14 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar14 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  if (local_60 != (longlong *)0x0) {
    LOCK();
    plVar11 = local_60 + 1;
    lVar12 = *plVar11;
    *(int *)plVar11 = (int)*plVar11 + -1;
    UNLOCK();
    if ((int)lVar12 == 1) {
      (**(code **)*local_60)(local_60);
      LOCK();
      piVar2 = (int *)((longlong)local_60 + 0xc);
      iVar14 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar14 == 1) {
        (**(code **)(*local_60 + 8))(local_60);
      }
    }
  }
  return;
}


=== FUN_1400e3ef0 1400e3ef0

void FUN_1400e3ef0(longlong param_1)

{
  longlong *plVar1;
  longlong lVar2;
  
  lVar2 = 0;
  *(undefined1 *)(param_1 + 0x170) = 0;
  *(undefined4 *)(param_1 + 0x1b8) = 0;
  FUN_1400f576c();
  plVar1 = (longlong *)FUN_14010423c();
  if (plVar1 != (longlong *)0x0) {
    lVar2 = (**(code **)(*plVar1 + 0xe8))(plVar1);
  }
                    /* WARNING: Could not recover jumptable at 0x0001400e3f35. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(longlong *)(lVar2 + 0x7d20) + 0x748))();
  return;
}


=== FUN_1400e2fe0 1400e2fe0

void FUN_1400e2fe0(longlong param_1,uint param_2,tagPOINT param_3)

{
  tagPOINT tVar1;
  longlong *plVar2;
  tagPOINT local_res18 [2];
  LONG LStack_14;
  
  local_res18[0] = param_3;
  ClientToScreen(*(HWND *)(param_1 + 0x40),local_res18);
  tVar1 = local_res18[0];
  if ((param_2 & 4) == 0) {
    plVar2 = (longlong *)FUN_140169060(&DAT_140406500);
    LStack_14 = tVar1.y;
    (**(code **)(*plVar2 + 0x20))(plVar2,0x77,(ulonglong)(uint)tVar1.x,LStack_14,param_1,1,0);
  }
  return;
}


=== _guard_check_icall 1400025f0

void _guard_check_icall(void)

{
  return;
}


=== 1400e4070 <no function>
