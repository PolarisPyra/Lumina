=== FUN_1400a0e20 1400a0e20

void FUN_1400a0e20(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *local_18;
  longlong *plStack_10;
  
  plStack_10 = (longlong *)FUN_1400f3188(0x88);
  if (plStack_10 == (longlong *)0x0) {
    plStack_10 = (longlong *)0x0;
  }
  else {
    *plStack_10 = 0;
    plStack_10[1] = 0;
    *(undefined4 *)(plStack_10 + 1) = 1;
    *(undefined4 *)((longlong)plStack_10 + 0xc) = 1;
    *plStack_10 = (longlong)std::_Ref_count_obj2<FloatingObjectMouseActionCommit>::vftable;
    plStack_10[2] = 0;
    plStack_10[3] = 0;
    plStack_10[4] = 0;
    plStack_10[5] = 0;
    plStack_10[6] = 0;
    plStack_10[7] = 0;
    plStack_10[8] = 0;
    plStack_10[9] = 0;
    plStack_10[10] = 0;
    plStack_10[0xb] = 0;
    plStack_10[0xc] = 0;
    plStack_10[0xd] = 0;
    plStack_10[0xe] = 0;
    plStack_10[0xf] = 0;
    plStack_10[0x10] = 0;
    *(undefined1 *)(plStack_10 + 3) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x1c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x24) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x2c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x34) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x3c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x44) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x4c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x54) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x5c) = 0;
    plStack_10[0xd] = 0;
    plStack_10[0xe] = 0;
    plStack_10[0xf] = 0;
    *(undefined1 *)(plStack_10 + 0x10) = 0;
    plStack_10[2] = (longlong)FloatingObjectMouseActionCommit::vftable;
  }
  local_18 = plStack_10 + 2;
  puVar4 = *(undefined8 **)(param_1 + 8);
  if (puVar4 == *(undefined8 **)(param_1 + 0x10)) {
    FUN_1400a3000(param_1,puVar4,&local_18);
    plVar6 = plStack_10;
  }
  else {
    *puVar4 = local_18;
    puVar4[1] = plStack_10;
    *(longlong *)(param_1 + 8) = *(longlong *)(param_1 + 8) + 0x10;
    plVar6 = (longlong *)0x0;
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar6 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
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
  return;
}


=== FUN_1400a1000 1400a1000

void FUN_1400a1000(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *local_18;
  longlong *plStack_10;
  
  plStack_10 = (longlong *)FUN_1400f3188(0x88);
  if (plStack_10 == (longlong *)0x0) {
    plStack_10 = (longlong *)0x0;
  }
  else {
    *plStack_10 = 0;
    plStack_10[1] = 0;
    *(undefined4 *)(plStack_10 + 1) = 1;
    *(undefined4 *)((longlong)plStack_10 + 0xc) = 1;
    *plStack_10 = (longlong)
                  std::_Ref_count_obj2<FloatingObjectMouseActionCurvedSlideHandle>::vftable;
    plStack_10[2] = 0;
    plStack_10[3] = 0;
    plStack_10[4] = 0;
    plStack_10[5] = 0;
    plStack_10[6] = 0;
    plStack_10[7] = 0;
    plStack_10[8] = 0;
    plStack_10[9] = 0;
    plStack_10[10] = 0;
    plStack_10[0xb] = 0;
    plStack_10[0xc] = 0;
    plStack_10[0xd] = 0;
    plStack_10[0xe] = 0;
    plStack_10[0xf] = 0;
    plStack_10[0x10] = 0;
    *(undefined1 *)(plStack_10 + 3) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x1c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x24) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x2c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x34) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x3c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x44) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x4c) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x54) = 0;
    *(undefined8 *)((longlong)plStack_10 + 0x5c) = 0;
    plStack_10[0xd] = 0;
    plStack_10[0xe] = 0;
    plStack_10[0xf] = 0;
    *(undefined1 *)(plStack_10 + 0x10) = 0;
    plStack_10[2] = (longlong)FloatingObjectMouseActionCurvedSlideHandle::vftable;
  }
  local_18 = plStack_10 + 2;
  puVar4 = *(undefined8 **)(param_1 + 8);
  if (puVar4 == *(undefined8 **)(param_1 + 0x10)) {
    FUN_1400a3000(param_1,puVar4,&local_18);
    plVar6 = plStack_10;
  }
  else {
    *puVar4 = local_18;
    puVar4[1] = plStack_10;
    *(longlong *)(param_1 + 8) = *(longlong *)(param_1 + 8) + 0x10;
    plVar6 = (longlong *)0x0;
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar6 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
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
  return;
}


