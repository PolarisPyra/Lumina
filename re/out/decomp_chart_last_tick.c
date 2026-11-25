=== FUN_14004a930 14004a930

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

int FUN_14004a930(longlong param_1,longlong *param_2,int param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  int *piVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  undefined1 auStack_68 [32];
  int local_48 [2];
  longlong local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  puVar10 = (undefined8 *)(param_1 + 0x328);
  if (*param_2 != 0) {
    puVar10 = (undefined8 *)(*param_2 + 0x58);
  }
  plVar4 = (longlong *)puVar10[1];
  for (plVar9 = (longlong *)*puVar10; plVar9 != plVar4; plVar9 = plVar9 + 2) {
    if (plVar9[1] != 0) {
      LOCK();
      piVar1 = (int *)(plVar9[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_40 = *plVar9;
    plStack_38 = (longlong *)plVar9[1];
    piVar1 = (int *)(local_40 + 0x4c);
    local_48[0] = FUN_14004a930(param_1,&local_40,param_3);
    plVar6 = plStack_38;
    piVar8 = local_48;
    if (local_48[0] < *piVar1) {
      piVar8 = piVar1;
    }
    iVar7 = *piVar8;
    if (*piVar8 < param_3) {
      iVar7 = param_3;
    }
    if (plStack_38 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_38 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_38)(plStack_38);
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
    param_3 = iVar7;
  }
  return param_3;
}


