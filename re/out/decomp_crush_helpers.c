=== FUN_140064590 140064590

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140064590(longlong *param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
                  int param_5)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  undefined1 auStack_68 [32];
  longlong local_48;
  longlong *plStack_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_48 = 0;
  plStack_40 = (longlong *)0x0;
  FUN_14004cee0(&local_48);
  lVar7 = local_48;
  *(undefined4 *)(local_48 + 0x24) = 10;
  *(undefined4 *)(local_48 + 0x28) = 1;
  *(undefined4 *)(local_48 + 0x38) = param_2;
  *(undefined4 *)(local_48 + 0x3c) = param_3;
  *(undefined4 *)(local_48 + 0x40) = param_4;
  *(int *)(local_48 + 0x4c) = param_5;
  *(undefined4 *)(local_48 + 0x34) = 0x23;
  *(undefined4 *)(local_48 + 0x44) = 0x7fffffff;
  local_38 = 0;
  plStack_30 = (longlong *)0x0;
  FUN_14004cee0(&local_38);
  *(undefined4 *)(local_38 + 0x24) = 10;
  *(undefined4 *)(local_38 + 0x28) = 5;
  *(undefined4 *)(local_38 + 0x38) = param_2;
  *(undefined4 *)(local_38 + 0x3c) = param_3;
  *(undefined4 *)(local_38 + 0x40) = param_4;
  *(int *)(local_38 + 0x4c) = param_5 + 1;
  FUN_140047610(lVar7,&local_38);
  lVar5 = *param_1;
  plVar6 = *(longlong **)(lVar5 + 8);
  if (plVar6 == *(longlong **)(lVar5 + 0x10)) {
    FUN_1400207a0(lVar5,plVar6,&local_48);
  }
  else {
    *plVar6 = 0;
    plVar6[1] = 0;
    if (plStack_40 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_40 + 1) = (int)plStack_40[1] + 1;
      UNLOCK();
    }
    *plVar6 = lVar7;
    plVar6[1] = (longlong)plStack_40;
    *(longlong *)(lVar5 + 8) = *(longlong *)(lVar5 + 8) + 0x10;
  }
  plVar3 = plStack_30;
  plVar6 = plStack_40;
  if (plStack_30 != (longlong *)0x0) {
    LOCK();
    plVar1 = plStack_30 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plStack_30)(plStack_30);
      LOCK();
      piVar2 = (int *)((longlong)plVar3 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar3 = plVar6 + 1;
    lVar5 = *plVar3;
    *(int *)plVar3 = (int)*plVar3 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar2 = (int *)((longlong)plVar6 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return;
}


=== FUN_140063aa0 140063aa0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140063aa0(longlong param_1,undefined4 param_2,undefined8 *param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined1 auStack_68 [32];
  undefined8 *local_48;
  undefined8 local_40;
  longlong *local_38;
  undefined4 local_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (param_3[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_3[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_40 = *param_3;
  local_38 = (longlong *)param_3[1];
  puVar4 = *(undefined8 **)(param_1 + 0x18);
  local_48 = param_3;
  local_30 = param_2;
  if (puVar4 == *(undefined8 **)(param_1 + 0x20)) {
    FUN_140064950(param_1 + 0x10,puVar4,&local_40);
  }
  else {
    *puVar4 = 0;
    puVar4[1] = 0;
    if (local_38 != (longlong *)0x0) {
      LOCK();
      *(int *)(local_38 + 1) = (int)local_38[1] + 1;
      UNLOCK();
    }
    *puVar4 = local_40;
    puVar4[1] = local_38;
    *(undefined4 *)(puVar4 + 2) = param_2;
    *(longlong *)(param_1 + 0x18) = *(longlong *)(param_1 + 0x18) + 0x18;
  }
  plVar5 = local_38;
  if (local_38 != (longlong *)0x0) {
    LOCK();
    plVar2 = local_38 + 1;
    lVar6 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*local_38)(local_38);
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
  plVar5 = (longlong *)param_3[1];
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
  return;
}


