=== FUN_140047950 140047950

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong * FUN_140047950(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  undefined8 *puVar8;
  longlong lVar9;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  longlong *local_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_48 = 0;
  *param_2 = 0;
  param_2[1] = 0;
  local_40 = param_2;
  FUN_14004cee0(param_2);
  local_48 = 1;
  *(undefined4 *)(*param_2 + 0x20) = *(undefined4 *)(param_1 + 0x20);
  *(undefined4 *)(*param_2 + 0x24) = *(undefined4 *)(param_1 + 0x24);
  *(undefined4 *)(*param_2 + 0x28) = *(undefined4 *)(param_1 + 0x28);
  *(undefined4 *)(*param_2 + 0x2c) = *(undefined4 *)(param_1 + 0x2c);
  *(undefined4 *)(*param_2 + 0x30) = *(undefined4 *)(param_1 + 0x30);
  *(undefined4 *)(*param_2 + 0x34) = *(undefined4 *)(param_1 + 0x34);
  *(undefined4 *)(*param_2 + 0x38) = *(undefined4 *)(param_1 + 0x38);
  *(undefined4 *)(*param_2 + 0x3c) = *(undefined4 *)(param_1 + 0x3c);
  *(undefined4 *)(*param_2 + 0x40) = *(undefined4 *)(param_1 + 0x40);
  *(undefined4 *)(*param_2 + 0x4c) = *(undefined4 *)(param_1 + 0x4c);
  *(undefined4 *)(*param_2 + 0x50) = *(undefined4 *)(param_1 + 0x50);
  *(undefined4 *)(*param_2 + 0x44) = *(undefined4 *)(param_1 + 0x44);
  puVar4 = *(undefined8 **)(param_1 + 0x60);
  for (puVar8 = *(undefined8 **)(param_1 + 0x58); puVar8 != puVar4; puVar8 = puVar8 + 2) {
    local_38 = 0;
    plStack_30 = (longlong *)0x0;
    FUN_140047950(*puVar8,&local_38);
    lVar7 = 0;
    lVar5 = param_2[1];
    lVar9 = 0;
    if (lVar5 != 0) {
      lVar7 = *param_2;
      LOCK();
      *(int *)(lVar5 + 0xc) = *(int *)(lVar5 + 0xc) + 1;
      UNLOCK();
      lVar9 = lVar5;
    }
    *(longlong *)(local_38 + 0x70) = lVar7;
    plVar6 = *(longlong **)(local_38 + 0x78);
    *(longlong *)(local_38 + 0x78) = lVar9;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))();
      }
    }
    lVar5 = *param_2;
    plVar6 = *(longlong **)(lVar5 + 0x60);
    if (plVar6 == *(longlong **)(lVar5 + 0x68)) {
      FUN_1400207a0(lVar5 + 0x58,plVar6,&local_38);
    }
    else {
      *plVar6 = 0;
      plVar6[1] = 0;
      if (plStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_30 + 1) = (int)plStack_30[1] + 1;
        UNLOCK();
      }
      *plVar6 = local_38;
      plVar6[1] = (longlong)plStack_30;
      *(longlong *)(lVar5 + 0x60) = *(longlong *)(lVar5 + 0x60) + 0x10;
    }
    plVar6 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_30 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_30)(plStack_30);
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
  }
  return param_2;
}


