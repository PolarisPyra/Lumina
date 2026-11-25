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


=== FUN_14001fc10 14001fc10

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_14001fc10(longlong param_1,undefined8 *param_2,undefined1 *param_3,int param_4,
                       int param_5)

{
  longlong *plVar1;
  int *piVar2;
  longlong lVar3;
  longlong lVar4;
  longlong *plVar5;
  bool bVar6;
  undefined8 uVar7;
  char cVar8;
  BOOL BVar9;
  int iVar10;
  undefined4 extraout_var;
  longlong lVar11;
  int iVar12;
  int iVar13;
  int iVar14;
  int iVar15;
  int iVar16;
  undefined1 auStackY_e8 [32];
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined4 local_70;
  tagRECT local_68;
  RECT local_58;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStackY_e8;
  lVar3 = *(longlong *)(param_1 + 8);
  lVar11 = *(longlong *)(lVar3 + 0xf0);
  lVar4 = *(longlong *)(lVar3 + 0xf8);
  if (lVar11 == lVar4) goto LAB_14002008c;
  iVar12 = 0;
  local_78 = 0;
  local_70 = 0;
  local_a8 = 0;
  uStack_a0 = 0;
  local_98 = 0;
  uStack_90 = 0;
  local_88 = 0;
  uStack_80 = 0;
  local_58._0_8_ = param_1;
  if (param_2 == (undefined8 *)0x0) {
    if (((lVar3 != 0) && (*(longlong *)(param_1 + 0x20) != 0)) &&
       (cVar8 = FUN_14001b080(0,lVar3,&local_a8), cVar8 != '\0')) goto LAB_14001fcd3;
    iVar13 = 0;
    iVar14 = 0;
    iVar16 = 0;
  }
  else {
    local_a8 = *param_2;
    uStack_a0 = param_2[1];
    local_98 = param_2[2];
    uStack_90 = param_2[3];
    local_88 = param_2[4];
    uStack_80 = param_2[5];
    local_78 = param_2[6];
    local_70 = *(undefined4 *)(param_2 + 7);
LAB_14001fcd3:
    uVar7 = local_58._0_8_;
    iVar12 = -0x80000000;
    iVar14 = 0x7fffffff;
    iVar15 = -0x80000000;
    iVar16 = -0x80000000;
    iVar13 = 0x7fffffff;
    do {
      FUN_14000f570(uVar7,&local_58,lVar11,&local_a8);
      BVar9 = IsRectEmpty(&local_58);
      if (BVar9 == 0) {
        if (local_58.left < iVar13) {
          iVar13 = local_58.left;
        }
        if (local_58.top < iVar14) {
          iVar14 = local_58.top;
        }
        bVar6 = iVar16 < local_58.right;
        iVar16 = iVar15;
        if (bVar6) {
          iVar16 = local_58.right;
        }
        iVar15 = iVar16;
        if (iVar12 < local_58.bottom) {
          iVar12 = local_58.bottom;
        }
      }
      lVar11 = lVar11 + 0x10;
    } while (lVar11 != lVar4);
  }
  iVar10 = (iVar16 + iVar13) / 2;
  local_68.left = 0;
  local_68.top = 0;
  local_68.right = 0;
  local_68.bottom = 0;
  iVar15 = iVar10 + 4;
  iVar10 = iVar10 + -4;
  local_58.left = iVar10;
  SetRect(&local_68,iVar10,iVar14 + -4,iVar15,iVar14 + 4);
  if (((local_68.left <= param_4) && (param_4 < local_68.right)) &&
     ((local_68.top <= param_5 && (param_5 < local_68.bottom)))) {
    *param_3 = 1;
    plVar5 = *(longlong **)(param_3 + 0x58);
    *(undefined8 *)(param_3 + 0x50) = 0;
    *(undefined8 *)(param_3 + 0x58) = 0;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar5 + 1;
      lVar3 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar12 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar12 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
    *(undefined4 *)(param_3 + 0x48) = 7;
    *(int *)(param_3 + 0x40) = param_4 - local_68.left;
    *(float *)(param_3 + 0x38) =
         ((float)param_4 - (float)local_68.left) / ((float)local_68.right - (float)local_68.left);
    *(int *)(param_3 + 0x44) = param_5 - local_68.right;
    *(float *)(param_3 + 0x3c) =
         ((float)param_5 - (float)local_68.top) / ((float)local_68.bottom - (float)local_68.top);
    return CONCAT71((uint7)(uint3)((uint)local_68.right >> 8),1);
  }
  BVar9 = SetRect(&local_68,local_58.left,iVar12 + -4,iVar15,iVar12 + 4);
  param_2 = (undefined8 *)CONCAT44(extraout_var,BVar9);
  if (local_68.left <= param_4) {
    param_2 = (undefined8 *)(ulonglong)(uint)local_68.right;
    if (((param_4 < local_68.right) && (local_68.top <= param_5)) && (param_5 < local_68.bottom)) {
      *param_3 = 1;
      plVar5 = *(longlong **)(param_3 + 0x58);
      *(undefined8 *)(param_3 + 0x50) = 0;
      *(undefined8 *)(param_3 + 0x58) = 0;
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar5 + 1;
        lVar3 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar2 = (int *)((longlong)plVar5 + 0xc);
          iVar12 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar12 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
        param_2 = (undefined8 *)(ulonglong)(uint)local_68.right;
      }
      *(undefined4 *)(param_3 + 0x48) = 8;
      *(int *)(param_3 + 0x40) = param_4 - local_68.left;
      *(float *)(param_3 + 0x38) =
           ((float)param_4 - (float)local_68.left) / ((float)(int)param_2 - (float)local_68.left);
      *(int *)(param_3 + 0x44) = param_5 - (int)param_2;
      *(float *)(param_3 + 0x3c) =
           ((float)param_5 - (float)local_68.top) / ((float)local_68.bottom - (float)local_68.top);
      return CONCAT71((int7)((ulonglong)param_2 >> 8),1);
    }
  }
  if ((((iVar13 <= param_4) && (param_4 < iVar16)) && (iVar14 <= param_5)) && (param_5 < iVar12)) {
    plVar5 = *(longlong **)(param_3 + 0x58);
    *param_3 = 1;
    *(undefined8 *)(param_3 + 0x50) = 0;
    *(undefined8 *)(param_3 + 0x58) = 0;
    if (plVar5 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar5 + 1;
      lVar3 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar3 == 1) {
        (**(code **)*plVar5)(plVar5);
        LOCK();
        piVar2 = (int *)((longlong)plVar5 + 0xc);
        iVar15 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar15 == 1) {
          (**(code **)(*plVar5 + 8))(plVar5);
        }
      }
    }
    *(undefined4 *)(param_3 + 0x48) = 6;
    *(int *)(param_3 + 0x40) = param_4 - iVar13;
    *(float *)(param_3 + 0x38) = ((float)param_4 - (float)iVar13) / ((float)iVar16 - (float)iVar13);
    *(int *)(param_3 + 0x44) = param_5 - iVar16;
    *(float *)(param_3 + 0x3c) = ((float)param_5 - (float)iVar14) / ((float)iVar12 - (float)iVar14);
    return CONCAT71((uint7)(uint3)((uint)iVar16 >> 8),1);
  }
LAB_14002008c:
  return (ulonglong)param_2 & 0xffffffffffffff00;
}


=== FUN_14001e2d0 14001e2d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_14001e2d0(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong *param_6)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  undefined1 *puVar8;
  char cVar9;
  int iVar10;
  longlong *plVar11;
  longlong lVar12;
  longlong *plVar13;
  double dVar14;
  float fVar15;
  double dVar16;
  undefined1 auStack_c8 [32];
  int local_a8;
  longlong *local_a0;
  int local_98;
  undefined1 *local_90;
  longlong *local_88;
  longlong local_80;
  longlong *local_78;
  longlong *plStack_70;
  ulonglong local_68;
  
  dVar14 = DAT_140398678;
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  local_88 = (longlong *)(param_1 + 0x20);
  if (param_6 == (longlong *)0x0) {
    plVar11 = (longlong *)(*(longlong *)(*local_88 + 0x180) + 0x328);
  }
  else {
    plVar11 = param_6;
  }
  lVar12 = plVar11[1];
  local_98 = param_4;
  local_90 = param_3;
  local_80 = param_1;
  do {
    plVar11 = param_6;
    if (param_6 == (longlong *)0x0) {
      plVar11 = (longlong *)(*(longlong *)(*local_88 + 0x180) + 0x328);
    }
    if (lVar12 == *plVar11) {
      return 0;
    }
    if (*(longlong *)(lVar12 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar12 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar11 = *(longlong **)(lVar12 + -0x10);
    plVar4 = *(longlong **)(lVar12 + -8);
    local_78 = plVar11;
    plStack_70 = plVar4;
    if ((*(int *)((longlong)plVar11 + 0x24) != 8) || ((int)plVar11[5] != 1)) {
      local_a0 = plVar11 + 0xb;
      local_a8 = param_5;
      cVar9 = FUN_14001e2d0(local_80,param_2,local_90,param_4);
      if (cVar9 != '\0') {
LAB_14001e75f:
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar11 = plVar4 + 1;
          lVar12 = *plVar11;
          *(int *)plVar11 = (int)*plVar11 + -1;
          UNLOCK();
          if ((int)lVar12 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar10 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar10 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        return 1;
      }
    }
    if ((((*(int *)((longlong)plVar11 + 0x24) == 8) && ((int)plVar11[5] == 1)) &&
        (*(int *)((longlong)plVar11 + 0x4c) <= param_2[0xd])) &&
       (param_2[0xc] <= *(int *)(*(longlong *)(plVar11[0xc] + -0x10) + 0x4c))) {
      iVar10 = *(int *)((longlong)plVar11 + 0x4c) - param_2[0xc];
      dVar16 = (double)iVar10 / (double)param_2[0xe];
      FUN_1402a8ee4(iVar10,(dVar14 - dVar16) * (double)param_2[3] + (double)param_2[1] * dVar16);
      plVar13 = (longlong *)plVar11[0xb];
      plVar11 = (longlong *)plVar11[0xc];
      local_78 = plVar11;
      if (plVar13 != plVar11) {
        do {
          if (plVar13[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar13[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar5 = *plVar13;
          plVar6 = (longlong *)plVar13[1];
          iVar10 = *(int *)(lVar5 + 0x4c);
          iVar3 = param_2[0xc];
          if ((iVar3 <= iVar10) && (iVar10 <= param_2[0xd])) {
            dVar16 = (double)(iVar10 - iVar3) / (double)param_2[0xe];
            dVar16 = (double)FUN_1402a8ee4(iVar3,(dVar14 - dVar16) * (double)param_2[3] +
                                                 (double)param_2[1] * dVar16);
            puVar8 = local_90;
            iVar10 = (int)dVar16;
            if ((((float)*(int *)(lVar5 + 0x38) <= *(float *)(local_90 + 0x10)) &&
                ((*(float *)(local_90 + 0x10) <=
                  (float)(*(int *)(lVar5 + 0x38) + *(int *)(lVar5 + 0x3c)) &&
                 (iVar10 + -4 <= param_5)))) && (param_5 <= iVar10 + 4)) {
              *local_90 = 1;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                UNLOCK();
              }
              *(longlong *)(local_90 + 0x50) = lVar5;
              plVar11 = *(longlong **)(local_90 + 0x58);
              *(longlong **)(local_90 + 0x58) = plVar6;
              if (plVar11 != (longlong *)0x0) {
                LOCK();
                plVar13 = plVar11 + 1;
                lVar12 = *plVar13;
                *(int *)plVar13 = (int)*plVar13 + -1;
                UNLOCK();
                if ((int)lVar12 == 1) {
                  (**(code **)*plVar11)(plVar11);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar3 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar3 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
              iVar7 = local_98;
              *(undefined4 *)(puVar8 + 0x48) = 1;
              iVar3 = *(int *)(lVar5 + 0x38);
              *(float *)(puVar8 + 0x38) =
                   ((((float)local_98 - (float)*param_2) / ((float)param_2[2] - (float)*param_2)) *
                    DAT_140398780 - (float)iVar3) /
                   ((float)(*(int *)(lVar5 + 0x3c) + iVar3) - (float)iVar3);
              *(undefined4 *)(puVar8 + 0x3c) = 0x3f000000;
              fVar15 = (float)*(int *)(lVar5 + 0x38) * DAT_1403985ec;
              dVar14 = (double)FUN_1402a8ee4(iVar3,fVar15,(double)*param_2,(double)fVar15);
              *(int *)(puVar8 + 0x40) = iVar7 - (int)dVar14;
              *(int *)(puVar8 + 0x44) = param_5 - iVar10;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                plVar11 = plVar6 + 1;
                lVar12 = *plVar11;
                *(int *)plVar11 = (int)*plVar11 + -1;
                UNLOCK();
                if ((int)lVar12 == 1) {
                  (**(code **)*plVar6)(plVar6);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar6 + 0xc);
                  iVar10 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar10 == 1) {
                    (**(code **)(*plVar6 + 8))(plVar6);
                  }
                }
              }
              goto LAB_14001e75f;
            }
            plVar11 = local_78;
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
              iVar10 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar10 == 1) {
                (**(code **)(*plVar6 + 8))(plVar6);
              }
            }
          }
          plVar13 = plVar13 + 2;
        } while (plVar13 != plVar11);
      }
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar11 = plVar4 + 1;
        lVar5 = *plVar11;
        *(int *)plVar11 = (int)*plVar11 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar1 = (int *)((longlong)plVar4 + 0xc);
          iVar10 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar10 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
      param_4 = local_98;
    }
    else if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar11 = plVar4 + 1;
      lVar5 = *plVar11;
      *(int *)plVar11 = (int)*plVar11 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar10 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar10 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    lVar12 = lVar12 + -0x10;
  } while( true );
}


=== FUN_14001d400 14001d400

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_14001d400(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong *param_6)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  float fVar7;
  double dVar8;
  float fVar9;
  char cVar10;
  longlong *plVar11;
  longlong lVar12;
  int iVar13;
  float fVar14;
  double dVar15;
  double dVar16;
  undefined1 auStack_f8 [32];
  int local_d8;
  longlong local_d0;
  undefined1 *local_c8;
  longlong *local_c0;
  longlong local_b8;
  longlong local_b0;
  longlong *plStack_a8;
  ulonglong local_a0;
  
  fVar9 = DAT_14039875c;
  dVar8 = DAT_140398678;
  fVar7 = DAT_14039860c;
  fVar14 = DAT_1403985ec;
  local_a0 = DAT_1403f19c0 ^ (ulonglong)auStack_f8;
  local_c0 = (longlong *)(param_1 + 0x20);
  if (param_6 == (longlong *)0x0) {
    plVar11 = (longlong *)(*(longlong *)(*local_c0 + 0x180) + 0x328);
  }
  else {
    plVar11 = param_6;
  }
  lVar12 = plVar11[1];
  local_c8 = param_3;
  local_b8 = param_1;
  do {
    plVar11 = param_6;
    if (param_6 == (longlong *)0x0) {
      plVar11 = (longlong *)(*(longlong *)(*local_c0 + 0x180) + 0x328);
    }
    if (lVar12 == *plVar11) {
      return 0;
    }
    if (*(longlong *)(lVar12 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar12 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    lVar5 = *(longlong *)(lVar12 + -0x10);
    plVar11 = *(longlong **)(lVar12 + -8);
    local_b0 = lVar5;
    plStack_a8 = plVar11;
    if ((*(int *)(lVar5 + 0x24) != 8) || (*(int *)(lVar5 + 0x28) != 1)) {
      local_d0 = lVar5 + 0x58;
      local_d8 = param_5;
      cVar10 = FUN_14001d400(local_b8,param_2,local_c8,param_4);
      if (cVar10 != '\0') goto LAB_14001d767;
    }
    if (((*(int *)(lVar5 + 0x24) == 8) && (*(int *)(lVar5 + 0x28) == 1)) &&
       (*(int *)(lVar5 + 0x4c) <= param_2[0xd])) {
      iVar3 = *(int *)(*(longlong *)(*(longlong *)(lVar5 + 0x60) + -0x10) + 0x4c);
      iVar4 = param_2[0xc];
      if (iVar4 <= iVar3) {
        dVar15 = (double)(((float)*(int *)(lVar5 + 0x3c) * fVar7 + (float)*(int *)(lVar5 + 0x38)) *
                         fVar14);
        iVar13 = (int)((dVar8 - dVar15) * (double)*param_2 + (double)param_2[2] * dVar15);
        dVar16 = (double)((float)(*(int *)(lVar5 + 0x4c) - iVar4) / (float)param_2[0xe]);
        dVar15 = (double)((float)(iVar3 - iVar4) / (float)param_2[0xe]);
        if ((((int)((dVar8 - dVar15) * (double)param_2[3] + (double)param_2[1] * dVar15) <= param_5)
            && (param_5 <=
                (int)((float)((dVar8 - dVar16) * (double)param_2[3] + (double)param_2[1] * dVar16) -
                     fVar9))) &&
           ((iVar3 = iVar13 + -10, iVar3 <= param_4 && (iVar13 = iVar13 + 10, param_4 <= iVar13))))
        {
          *local_c8 = 1;
          if (plVar11 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
            UNLOCK();
          }
          *(longlong *)(local_c8 + 0x50) = lVar5;
          plVar6 = *(longlong **)(local_c8 + 0x58);
          *(longlong **)(local_c8 + 0x58) = plVar11;
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            plVar2 = plVar6 + 1;
            lVar12 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar12 == 1) {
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
          *(undefined4 *)(local_c8 + 0x48) = 2;
          fVar14 = (float)iVar3;
          *(float *)(local_c8 + 0x38) = ((float)param_4 - fVar14) / ((float)iVar13 - fVar14);
          *(undefined4 *)(local_c8 + 0x3c) = 0x3f000000;
LAB_14001d767:
          if (plVar11 != (longlong *)0x0) {
            LOCK();
            plVar6 = plVar11 + 1;
            lVar12 = *plVar6;
            *(int *)plVar6 = (int)*plVar6 + -1;
            UNLOCK();
            if ((int)lVar12 == 1) {
              (**(code **)*plVar11)(plVar11);
              LOCK();
              piVar1 = (int *)((longlong)plVar11 + 0xc);
              iVar3 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar11 + 8))(plVar11);
              }
            }
          }
          return 1;
        }
      }
    }
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar6 = plVar11 + 1;
      lVar5 = *plVar6;
      *(int *)plVar6 = (int)*plVar6 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar1 = (int *)((longlong)plVar11 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
    lVar12 = lVar12 + -0x10;
  } while( true );
}


=== FUN_14001ef70 14001ef70

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14001ef70(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  longlong *plVar7;
  float fVar8;
  int iVar9;
  int iVar10;
  longlong lVar11;
  longlong lVar12;
  undefined1 *puVar13;
  longlong lVar14;
  int iVar15;
  longlong *plVar16;
  double dVar17;
  double dVar18;
  undefined1 auStack_d8 [32];
  int local_b8;
  int local_b4;
  int local_b0;
  longlong local_a8;
  undefined1 *local_a0;
  longlong *local_98;
  longlong local_90;
  longlong local_88;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_70;
  ulonglong local_68;
  
  fVar8 = DAT_1403987f0;
  dVar17 = DAT_140398678;
  local_68 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  lVar12 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  lVar11 = *(longlong *)(lVar12 + 0x330);
  local_b8 = param_4;
  local_a0 = param_3;
  local_88 = param_1;
  if (lVar11 != *(longlong *)(lVar12 + 0x328)) {
    do {
      lVar12 = lVar11 + -0x10;
      if (*(longlong *)(lVar11 + -8) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar11 + -8) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      lVar14 = *(longlong *)(lVar11 + -0x10);
      plVar6 = *(longlong **)(lVar11 + -8);
      local_90 = lVar14;
      if ((((*(int *)(lVar14 + 0x24) == 10) && (*(int *)(lVar14 + 0x28) == 1)) &&
          (*(int *)(lVar14 + 0x4c) <= param_2[0xd])) &&
         (param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(lVar14 + 0x60) + -0x10) + 0x4c))) {
        dVar18 = (double)((float)*(int *)(lVar14 + 0x40) / fVar8);
        dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[10] +
                                       (double)param_2[8] * dVar18);
        local_b0 = (int)dVar18 + -4;
        dVar18 = (double)((float)*(int *)(lVar14 + 0x40) / fVar8);
        dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[10] +
                                       (double)param_2[8] * dVar18);
        local_b4 = (int)dVar18 + 4;
        dVar18 = (double)(*(int *)(lVar14 + 0x4c) - param_2[0xc]) / (double)param_2[0xe];
        dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[3] +
                                       (double)param_2[1] * dVar18);
        iVar15 = (int)dVar18;
        if (((local_b0 <= local_b8) && (local_b8 <= local_b4)) &&
           ((iVar15 + -4 <= param_5 && (param_5 <= iVar15 + 4)))) {
          *param_3 = 1;
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
            UNLOCK();
          }
          plVar16 = *(longlong **)(param_3 + 0x58);
          *(longlong *)(param_3 + 0x50) = lVar14;
          *(longlong **)(param_3 + 0x58) = plVar6;
          if (plVar16 != (longlong *)0x0) {
            LOCK();
            plVar7 = plVar16 + 1;
            lVar12 = *plVar7;
            *(int *)plVar7 = (int)*plVar7 + -1;
            UNLOCK();
            if ((int)lVar12 == 1) {
              (**(code **)*plVar16)(plVar16);
              LOCK();
              piVar1 = (int *)((longlong)plVar16 + 0xc);
              iVar9 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar9 == 1) {
                (**(code **)(*plVar16 + 8))(plVar16);
              }
            }
          }
          *(undefined4 *)(param_3 + 0x48) = 3;
          *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
          *(int *)(param_3 + 0x40) = local_b8 - local_b0;
          *(int *)(param_3 + 0x44) = param_5 - iVar15;
          *(float *)(param_3 + 0x38) =
               ((float)local_b8 - (float)local_b0) / ((float)local_b4 - (float)local_b0);
LAB_14001f871:
          if (plVar6 != (longlong *)0x0) {
            LOCK();
            plVar16 = plVar6 + 1;
            lVar12 = *plVar16;
            *(int *)plVar16 = (int)*plVar16 + -1;
            UNLOCK();
            if ((int)lVar12 == 1) {
              (**(code **)*plVar6)(plVar6);
              LOCK();
              piVar1 = (int *)((longlong)plVar6 + 0xc);
              iVar15 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar15 == 1) {
                (**(code **)(*plVar6 + 8))(plVar6);
              }
            }
          }
          return 1;
        }
        local_70 = 0;
        local_80 = 0;
        uStack_78 = 0;
        if (plVar6 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
          UNLOCK();
        }
        local_98 = *(longlong **)(lVar14 + 0x60);
        plVar16 = *(longlong **)(lVar14 + 0x58);
        if (plVar16 != local_98) {
          do {
            if (plVar16[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar16[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            local_a8 = *plVar16;
            plVar7 = (longlong *)plVar16[1];
            dVar18 = (double)(*(int *)(local_a8 + 0x4c) - param_2[0xc]) / (double)param_2[0xe];
            dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[3] +
                                           (double)param_2[1] * dVar18);
            puVar13 = local_a0;
            iVar15 = (int)dVar18;
            if ((((float)*(int *)(local_a8 + 0x38) <= *(float *)(local_a0 + 0x10)) &&
                (*(float *)(local_a0 + 0x10) <=
                 (float)(*(int *)(local_a8 + 0x3c) + *(int *)(local_a8 + 0x38)))) &&
               ((iVar15 + -4 <= param_5 && (param_5 <= iVar15 + 4)))) {
              *local_a0 = 1;
              if (plVar7 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
                UNLOCK();
              }
              plVar16 = *(longlong **)(local_a0 + 0x58);
              *(longlong *)(local_a0 + 0x50) = local_a8;
              *(longlong **)(local_a0 + 0x58) = plVar7;
              if (plVar16 != (longlong *)0x0) {
                LOCK();
                plVar2 = plVar16 + 1;
                lVar12 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar12 == 1) {
                  (**(code **)*plVar16)(plVar16);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar16 + 0xc);
                  iVar9 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar9 == 1) {
                    (**(code **)(*plVar16 + 8))(plVar16);
                  }
                }
              }
              iVar10 = local_b8;
              *(undefined4 *)(puVar13 + 0x48) = 1;
              iVar9 = *param_2;
              iVar4 = *(int *)(local_a8 + 0x38);
              iVar5 = *(int *)(local_a8 + 0x3c);
              iVar3 = param_2[2];
              *(undefined4 *)(puVar13 + 0x3c) = 0x3f000000;
              *(float *)(puVar13 + 0x38) =
                   ((((float)local_b8 - (float)iVar9) / ((float)iVar3 - (float)iVar9)) *
                    DAT_140398780 - (float)iVar4) / ((float)(iVar5 + iVar4) - (float)iVar4);
              dVar17 = (double)FUN_1402a8ee4(iVar4,(double)param_2[2] *
                                                   (double)((float)*(int *)(local_a8 + 0x38) *
                                                           DAT_1403985ec));
              iVar9 = (int)dVar17;
LAB_14001f6d1:
              *(int *)(puVar13 + 0x40) = iVar10 - iVar9;
              *(int *)(puVar13 + 0x44) = param_5 - iVar15;
              if (plVar7 != (longlong *)0x0) {
                LOCK();
                plVar16 = plVar7 + 1;
                lVar12 = *plVar16;
                *(int *)plVar16 = (int)*plVar16 + -1;
                UNLOCK();
                if ((int)lVar12 == 1) {
                  (**(code **)*plVar7)(plVar7);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar7 + 0xc);
                  iVar15 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar15 == 1) {
                    (**(code **)(*plVar7 + 8))(plVar7);
                  }
                }
              }
              goto LAB_14001f837;
            }
            dVar18 = (double)((float)*(int *)(local_a8 + 0x40) / fVar8);
            dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[10] +
                                           (double)param_2[8] * dVar18);
            local_b4 = (int)dVar18 + -4;
            dVar18 = (double)((float)*(int *)(local_a8 + 0x40) / fVar8);
            dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[10] +
                                           (double)param_2[8] * dVar18);
            puVar13 = local_a0;
            local_b0 = (int)dVar18 + 4;
            if ((((local_b4 <= local_b8) && (local_b8 <= local_b0)) && (iVar15 + -4 <= param_5)) &&
               (param_5 <= iVar15 + 4)) {
              *local_a0 = 1;
              if (plVar7 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
                UNLOCK();
              }
              plVar16 = *(longlong **)(local_a0 + 0x58);
              *(longlong *)(local_a0 + 0x50) = local_a8;
              *(longlong **)(local_a0 + 0x58) = plVar7;
              if (plVar16 != (longlong *)0x0) {
                LOCK();
                plVar2 = plVar16 + 1;
                lVar12 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar12 == 1) {
                  (**(code **)*plVar16)(plVar16);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar16 + 0xc);
                  iVar9 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar9 == 1) {
                    (**(code **)(*plVar16 + 8))(plVar16);
                  }
                }
              }
              *(undefined4 *)(puVar13 + 0x48) = 3;
              *(undefined4 *)(puVar13 + 0x3c) = 0x3f000000;
              *(float *)(puVar13 + 0x38) =
                   ((float)local_b8 - (float)local_b4) / ((float)local_b0 - (float)local_b4);
              iVar10 = local_b8;
              iVar9 = local_b4;
              goto LAB_14001f6d1;
            }
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar2 = plVar7 + 1;
              lVar11 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar11 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar15 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar15 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            plVar16 = plVar16 + 2;
          } while (plVar16 != local_98);
          lVar14 = local_90;
          param_3 = local_a0;
        }
        iVar15 = *(int *)(lVar14 + 0x4c);
        if ((param_2[0xc] <= iVar15) && (iVar15 <= param_2[0xd])) {
          dVar18 = (double)(iVar15 - param_2[0xc]) / (double)param_2[0xe];
          dVar18 = (double)FUN_1402a8ee4((dVar17 - dVar18) * (double)param_2[3] +
                                         (double)param_2[1] * dVar18);
          local_b4 = (int)dVar18;
          if ((((float)*(int *)(lVar14 + 0x38) <= *(float *)(param_3 + 0x10)) &&
              ((*(float *)(param_3 + 0x10) <=
                (float)(*(int *)(lVar14 + 0x3c) + *(int *)(lVar14 + 0x38)) &&
               (local_b4 + -4 <= param_5)))) && (param_5 <= local_b4 + 4)) {
            *param_3 = 1;
            if (plVar6 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
              UNLOCK();
            }
            plVar16 = *(longlong **)(param_3 + 0x58);
            *(longlong *)(param_3 + 0x50) = lVar14;
            *(longlong **)(param_3 + 0x58) = plVar6;
            if (plVar16 != (longlong *)0x0) {
              LOCK();
              plVar7 = plVar16 + 1;
              lVar12 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar12 == 1) {
                (**(code **)*plVar16)(plVar16);
                LOCK();
                piVar1 = (int *)((longlong)plVar16 + 0xc);
                iVar15 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar15 == 1) {
                  (**(code **)(*plVar16 + 8))(plVar16);
                }
              }
            }
            iVar3 = local_b8;
            *(undefined4 *)(param_3 + 0x48) = 1;
            iVar15 = *param_2;
            iVar9 = *(int *)(lVar14 + 0x38);
            iVar4 = *(int *)(lVar14 + 0x3c);
            iVar5 = param_2[2];
            *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
            *(float *)(param_3 + 0x38) =
                 ((((float)local_b8 - (float)iVar15) / ((float)iVar5 - (float)iVar15)) *
                  DAT_140398780 - (float)iVar9) / ((float)(iVar4 + iVar9) - (float)iVar9);
            dVar17 = (double)FUN_1402a8ee4(iVar9,(double)*param_2,
                                           (double)param_2[2] *
                                           (double)((float)*(int *)(lVar14 + 0x38) * DAT_1403985ec))
            ;
            *(int *)(param_3 + 0x44) = param_5 - local_b4;
            *(int *)(param_3 + 0x40) = iVar3 - (int)dVar17;
LAB_14001f837:
            if (plVar6 != (longlong *)0x0) {
              LOCK();
              plVar16 = plVar6 + 1;
              lVar12 = *plVar16;
              *(int *)plVar16 = (int)*plVar16 + -1;
              UNLOCK();
              if ((int)lVar12 == 1) {
                (**(code **)*plVar6)(plVar6);
                LOCK();
                piVar1 = (int *)((longlong)plVar6 + 0xc);
                iVar15 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar15 == 1) {
                  (**(code **)(*plVar6 + 8))(plVar6);
                }
              }
            }
            FUN_1400201d0(&local_80);
            goto LAB_14001f871;
          }
        }
        if (plVar6 == (longlong *)0x0) {
LAB_14001f3dc:
          FUN_1400201d0(&local_80);
          goto LAB_14001f3e6;
        }
        LOCK();
        plVar16 = plVar6 + 1;
        lVar11 = *plVar16;
        *(int *)plVar16 = (int)*plVar16 + -1;
        UNLOCK();
        if ((int)lVar11 != 1) goto LAB_14001f3dc;
        (**(code **)*plVar6)(plVar6);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar15 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar15 != 1) goto LAB_14001f3dc;
        (**(code **)(*plVar6 + 8))(plVar6);
        FUN_1400201d0(&local_80);
LAB_14001f3eb:
        LOCK();
        plVar16 = plVar6 + 1;
        lVar11 = *plVar16;
        *(int *)plVar16 = (int)*plVar16 + -1;
        UNLOCK();
        if ((int)lVar11 == 1) {
          (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar1 = (int *)((longlong)plVar6 + 0xc);
          iVar15 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar15 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      else {
LAB_14001f3e6:
        if (plVar6 != (longlong *)0x0) goto LAB_14001f3eb;
      }
      lVar11 = lVar12;
    } while (lVar12 != *(longlong *)(*(longlong *)(*(longlong *)(local_88 + 0x20) + 0x180) + 0x328))
    ;
  }
  return 0;
}


=== FUN_14001e7c0 14001e7c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_14001e7c0(longlong *param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong *param_6)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined1 *puVar5;
  char cVar6;
  int iVar7;
  longlong *plVar8;
  longlong lVar9;
  int iVar10;
  longlong *plVar11;
  undefined1 *puVar12;
  double dVar13;
  float fVar14;
  double dVar15;
  undefined1 auStack_d8 [32];
  int local_b8;
  longlong *local_b0;
  int local_a8;
  int local_a4;
  int local_a0;
  undefined1 *local_98;
  longlong *local_90;
  longlong *local_88;
  longlong *local_80;
  longlong *plStack_78;
  ulonglong local_70;
  
  fVar14 = DAT_1403987f0;
  dVar13 = DAT_140398678;
  local_70 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  local_88 = param_1 + 4;
  if (param_6 == (longlong *)0x0) {
    plVar8 = (longlong *)(*(longlong *)(*local_88 + 0x180) + 0x328);
  }
  else {
    plVar8 = param_6;
  }
  lVar9 = plVar8[1];
  local_a8 = param_4;
  local_98 = param_3;
  local_90 = param_1;
  do {
    plVar8 = param_6;
    if (param_6 == (longlong *)0x0) {
      plVar8 = (longlong *)(*(longlong *)(*local_88 + 0x180) + 0x328);
    }
    if (lVar9 == *plVar8) {
      return 0;
    }
    if (*(longlong *)(lVar9 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar9 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar8 = *(longlong **)(lVar9 + -0x10);
    plVar3 = *(longlong **)(lVar9 + -8);
    local_80 = plVar8;
    plStack_78 = plVar3;
    if ((*(int *)((longlong)plVar8 + 0x24) != 9) || ((int)plVar8[5] != 1)) {
      local_b0 = plVar8 + 0xb;
      local_b8 = param_5;
      cVar6 = FUN_14001e7c0(local_90,param_2,param_3,param_4);
      if (cVar6 != '\0') goto LAB_14001ef03;
    }
    if ((((*(int *)((longlong)plVar8 + 0x24) == 9) && ((int)plVar8[5] == 1)) &&
        (*(int *)((longlong)plVar8 + 0x4c) <= param_2[0xd])) &&
       (param_2[0xc] <= *(int *)(*(longlong *)(plVar8[0xc] + -0x10) + 0x4c))) {
      dVar15 = (double)((float)(int)plVar8[8] / fVar14);
      dVar15 = (double)FUN_1402a8ee4(*(longlong *)(plVar8[0xc] + -0x10),
                                     (dVar13 - dVar15) * (double)param_2[10] +
                                     (double)param_2[8] * dVar15);
      local_a0 = (int)dVar15 + -4;
      dVar15 = (double)((float)(int)plVar8[8] / fVar14);
      dVar15 = (double)FUN_1402a8ee4((dVar13 - dVar15) * (double)param_2[10] +
                                     (double)param_2[8] * dVar15);
      local_a4 = (int)dVar15 + 4;
      dVar15 = (double)FUN_1402a8ee4();
      iVar10 = (int)dVar15;
      if (((local_a0 <= local_a8) && (local_a8 <= local_a4)) &&
         ((iVar10 + -4 <= param_5 && (param_5 <= iVar10 + 4)))) {
        *param_3 = 1;
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar3 + 1) = (int)plVar3[1] + 1;
          UNLOCK();
        }
        *(longlong **)(param_3 + 0x50) = plVar8;
        plVar8 = *(longlong **)(param_3 + 0x58);
        *(longlong **)(param_3 + 0x58) = plVar3;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          plVar11 = plVar8 + 1;
          lVar9 = *plVar11;
          *(int *)plVar11 = (int)*plVar11 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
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
        *(undefined4 *)(param_3 + 0x48) = 3;
        *(float *)(param_3 + 0x38) =
             ((float)local_a8 - (float)local_a0) / ((float)local_a4 - (float)local_a0);
        *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
        *(int *)(param_3 + 0x40) = local_a8 - local_a0;
        *(int *)(param_3 + 0x44) = param_5 - iVar10;
LAB_14001ef03:
        if (plVar3 != (longlong *)0x0) {
          LOCK();
          plVar8 = plVar3 + 1;
          lVar9 = *plVar8;
          *(int *)plVar8 = (int)*plVar8 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plVar3)(plVar3);
            LOCK();
            piVar1 = (int *)((longlong)plVar3 + 0xc);
            iVar10 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar10 == 1) {
              (**(code **)(*plVar3 + 8))(plVar3);
            }
          }
        }
        return 1;
      }
      plVar11 = (longlong *)plVar8[0xb];
      local_80 = (longlong *)plVar8[0xc];
      if (plVar11 != local_80) {
        do {
          if (plVar11[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar11[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar4 = *plVar11;
          plVar8 = (longlong *)plVar11[1];
          iVar10 = *(int *)(lVar4 + 0x4c);
          iVar7 = param_2[0xc];
          if ((iVar7 <= iVar10) && (iVar10 <= param_2[0xd])) {
            dVar15 = (double)(iVar10 - iVar7) / (double)param_2[0xe];
            dVar15 = (double)FUN_1402a8ee4(iVar7,(dVar13 - dVar15) * (double)param_2[3] +
                                                 (double)param_2[1] * dVar15);
            puVar5 = local_98;
            iVar10 = (int)dVar15;
            if ((*(float *)(local_98 + 0x10) < (float)*(int *)(lVar4 + 0x38)) ||
               ((((float)(*(int *)(lVar4 + 0x3c) + *(int *)(lVar4 + 0x38)) <
                  *(float *)(local_98 + 0x10) || (param_5 < iVar10 + -4)) || (iVar10 + 4 < param_5))
               )) {
              dVar15 = (double)((float)*(int *)(lVar4 + 0x40) / fVar14);
              dVar15 = (double)FUN_1402a8ee4((dVar13 - dVar15) * (double)param_2[10] +
                                             (double)param_2[8] * dVar15);
              local_a4 = (int)dVar15 + -4;
              dVar15 = (double)((float)*(int *)(lVar4 + 0x40) / fVar14);
              dVar15 = (double)FUN_1402a8ee4((dVar13 - dVar15) * (double)param_2[10] +
                                             (double)param_2[8] * dVar15);
              puVar12 = local_98;
              local_a0 = (int)dVar15 + 4;
              if ((((local_a8 < local_a4) || (local_a0 < local_a8)) || (param_5 < iVar10 + -4)) ||
                 (iVar10 + 4 < param_5)) goto LAB_14001eb8d;
              *local_98 = 1;
              if (plVar8 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
                UNLOCK();
              }
              *(longlong *)(local_98 + 0x50) = lVar4;
              plVar11 = *(longlong **)(local_98 + 0x58);
              *(longlong **)(local_98 + 0x58) = plVar8;
              if (plVar11 != (longlong *)0x0) {
                LOCK();
                plVar2 = plVar11 + 1;
                lVar9 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar9 == 1) {
                  (**(code **)*plVar11)(plVar11);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar11 + 0xc);
                  iVar7 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar7 == 1) {
                    (**(code **)(*plVar11 + 8))(plVar11);
                  }
                }
              }
              *(undefined4 *)(puVar12 + 0x48) = 3;
              *(float *)(puVar12 + 0x38) =
                   ((float)local_a8 - (float)local_a4) / ((float)local_a0 - (float)local_a4);
              *(undefined4 *)(puVar12 + 0x3c) = 0x3f000000;
              iVar7 = local_a4;
            }
            else {
              *local_98 = 1;
              if (plVar8 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
                UNLOCK();
              }
              *(longlong *)(local_98 + 0x50) = lVar4;
              local_90 = *(longlong **)(local_98 + 0x58);
              *(longlong **)(local_98 + 0x58) = plVar8;
              if (local_90 != (longlong *)0x0) {
                LOCK();
                plVar11 = local_90 + 1;
                lVar9 = *plVar11;
                *(int *)plVar11 = (int)*plVar11 + -1;
                UNLOCK();
                if ((int)lVar9 == 1) {
                  (**(code **)*local_90)();
                  LOCK();
                  piVar1 = (int *)((longlong)local_90 + 0xc);
                  iVar7 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar7 == 1) {
                    (**(code **)(*local_90 + 8))();
                  }
                }
              }
              puVar12 = local_98;
              *(undefined4 *)(puVar5 + 0x48) = 1;
              iVar7 = *(int *)(lVar4 + 0x38);
              *(float *)(local_98 + 0x38) =
                   ((((float)local_a8 - (float)*param_2) / ((float)param_2[2] - (float)*param_2)) *
                    DAT_140398780 - (float)iVar7) /
                   ((float)(*(int *)(lVar4 + 0x3c) + iVar7) - (float)iVar7);
              *(undefined4 *)(local_98 + 0x3c) = 0x3f000000;
              fVar14 = (float)*(int *)(lVar4 + 0x38) * DAT_1403985ec;
              dVar13 = (double)FUN_1402a8ee4(iVar7,fVar14,(double)*param_2,(double)fVar14);
              iVar7 = (int)dVar13;
            }
            *(int *)(puVar12 + 0x40) = local_a8 - iVar7;
            *(int *)(puVar12 + 0x44) = param_5 - iVar10;
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              plVar11 = plVar8 + 1;
              lVar9 = *plVar11;
              *(int *)plVar11 = (int)*plVar11 + -1;
              UNLOCK();
              if ((int)lVar9 == 1) {
                (**(code **)*plVar8)(plVar8);
                LOCK();
                piVar1 = (int *)((longlong)plVar8 + 0xc);
                iVar10 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar10 == 1) {
                  (**(code **)(*plVar8 + 8))(plVar8);
                }
              }
            }
            goto LAB_14001ef03;
          }
LAB_14001eb8d:
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            plVar2 = plVar8 + 1;
            lVar4 = *plVar2;
            *(int *)plVar2 = (int)*plVar2 + -1;
            UNLOCK();
            if ((int)lVar4 == 1) {
              (**(code **)*plVar8)(plVar8);
              LOCK();
              piVar1 = (int *)((longlong)plVar8 + 0xc);
              iVar10 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar10 == 1) {
                (**(code **)(*plVar8 + 8))(plVar8);
              }
            }
          }
          plVar11 = plVar11 + 2;
        } while (plVar11 != local_80);
        param_3 = local_98;
      }
      if (plVar3 != (longlong *)0x0) {
        LOCK();
        plVar8 = plVar3 + 1;
        lVar4 = *plVar8;
        *(int *)plVar8 = (int)*plVar8 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar3)(plVar3);
          LOCK();
          piVar1 = (int *)((longlong)plVar3 + 0xc);
          iVar10 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar10 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      param_4 = local_a8;
    }
    else if (plVar3 != (longlong *)0x0) {
      LOCK();
      plVar8 = plVar3 + 1;
      lVar4 = *plVar8;
      *(int *)plVar8 = (int)*plVar8 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar3)(plVar3);
        LOCK();
        piVar1 = (int *)((longlong)plVar3 + 0xc);
        iVar10 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar10 == 1) {
          (**(code **)(*plVar3 + 8))(plVar3);
        }
      }
    }
    lVar9 = lVar9 + -0x10;
  } while( true );
}


=== FUN_14001bcf0 14001bcf0

undefined8
FUN_14001bcf0(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong param_6)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  float fVar7;
  longlong lVar8;
  longlong lVar9;
  longlong *plVar10;
  int iVar11;
  int iVar12;
  double dVar13;
  double dVar14;
  
  dVar13 = DAT_140398678;
  iVar11 = 1;
  do {
    lVar8 = *(longlong *)(param_1 + 0x20);
    lVar9 = *(longlong *)(*(longlong *)(lVar8 + 0x180) + 0x330);
    if (lVar9 != *(longlong *)(*(longlong *)(lVar8 + 0x180) + 0x328)) {
      do {
        if (*(longlong *)(lVar9 + -8) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(lVar9 + -8) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar8 = *(longlong *)(lVar9 + -0x10);
        plVar10 = *(longlong **)(lVar9 + -8);
        if ((*(char *)(*(int *)(lVar8 + 0x24) + param_6) != '\0') &&
           (*(int *)(lVar8 + 0x3c) == iVar11)) {
          iVar12 = *(int *)(lVar8 + 0x4c);
          if ((param_2[0xc] <= iVar12) &&
             ((iVar12 <= param_2[0xd] && (*(int *)(lVar8 + 0x24) - 1U < 4)))) {
            dVar14 = (double)(iVar12 - param_2[0xc]) / (double)param_2[0xe];
            dVar14 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar13 - dVar14) +
                                           (double)param_2[1] * dVar14);
            iVar12 = (int)dVar14;
            if (((float)*(int *)(lVar8 + 0x38) <= *(float *)(param_3 + 0x10)) &&
               (((*(float *)(param_3 + 0x10) <=
                  (float)(*(int *)(lVar8 + 0x3c) + *(int *)(lVar8 + 0x38)) &&
                 (iVar12 + -4 <= param_5)) && (param_5 <= iVar12 + 4)))) {
              *param_3 = 1;
              if (plVar10 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
                UNLOCK();
              }
              plVar6 = *(longlong **)(param_3 + 0x58);
              *(longlong *)(param_3 + 0x50) = lVar8;
              *(longlong **)(param_3 + 0x58) = plVar10;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                plVar2 = plVar6 + 1;
                lVar9 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar9 == 1) {
                  (**(code **)*plVar6)(plVar6);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar6 + 0xc);
                  iVar11 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar11 == 1) {
                    (**(code **)(*plVar6 + 8))(plVar6);
                  }
                }
              }
              *(undefined4 *)(param_3 + 0x48) = 1;
              iVar11 = *param_2;
              iVar5 = *(int *)(lVar8 + 0x38);
              iVar3 = *(int *)(lVar8 + 0x3c);
              iVar4 = param_2[2];
              *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
              *(float *)(param_3 + 0x38) =
                   ((((float)param_4 - (float)iVar11) / ((float)iVar4 - (float)iVar11)) *
                    DAT_140398780 - (float)iVar5) / ((float)(iVar3 + iVar5) - (float)iVar5);
              dVar13 = (double)FUN_1402a8ee4(iVar5,(double)*param_2,
                                             (double)param_2[2] *
                                             (double)((float)*(int *)(lVar8 + 0x38) * DAT_1403985ec)
                                            );
              *(int *)(param_3 + 0x40) = param_4 - (int)dVar13;
              *(int *)(param_3 + 0x44) = param_5 - iVar12;
              goto LAB_14001c1ca;
            }
          }
        }
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          plVar6 = plVar10 + 1;
          lVar8 = *plVar6;
          *(int *)plVar6 = (int)*plVar6 + -1;
          UNLOCK();
          if ((int)lVar8 == 1) {
            (**(code **)*plVar10)(plVar10);
            LOCK();
            piVar1 = (int *)((longlong)plVar10 + 0xc);
            iVar12 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar12 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        lVar9 = lVar9 + -0x10;
        lVar8 = *(longlong *)(param_1 + 0x20);
      } while (lVar9 != *(longlong *)(*(longlong *)(lVar8 + 0x180) + 0x328));
    }
    fVar7 = DAT_140398780;
    iVar11 = iVar11 + 1;
    if (0x10 < iVar11) {
      lVar9 = *(longlong *)(*(longlong *)(lVar8 + 0x180) + 0x330);
      if (lVar9 != *(longlong *)(*(longlong *)(lVar8 + 0x180) + 0x328)) {
        do {
          if (*(longlong *)(lVar9 + -8) != 0) {
            LOCK();
            piVar1 = (int *)(*(longlong *)(lVar9 + -8) + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar8 = *(longlong *)(lVar9 + -0x10);
          plVar10 = *(longlong **)(lVar9 + -8);
          if ((*(char *)(*(int *)(lVar8 + 0x24) + param_6) != '\0') &&
             (*(int *)(lVar8 + 0x24) == 0xb)) {
            dVar14 = (double)(*(int *)(lVar8 + 0x4c) - param_2[0xc]) / (double)param_2[0xe];
            dVar14 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar13 - dVar14) +
                                           (double)param_2[1] * dVar14);
            iVar11 = (int)dVar14;
            if (((0.0 <= *(float *)(param_3 + 0x10)) &&
                ((*(float *)(param_3 + 0x10) <= fVar7 && (iVar11 + -4 <= param_5)))) &&
               (param_5 <= iVar11 + 4)) {
              *param_3 = 1;
              if (plVar10 != (longlong *)0x0) {
                LOCK();
                *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
                UNLOCK();
              }
              plVar6 = *(longlong **)(param_3 + 0x58);
              *(longlong *)(param_3 + 0x50) = lVar8;
              *(longlong **)(param_3 + 0x58) = plVar10;
              if (plVar6 != (longlong *)0x0) {
                LOCK();
                plVar2 = plVar6 + 1;
                lVar8 = *plVar2;
                *(int *)plVar2 = (int)*plVar2 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plVar6)(plVar6);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar6 + 0xc);
                  iVar12 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar12 == 1) {
                    (**(code **)(*plVar6 + 8))(plVar6);
                  }
                }
              }
              *(undefined4 *)(param_3 + 0x48) = 1;
              iVar12 = *param_2;
              iVar5 = param_2[2];
              *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
              *(float *)(param_3 + 0x38) =
                   ((float)param_4 - (float)iVar12) / ((float)iVar5 - (float)iVar12);
              *(int *)(param_3 + 0x40) = param_4 - *param_2;
              *(int *)(param_3 + 0x44) = param_5 - iVar11;
LAB_14001c1ca:
              if (plVar10 != (longlong *)0x0) {
                LOCK();
                plVar6 = plVar10 + 1;
                lVar8 = *plVar6;
                *(int *)plVar6 = (int)*plVar6 + -1;
                UNLOCK();
                if ((int)lVar8 == 1) {
                  (**(code **)*plVar10)(plVar10);
                  LOCK();
                  piVar1 = (int *)((longlong)plVar10 + 0xc);
                  iVar11 = *piVar1;
                  *piVar1 = *piVar1 + -1;
                  UNLOCK();
                  if (iVar11 == 1) {
                    (**(code **)(*plVar10 + 8))(plVar10);
                  }
                }
              }
              return 1;
            }
          }
          if (plVar10 != (longlong *)0x0) {
            LOCK();
            plVar6 = plVar10 + 1;
            lVar8 = *plVar6;
            *(int *)plVar6 = (int)*plVar6 + -1;
            UNLOCK();
            if ((int)lVar8 == 1) {
              (**(code **)*plVar10)(plVar10);
              LOCK();
              piVar1 = (int *)((longlong)plVar10 + 0xc);
              iVar11 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar11 == 1) {
                (**(code **)(*plVar10 + 8))(plVar10);
              }
            }
          }
          lVar9 = lVar9 + -0x10;
        } while (lVar9 != *(longlong *)
                           (*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328));
      }
      return 0;
    }
  } while( true );
}


=== FUN_14001c8c0 14001c8c0

undefined8
FUN_14001c8c0(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong param_6)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  int iVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong lVar10;
  int iVar11;
  int iVar12;
  longlong *plVar13;
  double dVar14;
  double dVar15;
  int local_60;
  
  dVar14 = DAT_140398678;
  iVar11 = 1;
  do {
    lVar9 = *(longlong *)(param_1 + 0x20);
    lVar10 = *(longlong *)(*(longlong *)(lVar9 + 0x180) + 0x330);
    if (lVar10 != *(longlong *)(*(longlong *)(lVar9 + 0x180) + 0x328)) {
      do {
        if (*(longlong *)(lVar10 + -8) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(lVar10 + -8) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar9 = *(longlong *)(lVar10 + -0x10);
        plVar6 = *(longlong **)(lVar10 + -8);
        if ((((*(char *)(*(int *)(lVar9 + 0x24) + param_6) != '\0') &&
             (*(int *)(lVar9 + 0x3c) == iVar11)) && (*(int *)(lVar9 + 0x24) - 5U < 2)) &&
           (((iVar12 = *(int *)(lVar9 + 0x4c), iVar12 <= param_2[0xd] &&
             (iVar3 = param_2[0xc],
             iVar3 <= *(int *)(*(longlong *)(*(longlong *)(lVar9 + 0x60) + -0x10) + 0x4c))) &&
            (iVar3 <= iVar12)))) {
          dVar15 = (double)(iVar12 - iVar3) / (double)param_2[0xe];
          dVar15 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar14 - dVar15) +
                                         (double)param_2[1] * dVar15);
          iVar12 = (int)dVar15;
          if ((((float)*(int *)(lVar9 + 0x38) <= *(float *)(param_3 + 0x10)) &&
              (*(float *)(param_3 + 0x10) <=
               (float)(*(int *)(lVar9 + 0x3c) + *(int *)(lVar9 + 0x38)))) &&
             ((iVar12 + -4 <= param_5 && (param_5 <= iVar12 + 4)))) {
            *param_3 = 1;
            if (plVar6 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
              UNLOCK();
            }
            plVar7 = *(longlong **)(param_3 + 0x58);
            *(longlong *)(param_3 + 0x50) = lVar9;
            *(longlong **)(param_3 + 0x58) = plVar6;
            if (plVar7 != (longlong *)0x0) {
              LOCK();
              plVar13 = plVar7 + 1;
              lVar10 = *plVar13;
              *(int *)plVar13 = (int)*plVar13 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar7)(plVar7);
                LOCK();
                piVar1 = (int *)((longlong)plVar7 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar7 + 8))(plVar7);
                }
              }
            }
            *(undefined4 *)(param_3 + 0x48) = 1;
            iVar11 = *param_2;
            iVar3 = *(int *)(lVar9 + 0x38);
            iVar4 = *(int *)(lVar9 + 0x3c);
            iVar5 = param_2[2];
            *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
            *(float *)(param_3 + 0x38) =
                 ((((float)param_4 - (float)iVar11) / ((float)iVar5 - (float)iVar11)) *
                  DAT_140398780 - (float)iVar3) / ((float)(iVar4 + iVar3) - (float)iVar3);
            dVar14 = (double)FUN_1402a8ee4(iVar3,(double)param_2[2] *
                                                 (double)((float)*(int *)(lVar9 + 0x38) *
                                                         DAT_1403985ec));
            *(int *)(param_3 + 0x40) = param_4 - (int)dVar14;
            *(int *)(param_3 + 0x44) = param_5 - iVar12;
            if (plVar6 != (longlong *)0x0) {
              LOCK();
              plVar7 = plVar6 + 1;
              lVar10 = *plVar7;
              *(int *)plVar7 = (int)*plVar7 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar6)(plVar6);
                LOCK();
                piVar1 = (int *)((longlong)plVar6 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar6 + 8))(plVar6);
                  return 1;
                }
              }
            }
            return 1;
          }
        }
        if (plVar6 != (longlong *)0x0) {
          LOCK();
          plVar7 = plVar6 + 1;
          lVar9 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plVar6)(plVar6);
            LOCK();
            piVar1 = (int *)((longlong)plVar6 + 0xc);
            iVar12 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar12 == 1) {
              (**(code **)(*plVar6 + 8))(plVar6);
            }
          }
        }
        lVar9 = *(longlong *)(param_1 + 0x20);
        lVar10 = lVar10 + -0x10;
      } while (lVar10 != *(longlong *)(*(longlong *)(lVar9 + 0x180) + 0x328));
    }
    iVar11 = iVar11 + 1;
  } while (iVar11 < 0x11);
  local_60 = 1;
  do {
    lVar10 = *(longlong *)(*(longlong *)(lVar9 + 0x180) + 0x330);
    if (lVar10 != *(longlong *)(*(longlong *)(lVar9 + 0x180) + 0x328)) {
      do {
        if (*(longlong *)(lVar10 + -8) != 0) {
          LOCK();
          piVar1 = (int *)(*(longlong *)(lVar10 + -8) + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar9 = *(longlong *)(lVar10 + -0x10);
        plVar6 = *(longlong **)(lVar10 + -8);
        if ((((*(char *)(*(int *)(lVar9 + 0x24) + param_6) != '\0') &&
             (*(int *)(lVar9 + 0x3c) == local_60)) && (*(int *)(lVar9 + 0x24) - 5U < 2)) &&
           ((*(int *)(lVar9 + 0x4c) <= param_2[0xd] &&
            (param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(lVar9 + 0x60) + -0x10) + 0x4c)))))
        {
          plVar7 = *(longlong **)(lVar9 + 0x60);
          for (plVar13 = *(longlong **)(lVar9 + 0x58); plVar13 != plVar7; plVar13 = plVar13 + 2) {
            if (plVar13[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar13[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            lVar9 = *plVar13;
            plVar8 = (longlong *)plVar13[1];
            iVar11 = *(int *)(lVar9 + 0x4c);
            if ((param_2[0xc] <= iVar11) && (iVar11 <= param_2[0xd])) {
              dVar15 = (double)(iVar11 - param_2[0xc]) / (double)param_2[0xe];
              dVar15 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar14 - dVar15) +
                                             (double)param_2[1] * dVar15);
              iVar11 = (int)dVar15;
              if (((float)*(int *)(lVar9 + 0x38) <= *(float *)(param_3 + 0x10)) &&
                 (((*(float *)(param_3 + 0x10) <=
                    (float)(*(int *)(lVar9 + 0x3c) + *(int *)(lVar9 + 0x38)) &&
                   (iVar11 + -4 <= param_5)) && (param_5 <= iVar11 + 4)))) {
                *param_3 = 1;
                if (plVar8 != (longlong *)0x0) {
                  LOCK();
                  *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
                  UNLOCK();
                }
                plVar7 = *(longlong **)(param_3 + 0x58);
                *(longlong *)(param_3 + 0x50) = lVar9;
                *(longlong **)(param_3 + 0x58) = plVar8;
                if (plVar7 != (longlong *)0x0) {
                  LOCK();
                  plVar13 = plVar7 + 1;
                  lVar10 = *plVar13;
                  *(int *)plVar13 = (int)*plVar13 + -1;
                  UNLOCK();
                  if ((int)lVar10 == 1) {
                    (**(code **)*plVar7)(plVar7);
                    LOCK();
                    piVar1 = (int *)((longlong)plVar7 + 0xc);
                    iVar12 = *piVar1;
                    *piVar1 = *piVar1 + -1;
                    UNLOCK();
                    if (iVar12 == 1) {
                      (**(code **)(*plVar7 + 8))(plVar7);
                    }
                  }
                }
                *(undefined4 *)(param_3 + 0x48) = 1;
                iVar12 = *param_2;
                iVar3 = *(int *)(lVar9 + 0x38);
                iVar4 = *(int *)(lVar9 + 0x3c);
                iVar5 = param_2[2];
                *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
                *(float *)(param_3 + 0x38) =
                     ((((float)param_4 - (float)iVar12) / ((float)iVar5 - (float)iVar12)) *
                      DAT_140398780 - (float)iVar3) / ((float)(iVar4 + iVar3) - (float)iVar3);
                dVar14 = (double)FUN_1402a8ee4(iVar3,(double)*param_2,
                                               (double)param_2[2] *
                                               (double)((float)*(int *)(lVar9 + 0x38) *
                                                       DAT_1403985ec));
                *(int *)(param_3 + 0x40) = param_4 - (int)dVar14;
                *(int *)(param_3 + 0x44) = param_5 - iVar11;
                if (plVar8 != (longlong *)0x0) {
                  LOCK();
                  plVar7 = plVar8 + 1;
                  lVar10 = *plVar7;
                  *(int *)plVar7 = (int)*plVar7 + -1;
                  UNLOCK();
                  if ((int)lVar10 == 1) {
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
                if (plVar6 == (longlong *)0x0) {
                  return 1;
                }
                LOCK();
                plVar7 = plVar6 + 1;
                lVar10 = *plVar7;
                *(int *)plVar7 = (int)*plVar7 + -1;
                UNLOCK();
                if ((int)lVar10 != 1) {
                  return 1;
                }
                (**(code **)*plVar6)(plVar6);
                LOCK();
                piVar1 = (int *)((longlong)plVar6 + 0xc);
                iVar11 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar11 == 1) {
                  (**(code **)(*plVar6 + 8))(plVar6);
                  return 1;
                }
                return 1;
              }
            }
            if (plVar8 != (longlong *)0x0) {
              LOCK();
              plVar2 = plVar8 + 1;
              lVar9 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar9 == 1) {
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
          }
        }
        if (plVar6 != (longlong *)0x0) {
          LOCK();
          plVar7 = plVar6 + 1;
          lVar9 = *plVar7;
          *(int *)plVar7 = (int)*plVar7 + -1;
          UNLOCK();
          if ((int)lVar9 == 1) {
            (**(code **)*plVar6)(plVar6);
            LOCK();
            piVar1 = (int *)((longlong)plVar6 + 0xc);
            iVar11 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar11 == 1) {
              (**(code **)(*plVar6 + 8))(plVar6);
            }
          }
        }
        lVar9 = *(longlong *)(param_1 + 0x20);
        lVar10 = lVar10 + -0x10;
      } while (lVar10 != *(longlong *)(*(longlong *)(lVar9 + 0x180) + 0x328));
    }
    local_60 = local_60 + 1;
    if (0x10 < local_60) {
      return 0;
    }
  } while( true );
}


=== FUN_14001cfb0 14001cfb0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_14001cfb0(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong *param_6)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  longlong *plVar4;
  float fVar5;
  float fVar6;
  double dVar7;
  char cVar8;
  int iVar9;
  int iVar10;
  longlong *plVar11;
  longlong lVar12;
  int iVar13;
  double dVar14;
  undefined1 auStack_d8 [32];
  int local_b8;
  longlong local_b0;
  int local_a8;
  int local_a4;
  longlong *local_a0;
  longlong local_98;
  longlong local_90;
  longlong *plStack_88;
  ulonglong local_80;
  
  dVar7 = DAT_140398678;
  fVar6 = DAT_14039860c;
  fVar5 = DAT_1403985ec;
  local_80 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  local_a0 = (longlong *)(param_1 + 0x20);
  if (param_6 == (longlong *)0x0) {
    plVar11 = (longlong *)(*(longlong *)(*local_a0 + 0x180) + 0x328);
  }
  else {
    plVar11 = param_6;
  }
  lVar12 = plVar11[1];
  local_98 = param_1;
  do {
    plVar11 = param_6;
    if (param_6 == (longlong *)0x0) {
      plVar11 = (longlong *)(*(longlong *)(*local_a0 + 0x180) + 0x328);
    }
    if (lVar12 == *plVar11) {
      return 0;
    }
    if (*(longlong *)(lVar12 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar12 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    lVar3 = *(longlong *)(lVar12 + -0x10);
    plVar11 = *(longlong **)(lVar12 + -8);
    local_90 = lVar3;
    plStack_88 = plVar11;
    if (*(int *)(lVar3 + 0x24) == 7) {
LAB_14001d0e3:
      iVar9 = *(int *)(lVar3 + 0x4c);
      if ((iVar9 < param_2[0xc]) || (param_2[0xd] < iVar9)) goto LAB_14001d2bf;
      dVar14 = (double)(iVar9 - param_2[0xc]) / (double)param_2[0xe];
      dVar14 = (double)FUN_1402a8ee4((dVar7 - dVar14) * (double)param_2[3] +
                                     dVar14 * (double)param_2[1]);
      local_a4 = (int)dVar14;
      iVar9 = *(int *)(lVar3 + 0x3c);
      dVar14 = (double)(((float)iVar9 * fVar6 + (float)*(int *)(lVar3 + 0x38)) * fVar5);
      local_a8 = (int)((dVar7 - dVar14) * (double)*param_2 + (double)param_2[2] * dVar14);
      iVar10 = (param_2[2] - *param_2) * iVar9;
      iVar13 = iVar9;
      if (iVar9 < 1) {
        iVar13 = 0;
      }
      if (iVar13 < 0x10) {
        if (iVar9 < 1) {
          iVar9 = 0;
        }
      }
      else {
        iVar9 = 0x10;
      }
      iVar9 = (int)((float)iVar10 * fVar5 * (float)(&DAT_140348d60)[iVar9]) / 2;
      iVar13 = local_a8 - iVar9;
      local_a8 = local_a8 + iVar9;
      dVar14 = (double)((float)(*(int *)(lVar3 + 0x4c) - param_2[0xc]) / (float)param_2[0xe]);
      iVar9 = (int)((dVar7 - dVar14) * (double)param_2[3] + (double)param_2[1] * dVar14);
      if ((((iVar9 + -0x2a <= param_5) && (param_5 <= iVar9 + -6)) && (iVar13 <= param_4)) &&
         (param_4 <= local_a8)) {
        *param_3 = 1;
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
          UNLOCK();
        }
        *(longlong *)(param_3 + 0x50) = lVar3;
        plVar4 = *(longlong **)(param_3 + 0x58);
        *(longlong **)(param_3 + 0x58) = plVar11;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar2 = plVar4 + 1;
          lVar12 = *plVar2;
          *(int *)plVar2 = (int)*plVar2 + -1;
          UNLOCK();
          if ((int)lVar12 == 1) {
            (**(code **)*plVar4)(plVar4);
            LOCK();
            piVar1 = (int *)((longlong)plVar4 + 0xc);
            iVar9 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar9 == 1) {
              (**(code **)(*plVar4 + 8))(plVar4);
            }
          }
        }
        *(undefined4 *)(param_3 + 0x48) = 1;
        *(float *)(param_3 + 0x38) =
             ((float)param_4 - (float)iVar13) / ((float)local_a8 - (float)iVar13);
        *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
        *(int *)(param_3 + 0x40) = param_4 - iVar13;
        *(int *)(param_3 + 0x44) = param_5 - local_a4;
LAB_14001d399:
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          plVar4 = plVar11 + 1;
          lVar12 = *plVar4;
          *(int *)plVar4 = (int)*plVar4 + -1;
          UNLOCK();
          if ((int)lVar12 == 1) {
            (**(code **)*plVar11)(plVar11);
            LOCK();
            piVar1 = (int *)((longlong)plVar11 + 0xc);
            iVar9 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar9 == 1) {
              (**(code **)(*plVar11 + 8))(plVar11);
            }
          }
        }
        return 1;
      }
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        plVar4 = plVar11 + 1;
        lVar3 = *plVar4;
        *(int *)plVar4 = (int)*plVar4 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*plVar11)(plVar11);
          LOCK();
          piVar1 = (int *)((longlong)plVar11 + 0xc);
          iVar9 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar9 == 1) {
            (**(code **)(*plVar11 + 8))(plVar11);
          }
        }
      }
    }
    else {
      local_b0 = lVar3 + 0x58;
      local_b8 = param_5;
      cVar8 = FUN_14001cfb0(local_98,param_2,param_3,param_4);
      if (cVar8 != '\0') goto LAB_14001d399;
      if (*(int *)(lVar3 + 0x24) == 7) goto LAB_14001d0e3;
LAB_14001d2bf:
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        plVar4 = plVar11 + 1;
        lVar3 = *plVar4;
        *(int *)plVar4 = (int)*plVar4 + -1;
        UNLOCK();
        if ((int)lVar3 == 1) {
          (**(code **)*plVar11)(plVar11);
          LOCK();
          piVar1 = (int *)((longlong)plVar11 + 0xc);
          iVar9 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar9 == 1) {
            (**(code **)(*plVar11 + 8))(plVar11);
          }
        }
      }
    }
    lVar12 = lVar12 + -0x10;
  } while( true );
}


=== FUN_14001ddd0 14001ddd0

undefined8 FUN_14001ddd0(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  bool bVar8;
  double dVar9;
  double dVar10;
  double dVar11;
  int iVar12;
  longlong lVar13;
  longlong lVar14;
  float *pfVar15;
  int *piVar16;
  float fVar17;
  double dVar18;
  double dVar19;
  double dVar20;
  double dVar21;
  
  dVar11 = DAT_140398718;
  dVar10 = DAT_1403986e0;
  dVar9 = DAT_140398678;
  lVar14 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  lVar13 = *(longlong *)(lVar14 + 0x330);
  if (lVar13 != *(longlong *)(lVar14 + 0x328)) {
    do {
      lVar14 = lVar13 + -0x10;
      if (*(longlong *)(lVar13 + -8) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar13 + -8) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      lVar5 = *(longlong *)(lVar13 + -0x10);
      plVar6 = *(longlong **)(lVar13 + -8);
      if ((((*(int *)(lVar5 + 0x24) == 10) && (*(int *)(lVar5 + 0x28) == 1)) &&
          (*(int *)(lVar5 + 0x4c) <= param_2[0xd])) &&
         ((param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(lVar5 + 0x60) + -0x10) + 0x4c) &&
          (lVar13 = *(longlong *)(lVar5 + 0x80), lVar13 != 0)))) {
        piVar1 = *(int **)(lVar13 + 0x18);
        bVar8 = true;
        piVar16 = *(int **)(lVar13 + 0x10);
        if (piVar16 != piVar1) {
          pfVar15 = (float *)(piVar16 + -7);
          do {
            if (bVar8) {
              bVar8 = false;
            }
            else {
              dVar18 = (double)((int)pfVar15[-2] - param_2[0xc]) / (double)param_2[0xe];
              dVar18 = (double)FUN_1402a8ee4((dVar9 - dVar18) * (double)param_2[3] +
                                             (double)param_2[1] * dVar18);
              dVar19 = (double)(*piVar16 - param_2[0xc]) / (double)param_2[0xe];
              dVar19 = (double)FUN_1402a8ee4((dVar9 - dVar19) * (double)param_2[3] +
                                             (double)param_2[1] * dVar19);
              if (((int)dVar19 <= param_5) && (param_5 <= (int)dVar18)) {
                fVar17 = (float)(int)dVar19;
                dVar19 = (double)(((float)param_5 - fVar17) / ((float)(int)dVar18 - fVar17));
                dVar18 = dVar9 - dVar19;
                dVar20 = (double)pfVar15[8] * dVar18 + (double)pfVar15[-1] * dVar19;
                dVar20 = (double)FUN_1402a8ee4((dVar9 - dVar20) * (double)*param_2 +
                                               (double)param_2[2] * dVar20);
                dVar21 = (double)pfVar15[9] * dVar18 + (double)*pfVar15 * dVar19;
                dVar21 = (double)FUN_1402a8ee4((dVar9 - dVar21) * (double)*param_2 +
                                               (double)param_2[2] * dVar21);
                iVar12 = ((int)dVar21 - (int)dVar20) / 2 + (int)dVar20;
                iVar3 = iVar12 + -10;
                if ((iVar3 <= param_4) && (iVar12 = iVar12 + 10, param_4 <= iVar12)) {
                  *param_3 = 1;
                  if (plVar6 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                    UNLOCK();
                  }
                  plVar7 = *(longlong **)(param_3 + 0x58);
                  *(longlong *)(param_3 + 0x50) = lVar5;
                  *(longlong **)(param_3 + 0x58) = plVar6;
                  if (plVar7 != (longlong *)0x0) {
                    LOCK();
                    plVar2 = plVar7 + 1;
                    lVar14 = *plVar2;
                    *(int *)plVar2 = (int)*plVar2 + -1;
                    UNLOCK();
                    if ((int)lVar14 == 1) {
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
                  *(undefined4 *)(param_3 + 0x48) = 2;
LAB_14001e258:
                  *(float *)(param_3 + 0x38) =
                       ((float)param_4 - (float)iVar3) / ((float)iVar12 - (float)iVar3);
                  *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
                  if (plVar6 != (longlong *)0x0) {
                    LOCK();
                    plVar7 = plVar6 + 1;
                    lVar14 = *plVar7;
                    *(int *)plVar7 = (int)*plVar7 + -1;
                    UNLOCK();
                    if ((int)lVar14 == 1) {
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
                  return 1;
                }
                dVar18 = (((double)pfVar15[10] * dVar18 + (double)pfVar15[1] * dVar19) * dVar10) /
                         dVar11;
                dVar18 = (double)FUN_1402a8ee4((double)param_2[10] * (dVar9 - dVar18) +
                                               (double)param_2[8] * dVar18);
                iVar3 = (int)dVar18 + -10;
                iVar12 = (int)dVar18 + 10;
                if ((iVar3 <= param_4) && (param_4 <= iVar12)) {
                  *param_3 = 1;
                  if (plVar6 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar6 + 1) = (int)plVar6[1] + 1;
                    UNLOCK();
                  }
                  plVar7 = *(longlong **)(param_3 + 0x58);
                  *(longlong *)(param_3 + 0x50) = lVar5;
                  *(longlong **)(param_3 + 0x58) = plVar6;
                  if (plVar7 != (longlong *)0x0) {
                    LOCK();
                    plVar2 = plVar7 + 1;
                    lVar14 = *plVar2;
                    *(int *)plVar2 = (int)*plVar2 + -1;
                    UNLOCK();
                    if ((int)lVar14 == 1) {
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
                  *(undefined4 *)(param_3 + 0x48) = 4;
                  goto LAB_14001e258;
                }
              }
            }
            piVar16 = piVar16 + 9;
            pfVar15 = pfVar15 + 9;
          } while (piVar16 != piVar1);
        }
      }
      if (plVar6 != (longlong *)0x0) {
        LOCK();
        plVar7 = plVar6 + 1;
        lVar13 = *plVar7;
        *(int *)plVar7 = (int)*plVar7 + -1;
        UNLOCK();
        if ((int)lVar13 == 1) {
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
      lVar13 = lVar14;
    } while (lVar14 != *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328));
  }
  return 0;
}


=== FUN_14001d7e0 14001d7e0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8
FUN_14001d7e0(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong *param_6)

{
  int *piVar1;
  longlong *plVar2;
  longlong *plVar3;
  double dVar4;
  float fVar5;
  longlong lVar6;
  double dVar7;
  double dVar8;
  double dVar9;
  char cVar10;
  int iVar11;
  int *piVar12;
  longlong *plVar13;
  longlong lVar14;
  float *pfVar15;
  undefined1 *puVar16;
  int *piVar17;
  int iVar18;
  double extraout_XMM0_Qa;
  double dVar19;
  double dVar20;
  undefined1 auStack_108 [32];
  int local_e8;
  int *local_e0;
  char local_d8;
  int local_d4;
  int local_d0;
  undefined1 *local_c8;
  longlong *local_c0;
  longlong local_b8;
  int *local_b0;
  longlong *plStack_a8;
  ulonglong local_a0;
  
  dVar9 = DAT_140398718;
  dVar8 = DAT_1403986e0;
  dVar7 = DAT_140398678;
  local_a0 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  local_c0 = (longlong *)(param_1 + 0x20);
  if (param_6 == (longlong *)0x0) {
    plVar13 = (longlong *)(*(longlong *)(*local_c0 + 0x180) + 0x328);
  }
  else {
    plVar13 = param_6;
  }
  lVar14 = plVar13[1];
  local_c8 = param_3;
  local_b8 = param_1;
  do {
    plVar13 = param_6;
    if (param_6 == (longlong *)0x0) {
      plVar13 = (longlong *)(*(longlong *)(*local_c0 + 0x180) + 0x328);
    }
    if (lVar14 == *plVar13) {
      return 0;
    }
    if (*(longlong *)(lVar14 + -8) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar14 + -8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    piVar1 = *(int **)(lVar14 + -0x10);
    plVar13 = *(longlong **)(lVar14 + -8);
    local_b0 = piVar1;
    plStack_a8 = plVar13;
    if ((piVar1[9] != 9) || (piVar1[10] != 1)) {
      local_e0 = piVar1 + 0x16;
      local_e8 = param_5;
      cVar10 = FUN_14001d7e0(local_b8,param_2,local_c8,param_4);
      if (cVar10 != '\0') {
LAB_14001dd56:
        if (plVar13 != (longlong *)0x0) {
          LOCK();
          plVar3 = plVar13 + 1;
          lVar14 = *plVar3;
          *(int *)plVar3 = (int)*plVar3 + -1;
          UNLOCK();
          if ((int)lVar14 == 1) {
            (**(code **)*plVar13)(plVar13);
            LOCK();
            piVar1 = (int *)((longlong)plVar13 + 0xc);
            iVar18 = *piVar1;
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (iVar18 == 1) {
              (**(code **)(*plVar13 + 8))(plVar13);
            }
          }
        }
        return 1;
      }
    }
    if ((((piVar1[9] == 9) && (piVar1[10] == 1)) && (piVar1[0x13] <= param_2[0xd])) &&
       ((param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(piVar1 + 0x18) + -0x10) + 0x4c) &&
        (*(longlong *)(piVar1 + 0x20) != 0)))) {
      local_d8 = '\x01';
      dVar19 = (double)(piVar1[0x13] - param_2[0xc]) / (double)param_2[0xe];
      dVar19 = (double)FUN_1402a8ee4((dVar7 - dVar19) * (double)param_2[3] +
                                     (double)param_2[1] * dVar19);
      local_d0 = (int)dVar19 + -6;
      piVar17 = *(int **)(*(longlong *)(piVar1 + 0x20) + 0x10);
      piVar12 = *(int **)(*(longlong *)(piVar1 + 0x20) + 0x18);
      local_b0 = piVar12;
      if (piVar17 != piVar12) {
        pfVar15 = (float *)(piVar17 + -7);
        cVar10 = '\x01';
        do {
          if (cVar10 == '\0') {
            dVar19 = (double)((int)pfVar15[-2] - param_2[0xc]) / (double)param_2[0xe];
            dVar19 = (double)FUN_1402a8ee4((dVar7 - dVar19) * (double)param_2[3] +
                                           dVar19 * (double)param_2[1]);
            iVar18 = (int)dVar19;
            dVar19 = (double)(*piVar17 - param_2[0xc]) / (double)param_2[0xe];
            dVar19 = (double)FUN_1402a8ee4((dVar7 - dVar19) * (double)param_2[3] +
                                           (double)param_2[1] * dVar19);
            if ((int)dVar19 <= param_5) {
              iVar11 = local_d0;
              if (iVar18 < local_d0) {
                iVar11 = iVar18;
              }
              if (param_5 <= iVar11) {
                fVar5 = (float)(int)dVar19;
                dVar4 = (double)(((float)param_5 - fVar5) / ((float)iVar18 - fVar5));
                dVar19 = dVar7 - dVar4;
                dVar20 = (double)pfVar15[-1] * dVar4 + (double)pfVar15[8] * dVar19;
                dVar20 = (double)FUN_1402a8ee4((dVar7 - dVar20) * (double)*param_2 +
                                               (double)param_2[2] * dVar20);
                local_d4 = (int)dVar20;
                dVar20 = (double)pfVar15[9] * dVar19 + (double)*pfVar15 * dVar4;
                FUN_1402a8ee4((dVar7 - dVar20) * (double)*param_2 + (double)param_2[2] * dVar20);
                puVar16 = local_c8;
                iVar18 = (int)extraout_XMM0_Qa;
                if ((param_4 < local_d4) || (iVar18 < param_4)) {
                  dVar19 = (((double)pfVar15[10] * dVar19 + (double)pfVar15[1] * dVar4) * dVar8) /
                           dVar9;
                  dVar19 = (double)FUN_1402a8ee4((dVar7 - dVar19) * (double)param_2[10] +
                                                 (double)param_2[8] * dVar19);
                  puVar16 = local_c8;
                  local_d4 = (int)dVar19 + -10;
                  iVar18 = (int)dVar19 + 10;
                  if ((param_4 < local_d4) || (iVar18 < param_4)) goto LAB_14001dbee;
                  *local_c8 = 1;
                  if (plVar13 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
                    UNLOCK();
                  }
                  *(int **)(local_c8 + 0x50) = piVar1;
                  plVar3 = *(longlong **)(local_c8 + 0x58);
                  *(longlong **)(local_c8 + 0x58) = plVar13;
                  if (plVar3 != (longlong *)0x0) {
                    LOCK();
                    plVar2 = plVar3 + 1;
                    lVar14 = *plVar2;
                    *(int *)plVar2 = (int)*plVar2 + -1;
                    UNLOCK();
                    if ((int)lVar14 == 1) {
                      (**(code **)*plVar3)(plVar3);
                      LOCK();
                      piVar1 = (int *)((longlong)plVar3 + 0xc);
                      iVar11 = *piVar1;
                      *piVar1 = *piVar1 + -1;
                      UNLOCK();
                      if (iVar11 == 1) {
                        (**(code **)(*plVar3 + 8))(plVar3);
                      }
                    }
                  }
                  *(undefined4 *)(puVar16 + 0x48) = 4;
                }
                else {
                  *local_c8 = 1;
                  if (plVar13 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
                    UNLOCK();
                  }
                  *(int **)(local_c8 + 0x50) = piVar1;
                  plVar3 = *(longlong **)(local_c8 + 0x58);
                  *(longlong **)(local_c8 + 0x58) = plVar13;
                  if (plVar3 != (longlong *)0x0) {
                    LOCK();
                    plVar2 = plVar3 + 1;
                    lVar14 = *plVar2;
                    *(int *)plVar2 = (int)*plVar2 + -1;
                    UNLOCK();
                    if ((int)lVar14 == 1) {
                      (**(code **)*plVar3)(plVar3);
                      LOCK();
                      piVar1 = (int *)((longlong)plVar3 + 0xc);
                      iVar11 = *piVar1;
                      *piVar1 = *piVar1 + -1;
                      UNLOCK();
                      if (iVar11 == 1) {
                        (**(code **)(*plVar3 + 8))(plVar3);
                      }
                    }
                  }
                  *(undefined4 *)(puVar16 + 0x48) = 2;
                }
                *(undefined4 *)(puVar16 + 0x3c) = 0x3f000000;
                *(float *)(puVar16 + 0x38) =
                     ((float)param_4 - (float)local_d4) / ((float)iVar18 - (float)local_d4);
                goto LAB_14001dd56;
              }
            }
LAB_14001dbee:
            piVar12 = local_b0;
          }
          else {
            local_d8 = '\0';
          }
          piVar17 = piVar17 + 9;
          pfVar15 = pfVar15 + 9;
          cVar10 = local_d8;
        } while (piVar17 != piVar12);
      }
    }
    if (plVar13 != (longlong *)0x0) {
      LOCK();
      plVar3 = plVar13 + 1;
      lVar6 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar13)(plVar13);
        LOCK();
        piVar1 = (int *)((longlong)plVar13 + 0xc);
        iVar18 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar18 == 1) {
          (**(code **)(*plVar13 + 8))(plVar13);
        }
      }
    }
    lVar14 = lVar14 + -0x10;
  } while( true );
}


=== FUN_14001c200 14001c200

undefined8
FUN_14001c200(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5,
             longlong param_6)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  int iVar4;
  longlong *plVar5;
  bool bVar6;
  double dVar7;
  longlong lVar8;
  longlong lVar9;
  longlong lVar10;
  int iVar11;
  int *piVar12;
  longlong *plVar13;
  int iVar14;
  float *pfVar15;
  float fVar16;
  double dVar17;
  double dVar18;
  
  dVar7 = DAT_140398678;
  lVar10 = *(longlong *)(param_1 + 0x20);
  lVar9 = *(longlong *)(*(longlong *)(lVar10 + 0x180) + 0x330);
  if (lVar9 != *(longlong *)(*(longlong *)(lVar10 + 0x180) + 0x328)) {
    do {
      lVar8 = lVar9 + -0x10;
      if (*(longlong *)(lVar9 + -8) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar9 + -8) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      lVar10 = *(longlong *)(lVar9 + -0x10);
      plVar13 = *(longlong **)(lVar9 + -8);
      iVar3 = *(int *)(lVar10 + 0x24);
      if ((((*(char *)(iVar3 + param_6) != '\0') && (iVar3 - 5U < 2)) &&
          (*(int *)(lVar10 + 0x4c) <= param_2[0xd])) &&
         (((param_2[0xc] <= *(int *)(*(longlong *)(*(longlong *)(lVar10 + 0x60) + -0x10) + 0x4c) &&
           (iVar3 == 6)) && (lVar9 = *(longlong *)(lVar10 + 0x80), lVar9 != 0)))) {
        piVar1 = *(int **)(lVar9 + 0x18);
        bVar6 = true;
        piVar12 = *(int **)(lVar9 + 0x10);
        if (piVar12 != piVar1) {
          pfVar15 = (float *)(piVar12 + -7);
          do {
            if (bVar6) {
              bVar6 = false;
            }
            else {
              dVar18 = (double)((int)pfVar15[-2] - param_2[0xc]) / (double)param_2[0xe];
              dVar18 = (double)FUN_1402a8ee4((dVar7 - dVar18) * (double)param_2[3] +
                                             (double)param_2[1] * dVar18);
              dVar17 = (double)(*piVar12 - param_2[0xc]) / (double)param_2[0xe];
              dVar17 = (double)FUN_1402a8ee4((dVar7 - dVar17) * (double)param_2[3] +
                                             (double)param_2[1] * dVar17);
              if (((int)dVar17 <= param_5) && (param_5 <= (int)dVar18)) {
                fVar16 = (float)(int)dVar17;
                dVar18 = (double)(((float)param_5 - fVar16) / ((float)(int)dVar18 - fVar16));
                dVar17 = (double)pfVar15[8] * (dVar7 - dVar18) + (double)pfVar15[-1] * dVar18;
                dVar17 = (double)FUN_1402a8ee4((dVar7 - dVar17) * (double)*param_2 +
                                               (double)param_2[2] * dVar17);
                dVar18 = (double)pfVar15[9] * (dVar7 - dVar18) + (double)*pfVar15 * dVar18;
                dVar18 = (double)FUN_1402a8ee4((dVar7 - dVar18) * (double)*param_2 +
                                               (double)param_2[2] * dVar18);
                if (((int)dVar17 <= param_4) && (param_4 <= (int)dVar18)) {
                  *param_3 = 1;
                  if (plVar13 != (longlong *)0x0) {
                    LOCK();
                    *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
                    UNLOCK();
                  }
                  plVar5 = *(longlong **)(param_3 + 0x58);
                  *(longlong *)(param_3 + 0x50) = lVar10;
                  *(longlong **)(param_3 + 0x58) = plVar13;
                  if (plVar5 != (longlong *)0x0) {
                    LOCK();
                    plVar2 = plVar5 + 1;
                    lVar10 = *plVar2;
                    *(int *)plVar2 = (int)*plVar2 + -1;
                    UNLOCK();
                    if ((int)lVar10 == 1) {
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
                  *(undefined4 *)(param_3 + 0x48) = 2;
                  *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
                  fVar16 = (float)(int)dVar17;
                  *(float *)(param_3 + 0x38) =
                       ((float)param_4 - fVar16) / ((float)(int)dVar18 - fVar16);
                  goto LAB_14001c856;
                }
              }
            }
            piVar12 = piVar12 + 9;
            pfVar15 = pfVar15 + 9;
          } while (piVar12 != piVar1);
        }
      }
      if (plVar13 != (longlong *)0x0) {
        LOCK();
        plVar5 = plVar13 + 1;
        lVar10 = *plVar5;
        *(int *)plVar5 = (int)*plVar5 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
          (**(code **)*plVar13)(plVar13);
          LOCK();
          piVar1 = (int *)((longlong)plVar13 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar13 + 8))(plVar13);
          }
        }
      }
      lVar10 = *(longlong *)(param_1 + 0x20);
      lVar9 = lVar8;
    } while (lVar8 != *(longlong *)(*(longlong *)(lVar10 + 0x180) + 0x328));
  }
  fVar16 = DAT_1403985ec;
  lVar9 = *(longlong *)(*(longlong *)(lVar10 + 0x180) + 0x330);
  if (lVar9 != *(longlong *)(*(longlong *)(lVar10 + 0x180) + 0x328)) {
    do {
      lVar10 = lVar9 + -0x10;
      if (*(longlong *)(lVar9 + -8) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar9 + -8) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      lVar8 = *(longlong *)(lVar9 + -0x10);
      plVar13 = *(longlong **)(lVar9 + -8);
      if ((*(int *)(lVar8 + 0x24) - 5U < 2) && (*(int *)(lVar8 + 0x4c) <= param_2[0xd])) {
        iVar3 = param_2[0xc];
        iVar4 = *(int *)(*(longlong *)(*(longlong *)(lVar8 + 0x60) + -0x10) + 0x4c);
        if ((iVar3 <= iVar4) && (*(int *)(lVar8 + 0x24) == 5)) {
          dVar18 = (double)((float)*(int *)(lVar8 + 0x38) * fVar16);
          iVar11 = (int)((dVar7 - dVar18) * (double)*param_2 + (double)param_2[2] * dVar18);
          dVar18 = (double)((float)(*(int *)(lVar8 + 0x3c) + *(int *)(lVar8 + 0x38)) * fVar16);
          iVar14 = (int)((dVar7 - dVar18) * (double)*param_2 + (double)param_2[2] * dVar18);
          dVar18 = (double)((float)(iVar4 - iVar3) / (float)param_2[0xe]);
          if (((((int)((dVar7 - dVar18) * (double)param_2[3] + (double)param_2[1] * dVar18) <=
                 param_5) &&
               (dVar18 = (double)((float)(*(int *)(lVar8 + 0x4c) - iVar3) / (float)param_2[0xe]),
               param_5 <= (int)((dVar7 - dVar18) * (double)param_2[3] + (double)param_2[1] * dVar18)
               )) && (iVar11 <= param_4)) && (param_4 <= iVar14)) {
            *param_3 = 1;
            if (plVar13 != (longlong *)0x0) {
              LOCK();
              *(int *)(plVar13 + 1) = (int)plVar13[1] + 1;
              UNLOCK();
            }
            plVar5 = *(longlong **)(param_3 + 0x58);
            *(longlong *)(param_3 + 0x50) = lVar8;
            *(longlong **)(param_3 + 0x58) = plVar13;
            if (plVar5 != (longlong *)0x0) {
              LOCK();
              plVar2 = plVar5 + 1;
              lVar10 = *plVar2;
              *(int *)plVar2 = (int)*plVar2 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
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
            *(undefined4 *)(param_3 + 0x48) = 2;
            *(undefined4 *)(param_3 + 0x3c) = 0x3f000000;
            fVar16 = (float)iVar11;
            *(float *)(param_3 + 0x38) = ((float)param_4 - fVar16) / ((float)iVar14 - fVar16);
LAB_14001c856:
            if (plVar13 != (longlong *)0x0) {
              LOCK();
              plVar5 = plVar13 + 1;
              lVar10 = *plVar5;
              *(int *)plVar5 = (int)*plVar5 + -1;
              UNLOCK();
              if ((int)lVar10 == 1) {
                (**(code **)*plVar13)(plVar13);
                LOCK();
                piVar1 = (int *)((longlong)plVar13 + 0xc);
                iVar3 = *piVar1;
                *piVar1 = *piVar1 + -1;
                UNLOCK();
                if (iVar3 == 1) {
                  (**(code **)(*plVar13 + 8))(plVar13);
                }
              }
            }
            return 1;
          }
        }
      }
      if (plVar13 != (longlong *)0x0) {
        LOCK();
        plVar5 = plVar13 + 1;
        lVar9 = *plVar5;
        *(int *)plVar5 = (int)*plVar5 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar13)(plVar13);
          LOCK();
          piVar1 = (int *)((longlong)plVar13 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar13 + 8))(plVar13);
          }
        }
      }
      lVar9 = lVar10;
    } while (lVar10 != *(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180) + 0x328));
  }
  return 0;
}


=== FUN_14001b550 14001b550

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_14001b550(longlong param_1,int *param_2,undefined1 *param_3,int param_4,int param_5)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  longlong *plVar4;
  longlong lVar5;
  float fVar6;
  float fVar7;
  double dVar8;
  longlong lVar9;
  longlong *plVar10;
  int iVar11;
  int iVar12;
  int iVar13;
  longlong *plVar14;
  double dVar15;
  double dVar16;
  undefined1 auStack_a8 [32];
  undefined4 local_88;
  longlong local_78;
  undefined1 local_70 [16];
  ulonglong local_60;
  
  dVar8 = DAT_140398678;
  local_60 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  lVar3 = *(longlong *)(*(longlong *)(param_1 + 0x20) + 0x180);
  plVar14 = *(longlong **)(lVar3 + 0x3b8);
  plVar4 = *(longlong **)(lVar3 + 0x3c0);
  local_78 = param_1;
  if (plVar14 != plVar4) {
    do {
      iVar13 = *(int *)(*plVar14 + 0x20);
      if ((param_2[0xc] <= *(int *)(*plVar14 + 0x24) + iVar13) && (iVar13 <= param_2[0xd])) {
        dVar16 = (double)(iVar13 - param_2[0xc]) / (double)param_2[0xe];
        dVar16 = (double)FUN_1402a8ee4((dVar8 - dVar16) * (double)param_2[3] +
                                       (double)param_2[1] * dVar16);
        iVar12 = (int)dVar16;
        dVar16 = (double)((*(int *)(*plVar14 + 0x24) + *(int *)(*plVar14 + 0x20)) - param_2[0xc]) /
                 (double)param_2[0xe];
        dVar16 = (double)FUN_1402a8ee4((dVar8 - dVar16) * (double)param_2[3] +
                                       (double)param_2[1] * dVar16);
        local_88 = 0;
        iVar11 = (int)dVar16;
        FUN_140105084(local_70);
        iVar2 = param_2[2];
        iVar13 = iVar2 + 10;
        if (((iVar13 <= param_4) &&
            (((param_4 < iVar2 + 0x14 && (iVar11 <= param_5)) && (param_5 < iVar11 + 0x14)))) ||
           ((((iVar13 <= param_4 && (param_4 < iVar2 + 0x14)) && (iVar12 + -0x14 <= param_5)) &&
            (param_5 < iVar12)))) {
          *param_3 = 1;
          FUN_140007970(param_3 + 0x50,plVar14);
          *(undefined4 *)(param_3 + 0x48) = 0xf;
          *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
          *(undefined4 *)(param_3 + 0x40) = 0;
          fVar7 = DAT_14039860c;
          fVar6 = ((float)param_5 - (float)iVar11) / ((float)iVar12 - (float)iVar11);
          *(float *)(param_3 + 0x3c) = fVar6;
          if (fVar6 < fVar7) {
            *(int *)(param_3 + 0x44) = param_5 - iVar11;
            return 1;
          }
LAB_14001bb41:
          *(int *)(param_3 + 0x44) = param_5 - iVar12;
          return 1;
        }
        if (((0x28 < iVar12 - iVar11) && (iVar13 <= param_4)) &&
           ((param_4 < iVar2 + 0x14 && ((iVar11 + 0x14 <= param_5 && (param_5 < iVar12 + -0x14))))))
        {
          *param_3 = 1;
          FUN_140007970(param_3 + 0x50,plVar14);
          *(undefined4 *)(param_3 + 0x48) = 0xe;
          *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
          *(undefined4 *)(param_3 + 0x40) = 0;
          *(float *)(param_3 + 0x3c) =
               ((float)param_5 - (float)iVar11) / ((float)iVar12 - (float)iVar11);
          goto LAB_14001bb41;
        }
      }
      plVar14 = plVar14 + 2;
    } while (plVar14 != plVar4);
  }
  lVar9 = local_78;
  lVar3 = *(longlong *)(*(longlong *)(local_78 + 0x20) + 0x180);
  plVar4 = *(longlong **)(lVar3 + 0x360);
  for (plVar14 = *(longlong **)(lVar3 + 0x358); plVar14 != plVar4; plVar14 = plVar14 + 2) {
    iVar13 = *(int *)(*plVar14 + 0x20);
    if ((param_2[0xc] <= iVar13) && (iVar13 <= param_2[0xd])) {
      dVar16 = (double)(iVar13 - param_2[0xc]) / (double)param_2[0xe];
      dVar16 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar8 - dVar16) +
                                     (double)param_2[1] * dVar16);
      iVar13 = (int)dVar16;
      if ((param_2[2] <= param_4) &&
         (((param_4 < param_2[2] + 0x32 && (iVar13 + -0x14 <= param_5)) && (param_5 < iVar13)))) {
        *param_3 = 1;
        if (plVar14[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar14[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar3 = plVar14[1];
        plVar4 = *(longlong **)(param_3 + 0x58);
        *(longlong *)(param_3 + 0x50) = *plVar14;
        *(longlong *)(param_3 + 0x58) = lVar3;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar4 + 1;
          lVar3 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar3 == 1) {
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
        *(undefined4 *)(param_3 + 0x48) = 0xc;
        goto LAB_14001bbab;
      }
    }
  }
  lVar3 = *(longlong *)(*(longlong *)(lVar9 + 0x20) + 0x180);
  plVar4 = *(longlong **)(lVar3 + 0x348);
  for (plVar14 = *(longlong **)(lVar3 + 0x340); plVar14 != plVar4; plVar14 = plVar14 + 2) {
    if (*(int *)(*plVar14 + 0x24) == **(int **)(*(longlong *)(lVar9 + 8) + 0x130)) {
      iVar13 = *(int *)(*plVar14 + 0x20);
      if ((param_2[0xc] <= iVar13) && (iVar13 <= param_2[0xd])) {
        dVar16 = (double)(iVar13 - param_2[0xc]) / (double)param_2[0xe];
        dVar16 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar8 - dVar16) +
                                       (double)param_2[1] * dVar16);
        iVar13 = (int)dVar16;
        if (((param_2[2] <= param_4) &&
            ((param_4 < param_2[2] + 100 && (iVar13 + -0x14 <= param_5)))) && (param_5 < iVar13)) {
          *param_3 = 1;
          if (plVar14[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar14[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          lVar3 = plVar14[1];
          plVar4 = *(longlong **)(param_3 + 0x58);
          *(longlong *)(param_3 + 0x50) = *plVar14;
          *(longlong *)(param_3 + 0x58) = lVar3;
          if (plVar4 != (longlong *)0x0) {
            LOCK();
            plVar14 = plVar4 + 1;
            lVar3 = *plVar14;
            *(int *)plVar14 = (int)*plVar14 + -1;
            UNLOCK();
            if ((int)lVar3 == 1) {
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
          *(undefined4 *)(param_3 + 0x48) = 10;
          goto LAB_14001bbab;
        }
      }
    }
  }
  lVar3 = *(longlong *)(*(longlong *)(lVar9 + 0x20) + 0x180);
  plVar4 = *(longlong **)(lVar3 + 0x390);
  for (plVar14 = *(longlong **)(lVar3 + 0x388); plVar14 != plVar4; plVar14 = plVar14 + 2) {
    iVar13 = *(int *)(*plVar14 + 0x20);
    if ((param_2[0xc] <= iVar13) && (iVar13 <= param_2[0xd])) {
      dVar16 = (double)(iVar13 - param_2[0xc]) / (double)param_2[0xe];
      dVar16 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar8 - dVar16) +
                                     (double)param_2[1] * dVar16);
      iVar13 = (int)dVar16;
      if ((param_2[2] <= param_4) &&
         (((param_4 < param_2[2] + 0x96 && (iVar13 + -0x14 <= param_5)) && (param_5 < iVar13)))) {
        *param_3 = 1;
        if (plVar14[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar14[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar3 = plVar14[1];
        plVar4 = *(longlong **)(param_3 + 0x58);
        *(longlong *)(param_3 + 0x50) = *plVar14;
        *(longlong *)(param_3 + 0x58) = lVar3;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar4 + 1;
          lVar3 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar3 == 1) {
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
        *(undefined4 *)(param_3 + 0x48) = 0xb;
        goto LAB_14001bbab;
      }
    }
  }
  lVar3 = *(longlong *)(*(longlong *)(lVar9 + 0x20) + 0x180);
  plVar14 = *(longlong **)(lVar3 + 0x370);
  plVar4 = *(longlong **)(lVar3 + 0x378);
  do {
    if (plVar14 == plVar4) {
      return 0;
    }
    dVar16 = 0.0;
    lVar3 = *(longlong *)(*(longlong *)(lVar9 + 0x20) + 0x180);
    dVar15 = dVar8;
    iVar13 = 0;
    for (plVar10 = *(longlong **)(lVar3 + 0x370); plVar10 != *(longlong **)(lVar3 + 0x378);
        plVar10 = plVar10 + 2) {
      lVar5 = *plVar10;
      iVar2 = *(int *)(lVar5 + 0x20);
      if (*(int *)(*plVar14 + 0x20) < iVar2) break;
      dVar16 = dVar16 + (double)((iVar2 - iVar13) * 0x780) * dVar15;
      dVar15 = (double)*(int *)(lVar5 + 0x24) / (double)*(int *)(lVar5 + 0x28);
      iVar13 = iVar2;
    }
    iVar13 = (int)((double)((*(int *)(*plVar14 + 0x20) - iVar13) * 0x780) * dVar15 + dVar16);
    if ((param_2[0xc] <= iVar13) && (iVar13 <= param_2[0xd])) {
      dVar16 = (double)(iVar13 - param_2[0xc]) / (double)param_2[0xe];
      dVar16 = (double)FUN_1402a8ee4((double)param_2[3] * (dVar8 - dVar16) +
                                     (double)param_2[1] * dVar16);
      iVar13 = (int)dVar16;
      if (((*param_2 + -0x56 <= param_4) &&
          ((param_4 < *param_2 + -0x20 && (iVar13 + -0x14 <= param_5)))) && (param_5 < iVar13)) {
        *param_3 = 1;
        if (plVar14[1] != 0) {
          LOCK();
          piVar1 = (int *)(plVar14[1] + 8);
          *piVar1 = *piVar1 + 1;
          UNLOCK();
        }
        lVar3 = plVar14[1];
        plVar4 = *(longlong **)(param_3 + 0x58);
        *(longlong *)(param_3 + 0x50) = *plVar14;
        *(longlong *)(param_3 + 0x58) = lVar3;
        if (plVar4 != (longlong *)0x0) {
          LOCK();
          plVar14 = plVar4 + 1;
          lVar3 = *plVar14;
          *(int *)plVar14 = (int)*plVar14 + -1;
          UNLOCK();
          if ((int)lVar3 == 1) {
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
        *(undefined4 *)(param_3 + 0x48) = 0xd;
LAB_14001bbab:
        *(undefined4 *)(param_3 + 0x38) = 0x3f000000;
        *(int *)(param_3 + 0x44) = param_5 - iVar13;
        *(undefined8 *)(param_3 + 0x3c) = 0x3f000000;
        return 1;
      }
    }
    plVar14 = plVar14 + 2;
  } while( true );
}


