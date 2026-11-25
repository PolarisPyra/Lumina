=== FUN_1400aa9f0 1400aa9f0

bool FUN_1400aa9f0(void)

{
  return DAT_1404066cc == 0x8018;
}


=== FUN_1400aaa00 1400aaa00

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x0001400aabfe) */
/* WARNING: Removing unreachable block (ram,0x0001400aac0a) */
/* WARNING: Removing unreachable block (ram,0x0001400aac0e) */
/* WARNING: Removing unreachable block (ram,0x0001400aac4b) */
/* WARNING: Removing unreachable block (ram,0x0001400aac57) */
/* WARNING: Removing unreachable block (ram,0x0001400aac5b) */

void FUN_1400aaa00(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  int iVar7;
  longlong *plVar8;
  longlong *plVar9;
  bool bVar10;
  int iStackX_1c;
  undefined1 auStack_118 [32];
  undefined *local_f8;
  undefined4 local_f0;
  undefined1 local_e8;
  longlong local_d8;
  longlong *plStack_d0;
  undefined8 local_c8;
  undefined8 uStack_c0;
  undefined8 local_b8;
  longlong local_b0;
  longlong *plStack_a8;
  char local_98 [72];
  int local_50;
  undefined8 local_48;
  longlong *local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_118;
  FUN_1400a7ae0();
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar8 = *(longlong **)(lVar4 + 0x100);
  lVar5 = *(longlong *)(*(longlong *)(lVar4 + 0xf8) + 0xf0);
  lVar4 = *(longlong *)(*(longlong *)(lVar4 + 0xf8) + 0xf8);
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar9 = plVar8 + 1;
    lVar6 = *plVar9;
    *(int *)plVar9 = (int)*plVar9 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  lVar6 = *(longlong *)(param_1 + 0x68);
  if (lVar5 == lVar4) {
    iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
    local_e8 = 0;
    local_f0 = 0;
    local_f8 = &DAT_1404067a8;
    FUN_14000db10(lVar6 + 0x108,local_98,(int)((float)(int)param_3 * *(float *)(lVar6 + 0x3d8)),
                  (int)((float)iStackX_1c * *(float *)(lVar6 + 0x3d8)));
    if ((local_98[0] != '\0') && (local_50 == 1)) {
      local_b0 = 0;
      plStack_a8 = (longlong *)0x0;
      local_f8 = (undefined *)((ulonglong)local_f8 & 0xffffffff00000000);
      local_b0 = FUN_1402cebe8(local_48,0,&ChuniChartObject::RTTI_Type_Descriptor,
                               &ChuniNote::RTTI_Type_Descriptor);
      if (local_b0 == 0) {
        local_b0 = 0;
        plStack_a8 = (longlong *)0x0;
      }
      else {
        if (local_40 != (longlong *)0x0) {
          LOCK();
          *(int *)(local_40 + 1) = (int)local_40[1] + 1;
          UNLOCK();
        }
        plStack_a8 = local_40;
      }
      plVar8 = plStack_a8;
      local_c8 = 0;
      uStack_c0 = 0;
      local_b8 = 0;
      local_d8 = 0;
      plStack_d0 = (longlong *)0x0;
      lVar4 = *(longlong *)(local_b0 + 0x78);
      if (lVar4 != 0) {
        iVar7 = *(int *)(lVar4 + 8);
        do {
          if (iVar7 == 0) goto LAB_1400aabc7;
          LOCK();
          iVar3 = *(int *)(lVar4 + 8);
          bVar10 = iVar7 == iVar3;
          if (bVar10) {
            *(int *)(lVar4 + 8) = iVar7 + 1;
          }
          else {
            iVar7 = iVar3;
          }
          UNLOCK();
        } while (!bVar10);
        local_d8 = *(longlong *)(local_b0 + 0x70);
        plStack_d0 = *(longlong **)(local_b0 + 0x78);
      }
LAB_1400aabc7:
      plVar9 = plStack_d0;
      if ((((local_d8 == 0) || (1 < *(int *)(local_b0 + 0x24) - 8U)) ||
          (1 < *(int *)(local_b0 + 0x28) - 5U)) ||
         ((*(longlong *)(local_d8 + 0x60) - *(longlong *)(local_d8 + 0x58) & 0xfffffffffffffff0U) !=
          0x10)) {
        FUN_1400209b0(&local_c8,0,&local_b0);
        plVar8 = plStack_a8;
      }
      else {
        FUN_1400209b0(&local_c8,0,&local_d8);
        plVar9 = plStack_d0;
      }
      FUN_1400c5f30(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),&local_c8);
      if (plVar9 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar9 + 1;
        lVar4 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar9)(plVar9);
          LOCK();
          piVar1 = (int *)((longlong)plVar9 + 0xc);
          iVar7 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar9 + 8))(plVar9);
          }
        }
      }
      FUN_1400200e0(&local_c8);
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
          iVar7 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
    }
    if (local_40 != (longlong *)0x0) {
      LOCK();
      plVar8 = local_40 + 1;
      lVar4 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_40)(local_40);
        LOCK();
        piVar1 = (int *)((longlong)local_40 + 0xc);
        iVar7 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*local_40 + 8))(local_40);
        }
      }
    }
  }
  else {
    PostMessageW(*(HWND *)(lVar6 + 0x40),0x111,0xe120,0);
  }
  return;
}


=== FUN_1400ab080 1400ab080

ulonglong FUN_1400ab080(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  uint uVar1;
  uint3 uVar2;
  ulonglong in_RAX;
  
  if (DAT_1404066cc != 0x8018) {
    return in_RAX & 0xffffffffffffff00;
  }
  uVar1 = *(int *)(param_3 + 0x48) - 10;
  uVar2 = (uint3)(uVar1 >> 8);
  if (uVar1 < 3) {
    return CONCAT71((uint7)uVar2,1);
  }
  return (ulonglong)CONCAT31(uVar2,*(int *)(param_3 + 0x48) == 0xd);
}


=== FUN_1400ab7b0 1400ab7b0

bool FUN_1400ab7b0(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8018) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 0xe;
  }
  return false;
}


=== FUN_1400ac090 1400ac090

ulonglong FUN_1400ac090(undefined8 param_1,undefined8 param_2,char *param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  uint3 uVar4;
  ulonglong in_RAX;
  longlong lVar5;
  longlong *plVar6;
  ulonglong uVar7;
  
  if ((DAT_1404066cc != 0x8016) || (*param_3 == '\0')) {
    return in_RAX & 0xffffffffffffff00;
  }
  iVar3 = *(int *)(param_3 + 0x48);
  if (iVar3 != 1) {
    uVar4 = (uint3)(iVar3 - 10U >> 8);
    if (iVar3 - 10U < 3) {
      return CONCAT71((uint7)uVar4,1);
    }
    return (ulonglong)CONCAT31(uVar4,iVar3 == 0xd);
  }
  plVar6 = (longlong *)0x0;
  lVar5 = FUN_1402cebe8(*(undefined8 *)(param_3 + 0x50),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar5 == 0) {
    lVar5 = 0;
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
  if (lVar5 == 0) {
    uVar7 = 0;
    goto LAB_1400ac127;
  }
  iVar3 = *(int *)(lVar5 + 0x24);
  if (iVar3 == 10) {
    if ((*(int *)(lVar5 + 0x28) - 1U & 0xfffffffb) != 0) {
LAB_1400ac17f:
      if (((iVar3 != 6) && (iVar3 != 9)) || (1 < *(int *)(lVar5 + 0x28) - 2U)) {
        uVar7 = 0;
        goto LAB_1400ac127;
      }
    }
  }
  else if ((1 < iVar3 - 8U) || (1 < *(int *)(lVar5 + 0x28) - 5U)) goto LAB_1400ac17f;
  uVar7 = 1;
LAB_1400ac127:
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
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return uVar7;
}


=== FUN_1400a7490 1400a7490

ulonglong FUN_1400a7490(undefined8 param_1,undefined8 param_2,char *param_3,ulonglong param_4)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  ulonglong in_RAX;
  longlong lVar4;
  longlong *plVar5;
  ulonglong uVar6;
  
  if ((((DAT_1404066cc != 0x8016) || ((param_4 & 4) == 0)) || (*param_3 == '\0')) ||
     (*(int *)(param_3 + 0x48) != 2)) {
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
  if ((lVar4 == 0) || (*(int *)(lVar4 + 0x24) != 10)) {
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


