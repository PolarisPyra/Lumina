=== FUN_1400dc440 1400dc440

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400dc440(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong *plVar7;
  longlong lVar8;
  int iVar9;
  int iVar10;
  int iVar11;
  undefined1 auStack_a8 [32];
  longlong *local_88;
  longlong *local_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 local_58;
  undefined8 uStack_50;
  undefined8 local_48;
  undefined4 local_40;
  tagRECT local_38;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  lVar8 = 0;
  FUN_14016f0d0();
  FUN_14000d2e0(param_1 + 0x108);
  local_88 = (longlong *)FUN_1400f3188(400);
  if (local_88 == (longlong *)0x0) {
    local_80 = (longlong *)0x0;
  }
  else {
    local_80 = (longlong *)FUN_1400b0e10(local_88);
  }
  local_88 = local_80 + 2;
  plVar7 = (longlong *)(param_1 + 0xf8);
  FUN_140004910(plVar7,&local_88);
  plVar4 = local_80;
  if (local_80 != (longlong *)0x0) {
    LOCK();
    plVar1 = local_80 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*local_80)(local_80);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar11 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  *(undefined4 *)(*plVar7 + 0x28) =
       *(undefined4 *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180) + 0x410);
  local_38.left = 0;
  local_38.top = 0;
  local_38.right = 0;
  local_38.bottom = 0;
  GetClientRect(*(HWND *)(param_1 + 0x40),&local_38);
  *(int *)(*plVar7 + 0x20) =
       (int)((float)(local_38.right - local_38.left) * *(float *)(param_1 + 0x3d8));
  *(int *)(*plVar7 + 0x24) =
       (int)((float)(local_38.bottom - local_38.top) * *(float *)(param_1 + 0x3d8));
  if (*(longlong *)(param_1 + 0x100) != 0) {
    LOCK();
    piVar2 = (int *)(*(longlong *)(param_1 + 0x100) + 8);
    *piVar2 = *piVar2 + 1;
    UNLOCK();
  }
  local_88 = (longlong *)*plVar7;
  local_80 = *(longlong **)(param_1 + 0x100);
  FUN_14000d210(param_1 + 0x108,&local_88,param_1);
  *(undefined4 *)(*plVar7 + 0x44) =
       *(undefined4 *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180) + 800);
  plVar4 = (longlong *)FUN_14010423c();
  if (plVar4 == (longlong *)0x0) {
    lVar5 = 0;
  }
  else {
    lVar5 = (**(code **)(*plVar4 + 0xe8))(plVar4);
  }
  (**(code **)(*(longlong *)(lVar5 + 0x7d20) + 0x740))((longlong *)(lVar5 + 0x7d20),0);
  plVar4 = (longlong *)FUN_14010423c();
  if (plVar4 == (longlong *)0x0) {
    uVar6 = 0;
  }
  else {
    uVar6 = (**(code **)(*plVar4 + 0xe8))(plVar4);
  }
  lVar5 = FUN_1400e9a50(uVar6);
  local_48 = 0;
  local_78 = 0;
  uStack_70 = 0;
  *(undefined8 *)(lVar5 + 0x1a8) = *(undefined8 *)(param_1 + 0xe8);
  iVar11 = 0;
  *(longlong *)(lVar5 + 0x1b0) = param_1;
  local_48._4_4_ = 0;
  lVar5 = *(longlong *)(param_1 + 0x110);
  local_40 = 0;
  local_68 = 0;
  uStack_60 = 0;
  local_58 = 0;
  uStack_50 = 0;
  if ((lVar5 == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
    iVar10 = 0x1e0;
    if (lVar5 == 0) goto LAB_1400dc719;
  }
  else {
    iVar3 = *(int *)(lVar5 + 0x48);
    if (iVar3 == 1) {
      iVar10 = 0xf0;
    }
    else if (iVar3 == 2) {
      iVar10 = 0xa0;
    }
    else if (iVar3 == 3) {
      iVar10 = 0x78;
    }
    else if (iVar3 == 4) {
      iVar10 = 0x60;
    }
    else if (iVar3 == 5) {
      iVar10 = 0x30;
    }
    else if (iVar3 == 6) {
      iVar10 = 0x18;
    }
    else if (iVar3 == 7) {
      iVar10 = 0xc;
    }
    else if (iVar3 == 8) {
      iVar10 = 6;
    }
    else {
      iVar10 = 0x1e0;
      if (8 < iVar3) {
        iVar10 = 3;
      }
    }
  }
  if (*(longlong *)(param_1 + 0x128) != 0) {
    FUN_14001b080(param_1 + 0x108,lVar5,&local_78);
    iVar11 = (int)local_48;
  }
LAB_1400dc719:
  iVar3 = *(int *)(*plVar7 + 0x28);
  iVar9 = iVar3 - iVar10;
  if ((iVar9 <= iVar11) || (local_48._4_4_ <= iVar3 + iVar10)) {
    *(int *)(*plVar7 + 0x40) = iVar9;
  }
  FUN_1400f576c(param_1);
  plVar7 = (longlong *)FUN_14010423c();
  if (plVar7 == (longlong *)0x0) {
    lVar5 = 0;
  }
  else {
    lVar5 = (**(code **)(*plVar7 + 0xe8))(plVar7);
  }
  (**(code **)(*(longlong *)(lVar5 + 0x7d20) + 0x748))();
  plVar7 = (longlong *)FUN_14010423c();
  if (plVar7 != (longlong *)0x0) {
    lVar8 = (**(code **)(*plVar7 + 0xe8))(plVar7);
  }
  (**(code **)(*(longlong *)(lVar8 + 0x7450) + 0x740))();
  return;
}


