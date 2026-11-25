=== FUN_1400f0690 1400f0690

void FUN_1400f0690(longlong *param_1)

{
  longlong lVar1;
  longlong lVar2;
  ulonglong uVar3;
  longlong *plVar4;
  int iVar5;
  ulonglong uVar6;
  bool bVar7;
  
  lVar1 = param_1[8];
  lVar2 = param_1[9];
  if (lVar1 == lVar2) {
    *(undefined4 *)(param_1 + 3) = 0;
    plVar4 = (longlong *)*param_1;
    if (plVar4 == (longlong *)0x0) {
      return;
    }
    if (*(char *)((longlong)param_1 + 0x1c) != '\0') {
                    /* WARNING: Could not recover jumptable at 0x0001400f06c1. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(*plVar4 + 200))(plVar4,1);
      return;
    }
    if (lVar1 != lVar2) {
      uVar3 = lVar2 - lVar1 >> 5;
      if (uVar3 != *(uint *)((longlong)param_1 + 0x14)) {
        bVar7 = *(int *)(((uVar3 - *(uint *)((longlong)param_1 + 0x14)) + -1) * 0x20 + lVar1) == 0;
        goto LAB_1400f075b;
      }
    }
  }
  else {
    uVar6 = (ulonglong)*(uint *)((longlong)param_1 + 0x14);
    uVar3 = lVar2 - lVar1 >> 5;
    if (uVar3 < *(uint *)((longlong)param_1 + 0x14) + 1) {
      iVar5 = 0;
    }
    else {
      iVar5 = *(int *)(((uVar3 - uVar6) + -1) * 0x20 + lVar1);
    }
    *(int *)(param_1 + 3) = iVar5;
    plVar4 = (longlong *)*param_1;
    *(undefined1 *)((longlong)param_1 + 0x1c) = 0;
    if (plVar4 == (longlong *)0x0) {
      return;
    }
    if (lVar1 != param_1[9]) {
      uVar3 = param_1[9] - lVar1 >> 5;
      if (uVar3 == uVar6) {
        bVar7 = iVar5 == 0;
      }
      else {
        bVar7 = iVar5 == *(int *)(((uVar3 - uVar6) + -1) * 0x20 + lVar1);
      }
LAB_1400f075b:
                    /* WARNING: Could not recover jumptable at 0x0001400f0765. Too many branches */
                    /* WARNING: Treating indirect jump as call */
      (**(code **)(*plVar4 + 200))(plVar4,!bVar7);
      return;
    }
  }
                    /* WARNING: Could not recover jumptable at 0x0001400f06d5. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*plVar4 + 200))(plVar4,0);
  return;
}


