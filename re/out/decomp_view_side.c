=== FUN_1400a70d0 1400a70d0

bool FUN_1400a70d0(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8016) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 4;
  }
  return false;
}


=== FUN_1400a70f0 1400a70f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400a70f0(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  double dVar4;
  longlong *plVar5;
  longlong *plVar6;
  undefined4 uVar7;
  longlong lVar8;
  int iVar9;
  int iVar10;
  undefined8 uVar11;
  double dVar12;
  double dVar13;
  undefined1 auStack_f8 [32];
  undefined4 local_d8;
  undefined4 local_d0;
  int local_c8;
  int local_c0;
  undefined4 local_b8;
  undefined4 local_b0;
  undefined4 local_a8;
  longlong *local_a0;
  int local_98;
  undefined4 local_90;
  undefined1 local_88 [8];
  longlong *local_80;
  longlong local_78;
  longlong *plStack_70;
  longlong local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  iVar9 = DAT_1404066c8;
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_f8;
  local_68 = 0;
  plStack_60 = (longlong *)0x0;
  local_78 = 0;
  plStack_70 = (longlong *)0x0;
  local_d8 = 0;
  local_78 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor);
  if (local_78 == 0) {
    local_78 = 0;
    plStack_70 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_70 = *(longlong **)(param_1 + 0x60);
  }
  if (iVar9 == 0x8027) {
    uVar7 = 9;
    uVar11 = 2;
LAB_1400a7200:
    iVar9 = *(int *)(local_78 + 0x38);
    iVar10 = *(int *)(local_78 + 0x3c);
    local_98 = *(int *)(local_78 + 0x40);
    plVar6 = *(longlong **)(local_78 + 0x58);
    if (plVar6 != *(longlong **)(local_78 + 0x60)) {
      lVar8 = local_78;
      do {
        lVar3 = *plVar6;
        if (*(int *)(param_1 + 0x24) < *(int *)(lVar3 + 0x4c)) {
          dVar4 = (double)(((float)*(int *)(param_1 + 0x24) - (float)*(int *)(lVar8 + 0x4c)) /
                          ((float)*(int *)(lVar3 + 0x4c) - (float)*(int *)(lVar8 + 0x4c)));
          dVar13 = DAT_140398678 - dVar4;
          dVar12 = (double)FUN_1402a8ee4(dVar13 * (double)*(int *)(lVar8 + 0x38) +
                                         (double)*(int *)(lVar3 + 0x38) * dVar4);
          iVar9 = (int)dVar12;
          dVar13 = (double)FUN_1402a8ee4(dVar13 * (double)*(int *)(lVar8 + 0x3c) +
                                         dVar4 * (double)*(int *)(*plVar6 + 0x3c));
          iVar10 = (int)dVar13;
          dVar13 = (double)FUN_1402a8ee4();
          local_98 = (int)dVar13;
          break;
        }
        plVar6 = plVar6 + 2;
        lVar8 = lVar3;
      } while (plVar6 != *(longlong **)(local_78 + 0x60));
    }
    local_b8 = *(undefined4 *)(param_1 + 0x24);
    local_90 = 0;
    local_a0 = &local_78;
    local_a8 = DAT_1404066d0;
    local_b0 = DAT_1404066d4;
    local_d0 = 0;
    local_d8 = 0;
    local_c8 = iVar9;
    local_c0 = iVar10;
    plVar5 = (longlong *)
             FUN_1400c5250(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),local_88,uVar7,
                           uVar11);
    lVar8 = *plVar5;
    plVar6 = (longlong *)plVar5[1];
    *plVar5 = 0;
    plVar5[1] = 0;
    local_68 = lVar8;
    plStack_60 = plVar6;
    if (local_80 != (longlong *)0x0) {
      LOCK();
      plVar5 = local_80 + 1;
      lVar3 = *plVar5;
      *(int *)plVar5 = (int)*plVar5 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*local_80)(local_80);
        LOCK();
        piVar1 = (int *)((longlong)local_80 + 0xc);
        iVar9 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar9 == 1) {
          (**(code **)(*local_80 + 8))(local_80);
        }
      }
    }
    if (lVar8 != 0) {
      FUN_140007970(param_1 + 0x78,&local_68);
      uVar11 = 1;
      goto LAB_1400a73ef;
    }
  }
  else {
    if (iVar9 == 0x8028) {
      uVar7 = 9;
LAB_1400a71fa:
      uVar11 = 3;
      goto LAB_1400a7200;
    }
    if ((iVar9 == 0x8029) || (iVar9 == 0x802a)) {
      uVar7 = 10;
      goto LAB_1400a71fa;
    }
    plVar6 = plStack_60;
  }
  *(undefined1 *)(param_1 + 0x70) = 1;
  uVar11 = 0;
LAB_1400a73ef:
  plVar5 = plStack_70;
  if (plStack_70 != (longlong *)0x0) {
    LOCK();
    plVar2 = plStack_70 + 1;
    lVar8 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plStack_70)(plStack_70);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar9 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar6 + 1;
    lVar8 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar9 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar9 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return uVar11;
}


=== FUN_1400a6e00 1400a6e00

bool FUN_1400a6e00(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8016) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 3;
  }
  return false;
}


=== FUN_1400a6e20 1400a6e20

ulonglong FUN_1400a6e20(longlong param_1)

{
  int *piVar1;
  uint *puVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  ulonglong in_RAX;
  undefined8 uVar6;
  
  if (*(longlong *)(param_1 + 0x78) == 0) {
    uVar6 = 0;
    in_RAX = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor,0);
    if (in_RAX == 0) {
      in_RAX = 0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      uVar6 = *(undefined8 *)(param_1 + 0x60);
    }
    *(ulonglong *)(param_1 + 0x78) = in_RAX;
    plVar5 = *(longlong **)(param_1 + 0x80);
    *(undefined8 *)(param_1 + 0x80) = uVar6;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      puVar2 = (uint *)(plVar5 + 1);
      uVar3 = *puVar2;
      in_RAX = (ulonglong)uVar3;
      *puVar2 = *puVar2 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        in_RAX = (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar1 = (int *)((longlong)plVar5 + 0xc);
        iVar4 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          in_RAX = (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
  }
  if (*(longlong *)(param_1 + 0x78) == 0) {
    return in_RAX & 0xffffffffffffff00;
  }
  *(undefined4 *)(param_1 + 0x88) = *(undefined4 *)(param_1 + 0x48);
  *(undefined4 *)(param_1 + 0x8c) = *(undefined4 *)(param_1 + 0x4c);
  return CONCAT71((uint7)(uint3)((uint)*(undefined4 *)(param_1 + 0x4c) >> 8),1);
}


=== FUN_1400a6f00 1400a6f00

void FUN_1400a6f00(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  float fVar1;
  undefined1 local_28 [16];
  undefined4 local_18;
  undefined4 local_10;
  
  fVar1 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,
                (int)((float)(int)param_3 * fVar1 - (float)*(int *)(param_1 + 0x88)),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar1 -
                     (float)*(int *)(param_1 + 0x8c)));
  FUN_1400c48d0(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),param_1 + 0x78,0xff000000,
                local_10,0xff000000,local_18,*(int *)(*(longlong *)(param_1 + 0x78) + 0x24) == 8);
  return;
}


=== FUN_1400a6fb0 1400a6fb0

undefined8 FUN_1400a6fb0(longlong param_1,undefined8 param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  longlong *plVar6;
  
  uVar5 = 0;
  if (*(longlong *)(param_1 + 0x78) == 0) {
    if (*(int *)(param_3 + 0x48) != 3) {
      return 0;
    }
    lVar4 = FUN_1402cebe8(*(undefined8 *)(param_3 + 0x50),0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniNote::RTTI_Type_Descriptor,0);
    if (lVar4 == 0) {
      plVar6 = (longlong *)0x0;
      lVar4 = 0;
    }
    else {
      if (*(longlong *)(param_3 + 0x58) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_3 + 0x58) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar6 = *(longlong **)(param_3 + 0x58);
    }
  }
  else {
    if (*(longlong *)(param_1 + 0x80) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x80) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar6 = *(longlong **)(param_1 + 0x80);
    lVar4 = *(longlong *)(param_1 + 0x78);
  }
  if (lVar4 != 0) {
    if (*(int *)(lVar4 + 0x24) == 8) {
      if (*(int *)(lVar4 + 0x28) != 1) {
        uVar5 = 0x7f85;
        goto LAB_1400a7081;
      }
    }
    else if ((*(int *)(lVar4 + 0x24) != 9) || (*(int *)(lVar4 + 0x28) != 1)) {
      uVar5 = 0x7f86;
      goto LAB_1400a7081;
    }
    uVar5 = 0x7f84;
  }
LAB_1400a7081:
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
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
  }
  return uVar5;
}


