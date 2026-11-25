=== FUN_1400ab520 1400ab520

bool FUN_1400ab520(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8016) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 0xf;
  }
  return false;
}


=== FUN_1400ab540 1400ab540

void FUN_1400ab540(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined1 local_28 [24];
  int local_10;
  
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,
                (int)((float)(int)param_3 * fVar3 - (float)*(int *)(param_1 + 0x48)),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar3 -
                     (float)*(int *)(param_1 + 0x4c)));
  plVar6 = (longlong *)0x0;
  lVar5 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniChartEventReferenceImage::RTTI_Type_Descriptor,0);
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
  if (DAT_14039860c < *(float *)(param_1 + 0x44) || DAT_14039860c == *(float *)(param_1 + 0x44)) {
    iVar4 = *(int *)(lVar5 + 0x20);
    *(int *)(lVar5 + 0x20) = local_10;
    *(int *)(lVar5 + 0x24) = *(int *)(lVar5 + 0x24) + (iVar4 - local_10);
    if (*(int *)(lVar5 + 0x24) < 0x78) {
      *(undefined4 *)(lVar5 + 0x24) = 0x78;
    }
  }
  else {
    local_10 = local_10 - *(int *)(lVar5 + 0x20);
    if (local_10 < 0x78) {
      local_10 = 0x78;
    }
    *(int *)(lVar5 + 0x24) = local_10;
  }
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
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


=== FUN_1400ab680 1400ab680

bool FUN_1400ab680(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8016) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 0xe;
  }
  return false;
}


=== FUN_1400ab6a0 1400ab6a0

void FUN_1400ab6a0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  undefined1 local_28 [24];
  undefined4 local_10;
  
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,
                (int)((float)(int)param_3 * fVar3 - (float)*(int *)(param_1 + 0x48)),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar3 -
                     (float)*(int *)(param_1 + 0x4c)));
  plVar6 = (longlong *)0x0;
  lVar5 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniChartEventReferenceImage::RTTI_Type_Descriptor,0);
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
  *(undefined4 *)(lVar5 + 0x20) = local_10;
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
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


