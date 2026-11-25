=== FUN_14001b080 14001b080

undefined8 FUN_14001b080(longlong param_1,longlong param_2,int *param_3)

{
  int iVar1;
  uint uVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  
  iVar3 = *(int *)(param_2 + 0x20);
  iVar5 = 400;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
    iVar5 = 800;
  }
  if (iVar3 < (int)(iVar5 + 0x108U)) {
    iVar4 = iVar5;
    if (iVar3 < iVar5) {
      iVar4 = iVar3;
    }
    if (iVar4 + -0x80 < 0x65) {
      iVar5 = 100;
    }
    else {
      if (iVar3 < iVar5) {
        iVar5 = iVar3;
      }
      iVar5 = iVar5 + -0x80;
    }
    iVar4 = iVar3 / 2 - iVar5 / 2;
    param_3[4] = iVar4;
    param_3[6] = iVar4 + iVar5;
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
      param_3[2] = (iVar4 + iVar5) - iVar5 / 3;
      *param_3 = iVar5 / 3 + iVar4;
      goto LAB_14001b18f;
    }
  }
  else {
    iVar4 = (iVar3 / 2 - (iVar5 + 0x108U >> 1)) + 0x148;
    param_3[4] = iVar4;
    iVar3 = (iVar5 - 0x80U) + iVar4;
    param_3[6] = iVar3;
    if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0xc) != '\0') {
      uVar2 = (iVar5 - 0x80U) / 3;
      param_3[2] = iVar3 - uVar2;
      *param_3 = uVar2 + iVar4;
      goto LAB_14001b18f;
    }
  }
  *(undefined8 *)param_3 = *(undefined8 *)(param_3 + 4);
  *(undefined8 *)(param_3 + 2) = *(undefined8 *)(param_3 + 6);
LAB_14001b18f:
  param_3[1] = 0;
  param_3[5] = 0;
  iVar5 = 0xa0;
  iVar3 = *(int *)(param_2 + 0x24);
  param_3[8] = iVar4 + -0x148;
  param_3[10] = iVar4 + -0x58;
  param_3[3] = iVar3;
  param_3[7] = iVar3;
  param_3[9] = 0;
  param_3[0xb] = iVar3;
  if ((*(longlong *)(param_1 + 8) == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    iVar4 = 1;
  }
  else {
    iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x48);
    if (iVar1 == 1) {
      iVar4 = 2;
    }
    else if (iVar1 == 2) {
      iVar4 = 3;
    }
    else if (iVar1 == 3) {
      iVar4 = 4;
    }
    else if (iVar1 == 4) {
      iVar4 = 5;
    }
    else if (iVar1 == 5) {
      iVar4 = 10;
    }
    else if (iVar1 == 6) {
      iVar4 = 0x14;
    }
    else if (iVar1 == 7) {
      iVar4 = 0x28;
    }
    else if (iVar1 == 8) {
      iVar4 = 0x50;
    }
    else {
      iVar4 = 1;
      if (8 < iVar1) {
        iVar4 = 0xa0;
      }
    }
  }
  iVar4 = (iVar3 * 10) / iVar4;
  param_3[0xe] = iVar4;
  if (iVar4 < 10) {
    param_3[0xe] = 10;
    iVar4 = 10;
  }
  iVar3 = *(int *)(param_2 + 0x40);
  if (*(int *)(param_2 + 0x40) < 1) {
    iVar3 = 0;
  }
  if ((*(longlong *)(param_1 + 8) == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    iVar5 = 0x1e0;
  }
  else {
    iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x48);
    if (iVar1 == 1) {
      iVar5 = 0xf0;
    }
    else if (iVar1 != 2) {
      if (iVar1 == 3) {
        iVar5 = 0x78;
      }
      else if (iVar1 == 4) {
        iVar5 = 0x60;
      }
      else if (iVar1 == 5) {
        iVar5 = 0x30;
      }
      else if (iVar1 == 6) {
        iVar5 = 0x18;
      }
      else if (iVar1 == 7) {
        iVar5 = 0xc;
      }
      else if (iVar1 == 8) {
        iVar5 = 6;
      }
      else {
        iVar5 = 0x1e0;
        if (8 < iVar1) {
          iVar5 = 3;
        }
      }
    }
  }
  param_3[0xc] = iVar3 - iVar5;
  iVar4 = (iVar3 - iVar5) + iVar4;
  param_3[0xd] = iVar4;
  return CONCAT71((uint7)(uint3)((uint)iVar4 >> 8),1);
}


=== FUN_14001b320 14001b320

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

LPRECT FUN_14001b320(longlong param_1,LPRECT param_2,longlong param_3)

{
  int iVar1;
  longlong lVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  int iVar8;
  double dVar9;
  double dVar10;
  
  param_2->left = 0;
  param_2->top = 0;
  param_2->right = 0;
  param_2->bottom = 0;
  param_2[1].left = 0;
  param_2[1].top = 0;
  param_2[1].right = 0;
  param_2[1].bottom = 0;
  param_2[2].left = 0;
  param_2[2].top = 0;
  param_2[2].right = 0;
  param_2[2].bottom = 0;
  param_2[3].left = 0;
  param_2[3].top = 0;
  param_2[3].right = 0;
  param_2[3].bottom = 0;
  param_2[4].left = 0;
  param_2[4].top = 0;
  param_2[4].right = 0;
  param_2[4].bottom = 0;
  param_2[5].left = 0;
  param_2[5].top = 0;
  param_2[5].right = 0;
  iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x20);
  SetRect(param_2,iVar1 + -0x12,0,iVar1,0x10);
  iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x24);
  iVar5 = *(int *)(*(longlong *)(param_1 + 8) + 0x20);
  SetRect(param_2 + 3,iVar5 + -0x12,iVar1 + -0x10,iVar5,iVar1);
  iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x20);
  SetRect(param_2 + 2,iVar1 + -0x12,param_2->bottom + 4,iVar1,param_2[3].top + -4);
  iVar1 = *(int *)(*(longlong *)(param_1 + 8) + 0x20);
  SetRect(param_2 + 4,iVar1 + -0x12,0,iVar1,*(int *)(*(longlong *)(param_1 + 8) + 0x24));
  iVar1 = *(int *)(param_3 + 0x38);
  lVar2 = *(longlong *)(param_1 + 8);
  dVar10 = (double)iVar1 * _DAT_140398688;
  dVar9 = (double)*(int *)(lVar2 + 0x44);
  if ((double)*(int *)(lVar2 + 0x44) <= dVar10) {
    dVar9 = dVar10;
  }
  iVar5 = (int)((double)iVar1 + dVar9);
  if ((lVar2 == 0) || (*(longlong *)(param_1 + 0x20) == 0)) {
    iVar6 = -0x1e0;
  }
  else {
    iVar3 = *(int *)(lVar2 + 0x48);
    if (iVar3 == 1) {
      iVar6 = -0xf0;
    }
    else if (iVar3 == 2) {
      iVar6 = -0xa0;
    }
    else if (iVar3 == 3) {
      iVar6 = -0x78;
    }
    else if (iVar3 == 4) {
      iVar6 = -0x60;
    }
    else if (iVar3 == 5) {
      iVar6 = -0x30;
    }
    else if (iVar3 == 6) {
      iVar6 = -0x18;
    }
    else if (iVar3 == 7) {
      iVar6 = -0xc;
    }
    else if (iVar3 == 8) {
      iVar6 = -6;
    }
    else {
      iVar6 = -0x1e0;
      if (8 < iVar3) {
        iVar6 = -3;
      }
    }
  }
  iVar8 = param_2[2].bottom - param_2[2].top;
  iVar7 = ((iVar6 - *(int *)(param_3 + 0x30)) - iVar1) + iVar5;
  iVar3 = (iVar8 * iVar1) / iVar5;
  iVar6 = 0xf;
  if (0xf < iVar3) {
    iVar6 = iVar3;
  }
  iVar4 = (param_2[2].right + param_2[2].left) / 2;
  iVar3 = ((iVar8 - iVar6) * iVar7) / (iVar5 - iVar1) + param_2[2].top;
  SetRect(param_2 + 1,iVar4 + -5,iVar3,iVar4 + 5,iVar3 + iVar6);
  param_2[5].left = iVar5;
  param_2[5].top = iVar1;
  param_2[5].right = iVar7;
  return param_2;
}


=== FUN_14001f8b0 14001f8b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_14001f8b0(undefined8 param_1,undefined8 param_2,undefined1 *param_3,int param_4,int param_5)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined1 auStack_b8 [32];
  int local_98;
  int local_94;
  int local_90;
  int local_8c;
  int local_88;
  int local_84;
  int local_7c;
  int local_78;
  int local_74;
  int local_70;
  int local_6c;
  int local_68;
  int local_64;
  int local_60;
  int local_5c;
  int local_58;
  int local_54;
  int local_50;
  int local_4c;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_b8;
  FUN_14001b320(param_1,&local_98,param_2);
  if ((((local_98 <= param_4) && (param_4 < local_90)) && (local_94 <= param_5)) &&
     (param_5 < local_8c)) {
    *param_3 = 1;
    plVar4 = *(longlong **)(param_3 + 0x58);
    *(undefined8 *)(param_3 + 0x50) = 0;
    *(undefined8 *)(param_3 + 0x58) = 0;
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
    *(int *)(param_3 + 0x44) = param_5 - local_94;
    *(undefined4 *)(param_3 + 0x48) = 0x14;
    *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
    *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
    *(int *)(param_3 + 0x40) = param_4 - local_98;
    return 1;
  }
  if (((local_68 <= param_4) && (param_4 < local_60)) &&
     ((local_64 <= param_5 && (param_5 < local_5c)))) {
    *param_3 = 1;
    plVar4 = *(longlong **)(param_3 + 0x58);
    *(undefined8 *)(param_3 + 0x50) = 0;
    *(undefined8 *)(param_3 + 0x58) = 0;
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
    *(int *)(param_3 + 0x44) = param_5 - local_64;
    *(undefined4 *)(param_3 + 0x48) = 0x15;
    *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
    *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
    *(int *)(param_3 + 0x40) = param_4 - local_68;
    return 1;
  }
  if (local_78 <= param_4) {
    if (((param_4 < local_70) && (local_84 <= param_5)) && (param_5 < local_7c)) {
      *param_3 = 1;
      plVar4 = *(longlong **)(param_3 + 0x58);
      *(undefined8 *)(param_3 + 0x50) = 0;
      *(undefined8 *)(param_3 + 0x58) = 0;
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
      *(undefined4 *)(param_3 + 0x48) = 0x11;
      *(int *)(param_3 + 0x44) = param_5 - local_84;
      *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
      *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
      *(int *)(param_3 + 0x40) = param_4 - local_88;
      return 1;
    }
    if (local_78 <= param_4) {
      if (((param_4 < local_70) && (local_74 <= param_5)) && (param_5 < local_84)) {
        *param_3 = 1;
        plVar4 = *(longlong **)(param_3 + 0x58);
        *(undefined8 *)(param_3 + 0x50) = 0;
        *(undefined8 *)(param_3 + 0x58) = 0;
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
        *(undefined4 *)(param_3 + 0x48) = 0x12;
        goto LAB_14001faf2;
      }
      if (((local_78 <= param_4) && (param_4 < local_70)) &&
         ((local_7c <= param_5 && (param_5 < local_6c)))) {
        *param_3 = 1;
        plVar4 = *(longlong **)(param_3 + 0x58);
        *(undefined8 *)(param_3 + 0x50) = 0;
        *(undefined8 *)(param_3 + 0x58) = 0;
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
        *(undefined4 *)(param_3 + 0x48) = 0x13;
        goto LAB_14001faf2;
      }
    }
  }
  if (((param_4 < local_58) || (local_50 <= param_4)) ||
     ((param_5 < local_54 || (local_4c <= param_5)))) {
    return 0;
  }
  plVar4 = *(longlong **)(param_3 + 0x58);
  *param_3 = 1;
  *(undefined8 *)(param_3 + 0x50) = 0;
  *(undefined8 *)(param_3 + 0x58) = 0;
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
  *(undefined4 *)(param_3 + 0x48) = 0x10;
  local_78 = local_58;
  local_74 = local_54;
LAB_14001faf2:
  *(int *)(param_3 + 0x40) = param_4 - local_78;
  *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
  *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
  *(int *)(param_3 + 0x44) = param_5 - local_74;
  return 1;
}


=== FUN_1400dd3a0 1400dd3a0

void FUN_1400dd3a0(longlong param_1)

{
  int iVar1;
  char cVar2;
  undefined8 local_48;
  undefined8 uStack_40;
  undefined8 local_38;
  undefined8 uStack_30;
  undefined8 local_28;
  undefined8 uStack_20;
  undefined8 local_18;
  int local_10;
  
  local_18 = 0;
  local_10 = 0;
  local_48 = 0;
  uStack_40 = 0;
  local_38 = 0;
  uStack_30 = 0;
  local_28 = 0;
  uStack_20 = 0;
  if ((*(longlong *)(param_1 + 0x110) != 0) && (*(longlong *)(param_1 + 0x128) != 0)) {
    cVar2 = FUN_14001b080(param_1 + 0x108,*(longlong *)(param_1 + 0x110),&local_48);
    if (cVar2 != '\0') {
      iVar1 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x44);
      if (iVar1 - local_10 / 2 <= (int)local_18) {
        *(int *)(*(longlong *)(param_1 + 0xf8) + 0x44) = iVar1 + 0x5a00;
      }
    }
  }
  return;
}


