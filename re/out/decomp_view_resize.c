=== FUN_1400a6a30 1400a6a30

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

ulonglong FUN_1400a6a30(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  ulonglong in_RAX;
  longlong lVar4;
  longlong *plVar5;
  ulonglong uVar6;
  
  if ((DAT_1404066cc != 0x8016) || (*(int *)(param_3 + 0x48) != 1)) {
    return in_RAX & 0xffffffffffffff00;
  }
  plVar5 = (longlong *)0x0;
  lVar4 = FUN_1402cebe8(*(undefined8 *)(param_3 + 0x50),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar4 == 0) {
    lVar4 = 0;
  }
  else {
    if (*(longlong *)(param_3 + 0x58) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_3 + 0x58) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar5 = *(longlong **)(param_3 + 0x58);
  }
  if (lVar4 == 0) {
    uVar6 = 0;
  }
  else if (((DAT_140398604 < *(float *)(param_3 + 0x38)) &&
           (*(float *)(param_3 + 0x38) < _DAT_140398614)) ||
          (((iVar3 = *(int *)(lVar4 + 0x24), 3 < iVar3 - 1U && (iVar3 != 6)) &&
           (((iVar3 != 5 || (*(int *)(lVar4 + 0x28) != 1)) && (1 < iVar3 - 9U)))))) {
    uVar6 = 0;
  }
  else {
    uVar6 = 1;
  }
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


=== FUN_1400a6b50 1400a6b50

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined1 FUN_1400a6b50(longlong param_1)

{
  *(bool *)(param_1 + 0x78) = _DAT_140398614 <= *(float *)(param_1 + 0x40);
  return 1;
}


=== FUN_1400a6b70 1400a6b70

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a6b70(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  longlong lVar4;
  undefined8 uVar5;
  int iVar6;
  longlong *plVar7;
  int iVar8;
  int iStackX_1c;
  undefined1 auStack_98 [32];
  int local_78;
  undefined4 local_70;
  undefined1 local_68;
  undefined1 local_58 [4];
  int local_54;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  local_38 = 0;
  plStack_30 = (longlong *)0x0;
  local_78 = 0;
  local_38 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor);
  if (local_38 == 0) {
    local_38 = 0;
    plStack_30 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_30 = *(longlong **)(param_1 + 0x60);
  }
  plVar7 = plStack_30;
  lVar4 = local_38;
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_58,(int)((float)(int)param_3 * fVar3),
                (int)((float)iStackX_1c * fVar3));
  if (*(char *)(param_1 + 0x78) == '\0') {
    iVar8 = *(int *)(lVar4 + 0x38) + *(int *)(lVar4 + 0x3c);
    iVar6 = iVar8 - local_54;
    if (iVar6 < 1) {
      iVar6 = 1;
    }
    else if (0x10 < iVar6) {
      iVar6 = 0x10;
    }
    if (*(int *)(lVar4 + 0x3c) == iVar6) goto LAB_1400a6d93;
    uVar5 = *(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8);
    if (((DAT_1404066da == '\0') || ((*(int *)(lVar4 + 0x24) - 6U & 0xfffffffb) != 0)) ||
       (*(int *)(lVar4 + 0x28) != 1)) {
      local_68 = 1;
    }
    else {
      local_68 = 0;
    }
    iVar8 = iVar8 - iVar6;
  }
  else {
    iVar6 = (local_54 - *(int *)(lVar4 + 0x38)) + 1;
    if (iVar6 < 1) {
      iVar6 = 1;
    }
    else if (0x10 < iVar6) {
      iVar6 = 0x10;
    }
    if (*(int *)(lVar4 + 0x3c) == iVar6) goto LAB_1400a6d93;
    uVar5 = *(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8);
    if (((DAT_1404066da == '\0') || ((*(int *)(lVar4 + 0x24) - 6U & 0xfffffffb) != 0)) ||
       (*(int *)(lVar4 + 0x28) != 1)) {
      local_68 = 1;
      iVar8 = -0x1000000;
    }
    else {
      local_68 = 0;
      iVar8 = -0x1000000;
    }
  }
  local_70 = 0xff000000;
  local_78 = iVar6;
  FUN_1400c48d0(uVar5,&local_38,iVar8,0xff000000);
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar7 = *(longlong **)(lVar4 + 0x100);
  *(int *)(*(longlong *)(lVar4 + 0xf8) + 0x120) = iVar6;
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar7 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  plVar7 = plStack_30;
LAB_1400a6d93:
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar7 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return;
}


=== FUN_1400a6df0 1400a6df0

undefined8 FUN_1400a6df0(void)

{
  return 0x7f84;
}


=== FUN_1402ad884 1402ad884

float FUN_1402ad884(float param_1)

{
  short sVar1;
  float local_res8 [8];
  
  local_res8[0] = param_1;
  sVar1 = FID_conflict__fd_int(local_res8,1);
  if (((sVar1 == 1) || (sVar1 == 2)) || (sVar1 = FID_conflict__fd_int(local_res8,0), sVar1 == 0)) {
    return local_res8[0];
  }
  if (((uint)local_res8[0] & 0x80000000) == 0) {
    return local_res8[0] + DAT_140398620;
  }
  return local_res8[0] + DAT_14039880c;
}


