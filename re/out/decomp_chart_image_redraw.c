=== FUN_14002c330 14002c330

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14002c330(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  code *pcVar4;
  longlong *plVar5;
  int iVar6;
  longlong lVar7;
  LRESULT LVar8;
  longlong *plVar9;
  undefined1 auStack_78 [32];
  undefined1 local_58 [8];
  longlong *local_50;
  longlong *local_48;
  undefined1 local_40 [16];
  undefined4 local_30 [2];
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  lVar7 = FUN_1401297ac();
  FUN_1400fdeb0(*(undefined8 *)(lVar7 + 8));
  lVar7 = *(longlong *)(param_1 + 0x770);
  if ((param_1 == -0x560) || (*(longlong *)(param_1 + 0x5a0) == 0)) {
    iVar6 = 0;
  }
  else {
    LVar8 = SendMessageW(*(HWND *)(param_1 + 0x5a0),0xf0,0,0);
    iVar6 = (int)LVar8;
  }
  *(bool *)(*(longlong *)(lVar7 + 8) + 0x68) = iVar6 != 0;
  (**(code **)**(undefined8 **)(param_1 + 0x770))(*(undefined8 **)(param_1 + 0x770),&local_50);
  plVar3 = local_48;
  if (local_48 != (longlong *)0x0) {
    LOCK();
    plVar9 = local_48 + 1;
    lVar7 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*local_48)(local_48);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  plVar3 = *(longlong **)(param_1 + 0x770);
  pcVar4 = *(code **)(*plVar3 + 8);
  if ((param_1 == -0x470) || (*(longlong *)(param_1 + 0x4b0) == 0)) {
    iVar6 = 0;
  }
  else {
    LVar8 = SendMessageW(*(HWND *)(param_1 + 0x4b0),0xf0,0,0);
    iVar6 = (int)LVar8;
  }
  (*pcVar4)(plVar3,&local_50,iVar6 != 0);
  if (local_48 != (longlong *)0x0) {
    LOCK();
    plVar3 = local_48 + 1;
    lVar7 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*local_48)(local_48);
      LOCK();
      piVar1 = (int *)((longlong)local_48 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*local_48 + 8))(local_48);
      }
    }
  }
  plVar3 = (longlong *)(param_1 + 0x650);
  plVar9 = (longlong *)
           (**(code **)(**(longlong **)(param_1 + 0x770) + 0x10))
                     (*(longlong **)(param_1 + 0x770),local_40);
  if (plVar9[1] != 0) {
    LOCK();
    piVar1 = (int *)(plVar9[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar7 = plVar9[1];
  *(longlong *)(param_1 + 0x738) = *plVar9;
  plVar5 = *(longlong **)(param_1 + 0x740);
  *(longlong *)(param_1 + 0x740) = lVar7;
  local_50 = plVar9;
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar5 + 1;
    lVar7 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  lVar7 = *plVar9;
  local_30[0] = 0;
  iVar6 = GdipGetImageWidth(*(undefined8 *)(lVar7 + 8),local_30);
  if (iVar6 != 0) {
    *(int *)(lVar7 + 0x10) = iVar6;
  }
  *(undefined4 *)(param_1 + 0x748) = local_30[0];
  lVar7 = *plVar9;
  local_30[0] = 0;
  iVar6 = GdipGetImageHeight(*(undefined8 *)(lVar7 + 8),local_30);
  if (iVar6 != 0) {
    *(int *)(lVar7 + 0x10) = iVar6;
  }
  *(undefined4 *)(param_1 + 0x74c) = local_30[0];
  if (*(longlong *)(param_1 + 0x690) != 0) {
    (**(code **)(*plVar3 + 0x2e0))(plVar3);
  }
  plVar9 = (longlong *)plVar9[1];
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar9 + 1;
    lVar7 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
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
  if ((plVar3 != (longlong *)0x0) && (*(longlong *)(param_1 + 0x690) != 0)) {
    InvalidateRect(*(HWND *)(param_1 + 0x690),(RECT *)0x0,1);
  }
  FUN_14002c5d0(local_58);
  return;
}


