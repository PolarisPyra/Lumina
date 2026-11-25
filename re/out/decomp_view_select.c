=== FUN_1400a53d0 1400a53d0

ulonglong FUN_1400a53d0(undefined8 param_1,undefined8 param_2,char *param_3,byte param_4)

{
  uint uVar1;
  int iVar2;
  ulonglong in_RAX;
  
  if (((((param_4 & 8) == 0) ||
       (in_RAX = (ulonglong)(DAT_1404066cc - 0x8016U), 1 < DAT_1404066cc - 0x8016U)) ||
      (*param_3 == '\0')) || (*(longlong *)(param_3 + 0x50) == 0)) {
    return in_RAX & 0xffffffffffffff00;
  }
  iVar2 = *(int *)(param_3 + 0x48);
  if (iVar2 != 1) {
    uVar1 = iVar2 - 10;
    in_RAX = (ulonglong)uVar1;
    if (2 < uVar1) {
      return (ulonglong)CONCAT31((int3)(uVar1 >> 8),iVar2 == 0xd);
    }
  }
  return CONCAT71((int7)(in_RAX >> 8),1);
}


=== FUN_1400a5420 1400a5420

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400a5420(longlong param_1)

{
  int *piVar1;
  uint *puVar2;
  uint uVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 uVar8;
  BOOL BVar9;
  undefined4 extraout_var;
  ulonglong uVar10;
  undefined1 auStack_58 [32];
  undefined8 local_38;
  undefined8 uStack_30;
  longlong local_28;
  longlong *plStack_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar5 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar5 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar5 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar6 = *(longlong *)(lVar5 + 0xf8);
  plVar7 = *(longlong **)(lVar5 + 0x100);
  uVar8 = *(undefined8 *)(param_1 + 0x68);
  if (*(longlong *)(param_1 + 0x60) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_38 = *(undefined8 *)(param_1 + 0x58);
  uStack_30 = *(undefined8 *)(param_1 + 0x60);
  local_28 = lVar6;
  plStack_20 = plVar7;
  FUN_1400dc970(uVar8,&local_38,1);
  *(undefined1 *)(lVar6 + 0x11c) = 1;
  BVar9 = RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  uVar10 = CONCAT44(extraout_var,BVar9);
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    puVar2 = (uint *)(plVar7 + 1);
    uVar3 = *puVar2;
    uVar10 = (ulonglong)uVar3;
    *puVar2 = *puVar2 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      uVar10 = (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        uVar10 = (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return uVar10 & 0xffffffffffffff00;
}


=== FUN_1400a7730 1400a7730

ulonglong FUN_1400a7730(undefined8 param_1,undefined8 param_2,longlong param_3)

{
  uint uVar1;
  ulonglong in_RAX;
  
  if (DAT_1404066cc == 0x8017) {
    uVar1 = *(int *)(param_3 + 0x48) - 6;
    in_RAX = (ulonglong)uVar1;
    if (1 < uVar1) {
      return (ulonglong)CONCAT31((int3)(uVar1 >> 8),*(int *)(param_3 + 0x48) != 8);
    }
  }
  return in_RAX & 0xffffffffffffff00;
}


=== FUN_1400a7760 1400a7760

ulonglong FUN_1400a7760(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  undefined8 uVar6;
  ulonglong uVar7;
  undefined4 uVar8;
  
  uVar8 = *(undefined4 *)(param_1 + 0x24);
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar5 = *(longlong **)(lVar4 + 0x100);
  *(undefined4 *)(*(longlong *)(lVar4 + 0xf8) + 0x28) = uVar8;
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
  lVar4 = *(longlong *)(param_1 + 0x68);
  uVar6 = *(undefined8 *)(*(longlong *)(lVar4 + 0xe8) + 0x180);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar5 = *(longlong **)(lVar4 + 0x100);
  uVar8 = FUN_140048b30(uVar6,*(undefined4 *)(*(longlong *)(lVar4 + 0xf8) + 0x28));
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
  plVar5 = (longlong *)FUN_14010423c();
  uVar6 = 0;
  if (plVar5 != (longlong *)0x0) {
    uVar6 = (**(code **)(*plVar5 + 0xe8))(plVar5);
  }
  uVar6 = FUN_1400e9a50(uVar6);
  uVar7 = FUN_140044120(uVar6,uVar8);
  return uVar7 & 0xffffffffffffff00;
}


=== FUN_1400a7880 1400a7880

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400a7880(longlong param_1,ulonglong param_2)

{
  int *piVar1;
  undefined4 uVar2;
  int iVar3;
  longlong lVar4;
  longlong *plVar5;
  longlong *plVar6;
  longlong lVar7;
  undefined1 auStack_48 [32];
  longlong local_28;
  longlong *plStack_20;
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_48;
  lVar7 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar7 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar7 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar4 = *(longlong *)(lVar7 + 0xf8);
  plVar5 = *(longlong **)(lVar7 + 0x100);
  *(byte *)(param_1 + 0x78) = (byte)(param_2 >> 2) & 1;
  *(undefined1 *)(lVar4 + 0xd8) = 0;
  uVar2 = *(undefined4 *)(param_1 + 0x18);
  *(undefined4 *)(lVar4 + 0xdc) = uVar2;
  *(undefined4 *)(lVar4 + 0xe4) = uVar2;
  uVar2 = *(undefined4 *)(param_1 + 0x24);
  *(undefined4 *)(lVar4 + 0xe0) = uVar2;
  *(undefined4 *)(lVar4 + 0xe8) = uVar2;
  local_28 = lVar4;
  plStack_20 = plVar5;
  if ((param_2 & 8) == 0) {
    if (*(longlong *)(lVar4 + 0xf0) != *(longlong *)(lVar4 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar4 + 0xf8) = *(undefined8 *)(lVar4 + 0xf0);
    }
  }
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  plVar6 = (longlong *)FUN_14010423c();
  lVar7 = 0;
  if (plVar6 != (longlong *)0x0) {
    lVar7 = (**(code **)(*plVar6 + 0xe8))(plVar6);
  }
  (**(code **)(*(longlong *)(lVar7 + 0x7450) + 0x740))();
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar5 + 1;
    lVar7 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar7 == 1) {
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
  return 1;
}


=== FUN_1400a79d0 1400a79d0

void FUN_1400a79d0(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  int iVar4;
  longlong lVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined1 uVar8;
  undefined1 local_28 [12];
  float local_1c;
  int local_10;
  
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_28,(int)((float)(int)param_3 * fVar3),
                (int)((float)(int)((ulonglong)param_3 >> 0x20) * fVar3));
  lVar5 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar5 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar5 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar6 = *(longlong *)(lVar5 + 0xf8);
  plVar7 = *(longlong **)(lVar5 + 0x100);
  *(float *)(lVar6 + 0xe4) = local_1c;
  *(int *)(lVar6 + 0xe8) = local_10;
  if ((*(float *)(lVar6 + 0xdc) == local_1c) || (*(int *)(lVar6 + 0xe0) == local_10)) {
    uVar8 = 0;
  }
  else {
    uVar8 = 1;
  }
  *(undefined1 *)(lVar6 + 0xd8) = uVar8;
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar7 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar4 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return;
}


=== FUN_1400a7ae0 1400a7ae0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a7ae0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  undefined8 uVar8;
  longlong lVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  undefined1 auStack_98 [32];
  undefined1 local_78;
  undefined8 local_68;
  undefined8 uStack_60;
  longlong local_58;
  longlong lStack_50;
  undefined8 local_48;
  longlong local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  lVar9 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar9 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar9 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  lVar3 = *(longlong *)(lVar9 + 0xf8);
  plVar4 = *(longlong **)(lVar9 + 0x100);
  local_58 = 0;
  lStack_50 = 0;
  local_48 = 0;
  local_78 = *(undefined1 *)(param_1 + 0x78);
  local_68 = 0;
  uStack_60 = 0;
  local_40 = lVar3;
  plStack_38 = plVar4;
  FUN_14000e680(*(longlong *)(param_1 + 0x68) + 0x108,&local_58,&local_68,&DAT_1404067a8);
  FUN_1400adff0(lVar3 + 0xf0,*(undefined8 *)(lVar3 + 0xf8),local_58,lStack_50 - local_58 >> 4);
  FUN_1400ae880(*(longlong *)(lVar3 + 0xf0),*(longlong *)(lVar3 + 0xf8),
                *(longlong *)(lVar3 + 0xf8) - *(longlong *)(lVar3 + 0xf0) >> 4,0);
  plVar5 = *(longlong **)(lVar3 + 0xf8);
  plVar10 = *(longlong **)(lVar3 + 0xf0);
  if ((plVar10 != plVar5) && (plVar10 + 2 != plVar5)) {
    plVar12 = plVar10 + 2;
    lVar9 = *plVar10;
    do {
      plVar11 = plVar12;
      plVar12 = plVar11 + 2;
      if (lVar9 == *plVar11) goto joined_r0x0001400a7c15;
      lVar9 = *plVar11;
      plVar10 = plVar11;
    } while (plVar12 != plVar5);
  }
LAB_1400a7ca9:
  *(undefined1 *)(lVar3 + 0xd8) = 0;
  *(undefined1 *)(lVar3 + 0x11c) = 0;
  RedrawWindow(*(HWND *)(*(longlong *)(param_1 + 0x68) + 0x40),(RECT *)0x0,(HRGN)0x0,0x105);
  FUN_1400200e0(&local_58);
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar5 = plVar4 + 1;
    lVar9 = *plVar5;
    *(int *)plVar5 = (int)*plVar5 + -1;
    UNLOCK();
    if ((int)lVar9 == 1) {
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
  return;
joined_r0x0001400a7c15:
  for (; plVar12 != plVar5; plVar12 = plVar12 + 2) {
    lVar9 = *plVar12;
    plVar11 = plVar10;
    if (*plVar10 != lVar9) {
      plVar11 = plVar10 + 2;
      lVar6 = plVar12[1];
      *plVar12 = 0;
      plVar12[1] = 0;
      *plVar11 = lVar9;
      plVar7 = (longlong *)plVar10[3];
      plVar10[3] = lVar6;
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar7 + 1;
        lVar9 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar2 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar2 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
    }
    plVar10 = plVar11;
  }
  if (plVar10 + 2 != plVar5) {
    uVar8 = FUN_14004d050(plVar5,*(undefined8 *)(lVar3 + 0xf8));
    FUN_140020260(uVar8,*(undefined8 *)(lVar3 + 0xf8));
    *(undefined8 *)(lVar3 + 0xf8) = uVar8;
  }
  goto LAB_1400a7ca9;
}


=== FUN_1400af370 1400af370

void FUN_1400af370(undefined8 *param_1)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  plVar4 = (longlong *)param_1[1];
  *param_1 = 0;
  param_1[1] = 0;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar4 + 1;
    lVar5 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar2 = (int *)((longlong)plVar4 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  *(undefined2 *)(param_1 + 2) = 0;
  *(undefined1 *)((longlong)param_1 + 0x12) = 0;
  *(undefined8 *)((longlong)param_1 + 0x14) = 0;
  return;
}


