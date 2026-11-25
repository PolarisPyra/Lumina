=== FUN_1400a09e0 1400a09e0

undefined8 FUN_1400a09e0(void)

{
  return 0x19;
}


=== FUN_1400a09f0 1400a09f0

ulonglong FUN_1400a09f0(undefined8 param_1,longlong param_2,longlong param_3)

{
  uint uVar1;
  ulonglong uVar2;
  
  uVar2 = *(ulonglong *)(*(longlong *)(param_2 + 0xe8) + 0x208);
  if (*(ulonglong *)(*(longlong *)(param_2 + 0xe8) + 0x200) != uVar2) {
    uVar1 = *(int *)(param_3 + 0x48) - 0x16;
    uVar2 = (ulonglong)uVar1;
    if (8 < uVar1) {
      return (ulonglong)CONCAT31((int3)(uVar1 >> 8),*(int *)(param_3 + 0x48) != 0x1f);
    }
  }
  return uVar2 & 0xffffffffffffff00;
}


=== FUN_1400a0a20 1400a0a20

undefined8 FUN_1400a0a20(longlong param_1)

{
  longlong lVar1;
  longlong lVar2;
  undefined8 *puVar3;
  undefined8 *puVar4;
  
  lVar1 = *(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8);
  lVar2 = *(longlong *)(lVar1 + 400);
  if ((*(int *)(lVar2 + 0x10) < 1) && (*(longlong *)(lVar2 + 0x28) != *(longlong *)(lVar2 + 0x30)))
  {
    FUN_140020260();
    *(undefined8 *)(lVar2 + 0x30) = *(undefined8 *)(lVar2 + 0x28);
  }
  *(int *)(lVar2 + 0x10) = *(int *)(lVar2 + 0x10) + 1;
  puVar3 = *(undefined8 **)(lVar1 + 0x208);
  for (puVar4 = *(undefined8 **)(lVar1 + 0x200); puVar4 != puVar3; puVar4 = puVar4 + 2) {
    (**(code **)(*(longlong *)*puVar4 + 0x18))
              ((longlong *)*puVar4,lVar1,*(undefined8 *)(param_1 + 0x68));
  }
  FUN_1400cfeb0(lVar1);
  if (*(longlong *)(lVar1 + 0x200) != *(longlong *)(lVar1 + 0x208)) {
    FUN_140020260();
    *(undefined8 *)(lVar1 + 0x208) = *(undefined8 *)(lVar1 + 0x200);
  }
  if (*(longlong *)(*(longlong *)(lVar1 + 400) + 0x30) -
      *(longlong *)(*(longlong *)(lVar1 + 400) + 0x28) >> 4 != 0) {
    FUN_1401643b8(lVar1,0,0x7001,0);
  }
  return 1;
}


=== FUN_1400a0b20 1400a0b20

undefined8 FUN_1400a0b20(void)

{
  return 0x1a;
}


=== FUN_1400a0b30 1400a0b30

ulonglong FUN_1400a0b30(undefined8 param_1,undefined8 param_2,char *param_3)

{
  uint uVar1;
  uint3 uVar2;
  ulonglong in_RAX;
  
  if (*param_3 == '\0') {
    return in_RAX & 0xffffffffffffff00;
  }
  uVar1 = *(int *)(param_3 + 0x48) - 0x16;
  uVar2 = (uint3)(uVar1 >> 8);
  if (uVar1 < 4) {
    return CONCAT71((uint7)uVar2,1);
  }
  return (ulonglong)CONCAT31(uVar2,*(int *)(param_3 + 0x48) == 0x1a);
}


=== FUN_1400a0b50 1400a0b50

undefined8 FUN_1400a0b50(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 uVar6;
  
  plVar5 = (longlong *)0x0;
  lVar4 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &FloatingObjectCurvedSlide::RTTI_Type_Descriptor,0);
  if (lVar4 == 0) {
    lVar4 = 0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar5 = *(longlong **)(param_1 + 0x60);
  }
  if (lVar4 != 0) {
    if (*(int *)(param_1 + 0x50) == 0x19) {
      *(undefined1 *)(lVar4 + 0x40) = 0;
      *(bool *)(lVar4 + 0x34) = *(char *)(lVar4 + 0x34) == '\0';
    }
    else {
      if (*(int *)(param_1 + 0x50) != 0x1a) {
        uVar6 = 0;
        goto LAB_1400a0bd6;
      }
      *(undefined1 *)(lVar4 + 0x40) = 0;
      *(bool *)(lVar4 + 0x35) = *(char *)(lVar4 + 0x35) == '\0';
    }
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  }
  uVar6 = 1;
LAB_1400a0bd6:
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar5 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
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
  return uVar6;
}


=== FUN_1400a0c40 1400a0c40

undefined4 FUN_1400a0c40(longlong param_1)

{
  int iVar1;
  
  iVar1 = *(int *)(param_1 + 0x50);
  if (iVar1 == 0x19) {
    return 0;
  }
  return CONCAT31((int3)((uint)iVar1 >> 8),iVar1 != 0x1a);
}


=== FUN_1400a0c60 1400a0c60

void FUN_1400a0c60(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined1 local_28 [4];
  int local_24;
  undefined4 local_20;
  float local_1c;
  int local_10;
  
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,
                (int)((float)(int)param_3 * fVar3 - (float)*(int *)(param_1 + 0x48)),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar3 -
                     (float)*(int *)(param_1 + 0x4c)));
  plVar6 = (longlong *)0x0;
  lVar5 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &FloatingObjectCurvedSlide::RTTI_Type_Descriptor,0);
  if (lVar5 == 0) {
    lVar5 = 0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar6 = *(longlong **)(param_1 + 0x60);
  }
  if (lVar5 != 0) {
    iVar4 = *(int *)(param_1 + 0x50);
    if (iVar4 == 0x16) {
      *(int *)(lVar5 + 0x20) = local_10;
      *(undefined4 *)(lVar5 + 0x30) = local_20;
    }
    else if (iVar4 == 0x17) {
      iVar4 = (local_24 - *(int *)(lVar5 + 0x30)) + 1;
      *(int *)(lVar5 + 0x28) = iVar4;
      if (iVar4 < 1) {
        *(undefined4 *)(lVar5 + 0x28) = 1;
      }
    }
    else if (iVar4 == 0x18) {
      local_10 = local_10 - *(int *)(lVar5 + 0x20);
      *(int *)(lVar5 + 0x24) = local_10;
      if (local_10 == 0) {
        *(undefined4 *)(lVar5 + 0x24) = 1;
      }
      iVar4 = (int)(local_1c + DAT_14039860c) - *(int *)(lVar5 + 0x30);
      *(int *)(lVar5 + 0x2c) = iVar4;
      if (iVar4 < 0x10) {
        if (iVar4 < -0xf) {
          *(undefined4 *)(lVar5 + 0x2c) = 0xfffffff1;
        }
      }
      else {
        *(undefined4 *)(lVar5 + 0x2c) = 0xf;
      }
    }
    *(undefined1 *)(lVar5 + 0x40) = 0;
    RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return;
}


