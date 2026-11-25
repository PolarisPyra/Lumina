=== FUN_1400dce00 1400dce00

void FUN_1400dce00(undefined8 param_1,undefined8 param_2)

{
  FUN_1400dccf0(param_1,param_1,param_2);
  return;
}


=== FUN_1400dccf0 1400dccf0

void FUN_1400dccf0(undefined8 param_1,longlong *param_2,undefined8 *param_3)

{
  int *piVar1;
  int iVar2;
  undefined8 *puVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  
  if (*(int *)(*(longlong *)param_3[1] + 0x4c) == *(int *)(*param_2 + 0x4c)) {
    puVar3 = (undefined8 *)*param_3;
    plVar4 = (longlong *)puVar3[1];
    for (plVar6 = (longlong *)*puVar3; (plVar6 != plVar4 && (*plVar6 != *param_2));
        plVar6 = plVar6 + 2) {
    }
    if (plVar6 == plVar4) {
      if (*(char *)(param_3 + 2) != '\0') {
        if (plVar4 == (longlong *)puVar3[2]) {
          FUN_1400209b0(puVar3,plVar4,param_2);
          return;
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
        puVar3[1] = puVar3[1] + 0x10;
        return;
      }
    }
    else if (*(char *)(param_3 + 2) == '\0') {
      FUN_14004d050(plVar6 + 2);
      plVar4 = *(longlong **)(puVar3[1] + -8);
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar4 + 1;
        lVar5 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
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
      puVar3[1] = puVar3[1] + -0x10;
    }
  }
  return;
}


