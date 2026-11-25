=== FUN_140048540 140048540

void FUN_140048540(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  
  plVar6 = *(longlong **)(param_1 + 0x370);
  do {
    if (plVar6 == *(longlong **)(param_1 + 0x378)) {
LAB_1400485f5:
      plVar6 = *(longlong **)(param_1 + 0x378);
      if (plVar6 == *(longlong **)(param_1 + 0x380)) {
        FUN_1400207a0((undefined8 *)(param_1 + 0x370),plVar6,param_2);
        return;
      }
      *plVar6 = 0;
      plVar6[1] = 0;
      if (param_2[1] != 0) {
        LOCK();
        piVar1 = (int *)(param_2[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      *plVar6 = *param_2;
      plVar6[1] = param_2[1];
      *(longlong *)(param_1 + 0x378) = *(longlong *)(param_1 + 0x378) + 0x10;
      return;
    }
    if (*(int *)(*param_2 + 0x20) == *(int *)(*plVar6 + 0x20)) {
      if (plVar6[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar6[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar3 = (longlong *)plVar6[1];
      lVar4 = *plVar6;
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar3 + 1;
        lVar5 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      if (lVar4 != 0) {
        return;
      }
      goto LAB_1400485f5;
    }
    plVar6 = plVar6 + 2;
  } while( true );
}


