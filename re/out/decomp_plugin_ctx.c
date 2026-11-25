=== FUN_1400d4f10 1400d4f10

void FUN_1400d4f10(longlong param_1)

{
  *(int *)(param_1 + 0x20) = *(int *)(param_1 + 0x20) + 1;
  return;
}


=== FUN_1400dae70 1400dae70

int FUN_1400dae70(longlong param_1)

{
  int iVar1;
  
  if (*(int *)(param_1 + 0x20) != 0) {
    iVar1 = *(int *)(param_1 + 0x20) + -1;
    *(int *)(param_1 + 0x20) = iVar1;
    if (iVar1 != 0) {
      return iVar1;
    }
  }
  if (*(longlong **)(param_1 + 0x18) != (longlong *)0x0) {
    (**(code **)(**(longlong **)(param_1 + 0x18) + 8))();
  }
  FUN_140004c40(param_1,0x28);
  return 0;
}


=== FUN_1400daeb0 1400daeb0

undefined8 FUN_1400daeb0(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  if (param_3 == (undefined8 *)0x0) {
    return 0;
  }
  if ((*param_2 == DAT_140349030) || (*param_2 == DAT_140348fc0)) {
    *param_3 = param_1;
    (**(code **)*param_1)();
  }
  return 1;
}


=== FUN_1400daef0 1400daef0

undefined8 FUN_1400daef0(longlong param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  undefined8 uVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  
  if (param_2 == (undefined8 *)0x0) {
LAB_1400dafae:
    uVar4 = 0;
  }
  else {
    puVar3 = *(undefined8 **)(param_1 + 0x18);
    puVar1 = (undefined8 *)(param_1 + 0x18);
    uVar4 = 0;
    if (puVar3 == (undefined8 *)0x0) {
      uVar2 = *(undefined8 *)(param_1 + 8);
      if (puVar1 == (undefined8 *)0x0) goto LAB_1400dafae;
      puVar3 = (undefined8 *)FUN_1400f3188(0x28);
      if (puVar3 == (undefined8 *)0x0) {
        puVar3 = (undefined8 *)0x0;
      }
      else {
        *puVar3 = 0;
        puVar3[1] = 0;
        puVar3[2] = 0;
        puVar3[3] = 0;
        puVar3[4] = 0;
        *puVar3 = CMargretePluginDocumentImpl::vftable;
        puVar3[1] = 0;
        puVar3[2] = 0;
        puVar3[3] = 0;
        *(undefined4 *)(puVar3 + 4) = 0;
      }
      if (*(code **)*puVar3 == FUN_1400d4f10) {
        *(int *)(puVar3 + 4) = *(int *)(puVar3 + 4) + 1;
      }
      else {
        (**(code **)*puVar3)(puVar3);
      }
      puVar3[1] = uVar2;
      *puVar1 = puVar3;
      if (puVar3 == (undefined8 *)0x0) goto LAB_1400dafb0;
    }
    (**(code **)*puVar3)(puVar3);
    uVar4 = 1;
    *param_2 = *puVar1;
  }
LAB_1400dafb0:
  return uVar4;
}


=== FUN_1400dafd0 1400dafd0

undefined8 FUN_1400dafd0(longlong param_1)

{
  if (*(longlong *)(param_1 + 0x10) == 0) {
    return 0;
  }
  return *(undefined8 *)(*(longlong *)(param_1 + 0x10) + 0x40);
}


=== FUN_1400dafe0 1400dafe0

undefined4 FUN_1400dafe0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined4 uVar4;
  longlong lVar5;
  longlong *plVar6;
  
  lVar5 = *(longlong *)(param_1 + 0x10);
  if (*(longlong *)(lVar5 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar5 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar6 = *(longlong **)(lVar5 + 0x100);
  uVar4 = *(undefined4 *)(*(longlong *)(lVar5 + 0xf8) + 0x28);
  if (plVar6 == (longlong *)0x0) {
    return uVar4;
  }
  LOCK();
  plVar2 = plVar6 + 1;
  lVar5 = *plVar2;
  *(int *)plVar2 = (int)*plVar2 + -1;
  UNLOCK();
  if ((int)lVar5 == 1) {
    (**(code **)*plVar6)(plVar6);
    LOCK();
    piVar1 = (int *)((longlong)plVar6 + 0xc);
    iVar3 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar3 == 1) {
      (**(code **)(*plVar6 + 8))(plVar6);
    }
  }
  return uVar4;
}


=== FUN_1400db070 1400db070

void FUN_1400db070(longlong param_1)

{
  longlong lVar1;
  
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x180);
  FUN_140048f50(lVar1,lVar1 + 0x328);
                    /* WARNING: Could not recover jumptable at 0x0001400db0a8. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x10) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  return;
}


=== FUN_1400dac40 1400dac40

int FUN_1400dac40(longlong param_1)

{
  int iVar1;
  
  if (*(int *)(param_1 + 0x20) != 0) {
    iVar1 = *(int *)(param_1 + 0x20) + -1;
    *(int *)(param_1 + 0x20) = iVar1;
    if (iVar1 != 0) {
      return iVar1;
    }
  }
  if (*(longlong **)(param_1 + 0x18) != (longlong *)0x0) {
    (**(code **)(**(longlong **)(param_1 + 0x18) + 8))();
  }
  if (*(longlong **)(param_1 + 0x10) != (longlong *)0x0) {
    (**(code **)(**(longlong **)(param_1 + 0x10) + 8))();
  }
  FUN_140004c40(param_1,0x28);
  return 0;
}


=== FUN_1400dac90 1400dac90

undefined8 FUN_1400dac90(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  if (param_3 == (undefined8 *)0x0) {
    return 0;
  }
  if ((*param_2 == DAT_140349030) || (*param_2 == DAT_140348fb0)) {
    *param_3 = param_1;
    (**(code **)*param_1)();
  }
  return 1;
}


=== FUN_1400dacd0 1400dacd0

undefined8 FUN_1400dacd0(longlong param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  undefined8 uVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  
  if (param_2 == (undefined8 *)0x0) {
LAB_1400dad78:
    uVar4 = 0;
  }
  else {
    puVar3 = *(undefined8 **)(param_1 + 0x10);
    puVar1 = (undefined8 *)(param_1 + 0x10);
    uVar4 = 0;
    if (puVar3 == (undefined8 *)0x0) {
      uVar2 = *(undefined8 *)(param_1 + 8);
      if (puVar1 == (undefined8 *)0x0) goto LAB_1400dad78;
      puVar3 = (undefined8 *)FUN_1400f3188(0x18);
      if (puVar3 == (undefined8 *)0x0) {
        puVar3 = (undefined8 *)0x0;
      }
      else {
        *(undefined4 *)((longlong)puVar3 + 0x14) = 0;
        *puVar3 = CMargretePluginChartImpl::vftable;
        puVar3[1] = 0;
        *(undefined4 *)(puVar3 + 2) = 0;
      }
      if (*(code **)*puVar3 == FUN_1400d4cf0) {
        *(int *)(puVar3 + 2) = *(int *)(puVar3 + 2) + 1;
      }
      else {
        (**(code **)*puVar3)(puVar3);
      }
      puVar3[1] = uVar2;
      *puVar1 = puVar3;
      if (puVar3 == (undefined8 *)0x0) goto LAB_1400dad7a;
    }
    (**(code **)*puVar3)(puVar3);
    uVar4 = 1;
    *param_2 = *puVar1;
  }
LAB_1400dad7a:
  return uVar4;
}


=== FUN_1400dada0 1400dada0

undefined8 FUN_1400dada0(longlong param_1,undefined8 *param_2)

{
  undefined8 *puVar1;
  undefined8 uVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  
  if (param_2 == (undefined8 *)0x0) {
LAB_1400dae48:
    uVar4 = 0;
  }
  else {
    puVar3 = *(undefined8 **)(param_1 + 0x18);
    puVar1 = (undefined8 *)(param_1 + 0x18);
    uVar4 = 0;
    if (puVar3 == (undefined8 *)0x0) {
      uVar2 = *(undefined8 *)(param_1 + 8);
      if (puVar1 == (undefined8 *)0x0) goto LAB_1400dae48;
      puVar3 = (undefined8 *)FUN_1400f3188(0x18);
      if (puVar3 == (undefined8 *)0x0) {
        puVar3 = (undefined8 *)0x0;
      }
      else {
        *(undefined4 *)((longlong)puVar3 + 0x14) = 0;
        *puVar3 = CMargretePluginUndoBufferImpl::vftable;
        puVar3[1] = 0;
        *(undefined4 *)(puVar3 + 2) = 0;
      }
      if (*(code **)*puVar3 == FUN_1400d4cf0) {
        *(int *)(puVar3 + 2) = *(int *)(puVar3 + 2) + 1;
      }
      else {
        (**(code **)*puVar3)(puVar3);
      }
      puVar3[1] = uVar2;
      *puVar1 = puVar3;
      if (puVar3 == (undefined8 *)0x0) goto LAB_1400dae4a;
    }
    (**(code **)*puVar3)(puVar3);
    uVar4 = 1;
    *param_2 = *puVar1;
  }
LAB_1400dae4a:
  return uVar4;
}


=== FUN_1400d4cf0 1400d4cf0

void FUN_1400d4cf0(longlong param_1)

{
  *(int *)(param_1 + 0x10) = *(int *)(param_1 + 0x10) + 1;
  return;
}


=== FUN_1400d4d00 1400d4d00

int FUN_1400d4d00(longlong param_1)

{
  int iVar1;
  
  if (*(int *)(param_1 + 0x10) != 0) {
    iVar1 = *(int *)(param_1 + 0x10) + -1;
    *(int *)(param_1 + 0x10) = iVar1;
    if (iVar1 != 0) {
      return iVar1;
    }
  }
  FUN_140004c40(param_1,0x18);
  return 0;
}


=== FUN_1400d4d30 1400d4d30

undefined8 FUN_1400d4d30(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  if ((param_3 == (undefined8 *)0x0) || ((*param_2 != DAT_140349030 && (*param_2 != DAT_140349040)))
     ) {
    return 0;
  }
  *param_3 = param_1;
  (**(code **)*param_1)();
  return 1;
}


=== FUN_1400d4d70 1400d4d70

undefined8 FUN_1400d4d70(longlong param_1)

{
  longlong lVar1;
  
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
  if (*(int *)(lVar1 + 0x10) < 1) {
    if (*(longlong *)(lVar1 + 0x28) != *(longlong *)(lVar1 + 0x30)) {
      FUN_140020260();
      *(undefined8 *)(lVar1 + 0x30) = *(undefined8 *)(lVar1 + 0x28);
    }
  }
  *(int *)(lVar1 + 0x10) = *(int *)(lVar1 + 0x10) + 1;
  return 1;
}


=== FUN_1400d4db0 1400d4db0

undefined1 FUN_1400d4db0(longlong param_1)

{
  undefined1 uVar1;
  
  uVar1 = FUN_1400f02d0(*(undefined8 *)(*(longlong *)(param_1 + 8) + 400));
  return uVar1;
}


=== FUN_1400d4dd0 1400d4dd0

undefined8 FUN_1400d4dd0(longlong param_1)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  longlong lVar3;
  longlong lVar4;
  
  puVar2 = *(undefined8 **)(*(longlong *)(param_1 + 8) + 400);
  if (*(int *)(puVar2 + 2) < 1) {
    return 0;
  }
  lVar3 = puVar2[5];
  lVar4 = puVar2[6];
  if (lVar4 != lVar3) {
    do {
      puVar1 = (undefined8 *)(lVar4 + -0x10);
      lVar4 = lVar4 + -0x10;
      (**(code **)(*(longlong *)*puVar1 + 8))((longlong *)*puVar1,*puVar2);
      lVar3 = puVar2[5];
    } while (lVar4 != lVar3);
  }
  if (lVar3 != puVar2[6]) {
    FUN_140020260();
    puVar2[6] = puVar2[5];
  }
  *(undefined4 *)(puVar2 + 2) = 0;
  return 1;
}


=== FUN_1400d4e60 1400d4e60

undefined1 FUN_1400d4e60(longlong param_1)

{
  undefined1 uVar1;
  
  uVar1 = FUN_1400f0560(*(undefined8 *)(*(longlong *)(param_1 + 8) + 400));
  return uVar1;
}


=== FUN_1400d4e80 1400d4e80

undefined1 FUN_1400d4e80(longlong param_1)

{
  undefined1 uVar1;
  
  uVar1 = FUN_1400f0600(*(undefined8 *)(*(longlong *)(param_1 + 8) + 400));
  return uVar1;
}


=== FUN_1400d4ea0 1400d4ea0

bool FUN_1400d4ea0(longlong param_1)

{
  longlong lVar1;
  
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 8) + 400);
  return (ulonglong)*(uint *)(lVar1 + 0x14) <
         (ulonglong)(*(longlong *)(lVar1 + 0x48) - *(longlong *)(lVar1 + 0x40) >> 5);
}


=== FUN_1400d4ed0 1400d4ed0

bool FUN_1400d4ed0(longlong param_1)

{
  return *(int *)(*(longlong *)(*(longlong *)(param_1 + 8) + 400) + 0x14) != 0;
}


=== FUN_1400d4ef0 1400d4ef0

bool FUN_1400d4ef0(longlong param_1)

{
  return 0 < *(int *)(*(longlong *)(*(longlong *)(param_1 + 8) + 400) + 0x10);
}


