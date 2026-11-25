=== FUN_1400a6690 1400a6690

bool FUN_1400a6690(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8016) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 2;
  }
  return false;
}


=== FUN_1400a66b0 1400a66b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400a66b0(longlong param_1,uint param_2)

{
  int *piVar1;
  longlong *plVar2;
  undefined4 uVar3;
  longlong lVar4;
  longlong lVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  longlong *plVar8;
  longlong *plVar9;
  char cVar10;
  int iVar11;
  undefined8 uVar12;
  float fVar13;
  double dVar14;
  undefined1 auStack_f8 [32];
  undefined4 local_d8;
  undefined4 local_d0;
  int local_c8;
  int local_c0;
  undefined4 local_b8;
  undefined4 local_b0;
  undefined4 local_a8;
  longlong *local_a0;
  undefined4 local_98;
  undefined4 local_90;
  undefined4 local_88;
  undefined8 local_80;
  undefined1 local_78 [8];
  longlong *local_70;
  longlong local_68;
  longlong *plStack_60;
  longlong local_58;
  longlong *plStack_50;
  ulonglong local_48;
  
  iVar11 = DAT_1404066c8;
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_f8;
  local_58 = 0;
  plStack_50 = (longlong *)0x0;
  local_68 = 0;
  plStack_60 = (longlong *)0x0;
  local_d8 = 0;
  local_68 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor);
  if (local_68 == 0) {
    local_68 = 0;
    plStack_60 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_60 = *(longlong **)(param_1 + 0x60);
  }
  uVar7 = DAT_1404066d4;
  uVar6 = DAT_1404066d0;
  local_80 = *(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8);
  if (iVar11 == 0x801d) {
    uVar12 = 6;
LAB_1400a67fc:
    cVar10 = ((param_2 & 4) != 0) + '\x03';
  }
  else if (iVar11 == 0x801e) {
    cVar10 = '\x02';
    uVar12 = 6;
  }
  else if (iVar11 == 0x8026) {
    cVar10 = '\x02';
    uVar12 = 8;
  }
  else if (iVar11 == 0x8027) {
    cVar10 = '\x02';
    uVar12 = 9;
  }
  else {
    if (iVar11 == 0x8028) {
      uVar12 = 9;
      goto LAB_1400a67fc;
    }
    if ((iVar11 != 0x8029) && (iVar11 != 0x802a)) {
      plVar8 = plStack_50;
      goto LAB_1400a698b;
    }
    uVar12 = 10;
    cVar10 = '\x03';
  }
  iVar11 = *(int *)(local_68 + 0x3c);
  local_88 = *(undefined4 *)(local_68 + 0x40);
  plVar8 = *(longlong **)(local_68 + 0x58);
  if (plVar8 != *(longlong **)(local_68 + 0x60)) {
    do {
      lVar4 = *plVar8;
      if (*(int *)(param_1 + 0x24) < *(int *)(lVar4 + 0x4c)) break;
      iVar11 = *(int *)(lVar4 + 0x3c);
      local_88 = *(undefined4 *)(lVar4 + 0x40);
      plVar8 = plVar8 + 2;
    } while (plVar8 != *(longlong **)(local_68 + 0x60));
  }
  uVar3 = *(undefined4 *)(param_1 + 0x24);
  fVar13 = (float)FUN_1402ad884(*(float *)(param_1 + 0x18) - (float)iVar11 * DAT_14039860c);
  dVar14 = (double)FUN_1402ad848((double)fVar13);
  local_c8 = (int)dVar14;
  local_90 = 0;
  local_98 = local_88;
  local_a0 = &local_68;
  local_a8 = uVar6;
  local_b0 = uVar7;
  local_d0 = 0;
  local_d8 = 0;
  local_c0 = iVar11;
  local_b8 = uVar3;
  plVar9 = (longlong *)FUN_1400c5250(local_80,local_78,uVar12,cVar10);
  lVar4 = *plVar9;
  plVar8 = (longlong *)plVar9[1];
  *plVar9 = 0;
  plVar9[1] = 0;
  local_58 = lVar4;
  plStack_50 = plVar8;
  if (local_70 != (longlong *)0x0) {
    LOCK();
    plVar9 = local_70 + 1;
    lVar5 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*local_70)(local_70);
      LOCK();
      piVar1 = (int *)((longlong)local_70 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*local_70 + 8))(local_70);
      }
    }
  }
  if (lVar4 != 0) {
    FUN_140007970(param_1 + 0x80,&local_58);
  }
LAB_1400a698b:
  plVar9 = plStack_60;
  if (plStack_60 != (longlong *)0x0) {
    LOCK();
    plVar2 = plStack_60 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plStack_60)(plStack_60);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar9 = plVar8 + 1;
    lVar4 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar11 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar11 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return 1;
}


