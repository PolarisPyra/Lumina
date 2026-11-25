=== FUN_140062390 140062390

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_140062390(longlong param_1,longlong param_2,int param_3)

{
  int *piVar1;
  longlong lVar2;
  longlong *plVar3;
  double dVar4;
  uint uVar5;
  undefined4 uVar6;
  int iVar7;
  longlong *plVar8;
  int iVar9;
  longlong lVar10;
  undefined8 uVar11;
  longlong *plVar12;
  longlong *plVar13;
  bool bVar14;
  bool bVar15;
  undefined1 auStack_d8 [32];
  int local_b8;
  longlong local_b0;
  byte local_a8;
  byte local_a7;
  byte local_a6;
  byte local_a5;
  byte local_a4;
  byte local_a3;
  byte local_a2;
  char local_a1;
  ushort local_a0;
  undefined2 local_9e;
  undefined4 local_9c;
  undefined4 local_98;
  longlong local_90;
  longlong *plStack_88;
  byte local_80;
  byte local_7f;
  byte local_7e;
  byte local_7d;
  byte local_7c;
  byte local_7b;
  byte local_7a;
  byte local_79;
  undefined4 local_78;
  undefined4 local_74;
  undefined4 local_70 [2];
  longlong local_68;
  longlong *plStack_60;
  longlong local_58;
  longlong local_50;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_d8;
  local_b8 = param_3;
  local_b0 = param_2;
  FUN_140062940(*(undefined8 *)(param_1 + 8),&local_58);
  local_68 = 0;
  plStack_60 = (longlong *)0x0;
  plVar8 = (longlong *)FUN_140062940(*(undefined8 *)(param_1 + 8),&local_a8);
  dVar4 = DAT_1403986d0;
  plVar13 = plStack_60;
  plVar12 = plStack_60;
  if ((longlong)(ulonglong)*(uint *)(param_2 + 4) <= ((plVar8[1] - local_50) - local_58) + *plVar8)
  {
LAB_1400628b5:
    uVar11 = 1;
    plVar12 = plVar13;
LAB_1400628b7:
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      plVar13 = plVar12 + 1;
      lVar10 = *plVar13;
      *(int *)plVar13 = (int)*plVar13 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
        (**(code **)*plVar12)(plVar12);
        LOCK();
        piVar1 = (int *)((longlong)plVar12 + 0xc);
        iVar7 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
        }
      }
    }
    return uVar11;
  }
  do {
    local_90 = 0;
    plStack_88 = (longlong *)0x0;
    FUN_14004cee0(&local_90);
    if (param_3 != 1) {
      if (param_3 < 4) {
        local_a1 = '\0';
        local_9e = 0;
        FUN_140062c20(*(undefined8 *)(param_1 + 8),&local_a8,0x14);
        plVar13 = *(longlong **)(param_1 + 8);
        if ((*(int *)((longlong)*(int *)(*plVar13 + 4) + 0x10 + (longlong)plVar13) == 0) &&
           (plVar13[1] == 0x14)) {
          *(uint *)(local_90 + 0x24) = (uint)local_a8;
          *(uint *)(local_90 + 0x28) = (uint)local_a7;
          *(uint *)(local_90 + 0x2c) = (uint)local_a6;
          *(uint *)(local_90 + 0x30) = (uint)local_a5;
          *(uint *)(local_90 + 0x34) = (uint)local_a4;
          uVar5 = (uint)local_a3;
LAB_1400625bb:
          *(uint *)(local_90 + 0x38) = uVar5;
          *(uint *)(local_90 + 0x3c) = (uint)local_a2;
          *(int *)(local_90 + 0x40) =
               (int)((dVar4 / *(double *)(param_1 + 0x20)) * (double)local_a0);
          *(undefined4 *)(local_90 + 0x4c) = local_9c;
          uVar6 = local_98;
          goto LAB_1400625ee;
        }
      }
      else if (param_3 < 5) {
        local_a3 = 0;
        local_9e = 0;
        FUN_140062c20(*(undefined8 *)(param_1 + 8),&local_a8,0x14);
        plVar13 = *(longlong **)(param_1 + 8);
        if ((*(int *)((longlong)*(int *)(*plVar13 + 4) + 0x10 + (longlong)plVar13) == 0) &&
           (plVar13[1] == 0x14)) {
          *(uint *)(local_90 + 0x24) = (uint)local_a8;
          *(uint *)(local_90 + 0x28) = (uint)local_a7;
          *(uint *)(local_90 + 0x2c) = (uint)local_a6;
          *(uint *)(local_90 + 0x30) = (uint)local_a5;
          *(uint *)(local_90 + 0x34) = (uint)local_a4;
          uVar5 = (uint)local_a1;
          goto LAB_1400625bb;
        }
      }
LAB_14006287d:
      plVar8 = plStack_88;
LAB_140062881:
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar13 = plVar8 + 1;
        lVar10 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar10 == 1) {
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
      uVar11 = 0;
      goto LAB_1400628b7;
    }
    FUN_140062c20(*(undefined8 *)(param_1 + 8),&local_80,0x10);
    plVar13 = *(longlong **)(param_1 + 8);
    if ((*(int *)((longlong)*(int *)(*plVar13 + 4) + 0x10 + (longlong)plVar13) != 0) ||
       (plVar13[1] != 0x10)) goto LAB_14006287d;
    *(uint *)(local_90 + 0x24) = (uint)local_80;
    *(uint *)(local_90 + 0x28) = (uint)local_7f;
    *(uint *)(local_90 + 0x2c) = (uint)local_7e;
    *(uint *)(local_90 + 0x30) = (uint)local_7d;
    *(uint *)(local_90 + 0x34) = (uint)local_7c;
    *(uint *)(local_90 + 0x38) = (uint)local_7b;
    *(uint *)(local_90 + 0x3c) = (uint)local_7a;
    *(int *)(local_90 + 0x40) = (int)((dVar4 / *(double *)(param_1 + 0x20)) * (double)local_79);
    *(undefined4 *)(local_90 + 0x4c) = local_78;
    uVar6 = local_74;
LAB_1400625ee:
    lVar10 = local_90;
    *(undefined4 *)(local_90 + 0x50) = uVar6;
    if (*(ushort *)(param_1 + 0x28) < 4) {
      iVar7 = *(int *)(local_90 + 0x3c);
      if (iVar7 < 1) {
        iVar7 = 1;
      }
      else if (0x10 < iVar7) {
        iVar7 = 0x10;
      }
      *(int *)(local_90 + 0x3c) = iVar7;
      iVar9 = *(int *)(local_90 + 0x38);
      if (iVar9 < 0) {
        iVar9 = 0;
      }
      else if (0x10 - iVar7 < iVar9) {
        iVar9 = 0x10 - iVar7;
      }
      *(int *)(local_90 + 0x38) = iVar9;
      iVar7 = *(int *)(local_90 + 0x40);
      if (iVar7 < 0) {
        iVar7 = 0;
      }
      else if (0x32a0 < iVar7) {
        iVar7 = 0x32a0;
      }
LAB_140062690:
      *(int *)(local_90 + 0x40) = iVar7;
    }
    else if (*(ushort *)(param_1 + 0x28) < 5) {
      iVar7 = *(int *)(local_90 + 0x3c);
      if (iVar7 < 1) {
        iVar7 = 1;
      }
      else if (0x10 < iVar7) {
        iVar7 = 0x10;
      }
      *(int *)(local_90 + 0x3c) = iVar7;
      iVar9 = *(int *)(local_90 + 0x38);
      if (iVar9 < -0x10) {
        iVar9 = -0x10;
      }
      else if (0x20 - iVar7 < iVar9) {
        iVar9 = 0x20 - iVar7;
      }
      *(int *)(local_90 + 0x38) = iVar9;
      iVar7 = *(int *)(local_90 + 0x40);
      if (iVar7 < 0) {
        iVar7 = 0;
      }
      else if (0x168 < iVar7) {
        iVar7 = 0x168;
      }
      goto LAB_140062690;
    }
    if ((0xc < *(int *)(local_90 + 0x24) - 1U) || (uVar5 = *(uint *)(local_90 + 0x28), 6 < uVar5))
    goto LAB_14006287d;
    bVar15 = true;
    switch(*(int *)(local_90 + 0x24)) {
    case 5:
    case 6:
      bVar14 = uVar5 != 1;
      bVar15 = (uVar5 - 1 & 0xfffffffb) == 0;
      break;
    case 7:
      goto switchD_1400626ce_caseD_7;
    case 8:
    case 9:
      bVar15 = uVar5 == 1;
      FUN_140047610(local_68,&local_90);
      goto LAB_140062783;
    case 10:
      bVar15 = uVar5 == 1;
      bVar14 = !bVar15;
      break;
    default:
      goto switchD_1400626ce_default;
    }
    if (bVar14) {
switchD_1400626ce_caseD_7:
      FUN_140047610(local_68,&local_90);
LAB_140062783:
      lVar10 = local_90;
    }
    else {
switchD_1400626ce_default:
      lVar2 = *(longlong *)(param_1 + 0x10);
      *(undefined8 *)(local_90 + 0x70) = 0;
      plVar13 = *(longlong **)(local_90 + 0x78);
      *(undefined8 *)(local_90 + 0x78) = 0;
      if (plVar13 != (longlong *)0x0) {
        LOCK();
        piVar1 = (int *)((longlong)plVar13 + 0xc);
        iVar7 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar13 + 8))();
        }
      }
      plVar13 = *(longlong **)(lVar2 + 0x330);
      if (plVar13 == *(longlong **)(lVar2 + 0x338)) {
        FUN_1400207a0(lVar2 + 0x328,plVar13,&local_90);
        goto LAB_140062783;
      }
      *plVar13 = 0;
      plVar13[1] = 0;
      if (plStack_88 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_88 + 1) = (int)plStack_88[1] + 1;
        UNLOCK();
      }
      *plVar13 = lVar10;
      plVar13[1] = (longlong)plStack_88;
      *(longlong *)(lVar2 + 0x330) = *(longlong *)(lVar2 + 0x330) + 0x10;
    }
    plVar8 = plStack_88;
    plVar13 = plVar12;
    if (bVar15) {
      if (plStack_88 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_88 + 1) = (int)plStack_88[1] + 1;
        UNLOCK();
      }
      plVar13 = plVar8;
      local_68 = lVar10;
      plStack_60 = plStack_88;
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar3 = plVar12 + 1;
        lVar2 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar2 == 1) {
          (**(code **)*plVar12)(plVar12);
          LOCK();
          piVar1 = (int *)((longlong)plVar12 + 0xc);
          iVar7 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar12 + 8))(plVar12);
          }
        }
      }
    }
    plVar12 = plVar13;
    if (((*(short *)(param_1 + 0x28) != 0) && (*(int *)(lVar10 + 0x24) == 10)) &&
       (*(int *)(lVar10 + 0x28) == 1)) {
      FUN_140062c20(*(undefined8 *)(param_1 + 8),local_70,4);
      plVar3 = *(longlong **)(param_1 + 8);
      if ((*(int *)((longlong)*(int *)(*plVar3 + 4) + 0x10 + (longlong)plVar3) != 0) ||
         (plVar3[1] != 4)) goto LAB_140062881;
      *(undefined4 *)(lVar10 + 0x44) = local_70[0];
    }
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar3 = plVar8 + 1;
      lVar10 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar10 == 1) {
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
    plVar8 = (longlong *)FUN_140062940(*(undefined8 *)(param_1 + 8),&local_a8);
    if ((longlong)(ulonglong)*(uint *)(local_b0 + 4) <=
        ((plVar8[1] - local_50) - local_58) + *plVar8) goto LAB_1400628b5;
    param_3 = local_b8;
  } while( true );
}


=== FUN_14005c150 14005c150

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14005c150(longlong *param_1,longlong param_2)

{
  longlong lVar1;
  undefined1 auStack_58 [32];
  undefined1 local_38;
  undefined1 local_37;
  undefined1 local_36;
  undefined1 local_35;
  undefined1 local_34;
  undefined1 local_33;
  undefined1 local_32;
  undefined1 local_31;
  undefined2 local_30;
  undefined2 local_2e;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_20 [2];
  ulonglong local_18;
  
  local_18 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  lVar1 = *param_1;
  local_33 = 0;
  local_2e = 0;
  local_38 = *(undefined1 *)(lVar1 + 0x24);
  local_37 = *(undefined1 *)(lVar1 + 0x28);
  local_36 = *(undefined1 *)(lVar1 + 0x2c);
  local_35 = *(undefined1 *)(lVar1 + 0x30);
  local_34 = *(undefined1 *)(lVar1 + 0x34);
  local_31 = *(undefined1 *)(lVar1 + 0x38);
  local_32 = *(undefined1 *)(lVar1 + 0x3c);
  local_30 = *(undefined2 *)(lVar1 + 0x40);
  local_2c = *(undefined4 *)(lVar1 + 0x4c);
  local_28 = *(undefined4 *)(lVar1 + 0x50);
  FUN_14005c240(param_2 + 0x18,&local_38,0x14);
  *(int *)(param_2 + 4) = *(int *)(param_2 + 4) + 0x14;
  lVar1 = *param_1;
  if ((*(int *)(lVar1 + 0x24) == 10) && (*(int *)(lVar1 + 0x28) == 1)) {
    local_20[0] = *(undefined4 *)(lVar1 + 0x44);
    FUN_14005c240(param_2 + 0x18,local_20,4);
    *(int *)(param_2 + 4) = *(int *)(param_2 + 4) + 4;
  }
  return;
}


